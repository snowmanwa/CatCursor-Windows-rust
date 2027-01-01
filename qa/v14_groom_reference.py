from pathlib import Path
from PIL import Image,ImageDraw
import json
pose=Path('native-groom-reference')
world=Path('native-groom-world/groom-reference-world')
def load(p):
 m=json.loads((p/'manifest.json').read_text())
 images=[Image.open(p/r['png']).convert('RGBA') for r in m]
 boxes=[im.getbbox() for im in images if im.getbbox()]
 box=(max(0,min(b[0] for b in boxes)-8),max(0,min(b[1] for b in boxes)-8),min(images[0].width,max(b[2] for b in boxes)+8),min(images[0].height,max(b[3] for b in boxes)+8))
 return m,images,box
def compose_gif(p,out,label):
 m,images,box=load(p)
 factor=min(2.3,540/(box[2]-box[0]),400/(box[3]-box[1]))
 frames=[]
 for im in images:
  im=im.crop(box).convert('RGBA').resize((round((box[2]-box[0])*factor),round((box[3]-box[1])*factor)),Image.Resampling.LANCZOS)
  b=Image.new('RGB',(im.width,im.height+28),'#eff4fa')
  b.paste(im,(0,0),im)
  ImageDraw.Draw(b).text((8,im.height+7),label,fill='#1a2934')
  frames.append(b)
 # GIF delays are multiples of 10 ms. Quantize cumulative timestamps,
 # not each 33ms frame (which systematically sped up the old preview).
 if 'seconds' in m[0]:
  ts=[r['seconds'] for r in m]
  interval=ts[-1]-ts[-2] if len(ts)>1 else 1/30
  ends=ts+[ts[-1]+interval]
 else:
  ts=[r['progress']*r['duration_seconds'] for r in m]
  interval=ts[-1]-ts[-2] if len(ts)>1 else 1/30
  ends=ts+[ts[-1]+interval]
 d=[max(10,10*(round(ends[i+1]*100)-round(ends[i]*100))) for i in range(len(frames))]
 print(out, len(frames), 'native samples; exact GIF time ms',sum(d))
 frames[0].save(out,save_all=True,append_images=frames[1:],duration=d,loop=0,disposal=2)
if (pose/'manifest.json').exists():
 m,images,box=load(pose)
 compose_gif(pose,pose/'groom-seated-pose.gif','Native seated pose | relaxed 5.9 s')
 # Eight original render samples across both lick-wipe cycles. Whole body
 # fixed crop, allowing support, rump and forearm motion to be judged.
 desired=[(.12,'Sit / tuck back feet'),(.27,'Lick wrist 1'),(.40,'Wash eye / ear 1'),(.47,'Paw leaves face'),(.57,'Lick wrist 2'),(.70,'Wash eye / ear 2'),(.83,'Lower paw'),(.94,'Rise')]
 report=Image.new('RGB',(1280,620),'#eff4fa');d=ImageDraw.Draw(report)
 for j,(t,label) in enumerate(desired):
  k=min(range(len(m)),key=lambda k:abs(m[k]['progress']-t));im=images[k].crop(box)
  # One common scale across all rows, no individual re-centering.
  f=min(280/im.width,245/im.height);im=im.resize((round(im.width*f),round(im.height*f)),Image.Resampling.LANCZOS)
  x=(j%4)*320;y=(j//4)*310
  report.paste(im,(x+(320-im.width)//2,y+30),im)
  d.text((x+13,y+10),label,fill='#1a2934')
  d.text((x+13,y+280),f"{m[k]['progress']*m[k]['duration_seconds']:.2f}s | {m[k]['groom_contact']['phase']}",fill='#1a2934')
 report.save(pose/'groom-seated-sequence.png')
 # Actual contact close-ups repeated for both cycles; include phase and
 # measured tangent gap, not a drawn paw or tongue.
 phases=[]
 for cycle in [0,1]:
  for phase in ['lick-contact','face-wipe']:
   candidates=[(k,e) for k,e in enumerate(m) if e['groom_contact']['cycle']==cycle and e['groom_contact']['phase']==phase]
   if phase=='face-wipe':
    visible=[v for v in candidates if v[1]['groom_contact']['near_eye_overlapped_by_actual_arm']]
    if visible:candidates=visible
   if candidates: phases.extend([candidates[len(candidates)//3],candidates[2*len(candidates)//3]])
 detail=Image.new('RGB',(1280,640),'#ecf2f8');d=ImageDraw.Draw(detail)
 for j,(k,e) in enumerate(phases):
  v=e['groom_contact'];x,y,z=v['tongue_or_cheek'];px=round(300+2*x);py=round(300+2*(z*0.374606593415912-y*0.9271838545667874))
  im=images[k].crop((px-65,py-65,px+65,py+65)).resize((260,260),Image.Resampling.LANCZOS)
  X=(j%4)*320;Y=(j//4)*320
  detail.paste(im,(X+30,Y+20),im)
  d.text((X+8,Y+285),f"Beat {v['cycle']+1} | {v['phase']} | gap {v['gap']:.2f}",fill='#1a2934')
 detail.save(pose/'groom-contact-wipe-detail.png')
if (world/'manifest.json').exists():
 compose_gif(world,world.parent/'groom-actual-world.gif','Native 30 Hz preview | seated wash, 5.9 s')
