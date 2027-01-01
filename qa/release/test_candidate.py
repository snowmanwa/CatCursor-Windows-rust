"""In-memory contract checks. Actual native payload verification remains in CI."""
import io
import pathlib
import tempfile
import json
import struct
import types
import unittest
import zipfile
from unittest.mock import patch
from assemble import pe, zip_gate, verify, digest, MACHINE, SETUP_CHECKS, prepare_fixture
from repo_identity import REPOSITORY_ID, OLD_REPOSITORY, NEW_REPOSITORY, official_ci_repository
from version import stable, resolve

VERSION='1.0.1'
SOURCE='a'*40

class MemoryPath(io.BytesIO):
    """Minimal virtual paths without filesystem or process side effects."""
    def __init__(self, files, name=''):
        self.files, self.path=files,name
        self.name=name.rsplit('/',1)[-1]
        super().__init__(files.get(name,b''))
    def __truediv__(self, name):
        return MemoryPath(self.files,(self.path+'/' if self.path else '')+name)
    def read_bytes(self):
        return self.files[self.path]
    def read_text(self, encoding='utf-8'):
        return self.read_bytes().decode(encoding)
    def stat(self):
        return types.SimpleNamespace(st_size=len(self.read_bytes()))
    def iterdir(self):
        prefix=self.path+'/' if self.path else ''
        for name in sorted(set(n[len(prefix):].split('/')[0] for n in self.files if n.startswith(prefix))):
            yield self/name

def synthetic_pe(arch):
    b=bytearray(512);off=128
    b[:2]=b'MZ';struct.pack_into('<I',b,60,off)
    b[off:off+4]=b'PE\0\0'
    struct.pack_into('<H',b,off+4,MACHINE[arch])
    struct.pack_into('<HH',b,off+22,2,0x20b)
    struct.pack_into('<H',b,off+24+68,2)
    return bytes(b)

def synthetic_zip(exe, arch, readme=None):
    bio=io.BytesIO()
    with zipfile.ZipFile(bio,'w') as z:
        for n,b in {
            'CatCursorRust.exe':exe,'LICENSE':b'license','NOTICE.md':b'notice',
            'README.txt':(readme or f'ChasePaw v{VERSION} - native Windows {arch} portable package').encode(),
            'SHA256.txt':(digest(exe)+'  CatCursorRust.exe\r\n').encode(),
            'THIRD-PARTY-LICENSES.txt':b'notices'
        }.items():
            z.writestr(n,b)
    return bio.getvalue()

def candidate():
    files={}
    report={'version':VERSION,'source_commit':SOURCE,'release_commit':SOURCE,'candidate_only':True,
            'published':False,'architectures':{}}
    def meta(name,raw):
        files[name]=raw
        return {'name':name,'bytes':len(raw),'sha256':digest(raw)}
    for arch,machine in MACHINE.items():
        raw=synthetic_pe(arch);base=f'ChasePaw-v{VERSION}-Windows-{arch}'
        m={'exe':meta(f'CatCursor-Rust-v{VERSION}-Windows-{arch}.exe',raw),
           'display_exe':meta(base+'.exe',raw),'zip':meta(base+'.zip',synthetic_zip(raw,arch)),
           'setup':meta(base+'-Setup.exe',b'synthetic installer fixture'),
           'license':meta(f'THIRD-PARTY-LICENSES-{arch}.txt',b'notices'),
           'pe_machine':f'0x{machine:04x}','native_tests_passed':1}
        m['setup_test']={**{k:True for k in SETUP_CHECKS},'source_commit':SOURCE,
                        'architecture':arch,'version':VERSION,'setup_sha256':m['setup']['sha256'],
                        'installed_sha256':m['exe']['sha256'],'third_party_sha256':m['license']['sha256']}
        report['architectures'][arch]=m
    files['build-manifest.json']=json.dumps(report).encode()
    files['SHA256SUMS.txt']=''.join(f'{digest(raw)}  {name}\n' for name,raw in sorted(files.items())).encode()
    return files

class CandidateContract(unittest.TestCase):
    def test_future_stable_version_and_pe_metadata(self):
        v='1.3.42'
        root=MemoryPath({'Cargo.toml':f'[package]\nversion="{v}"\n'.encode(),
                         'Cargo.lock':f'[[package]]\nname="catcursor-rust"\nversion="{v}"\n'.encode(),
                         'resources/app.rc':(f' FILEVERSION 1,3,42,0\n PRODUCTVERSION 1,3,42,0\n'
                            f'VALUE "FileVersion", "{v}"\nVALUE "ProductVersion", "{v}"\n'
                            'VALUE "ProductName", "CatCursor Rust"\nVALUE "FileDescription", "ChasePaw for Windows"\n').encode()})
        with patch('version.subprocess.check_output',return_value='v1.0.1\nv1.3.41\nv1.3.42\nv1.4.0-beta\n'):
            self.assertEqual(resolve(root),(v,'v1.3.41'))
            root.files['Cargo.lock']=root.files['Cargo.lock'].replace(b'1.3.42',b'1.3.41')
            with self.assertRaisesRegex(ValueError,'lock'): resolve(root)
        for bad in ['v1.0.1','1.0.1-beta','01.0.1','1.0','1.0.1/../2.0.0']:
            with self.assertRaises(ValueError): stable(bad)

    def test_architecture_and_pe_type(self):
        for arch in MACHINE:
            pe(synthetic_pe(arch),arch)
            with self.assertRaisesRegex(ValueError,'native GUI'):
                pe(synthetic_pe('arm64' if arch=='x64' else 'x64'),arch)
        with self.assertRaisesRegex(ValueError,'DOS'): pe(b'bad','x64')

    def test_zip_uses_exact_payload_and_public_ready_notes(self):
        raw=synthetic_pe('x64')
        path=MemoryPath({'fixture.zip':synthetic_zip(raw,'x64')},'fixture.zip')
        zip_gate(path,raw,b'notices',VERSION,'x64')
        with self.assertRaisesRegex(ValueError,'payload differs'):
            zip_gate(path,synthetic_pe('arm64'),b'notices',VERSION,'x64')
        bad=MemoryPath({'fixture.zip':synthetic_zip(raw,'x64','NOT RELEASED')},'fixture.zip')
        with self.assertRaisesRegex(ValueError,'README'): zip_gate(bad,raw,b'notices',VERSION,'x64')

    def test_complete_manifest_checksums_and_aliases(self):
        files=candidate()
        verify(MemoryPath(files),VERSION,SOURCE)
        name=f'ChasePaw-v{VERSION}-Windows-x64.exe'
        files[name]=files[name]+b'tampered bytes'
        with self.assertRaisesRegex(ValueError,'metadata'): verify(MemoryPath(files),VERSION,SOURCE)
        files=candidate()
        files['SHA256SUMS.txt']+=files['SHA256SUMS.txt'].splitlines()[0]+b'\n'
        with self.assertRaisesRegex(ValueError,'duplicate checksum'): verify(MemoryPath(files),VERSION,SOURCE)
        files=candidate()
        first=files['SHA256SUMS.txt'].splitlines()[0]
        files['SHA256SUMS.txt']=files['SHA256SUMS.txt'].replace(first,b'0'*64+first[64:],1)
        with self.assertRaisesRegex(ValueError,'SHA256SUMS mismatch'): verify(MemoryPath(files),VERSION,SOURCE)

    def test_official_packaging_identity_is_stable_across_rename(self):
        base={'GITHUB_SERVER_URL':'https://github.com','GITHUB_REPOSITORY_ID':REPOSITORY_ID}
        for slug in [OLD_REPOSITORY,NEW_REPOSITORY]:
            self.assertEqual(official_ci_repository({**base,'GITHUB_REPOSITORY':slug}),slug)
        for wrong in ['1','0','1516715243','',None]:
            for slug in [OLD_REPOSITORY,NEW_REPOSITORY]:
                with self.assertRaisesRegex(ValueError,'ID mismatch'):
                    official_ci_repository({**base,'GITHUB_REPOSITORY_ID':wrong,'GITHUB_REPOSITORY':slug})
        for bad in ['other/ChasePaw','snowmanwa/ChasePaw/extra','snowmanwa/ChasePaw?x=1','snowmanwa/Other',None]:
            with self.assertRaisesRegex(ValueError,'repository name'):
                official_ci_repository({**base,'GITHUB_REPOSITORY':bad})
        with self.assertRaisesRegex(ValueError,'GitHub.com'):
            official_ci_repository({**base,'GITHUB_SERVER_URL':'https://github.com.attacker.invalid',
                                    'GITHUB_REPOSITORY':NEW_REPOSITORY})

    def test_both_synthetic_release_envelopes_keep_same_candidate_bytes(self):
        files=candidate()
        with tempfile.TemporaryDirectory() as tmp:
            root=pathlib.Path(tmp);pkg=root/'package';pkg.mkdir()
            for name,raw in files.items():
                (pkg/name).write_bytes(raw)
            manifest=verify(pkg,VERSION,SOURCE)
            old=root/'old';new=root/'new'
            # Legacy parsers explicitly receive the default OLD envelope.
            prepare_fixture(pkg,old,manifest)
            prepare_fixture(pkg,new,manifest,repository=NEW_REPOSITORY)
            for directory,slug in [(old,OLD_REPOSITORY),(new,NEW_REPOSITORY)]:
                api=json.loads((directory/'api.json').read_text(encoding='utf-8'))
                self.assertEqual(api['tag_name'],'v'+VERSION)
                self.assertEqual(len(api['assets']),len(files))
                for x in api['assets']:
                    self.assertEqual(x['browser_download_url'],f'https://github.com/{slug}/releases/download/v{VERSION}/{x["name"]}')
                    self.assertEqual(x['digest'],'sha256:'+digest(files[x['name']]))
                for arch in MACHINE:
                    legacy=f'CatCursor-Rust-v{VERSION}-Windows-{arch}.exe'
                    branded=f'ChasePaw-v{VERSION}-Windows-{arch}.exe'
                    self.assertEqual((directory/legacy).read_bytes(),(directory/branded).read_bytes())
                self.assertEqual((directory/'build-manifest.json').read_bytes(),files['build-manifest.json'])
                self.assertEqual((directory/'SHA256SUMS.txt').read_bytes(),files['SHA256SUMS.txt'])
            forbidden=root/'wrong'
            with self.assertRaisesRegex(ValueError,'repository name'):
                prepare_fixture(pkg,forbidden,manifest,repository='other/ChasePaw')
            self.assertFalse(forbidden.exists())

if __name__=='__main__':
    unittest.main()
