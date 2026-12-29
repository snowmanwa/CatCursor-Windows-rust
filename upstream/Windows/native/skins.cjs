// The native baker uses CatRig's existing geometry, shadow and rim passes.
// Projected ellipsoid coefficients come from CatRig's own depthAt calculation.
const {createCanvas}=require('@napi-rs/canvas');
const ink='#202127', milk='#fffcf6', ginger='#f2b463', cream='#fff1d8';
const S=4, W=220*S, H=210*S, X=110*S, Y=135*S;
const depths=new Float32Array(W*H), parts=new Uint8Array(W*H);
const surface=createCanvas(W,H), dc=surface.getContext('2d');
const image=dc.createImageData(W,H), pixels=new Uint32Array(image.data.buffer);
function rgba(hex){
    const rgb=parseInt(hex.slice(1),16);
    return (0xff000000 | ((rgb&255)<<16) | (rgb&65280) | (rgb>>16))>>>0;
}
const dark=rgba(ink), light=rgba(milk), white=rgba(cream), gold=rgba(ginger);
const stem=rgba('#51802c'),peel=rgba('#255f39'),edge=rgba('#d4e97c'),melon=rgba('#92bc49');
const silver=rgba('#918c96'),fog=rgba('#e0dee3');
function paint(ctx,rig,pose,api,{coat}) {
    const panda=coat.animal==='panda';
    let x0=W,y0=H,x1=0,y1=0;
    // At bake time, find the frontmost fur at each sample. The original
    // silhouette clips the result, including joints in the limbs and tail.
    depths.fill(-1e6);
    // For each projected ellipsoid, (xx,yy) bounds the projected disk.
    // Its inverse covariance (a,b,c) yields the normalized depth residual,
    // and (dx,dy,dd) reconstructs depth along the view ray.
    api.surfaces((part,cx,cy,depth,xx,yy,a,b,c,dx,dy,dd)=>{
        const rx=Math.sqrt(xx), ry=Math.sqrt(yy);
        const left=Math.max(0,Math.floor(X+S*(cx-rx-1)));
        const right=Math.min(W,Math.ceil(X+S*(cx+rx+1)));
        const top=Math.max(0,Math.floor(Y+S*(cy-ry-1)));
        const bottom=Math.min(H,Math.ceil(Y+S*(cy+ry+1)));
        x0=Math.min(x0,left);x1=Math.max(x1,right);
        y0=Math.min(y0,top);y1=Math.max(y1,bottom);
        for(let j=top;j<bottom;j++){
            const v=(j+.5-Y)/S-cy, D=depth+dy*v, k=1-c*v*v, l=2*b*v;
            for(let i=left,idx=j*W+left;i<right;i++,idx++){
                const u=(i+.5-X)/S-cx,m=k-u*(u*a+l);
                if(m<0)continue;
                const z=D+dx*u+Math.sqrt(m*dd);
                if(z>depths[idx]){depths[idx]=z;parts[idx]=part}
            }
        }
    });
    const {x,y,z}=rig.headAxes;
    const det=api.dot(x,api.cross(y,z));
    const inv=(a,b)=>{
        const v=api.cross(a,b);
        return [v.x/det,(v.z*api.SE-v.y*api.CE)/det,(v.z*api.CE+v.y*api.SE)/det];
    };
    const ax=inv(y,z), ay=inv(z,x), az=inv(x,y), head=api.project(rig.head);
    const spine=api.nrm(api.sub(rig.chest,rig.pelvis)), shoulder=api.project(api.spine(rig,.65));
    const legs=[null,...['legFL','legFR','legBL','legBR'].map(key=>{
        const leg=rig[key],base=api.project(leg.paw);
        const up=api.project(api.nrm(api.sub(leg.knee,leg.paw)));
        return {base,up};
    })];
    const fore=api.project(spine), back=api.project(api.back(rig));
    for(let j=y0;j<y1;j++)for(let i=x0,n=j*W+i;i<x1;i++,n++){
        const d=depths[n], pt=parts[n];
        if(d<-1e5){pixels[n]=0;continue}
        const u=(i+.5-X)/S,v=(j+.5-Y)/S;
        let color=panda?light:gold;
        if(pt===api.SKULL){
            const a=u-head.x,b=v-head.y,c=d-head.depth;
            const hx=Math.abs(ax[0]*a+ax[1]*b+ax[2]*c);
            const hy=ay[0]*a+ay[1]*b+ay[2]*c;
            const hz=az[0]*a+az[1]*b+az[2]*c;
            if(panda){
                // The watermelon rind wraps around the skull in head space.
                const brim=hy-(2.6+.39*hz-.005*hx*hx);
                const phi=Math.atan2(hx,hz);
                const wave=Math.cos(12*phi+.23*Math.sin(hy*1.8)+.24*Math.sin(hy*.69));
                if(brim>0)color=hy>25.4?stem:brim<.9?peel:brim<2.7?edge:wave>.24?peel:melon;
                else if(hz>6){
                    if(hy>2 && hx<1.5+.18*hy || hy>5 && Math.abs(hx-4.5-.18*hy)<1.5)color=silver;
                    else if(hy>0||hy>-8&&hx>16)color=fog;
                }
            }else{
                if(hz>0 && (hy < -8-.025*hx*hx || ((hx-7)/8.9)**2+((hy+5)/6.4)**2<1))color=white;
                if(hz>12 && ((hx-7.4)/3.35)**2+((hy+3.7)/2.4)**2<1)color=gold;
            }
        }else if(pt>=api.EARL)color=panda?dark:gold;
        else if(pt===api.BODY){
            const a=u-shoulder.x,b=v-shoulder.y,c=d-shoulder.depth;
            const f=a*fore.x+b*fore.y+c*fore.depth;
            const h=a*back.x+b*back.y+c*back.depth;
            if(panda?f>2:h < -13+Math.min(12,Math.max(0,f-1)*.76))color=panda?dark:white;
        }else if(pt===api.TAIL)color=panda?dark:gold;
        else if(panda)color=dark;
        else {
            const {base,up}=legs[pt];
            if((u-base.x)*up.x+(v-base.y)*up.y+(d-base.depth)*up.depth<1.9)color=white;
        }
        pixels[n]=color;
    }
    // Extend the nearest sample into the rig's smooth silhouette blend.
    for(let step=1;step<=6;step++){
        for(let j=y0+1;j<y1-1;j++)for(let i=x0+1,n=j*W+i;i<x1-1;i++,n++){
            if(pixels[n])continue;
            const threshold=-1000-step;
            const k=depths[n-W]>threshold?n-W:depths[n+W]>threshold?n+W:
                depths[n-1]>threshold?n-1:depths[n+1]>threshold?n+1:-1;
            if(k>=0){pixels[n]=pixels[k];depths[n]=threshold}
        }
    }
    dc.putImageData(image,0,0,x0,y0,x1-x0,y1-y0);
    ctx.drawImage(surface,x0,y0,x1-x0,y1-y0,(x0-X)/S,(y0-Y)/S,(x1-x0)/S,(y1-y0)/S);
}
// Keep the face attached to the head through turns and rolls.
function face(ctx,r,p,api,{coat}){
    const panda=coat.animal==='panda', reaction=p.reaction||0;
    const outline=panda?'#251f29':'#542418';
    const loop=(fn,n=36)=>Array.from({length:n},(_,i)=>fn(2*Math.PI*i/n));
    function fill(at,pts,color){
        const path=pts.map(([x,y])=>at(x,y)).filter(v=>v.ok);
        if(path.length<3)return;
        ctx.fillStyle=color;ctx.beginPath();
        path.forEach(({u,v},i)=>i?ctx.lineTo(u,v):ctx.moveTo(u,v));ctx.closePath();ctx.fill();
    }
    function line(at,pts,color,w){
        ctx.strokeStyle=color;api.strokeDecal(ctx,pts.map(([x,y])=>at(x,y)),false,w,.75);
    }
    const oval=(at,x,y,w,h,color)=>fill(at,loop(t=>[x+w*Math.cos(t),y+h*Math.sin(t)]),color);
    ctx.lineCap='round';ctx.lineJoin='round';
    for(const side of [-1,1]){
        const eye=api.decal(r,side*(panda ? .48:.51),panda ? .045:.14,.65);
        const op=Math.max(0,Math.min(1,p.eyes.open));
        const width=panda?7.7+reaction:6.4;
        const slope=panda ? .13:.26;
        const height=op*(panda?6.8+reaction:5.25-3.5*reaction);
        if(p.eyes.dizzy>.5){
            line(eye,Array.from({length:30},(_,i)=>{
                const a=i*.45+p.eyes.phase;
                return [side*Math.cos(a)*i*.23,Math.sin(a)*i*.23];
            }),outline,2.3);
        }else if(op<.18||p.eyes.happy>.5){
            line(eye,[[-6,-.3],[-3,1],[0,1.5],[3,1],[6,-.3]],outline,2);
        }else{
            const almond=(w,h)=>loop(t=>{
                const u=Math.cos(t),v=Math.sin(t);
                return [side*w*u,height*v*h*(1-.34*u*u)+slope*u*w];
            });
            fill(eye,almond(width+1.25,1.13),outline);
            fill(eye,almond(width,1),panda?'#a0adb0':'#e6b258');
            const pupil=panda?'#10101a':'#291815';
            fill(eye,almond(width*.82,.98),pupil);
            if(height>3)oval(eye,-1.65,height*.44,1.35,1.35,'#fffefa');
            if(panda)oval(eye,2.6,-height*.43,.78,.76,'#b9c7da');
        }
        const cheek=api.decal(r,side*.62,-.215,.8);
        for(const k of [-1,1]){
            line(cheek,[[side*(-2),k*1.8],[side*2,k*2],[side*7,k*2.5+1.1]],
                panda?'#9d9698':'#ca7b3d',1.35);
        }
    }
    const at=api.decal(r,0,panda ? -.24:-.105,.8);
    // The panda kitten sticks its tongue out. The tabby opens a deep
    // triangular mouth with two long upper canines and tiny lower teeth.
    if(reaction>.04){
        const jaw=api.decal(r,0,panda ? -.46:-.415,.9);
        const wide=(panda?7:14.8)*Math.sqrt(reaction);
        const h=(panda?5.2:10.8)*reaction;
        const gap=panda?-1:3.6-6.6*reaction;
        const mouth=loop(t=>{
            const u=Math.cos(t),v=Math.sin(t);
            return [wide*u*(1+.23*v),gap+h*(v*(v>0 ? .78:1)-.12*u*u)];
        });
        fill(jaw,mouth,panda?'#442129':'#491320');
        if(reaction>.3){
            oval(jaw,0,gap-h*.59,wide*.57,h*.34,'#f18693');
            if(!panda)for(const sign of [-1,1]){
                const x=sign*wide;
                fill(jaw,[[x*.76,gap+h*.56],[x*.36,gap+h*.70],[x*.51,gap-h*.17]],'#fffff7');
                fill(jaw,[[x*.52,gap-h*.75],[x*.35,gap-h*.87],[x*.42,gap-h*.45]],'#fff6df');
            }
        }
    }else{
        for(const s of [-1,1])line(at,[[0,-1],[0,-3],[s*2,-4],[s*5,-4.6]],outline,1.35);
    }
    const nose=[[-4.7,1.5],[-3.4,2.6],[3.4,2.6],[4.7,1.5],[1,-2.45],[0,-2.8],[-1,-2.45]];
    fill(at,nose,outline);
    fill(at,nose.map(([x,y])=>[x*.7,y*.62+.18]),panda?'#dd9596':'#fb9185');
}
CatRig.addAnimal('panda',{
    coats:{panda:{label:'熊喵喵',fur:milk,rim:'#726872',spin:[[255,255,255],[55,55,55]]}},
    eyes:false,mouth:false,
    dim:{skull:[30.6,26,25.4],tailLen:11,tailR0:5.8,tailR1:4.7},
    body:{pelvis:[17,22],mid:[17,22],chest:[16,17],paw:5.9},
    ears(side,e){
        return [{x:side*(23+2*e.splay),y:18.2,z:-6+5*e.pitch,a:0,b:0,hw:9.5,hh:10.3,th:8},
            {x:side*17,y:13,z:-4,a:0,b:0,hw:6,hh:6,th:6}];
    },
    skull(){return [[{x:0,y:25,z:0,r:[2.1,3,2.1]},{x:1.8,y:29,z:0,r:[2,3,2]},{x:4.4,y:31,z:0,r:[2.6,1.55,1.75]}]]},
    paint,face
});
CatRig.addAnimal('maodie',{
    coats:{maodie:{label:'耄耋',fur:ginger,rim:'#b46c38',socks:true,stripe:'#dc8a40',spin:[[255,255,255],[197,95,24]]}},
    dim:{skull:[31,26,25],tailR1:2.6},
    eyes:false,mouth:false,
    ears(side,e){
        const fold=e.fold||0;
        return [{x:side*(24-3*fold),y:11-5*fold,z:-9,a:0,b:-side*.8,hw:5,hh:4,th:5},
            {x:side*18,y:10,z:-5,a:0,b:0,hw:7,hh:5,th:6}];
    },
    paint,face
});
function stylePose(coat,key,t,p){
    if(coat!=='panda'&&coat!=='maodie')return;
    const panda=coat==='panda',swipe=key.startsWith('paw'),sit=key==='sit';
    const pulse=(a,b,c,d)=>smoothStep(t,a,b)*(1-smoothStep(t,c,d));
    const reaction=swipe?pulse(.02,.25,.63,.97):sit&&!panda?pulse(.04,.115,.20,.294):0;
    const awake=Math.min(1,p.eyes.open*1.7);
    p.reaction=reaction;
    if(panda){
        p.tail.side+=.76;p.tail.lift*=.28;p.tail.curlUp*=.4;
        if(sit){
            p.root.yaw+=.53;
            for(const side of [1,-1]){
                const leg=p[side===1?'legFL':'legFR'];
                Object.assign(leg,{x:side*11,y:14+2*Math.sin(t*12+side),z:21,curl:.4});
            }
            p.head.roll+=.07*Math.sin(t*12);
        }
    }else{
        p.earL.fold=p.earR.fold=reaction;
        if(key==='idle')p.eyes.open*=.82;
        if(key==='idle'||swipe||key==='walk'||key==='run'){
            const side=Math.max(0,Math.cos(p.root.yaw))**5;
            p.tail.side+=1.92*side;p.tail.lift=p.tail.lift*(1-side)-.63*side;p.tail.curlUp*=1-.2*side;
        }
        if(sit)p.head.roll*=.24;
    }
    if(['idle','sit','walk','run','stretch'].includes(key)||swipe){
        const yaw=p.head.yaw+p.root.yaw;
        const turn=swipe ? .46+reaction*.42:key==='idle'||sit ? .82:.31;
        p.head.yaw-=Math.sin(yaw)*turn;
        p.head.pitch-=awake*(swipe ? .28:key==='idle'||sit ? .32:.16);
        if(swipe||sit){
            p.head.pitch+=(panda ? -.40:-.585-p.head.pitch)*reaction;
            p.head.roll+=reaction*(panda ? .26:-.035);
            p.head.y+=reaction*(panda?3:6);
        }
    }
}
function smoothStep(t,a,b){
    const v=Math.min(1,Math.max(0,(t-a)/(b-a)));
    return v*v*(3-2*v);
}
module.exports={stylePose};
