import subprocess,hashlib,json,pathlib,collections
r='catcursor-upstream-review';old='96d3ba0cdf69181f7e100f278c1098d9a8d170eb';new='7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d'
g=lambda *a:subprocess.check_output(['git','-C',r,*a]);sha=lambda x:hashlib.sha256(x).hexdigest();rows=[]
def add(p,q,category,normalize=lambda x:x):
 a,b=g('show',old+':'+p),g('show',new+':'+q);an,bn=normalize(a),normalize(b);rows.append(dict(category=category,old_path=p,new_path=q,old_bytes=len(a),new_bytes=len(b),old_sha256=sha(a),new_sha256=sha(b),old_normalized_sha256=sha(an),new_normalized_sha256=sha(bn),raw_equal=a==b,normalized_equal=an==bn));assert an==bn,(p,q)
comments=lambda x:b'\n'.join(l for l in x.splitlines() if not l.lstrip().startswith(b'//'))
for p in g('ls-tree','-r','--name-only',old,'Windows/native/rig').decode().splitlines():
 if p.endswith('.h'):add(p,p.replace('Windows/native/','src/'),'rig-header',comments)
for f in ['clips.h','graphics.h','placement.h','frame_cache.h','frame_png.h','cursors.h','laser.h','sounds.h','sound_ids.h','startup.h','updates.h']:add('Windows/native/'+f,'src/'+f,'native-render-resource-header')
for p in g('ls-tree','-r','--name-only',old,'Resources').decode().splitlines():add(p,p if '/Sounds/' in p else p.replace('Resources/','Resources/upstream/'),'WAV' if '/Sounds/' in p else 'upstream-JS')
for f in ['AppIcon.ico','skins-preview.png']:add('Assets/'+f,'Assets/'+f,'asset')
add('LICENSE','LICENSE','license');add('Windows/native/rig/skins.json','src/rig/skins.json','skin-registry');add('Windows/native/skins.cjs','tools/rig/skins.cjs','truth-style',comments)
def manifest(x):
 a=json.loads(x);a.pop('generator');a.pop('source');return json.dumps(a,sort_keys=True,separators=(',',':')).encode()
add('Windows/native/rig/port-manifest.json','src/rig/port-manifest.json','port-manifest',manifest)
report=dict(upstream_old_commit=old,upstream_new_commit=new,release_url='https://github.com/libook/CatCursor-Windows/releases/tag/v1.6.0',scope='Comparing entire raw git blobs, excluding only standalone // path comments for selected headers; manifest omits two provenance path strings. Source math unchanged, new platform behavior separate.',normalization={'rig-header':'drop lines starting //; normalize line separators LF','truth-style':'same','port-manifest':'omit generator/source metadata strings; canonical JSON'},counts=dict(collections.Counter(x['category'] for x in rows)),all_normalized_equal=all(x['normalized_equal'] for x in rows),rows=rows)
p=pathlib.Path('catcursor-v04-integrated/qa/v16/upstream-render-diff.json');p.write_text(json.dumps(report,indent=2,ensure_ascii=False),encoding='utf-8');print(len(rows),report['counts'],sha(p.read_bytes()))
