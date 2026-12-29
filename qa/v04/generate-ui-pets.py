from PIL import Image
import csv,zipfile,hashlib,json,sys
import numpy as np
from pathlib import Path
root=Path(sys.argv[1]).resolve()
rows=list(csv.DictReader((root/'docs/windows-msvc-1516-final.csv').open(encoding='utf-8-sig')))
files=sys.argv[2:]
if len(files)!=4:raise SystemExit("Usage: python generate-ui-pets.py <repo> <4 raw parity artifact zip files>")
out=root/'assets/ui-pets';out.mkdir(exist_ok=True)
manifest=[]
for index in range(12):
 r=next((x for x in rows if x['skin'] and int(x['coat_index'])==index and x['action']=='sit' and int(x['frame_index'])==9 and int(x['direction_index'])==0),None)
 if not r: raise ValueError(index)
 n=int(r['sample_index']);fname=f'comparison/raw/{n:04d}.rust.bgra';b=None
 for f in files:
  with zipfile.ZipFile(f) as z:
   if fname in z.namelist():b=z.read(fname);break
 if b is None:raise ValueError(fname)
 assert hashlib.sha256(b).hexdigest()==r['rust_raw600_pixel_sha256']
 im=Image.frombytes('RGBA',(600,600),b,'raw','BGRA');bbox=im.getchannel('A').getbbox()
 crop=im.crop(bbox)
 # Resample premultiplied channel planes individually so antialiasing remains correct.
 w,h=crop.size;s=min(145/w,145/h);wh=(max(1,round(w*s)),max(1,round(h*s)))
 planes=[p.resize(wh,Image.Resampling.LANCZOS) for p in crop.split()]
 ar=np.asarray(Image.merge('RGBA',planes),dtype=np.uint8).copy()
 ar[:,:,:3]=np.minimum(ar[:,:,:3],ar[:,:,3:4])
 canvas=np.zeros((160,160,4),dtype=np.uint8);y=(160-wh[1])//2;x=(160-wh[0])//2;canvas[y:y+wh[1],x:x+wh[0]]=ar
 data=canvas[:,:,[2,1,0,3]].tobytes();p=out/(r['skin']+'.bgra');p.write_bytes(data)
 manifest.append({'skin':r['skin'],'source_sample_index':n,'source_rust_bgra_sha256':r['rust_raw600_pixel_sha256'],'source_frame':9,'bbox':bbox,'thumbnail_sha256':hashlib.sha256(data).hexdigest(),'width':160,'height':160,'format':'top-down BGRA premultiplied alpha'})
(out/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2))
print(len(manifest), sum(p.stat().st_size for p in out.glob('*.bgra')))
