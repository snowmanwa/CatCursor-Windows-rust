""" Compose only the actual native frames from the fixed WORLD export. """
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,math
base=Path('native-pounce-world/pounce-natural')
if not (base/'manifest.json').exists():
 print('No completed native pounce export. No visual was fabricated.')
 raise SystemExit(0)
m=json.loads((base/'manifest.json').read_text())
ims=[Image.open(base/r['png']).convert('RGBA') for r in m]
boxes=[im.getbbox() for im in ims if im.getbbox()]
box=(max(0,min(b[0] for b in boxes)-10),max(0,min(b[1] for b in boxes)-10),
     min(ims[0].width,max(b[2] for b in boxes)+10),min(ims[0].height,max(b[3] for b in boxes)+10))
factor=min(3.4,560/(box[2]-box[0]),380/(box[3]-box[1]))
def canvas(im):
 im=im.crop(box);im=im.resize((round(im.width*factor),round(im.height*factor)),Image.Resampling.LANCZOS)
 b=Image.new('RGB',(im.width,im.height+27),'#eff4fa');b.paste(im,(0,0),im)
 return b
frames=[canvas(im) for im in ims]
t=[e['seconds'] for e in m]
action=t[-1]
duration=[10*(round(t[i+1]*100)-round(t[i]*100)) for i in range(len(m)-1)]
# Present every real 60 Hz sample. An explicit pause at the last actual
# neutral landing prevents an immediate loop-reset from looking like a slide.
duration.append(460)
for i,b in enumerate(frames):
 ImageDraw.Draw(b).text((10,b.height-22),'Actual native short pounce | 1.30 s action',fill='#233041')
frames[0].save(base.parent/'pounce-natural-world.gif',save_all=True,append_images=frames[1:],duration=duration,loop=0,disposal=2)
print('Native action seconds',action,'actual samples',len(m),'GIF total ms',sum(duration),'including labeled terminal preview hold 460ms')
# A separate fixed-origin actual image board documents anatomy and timing.
phases=[(.0,'Aim'),(.21,'Crouch / hold'),(.36,'Rear push'),(.47,'Airborne'),
 (.61,'Forepaw landing'),(.70,'Rear landing'),(.78,'Brake and settle'),(1.,'New position')]
board=Image.new('RGB',(1280,644),'#eff4fa');d=ImageDraw.Draw(board)
for i,(u,label) in enumerate(phases):
 k=min(range(len(m)),key=lambda k:abs(m[k]['proof']['u']-u))
 im=ims[k].crop(box)
 s=min(294/im.width,244/im.height);im=im.resize((round(im.width*s),round(im.height*s)),Image.Resampling.LANCZOS)
 x=i%4*320;y=i//4*322
 board.paste(im,(x+(320-im.width)//2,y+32),im)
 feet=m[k]['proof']['feet'];n=sum(f['grounded'] for f in feet)
 d.text((x+9,y+8),label,fill='#233041')
 d.text((x+9,y+283),f"{m[k]['seconds']:.2f}s | {n} planted | world anchor {m[k]['anchor'][0]:.0f},{m[k]['anchor'][1]:.0f}",fill='#233041')
board.save(base.parent/'pounce-native-sequence.png')
