from PIL import Image,ImageDraw
from pathlib import Path
import json
src=Path('native-action-frames')
m=json.loads((src/'manifest.json').read_text())
board=Image.new('RGB',(1200,760),'#eef2f8')
draw=ImageDraw.Draw(board)
for i, key in enumerate(['pounce','groom','tail-chase','wall-stretch']):
  entries=[v for v in m if v['action']==key]
  images=[Image.open(src/v['png']).convert('RGBA') for v in entries]
  if key=='wall-stretch':
    annotated=[]
    raw_bounds=[im.getbbox() for im in images]
    line_top=min(bb[1] for bb in raw_bounds if bb)-8
    line_bottom=max(bb[3] for bb in raw_bounds if bb)+8
    for im,e in zip(images,entries):
      line=round(300+2*e['wall_contact']['wall_plane_x'])
      layer=Image.new('RGBA',im.size)
      ImageDraw.Draw(layer).line((line,line_top,line,line_bottom), fill=(130,153,170,180), width=2)
      annotated.append(Image.alpha_composite(layer,im))
    images=annotated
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
  for col,j in enumerate([round((len(images)-1)*f) for f in [0,.2,.4,.6,.8,1]]):
    f=images[j].crop(box)
    f.thumbnail((180,150))
    board.paste(f,(col*200+(200-f.width)//2,y+35),f)
board.save(src/'action-contact-sheet.png')

# Visual proof from the original native render only: shared 2x mouth crop
# plus geometric gap measured from the exact production skeleton per sample.
g=[x for x in m if x['action']=='groom' and x['groom_contact']['phase']=='lick-contact']
detail=Image.new('RGB',(1200,330),'#eef2f8')
d=ImageDraw.Draw(detail)
for col,j in enumerate([0,len(g)//5,2*len(g)//5,3*len(g)//5,4*len(g)//5,len(g)-1]):
  e=g[j];v=e['groom_contact'];x,y,z=v['tongue_or_cheek']
  px=round(300+2*x);py=round(300+2*(z*0.374606593415912-y*0.9271838545667874))
  f=Image.open(src/e['png']).convert('RGBA').crop((px-45,py-50,px+45,py+50))
  f=f.resize((180,200),Image.Resampling.LANCZOS)
  detail.paste(f,(col*200+10,55),f)
  d.text((col*200+10,265),f"Frame {e['frame']:02d}",fill='#172234')
  d.text((col*200+10,286),f"3D gap {v['gap']:.3f} rig units",fill='#172234')
d.text((15,12),"Native grooming: tongue and articulated forepaw, original render enlarged 2x",fill='#172234')
detail.save(src/'groom-contact-detail.png')
