from pathlib import Path
from PIL import Image, ImageChops
import hashlib, json
root=Path('native-recording')
report={}
for name in ('laser-chase','yarn-push'):
    frames=[Image.open(p).convert('RGB') for p in sorted((root/name).glob('*.png'))]
    assert len(frames)==120
    bg=Image.new('RGB',frames[0].size,(237,240,242))
    boxes=[ImageChops.difference(f,bg).getbbox() for f in frames]
    assert all(boxes)
    x0=min(b[0] for b in boxes);y0=min(b[1] for b in boxes);x1=max(b[2] for b in boxes);y1=max(b[3] for b in boxes)
    x0=max(0,x0-12);y0=max(0,y0-12);x1=min(frames[0].width,x1+12);y1=min(frames[0].height,y1+12)
    scale=min(1,420/(x1-x0),300/(y1-y0))
    size=(round((x1-x0)*scale),round((y1-y0)*scale))
    result=[]
    for f in frames:
        f=f.crop((x0,y0,x1,y1))
        if f.size!=size:f=f.resize(size,Image.Resampling.LANCZOS)
        dst=Image.new('RGB',(420,300),(237,240,242));dst.paste(f,((420-size[0])//2,(300-size[1])//2));result.append(dst)
    # Continuous palette across the animation, using actual source pixels only.
    sample=Image.new('RGB',(420*4,300*4))
    for idx in range(16):sample.paste(result[round(idx*119/15)],((idx%4)*420,(idx//4)*300))
    palette=sample.quantize(colors=192,method=Image.Quantize.MEDIANCUT)
    indexed=[f.quantize(palette=palette,dither=Image.Dither.NONE) for f in result]
    durations=[30 if i%3!=2 else 40 for i in range(120)]
    path=root/(name+'.gif');indexed[0].save(path,save_all=True,append_images=indexed[1:],duration=durations,loop=0,optimize=True,disposal=1)
    with Image.open(path) as out:
        times=[];distinct=set()
        for i in range(out.n_frames):
            out.seek(i);times.append(out.info.get('duration',0));distinct.add(hashlib.sha256(out.convert('RGB').tobytes()).hexdigest())
        assert out.size==(420,300) and sum(times)==4000 and len(distinct)>75
        report[name]={'bytes':path.stat().st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'git_blob':hashlib.sha1(b'blob '+str(path.stat().st_size).encode()+b'\0'+path.read_bytes()).hexdigest(),'source_frames':120,'gif_frames':out.n_frames,'distinct':len(distinct),'duration_ms':sum(times),'crop':[x0,y0,x1,y1],'scale':scale}
    result[32].save(root/(name+'-preview.png'))
(root/'gif-proof.json').write_text(json.dumps(report,indent=2),encoding='utf8')
print(json.dumps(report,indent=2))
