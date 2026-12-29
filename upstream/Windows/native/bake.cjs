/* Bake the same rig used by macOS. The Windows executable needs only the
   cropped PNG frames and their offsets, never Node or a browser. */
const {createCanvas} = require('@napi-rs/canvas');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
require('../../Resources/cat.js');
const {stylePose} = require('./skins.cjs');
globalThis.CatCalicoCanvas = createCanvas;
require('../../Resources/calico.js');
require('../../Resources/golden.js');
const local = {CatRig, CatClips};
// Upstream macOS rig (v1.3.0) supplies the golden retriever, which the local
// cat.js fork does not contain. It runs in its own VM context so both rigs
// keep their own globals; only the golden coat is baked from it.
const upstream = {console};
upstream.globalThis = upstream;
vm.createContext(upstream);
vm.runInContext(fs.readFileSync('../../Resources/animals.js', 'utf8'), upstream);
const yarn = Function(fs.readFileSync('../../Resources/yarn.js','utf8')+';return createYarn()')();
const out = process.argv[2];
fs.mkdirSync(out,{recursive:true});
const table = [], frames = [], header = [];
const origin=300, tau=2*Math.PI;
const canvas = createCanvas(600,600), ctx=canvas.getContext('2d');
const small = createCanvas(1,1);
let scale=2;
function capture(draw) {
    ctx.resetTransform();
    ctx.clearRect(0,0,600,600);
    ctx.save();
    ctx.translate(origin,origin);
    ctx.scale(scale,scale);
    draw(ctx);
    ctx.restore();
    const pixels=canvas.data();
    let x0=600,y0=600,x1=0,y1=0;
    for(let i=3;i<pixels.length;i+=4) {
        if(!pixels[i])continue;
        const x=(i>>2)%600,y=Math.floor(i/2400);
        x0=Math.min(x,x0);x1=Math.max(x,x1);
        y0=Math.min(y,y0);y1=Math.max(y,y1);
    }
    if(x0<=0||y0<=0||x1>=599||y1>=599||x0>x1)throw Error('clipped or blank frame');
    const w=x1-x0+1,h=y1-y0+1;
    small.width=w;small.height=h;
    small.getContext('2d').drawImage(canvas,x0,y0,w,h,0,0,w,h);
    const png=small.toBuffer('image/png');
    table.push([x0-origin,y0-origin,w,h,0,png.length]);
    frames.push(png);
}
function clip(name,dirs,count,draw) {
    header.push('constexpr Clip '+name+'{'+[frames.length,dirs,count].join(',')+'};');
    for(let d=0;d<dirs;d++)for(let f=0;f<count;f++)draw(tau*d/dirs,f,count);
}
// Keep atlas order, preference keys and the tray/settings lists in sync.
// The first six are the Windows cat-family skins; they keep their original
// preference keys (notably 金渐层 stays "golden"). The last six are the
// upstream animal rigs, with 金毛犬 under its own "retriever" key.
const specs = require('./rig/skins.json');
header.push('struct Coat {const char* key; const wchar_t* title;};\nconstexpr Coat coats[] = {');
for(const s of specs)header.push('    {"'+s.key+'",L"'+s.title+'"},');
header.push('};');
const CLIPS = [
    ['walk',16,24],['run',16,20],['idle',16,6],['stretch',16,8],
    ['pawLeft',8,15],['pawRight',8,15],['pawBoth',8,18],
    ['sit',1,18],['lieDown',1,40],['sleep',1,36],['wake',1,26],
    ['roll',1,26],['spinFall',1,74],['purr360',1,56],['meow',1,28]
];
for(let ci=0;ci<specs.length;ci++) {
    const spec=specs[ci];
    console.log('Rendering',spec.key);
    if(ci===1)header.push('constexpr int coatOffset = '+frames.length+';');
    const isUp=spec.rig==='upstream';
    const rig=isUp?upstream:local;
    const animalScale=Number(rig.CatRig.ANIMALS[spec.animal]&&rig.CatRig.ANIMALS[spec.animal].scale)||1;
    scale=2*animalScale;
    rig.CatRig.coat=spec.coat;
    rig.CatClips.animal=spec.animal;
    for(const [key,dirs,count] of CLIPS) {
        const c=rig.CatClips.clips[key];
        clip(spec.key+'_'+key,dirs,count,(angle,f,n)=>{
            const yaw=dirs===1? -Math.PI/4 : angle;
            const t=f/(c.loop?n:n-1);
            const pose=key==='stretch'?rig.CatClips.stretchAt(t,24):c.pose(t,yaw);
            pose.root.yaw+=yaw;
            if(key==='sleep')pose.fx.phase=t;
            if(!isUp)stylePose(spec.coat,key,t,pose);
            capture(g=>rig.CatRig.draw(g,pose,{coat:spec.coat}));
        });
    }
}
scale=2;
yarn.bounds(-500,1000,-500,500,1,true);
const b=yarn.b;
b.x=b.z=0;
clip('ball',1,32,(_,f,n)=>{
    yarn.carry(b.x+tau*b.r/n,0,1/60);
    b.x=0;
    b.tail.forEach((p,i)=>{p.x=i*3.4;p.z=7*Math.sin(i*.62+tau*f/n)});
    capture(g=>yarn.draw(g));
});
// Same roll, mirrored about the anchor so the loose tail trails away from the
// pointer when the ball is pushed from its right-hand side.
clip('ballFlip',1,32,(_,f,n)=>{
    yarn.carry(b.x+tau*b.r/n,0,1/60);
    b.x=0;
    b.tail.forEach((p,i)=>{p.x=i*3.4;p.z=7*Math.sin(i*.62+tau*f/n)});
    capture(g=>{g.save();g.scale(-1,1);yarn.draw(g);g.restore();});
});
let offset=table.length*24;
const bytes=Buffer.alloc(offset);
table.forEach((row,i)=>{
    row[4]=offset;offset+=row[5];
    row.forEach((v,j)=>bytes.writeInt32LE(v,i*24+j*4));
});
fs.writeFileSync(path.join(out,'frames.bin'),Buffer.concat([bytes,...frames]));
fs.writeFileSync(path.join(out,'clips.h'),header.join('\n'));
console.log(frames.length,'frames,',offset,'bytes');