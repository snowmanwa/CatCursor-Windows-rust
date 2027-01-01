"""Export a review GIF from actual 60Hz native frames. One global crop."""
from pathlib import Path
from PIL import Image
import json, hashlib
root=Path("native-tail-world")
d=root/"tail-natural"
manifest=d/"manifest.json"
if not manifest.is_file():
    raise SystemExit("No completed real Motion tail trace; no synthesized preview.")
rows=json.loads(manifest.read_text())
assert len(rows)==241 and [r["sample"] for r in rows]==list(range(241))
assert len({tuple(r["world_origin"]) for r in rows})==1
frames=[Image.open(d/r["png"]).convert("RGBA") for r in rows]
bounds=[im.getchannel("A").getbbox() for im in frames]
assert all(bounds)
crop=(max(0,min(b[0] for b in bounds)-12), max(0,min(b[1] for b in bounds)-12), min(frames[0].width,max(b[2] for b in bounds)+12), min(frames[0].height,max(b[3] for b in bounds)+12))
output=[]
for im in frames[::2]:
    im=im.crop(crop)
    bg=Image.new("RGBA",im.size,"#edf0f2")
    bg.alpha_composite(im)
    output.append(bg.convert("RGB").resize((bg.width*3,bg.height*3),Image.Resampling.NEAREST))
# 120 alternating 30/40/30ms frames equal the actual four seconds. The
# extra terminal frame is held 30ms for visual confirmation in the preview.
dur=[30,40,30]*40+[30]
gif=root/"tail-chase-native-fixed-world.gif"
output[0].save(gif,save_all=True,append_images=output[1:],duration=dur,loop=0,disposal=2,optimize=False)
sha=hashlib.sha256(gif.read_bytes()).hexdigest()
info={"native_frames":len(frames),"actual_action_seconds":4.0,"gif_frames":len(output),"gif_ms":sum(dur),"fixed_world_crop":crop,"scale":3,"source":manifest.as_posix(),"sha256":sha,"description":"Real Windows native output. Fixed all-frame crop on original world coordinates, composited on neutral background and magnified 3x solely for review."}
(root/"gif-proof.json").write_text(json.dumps(info,indent=2))
print(info)
