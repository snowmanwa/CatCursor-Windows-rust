#!/usr/bin/env python3
"""Windows-only offscreen QA. Each Rust crop is generated from production code, not replay."""
import argparse, csv, hashlib, json, math, os, struct, subprocess, sys, time
from pathlib import Path
H=Path(__file__).resolve().parent
def sha(data):return hashlib.sha256(data).hexdigest()
def execute(exe,*args):
    result=subprocess.run([str(exe),*map(str,args)],capture_output=True,timeout=120)
    if result.returncode:
        raise RuntimeError(f'{exe.name}: exit={result.returncode} 0x{result.returncode&0xffffffff:08X}, stdout={result.stdout[-500:]!r}, stderr={result.stderr[-500:]!r}')
    return result.stdout.decode('utf-8','replace').strip()
def read_crop(path):
    b=path.read_bytes()
    if len(b)<28 or b[:8]!=b'CCROP001':raise ValueError(f'invalid header {path}')
    x,y,w,h=struct.unpack_from('<iiII',b,8)
    if not(1<=w<=1280 and 1<=h<=1280 and len(b)==24+w*h*4):raise ValueError(f'invalid geometry {path}')
    p=b[24:]; a=p[3::4]; premul=all(all(c<=aa for c,aa in zip(p[o::4],a)) for o in (0,1,2))
    tight=bool(any(a[:w]) and any(a[-w:]) and any(a[::w]) and any(a[w-1::w]))
    return dict(x=x,y=y,w=w,h=h,pixel_sha256=sha(p),crop_sha256=sha(b),premul=premul,tight=tight,pixels=p,odd_origin=bool(x%2 or y%2))
def over_alpha(p,a):
    # SourceConstantAlpha multiplies all premultiplied BGRA channels.
    # Materialized source model; this is NOT a desktop compositor screenshot.
    return p.translate(bytes((v*a+127)//255 for v in range(256)))
def validate_manifest(cases):
    expected={(c,d,s) for c in range(12) for d in [100,125,150,175,200] for s in [55,78,116]}
    if len(cases)!=180 or {(r['coat'],r['dpi'],r['size']) for r in cases}!=expected:raise ValueError('manifest not complete')
    for r in cases:
        assert r['scale']==r['dpi']/100*r['size']/200 and r['opacity']==[10,55,100] and (r['kind'],r['dir'],r['frame'])==(3,0,4)
def main():
    ap=argparse.ArgumentParser();ap.add_argument('--out',type=Path,default=H/'results');ap.add_argument('--cache-exe',type=Path,default=None,help='Optional actual production FrameCache + Motion entry path, required for full production pass');ap.add_argument('--keep-crops',action='store_true');args=ap.parse_args()
    out=args.out.resolve();out.mkdir(parents=True,exist_ok=True)
    cases=json.loads((H/'matrix.json').read_text());validate_manifest(cases)
    native_gen=H/'native_truth.exe';native_adapt=native_gen;live=H/'live_raster.exe';rust_command=H/'command_truth.exe'
    hashes={p.name:sha(p.read_bytes()) for p in [native_gen,rust_command,live]+([args.cache_exe.resolve()] if args.cache_exe else [])}
    rows=[];failures=[];start=time.monotonic()
    for r in cases:
      tag=r['name'];args0=[r[k] for k in ('coat','kind','dir','frame','scale')]
      f=out/(tag+'.ccg');a_path=out/(tag+'.cpp.crop');b_path=out/(tag+'.rust.crop');c_path=out/(tag+'.cache.crop')
      try:
        for p in (f,a_path,b_path,c_path):
          if p.exists():p.unlink()
        execute(native_gen,'commands',*args0,f);native_fixture_sha=sha(f.read_bytes())
        command_result=subprocess.run([str(rust_command),*map(str,args0)],capture_output=True,timeout=120)
        if command_result.returncode or command_result.stdout!=f.read_bytes():raise RuntimeError('strict native MSVC/Rust command mismatch: '+native_fixture_sha+' vs '+sha(command_result.stdout))
        execute(native_adapt,'crop',*args0,a_path);execute(live,*args0,b_path)
        a,b=read_crop(a_path),read_crop(b_path)
        c=None;alphas=None
        if args.cache_exe:
          msg=execute(args.cache_exe.resolve(),r['coat'],r['kind'],r['dir'],r['frame'],r['dpi'],r['size'],c_path)
          # actual production Motion::tick outputs alpha and scale for same DPI/size.
          meta=json.loads(msg);alphas=meta['alpha'];assert meta['scale']==r['scale'],meta
          c=read_crop(c_path)
        raw_match=a['crop_sha256']==b['crop_sha256'];cache_match=None if c is None else a['crop_sha256']==c['crop_sha256']
        quality=a['premul'] and b['premul'] and a['tight'] and b['tight'] and (c is None or c['premul'] and c['tight'])
        for ix,opacity in enumerate(r['opacity']):
          alpha=(opacity*255+50)//100
          act_alpha=alpha if alphas is None else alphas[ix]
          # Check each output independently. Straight alpha missing or incorrectly applied is a failure.
          pa,pb=over_alpha(a['pixels'],alpha),over_alpha(b['pixels'],act_alpha)
          pc=None if c is None else over_alpha(c['pixels'],act_alpha)
          row={k:r[k] for k in ('name','skin','coat','dpi','sizeLabel','size','scale','kind','dir','frame')}
          row.update(opacity=opacity,source_constant_alpha=alpha,actual_motion_alpha=None if alphas is None else act_alpha,cpp_command_sha256=native_fixture_sha,rust_command_sha256=sha(command_result.stdout),command_match=True)
          for pre,v in [('cpp',a),('rust',b),('cache',c)]:
            for k in ('x','y','w','h','pixel_sha256','crop_sha256','premul','tight','odd_origin'):row[pre+'_'+k]=None if v is None else v[k]
          row.update(source_alpha_cpp_sha256=sha(pa),source_alpha_rust_sha256=sha(pb),source_alpha_cache_sha256=None if pc is None else sha(pc),raw_match=raw_match,cache_match=cache_match,alpha_match=pa==pb and (pc is None or pa==pc) and alpha==act_alpha,quality=quality)
          row['pass']=row['raw_match'] and row['quality'] and row['alpha_match'] and (cache_match is not False)
          rows.append(row)
        if not all(q['pass'] for q in rows[-3:]):failures.append(tag+': pixel/crop/alpha/quality mismatch')
      except Exception as e:failures.append(tag+': '+str(e))
      finally:
        if not args.keep_crops:
          for p in (f,a_path,b_path,c_path):
            if p.exists():p.unlink()
      if len(rows)%30==0: print(f'{tag}: {len(rows)} data rows, {len(failures)} failures',flush=True)
    odd=sum(1 for r in rows if r['opacity']==100 and r['cpp_odd_origin'])
    if not odd:failures.append('no odd crop origin exercised')
    if len(rows)!=540:failures.append(f'expected 540 rows, got {len(rows)}')
    report=dict(host=sys.platform,scope='native MSVC original vs actual Rust offscreen, strict command equality before crop; global alpha materialized source calculation, NOT desktop compositor',cache_entry_tested=bool(args.cache_exe),binaries_sha256=hashes,case_count=180,row_count=len(rows),odd_crop_origin_cases=odd,pass_count=sum(r['pass'] for r in rows),seconds=time.monotonic()-start,failures=failures,rows=rows)
    (out/'report.json').write_text(json.dumps(report,indent=2))
    if rows:
      with (out/'results.csv').open('w',newline='',encoding='utf-8-sig') as fp:
        w=csv.DictWriter(fp,fieldnames=rows[0].keys());w.writeheader();w.writerows(rows)
    print(json.dumps({k:v for k,v in report.items() if k!='rows'},indent=2),flush=True)
    return 1 if failures else 0
if __name__=='__main__':sys.exit(main())
