"""Only actual Native Motion frames; fixed world crop, no per-frame recenter."""
from pathlib import Path
from PIL import Image, ImageDraw
import json, math
root=Path('native-wall-world')
for name in ('left','right','art-left','art-right'):
 side='left' if name.endswith('left') else 'right'
 art=name.startswith('art-')
 p=root/name
 if not (p/'manifest.json').exists():
  print('no actual export',side);continue
 rows=json.loads((p/'manifest.json').read_text())
 if not rows: print('no actual frames',side);continue
 ims=[Image.open(p/r['png']).convert('RGBA') for r in rows]
 boxes=[im.getbbox() for im in ims if im.getbbox()]
 wall=round(rows[0]['wall_x']-rows[0]['world_origin'][0])
 physical=wall if art else (0 if side=='left' else 2500)-rows[0]['world_origin'][0]
 left=max(0,min(min(b[0] for b in boxes),wall,physical)-14)
 right=min(ims[0].width,max(max(b[2] for b in boxes),wall,physical)+14)
 top=max(0,min(b[1] for b in boxes)-14)
 bottom=min(ims[0].height,max(b[3] for b in boxes)+14)
 box=(left,top,right,bottom)
 k=min(3.5,440/(right-left),330/(bottom-top))
 def canvas(im,label=None):
  im=im.crop(box)
  base=Image.new('RGBA',im.size,'#eef3fa')
  d=ImageDraw.Draw(base);x=wall-left;edge=physical-left
  if side=='left':d.rectangle((0,0,x-1,base.height),fill='#d5e1ed')
  else:d.rectangle((x+1,0,base.width,base.height),fill='#d5e1ed')
  d.line((x,0,x,base.height),fill='#8399a8',width=1)
  if not art: d.line((edge,0,edge,base.height),fill='#aab7c1',width=1)
  base.alpha_composite(im)
  base=base.convert('RGB').resize((round(base.width*k),round(base.height*k)),Image.Resampling.LANCZOS)
  out=Image.new('RGB',(base.width,base.height+27),'#eef3fa');out.paste(base,(0,0))
  if label:ImageDraw.Draw(out).text((8,out.height-21),label,fill='#293540')
  return out
 frames=[canvas(im,('Native rig art study (not production edge) | ' if art else 'Actual native Motion | ')+side+' wall') for im in ims]
 # Exact 60 Hz samples, duration quantized for GIF, with labeled final hold.
 ts=[r['seconds'] for r in rows];durations=[10*(round(ts[i+1]*100)-round(ts[i]*100)) for i in range(len(rows)-1)]+[500]
 frames[0].save(root/f'wall-{name}-actual.gif',save_all=True,append_images=frames[1:],duration=durations,loop=0,disposal=2)
 phases=[(0.,'Approach'),(.19,'Raise paws'),(.30,'Both grasp'),(.46,'Stretch'),(.61,'Hold'),(.71,'Release one'),(.82,'Lower'),(.94,'Settle')]
 board=Image.new('RGB',(1440,780),'#eef3fa');d=ImageDraw.Draw(board)
 d.text((12,753),('INTERNAL-WALL NATIVE RIG RESEARCH - NOT THE PRODUCTION MONITOR EDGE' if art else 'ACTUAL PRODUCTION MOTION WITH FIXED MONITOR WALL'),fill='#293540')
 for j,(u,label) in enumerate(phases):
  i=min(range(len(rows)),key=lambda i:abs(rows[i]['proof']['u']-u))
  im=canvas(ims[i]);im.thumbnail((332,285),Image.Resampling.LANCZOS)
  x=j%4*360;y=j//4*375;board.paste(im,(x+(360-im.width)//2,y+34));d.text((x+12,y+10),label,fill='#293540')
  f=rows[i]['proof'];d.text((x+12,y+330),f"u={f['u']:.3f} | torso {f['torso_ratio']:.2f}x | wall contacts {sum(a['wall'] for a in f['feet'])}",fill='#293540')
 board.save(root/f'wall-{name}-actual-sequence.png')
 print(side,'actual captured frames',len(rows),'fixed line x',rows[0]['wall_x'],'physical screen edge',0 if side=='left' else 2500)
