from PIL import Image,ImageDraw
from pathlib import Path
import json
src=Path('native-action-frames')
m=json.loads((src/'manifest.json').read_text())
board=Image.new('RGB',(1200,760),'#eef2f8')
draw=ImageDraw.Draw(board)
for i, key in enumerate(['pounce','groom','tail-chase','wall-scratch']):
  entries=[v for v in m if v['action']==key]
  images=[Image.open(src/v['png']).convert('RGBA') for v in entries]
  bounds=[v.getbbox() for v in images]
  box=(min(b[0] for b in bounds if b),min(b[1] for b in bounds if b),max(b[2] for b in bounds if b),max(b[3] for b in bounds if b))
  x0,y0,x1,y1=box
  box=(max(0,x0-15),max(0,y0-15),min(600,x1+15),min(600,y1+15))
  # All frames share a single crop; no per-frame auto-fitting.
  frames=[]
  for f in images:
    f=f.crop(box)
    f.thumbnail((350,270))
    frame=Image.new('RGB',(400,300),'#eef2f8')
    frame.paste(f,((400-f.width)//2,15),f)
    ImageDraw.Draw(frame).text((15,280),key+' / experimental native rig',fill='#172234')
    frames.append(frame)
  frames[0].save(src/(key+'.gif'),save_all=True,append_images=frames[1:],duration=round(entries[0]['duration_seconds']*1000/len(frames)),loop=0,disposal=2)
  y=i*190
  draw.text((15,y+12),key+' - original native pose preview (black cat only)',fill='#172234')
  for col,j in enumerate([0,5,10,14,18,23]):
    f=images[j].crop(box)
    f.thumbnail((180,150))
    board.paste(f,(col*200+(200-f.width)//2,y+35),f)
board.save(src/'action-contact-sheet.png')
