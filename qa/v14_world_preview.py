from pathlib import Path
from PIL import Image,ImageDraw
import json
root=Path('native-world-frames')
for name in ['pounce','groom-world','tail-chase','wall-left','wall-right']:
 src=root/name
 if not (src/'manifest.json').exists(): continue
 m=json.loads((src/'manifest.json').read_text())
 raw=[Image.open(src/r['png']).convert('RGBA') for r in m]
 boxes=[im.getbbox() for im in raw if im.getbbox()]
 if not boxes: raise ValueError(name+' empty output')
 x0=min(b[0] for b in boxes); y0=min(b[1] for b in boxes)
 x1=max(b[2] for b in boxes); y1=max(b[3] for b in boxes)
 ox,oy=m[0]['world_origin']; px,py=m[0]['true_pointer']; px-=ox;py-=oy
 wall=None if m[0]['fixed_wall_x'] is None else m[0]['fixed_wall_x']-ox
 if name=='pounce':
  x0=min(x0,px-6);x1=max(x1,px+6);y0=min(y0,py-6);y1=max(y1,py+6)
 if wall is not None:
  x0=min(x0,wall-8);x1=max(x1,wall+8)
 box=(max(0,int(x0)-12),max(0,int(y0)-12),min(raw[0].width,int(x1)+12),min(raw[0].height,int(y1)+12))
 overlays=[]
 for im in raw:
  board=Image.new('RGBA',im.size,'#edf2f8')
  draw=ImageDraw.Draw(board)
  if wall is not None:
   draw.line((wall,y0-12,wall,y1+12),fill=(114,137,153,255),width=2)
  if name=='pounce':
   draw.line((px-5,py,px+5,py),fill='#a1543c',width=2)
   draw.line((px,py-5,px,py+5),fill='#a1543c',width=2)
  board=Image.alpha_composite(board,im).crop(box).convert('RGB')
  # One fixed scale and crop for whole sequence.
  factor=min(2.0,900/board.width,500/board.height)
  board=board.resize((round(board.width*factor),round(board.height*factor)),Image.Resampling.LANCZOS)
  canvas=Image.new('RGB',(board.width,board.height+28),'#edf2f8')
  canvas.paste(board,(0,0))
  ImageDraw.Draw(canvas).text((8,board.height+8),name+' | actual native world coordinates',fill='#172234')
  overlays.append(canvas)
 times=[round(max(0.016,m[i+1]['seconds']-m[i]['seconds'])*1000) for i in range(len(m)-1)]
 times.append(times[-1] if times else 50)
 overlays[0].save(root/(name+'-world.gif'),save_all=True,append_images=overlays[1:],duration=times,loop=0,disposal=2)
