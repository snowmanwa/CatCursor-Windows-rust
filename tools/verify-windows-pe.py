"""Verify the new EXE resource bytes and x64 GUI PE metadata (does not execute it)."""
from pathlib import Path
from struct import unpack_from
import hashlib, re, sys
p=Path(sys.argv[1]) if len(sys.argv)>1 else Path('target/x86_64-pc-windows-gnu/release/CatCursorRust.exe')
b=p.read_bytes()
u16=lambda o: unpack_from('<H',b,o)[0]
u32=lambda o: unpack_from('<I',b,o)[0]
pe=u32(0x3c)
assert b[:2]==b'MZ' and b[pe:pe+4]==b'PE\0\0'
assert u16(pe+4)==0x8664
n=u16(pe+6); opt=pe+24; assert u16(opt)==0x20b and u16(opt+68)==2
assert u32(opt+112+8*4)==0 # unsigned certificate table
rsrc_rva=u32(opt+112+8*2); sh=opt+u16(pe+20)
sections=[]
for i in range(n):
    o=sh+i*40; vs,va,rs,ro=unpack_from('<IIII',b,o+8); sections.append((va, max(vs,rs), ro))
def offset(rva):
    for va,sz,ro in sections:
        if va<=rva<va+sz:return ro+(rva-va)
    raise AssertionError(f'bad rva {rva:x}')
base=offset(rsrc_rva); resources={}
def scan(off,path):
    o=base+off
    named,ids=unpack_from('<HH',b,o+12)
    for i in range(named+ids):
        v,a=unpack_from('<II',b,o+16+i*8)
        assert not v&0x80000000
        if a&0x80000000:scan(a&0x7fffffff,path+(v,))
        else:
            rva,size=unpack_from('<II',b,base+a)
            start=offset(rva); resources[path+(v,)]=b[start:start+size]
scan(0,())
def find(t,n):
    out=[v for k,v in resources.items() if k[:2]==(t,n)]
    assert len(out)==1,(t,n)
    return out[0]
ids={name:int(num) for name,num in re.findall(r'#define\s+(IDR_SND_\w+)\s+(\d+)',Path('resources/sound_ids.h').read_text())}
maps=re.findall(r'^(IDR_SND_\w+)\s+RCDATA\s+"([^"]+)"',Path('resources/app.rc').read_text(),re.M)
assert len(ids)==len(maps)==36
for name,path in maps:assert find(10,ids[name])==Path(path).read_bytes(),path
assert len([k for k in resources if k[0]==3])==7
assert find(14,101)
manifest=find(24,1)
assert b'asInvoker' in manifest and b'PerMonitorV2' in manifest
assert find(5,300) # native dialog
assert find(16,1) # version
print(f'PASS x64 GUI PE; unsigned; {len(resources)} resources; 36/36 WAV byte-exact; 7 icon images, native settings dialog, version, PerMonitorV2 and asInvoker manifest')
print('SHA256',hashlib.sha256(b).hexdigest(),'bytes',len(b))
