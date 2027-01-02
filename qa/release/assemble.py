#!/usr/bin/env python3
"""Assemble exact tested native candidate bytes; verify again after artifact roundtrip."""
import argparse
import hashlib
import io
import json
import pathlib as P
import re
import shutil
import struct
import zipfile
from version import resolve
from repo_identity import OLD_REPOSITORY, NEW_REPOSITORY, OFFICIAL_REPOSITORIES, fixture_repository

MACHINE = {'x64': 0x8664, 'arm64': 0xaa64}
PACK_SHA = 'c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
SETUP_CHECKS = ('native_startup','prefs_cache_preserved','owned_startup_removed',
                'foreign_startup_preserved','mutex_blocked','wrong_arch_rejected',
                'unmanaged_portable_rejected','english_install','chinese_install')
ZIP_MEMBERS = {'CatCursorRust.exe','LICENSE','NOTICE.md','README.txt','SHA256.txt','THIRD-PARTY-LICENSES.txt'}

def require(ok, message):
    if not ok:
        raise ValueError(message)

def digest(raw):
    return hashlib.sha256(raw).hexdigest()

def file_meta(path):
    raw = path.read_bytes()
    return {'name':path.name,'bytes':len(raw),'sha256':digest(raw)}

def read_json(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))

def pe(raw, arch):
    require(len(raw) >= 64 and raw[:2] == b'MZ', f'{arch}: invalid DOS header')
    off = struct.unpack_from('<I',raw,60)[0]
    require(64 <= off <= len(raw)-94 and raw[off:off+4] == b'PE\0\0', f'{arch}: invalid PE offset')
    flags = struct.unpack_from('<H',raw,off+22)[0]
    require(struct.unpack_from('<H',raw,off+4)[0] == MACHINE[arch]
            and struct.unpack_from('<H',raw,off+24)[0] == 0x20b
            and flags & 2 and not flags & 0x2000
            and struct.unpack_from('<H',raw,off+24+68)[0] == 2,
            f'{arch}: not native GUI PE32+ EXE')

def exact_meta(path, meta):
    require(file_meta(path) == {k:meta[k] for k in ('name','bytes','sha256')},
            f'bad metadata for {path.name}')

def zip_gate(path, exe, licenses, version, arch):
    # v1.4 ZIP budget; keep in sync with package-candidate.py's hard gate.
    require(path.stat().st_size <= 4_500_000, f'{arch}: ZIP hard limit exceeded')
    with zipfile.ZipFile(path) as z:
        require(z.testzip() is None and len(z.namelist()) == len(ZIP_MEMBERS)
                and set(z.namelist()) == ZIP_MEMBERS, f'{arch}: unexpected ZIP members')
        require(z.read('CatCursorRust.exe') == exe and z.read('THIRD-PARTY-LICENSES.txt') == licenses,
                f'{arch}: ZIP payload differs')
        require(z.read('SHA256.txt').decode('ascii').splitlines() == [f'{digest(exe)}  CatCursorRust.exe'],
                f'{arch}: inner checksum differs')
        readme = z.read('README.txt').decode('utf-8')
        require(readme.startswith(f'ChasePaw v{version} - native Windows {arch} portable package')
                and 'NOT RELEASED' not in readme and 'rename test candidate' not in readme,
                f'{arch}: ZIP README still describes a candidate')

def verify(out, version, source):
    manifest = read_json(out/'build-manifest.json')
    require(manifest['version'] == version and manifest['source_commit'] == source
            and manifest['release_commit'] == source
            and manifest['candidate_only'] is True and manifest['published'] is False,
            'not an exact unpublished candidate manifest')
    require(set(manifest['architectures']) == set(MACHINE), 'missing architecture')
    sums = {}
    for line in (out/'SHA256SUMS.txt').read_text(encoding='ascii').splitlines():
        require(bool(re.fullmatch(r'[0-9a-f]{64}  [A-Za-z0-9._-]+',line)), 'malformed checksum line')
        h,n = line.split('  ')
        require(n.lower() not in (k.lower() for k in sums), 'duplicate checksum filename')
        sums[n] = h
    expected = {'build-manifest.json'}
    for arch,machine in MACHINE.items():
        a = manifest['architectures'][arch]
        base = f'ChasePaw-v{version}-Windows-{arch}'
        for key,name in [('exe',f'CatCursor-Rust-v{version}-Windows-{arch}.exe'),
                         ('display_exe',base+'.exe'),('zip',base+'.zip'),('setup',base+'-Setup.exe'),
                         ('license',f'THIRD-PARTY-LICENSES-{arch}.txt')]:
            require(a[key]['name'] == name, f'{arch}: unexpected {key} filename')
            expected.add(name)
            exact_meta(out/name,a[key])
        require(a['pe_machine'] == f'0x{machine:04x}' and
                isinstance(a['native_tests_passed'],int) and a['native_tests_passed']>0,
                f'{arch}: missing native evidence')
        raw=(out/a['exe']['name']).read_bytes()
        require(raw == (out/a['display_exe']['name']).read_bytes(),f'{arch}: compatibility alias mismatch')
        pe(raw,arch)
        zip_gate(out/a['zip']['name'],raw,(out/a['license']['name']).read_bytes(),version,arch)
        proof = a['setup_test']
        require(proof['source_commit']==source and proof['architecture']==arch and proof['version']==version
                and proof['setup_sha256']==a['setup']['sha256']
                and proof['installed_sha256']==a['exe']['sha256']
                and proof['third_party_sha256']==a['license']['sha256']
                and all(proof[k] is True for k in SETUP_CHECKS),f'{arch}: invalid native installer proof')
    require(set(sums)==expected and {p.name for p in out.iterdir()}==expected|{'SHA256SUMS.txt'},'unexpected output files')
    require(all(digest((out/n).read_bytes())==h for n,h in sums.items()),'candidate SHA256SUMS mismatch')
    print(f'CANDIDATE_VERIFIED v{version} source={source}, x64/arm64, {len(sums)} verified hashes')
    return manifest

def assemble(a, version):
    require(a.stage and a.proofs and a.run, 'stage, installer proofs, run ID required')
    out=a.out
    out.mkdir()
    report={'version':version,'source_commit':a.source,'release_commit':a.source,
            'workflow_run':a.run,'candidate_only':True,'published':False,
            'physical_windows_tested':False,'user_specific_network_reproduced':False,
            'native_tests_verified':True,'native_setup_tests_verified':True,
            'end_to_end_previous_version_upgrade_tested_by_this_workflow':False,
            'performance_and_render_regression_tested_by_this_workflow':False,'architectures':{}}
    for arch,machine in MACHINE.items():
        d = a.stage/arch
        m = read_json(d/'build-manifest.json')
        native = read_json(d/'build-proof.json')
        proof = read_json(a.proofs/arch/'setup-proof.json')
        require(m['source_commit']==native['source_commit']==a.source and
                m['version']==native['version']==version and m['architecture']==native['architecture']==arch,
                f'{arch}: stale proof/source/version')
        require(m['hard_gate_ok'] and m['embedded_pack']['gate_ok'] and
                m['embedded_pack']['sha256']==PACK_SHA and m['embedded_pack']['exact_occurrences']==1
                and m['candidate_only'] and not m['published'],
                f'{arch}: embedded pack/size gate failure')
        require(native['pe_machine']==f'0x{machine:04x}' and native['native_tests_passed']>0
                and native['startup_bench']=='passed' and native['dynamic_msvc_runtime'] is False,
                f'{arch}: native tests/startup evidence missing')
        name=f'ChasePaw-v{version}-candidate-Windows-{arch}'
        require(m['exe']['name']==name+'.exe' and m['zip']['name']==name+'.zip'
                and m['third_party_licenses']['name']=='THIRD-PARTY-LICENSES.txt',
                f'{arch}: malformed input filenames')
        for kind in ('exe','zip','third_party_licenses'):
            exact_meta(d/m[kind]['name'],m[kind])
        raw=(d/m['exe']['name']).read_bytes()
        licenses=(d/m['third_party_licenses']['name']).read_bytes()
        require(m['exe']['sha256']==native['exe']['sha256'] and m['exe']['bytes']==native['exe']['bytes'],
                f'{arch}: executable differs from native tested build')
        pe(raw,arch)
        zip_gate(d/m['zip']['name'],raw,licenses,version,arch)
        base=f'ChasePaw-v{version}-Windows-{arch}'
        legacy=f'CatCursor-Rust-v{version}-Windows-{arch}.exe'
        dest=out/(base+'.exe')
        dest.write_bytes(raw)
        (out/legacy).write_bytes(raw)
        shutil.copyfile(d/m['zip']['name'],out/(base+'.zip'))
        shutil.copyfile(d/(base+'-Setup.exe'),out/(base+'-Setup.exe'))
        (out/f'THIRD-PARTY-LICENSES-{arch}.txt').write_bytes(licenses)
        helper_path=a.proofs/arch/'legacy-helper-status.json'
        helper=read_json(helper_path) if helper_path.is_file() else {'result':'UNTESTED','reason':'No real helper test for this version'}
        if helper.get('actual_old_helper'):
            require(helper['architecture']==arch and helper['candidate_version']==version
                    and helper['new_sha256']==digest(raw) and helper['backup_exact'] and helper['legacy_marker_exact']
                    and helper['native_health_handoff'] and helper['tested_elevated'] is False,
                    f'{arch}: real old helper proof mismatch')
        else:
            require(helper.get('result')=='UNTESTED',f'{arch}: ambiguous helper status')
        report['architectures'][arch]={'pe_machine':f'0x{machine:04x}',
                  'exe':file_meta(out/legacy),'display_exe':file_meta(dest),
                  'zip':file_meta(out/(base+'.zip')),'setup':file_meta(out/(base+'-Setup.exe')),
                  'license':file_meta(out/f'THIRD-PARTY-LICENSES-{arch}.txt'),
                  'native_tests_passed':native['native_tests_passed'],'native_build':native,'setup_test':proof,'legacy_helper_test':helper}
    (out/'build-manifest.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    (out/'SHA256SUMS.txt').write_text(''.join(f'{digest(p.read_bytes())}  {p.name}\n' for p in sorted(out.iterdir())),encoding='ascii')
    verify(out,version,a.source)

def prepare_fixture(package, fixture, manifest, repository=OLD_REPOSITORY):
    repository = fixture_repository(repository)
    # A representative API envelope from actual candidate bytes, not an actual GitHub response.
    fixture.mkdir()
    tag='v'+manifest['version']
    records=[]
    for p in sorted(package.iterdir()):
        meta=file_meta(p)
        records.append({'name':meta['name'],'size':meta['bytes'],'digest':'sha256:'+meta['sha256'],
                        'state':'uploaded','browser_download_url':
                        f'https://github.com/{repository}/releases/download/{tag}/{p.name}'})
        if p.name.endswith('.exe') or p.name in ('build-manifest.json','SHA256SUMS.txt'):
            shutil.copyfile(p,fixture/p.name)
    (fixture/'api.json').write_text(json.dumps({'tag_name':tag,'draft':False,'prerelease':False,
                    'body':'Synthetic candidate envelope - NOT public','assets':records}),encoding='utf-8')

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--out',type=P.Path,required=True)
    p.add_argument('--stage',type=P.Path)
    p.add_argument('--proofs',type=P.Path)
    p.add_argument('--root',type=P.Path,default=P.Path('.'))
    p.add_argument('--source',required=True)
    p.add_argument('--run',type=int)
    p.add_argument('--verify',action='store_true')
    p.add_argument('--fixture',type=P.Path)
    p.add_argument('--fixture-repository',choices=OFFICIAL_REPOSITORIES,default=OLD_REPOSITORY,
                   help='explicit synthetic browser_download_url repository (legacy defaults to old)')
    a=p.parse_args()
    require(bool(re.fullmatch(r'[0-9a-f]{40}',a.source)),'bad source commit')
    version,_=resolve(a.root)
    if not a.verify:
        assemble(a,version)
    else:
        manifest=verify(a.out,version,a.source)
        if a.fixture:
            prepare_fixture(a.out,a.fixture,manifest,a.fixture_repository)
if __name__=='__main__':
    main()
