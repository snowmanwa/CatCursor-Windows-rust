//! Real-time animation pose rig, mechanical Rust translation of upstream
//! Windows/native/rig/pose_clips.h (MIT, libook/CatCursor-Windows).
//! No runtime C++, JS, atlas, or baked pose state. Original curves, operation
//! order, and f64 arithmetic are preserved. Cached keyframe tangents only.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_mut, unused_parens, unused_variables, unused_assignments)]
pub const PI:f64=3.14159265358979323846;
pub const TAU:f64=6.28318530717958647692;
pub const DEG:f64=PI/180.0;
pub const NP:usize=70;
#[inline] fn cpp_min<T:PartialOrd+Copy>(a:T,b:T)->T{if b<a{b}else{a}}
#[inline] fn cpp_max<T:PartialOrd+Copy>(a:T,b:T)->T{if a<b{b}else{a}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Root { pub x: f64, pub y: f64, pub z: f64, pub yaw: f64, pub pitch: f64, pub roll: f64, pub pivotY: f64, pub squash: f64 }
impl Default for Root{fn default()->Self{Self{x:0.0, y:0.0, z:0.0, yaw:0.0, pitch:0.0, roll:0.0, pivotY:0.0, squash:1.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Body { pub x: f64, pub y: f64, pub z: f64, pub roll: f64 }
impl Default for Body{fn default()->Self{Self{x:0.0, y:0.0, z:0.0, roll:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Head { pub x: f64, pub y: f64, pub z: f64, pub yaw: f64, pub pitch: f64, pub roll: f64 }
impl Default for Head{fn default()->Self{Self{x:0.0, y:0.0, z:0.0, yaw:0.0, pitch:0.0, roll:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Ear { pub pitch: f64, pub splay: f64, pub fold: f64, pub g: [f64;3], pub floor: f64 }
impl Default for Ear{fn default()->Self{Self{pitch:0.0, splay:0.0, fold:0.0, g:[0.0,-1.0,0.0], floor:99.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Leg { pub x: f64, pub y: f64, pub z: f64, pub curl: f64 }
impl Default for Leg{fn default()->Self{Self{x:0.0, y:0.0, z:0.0, curl:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Tail { pub lift: f64, pub side: f64, pub curlUp: f64, pub curlSide: f64, pub wave: f64, pub phase: f64, pub ground: f64 }
impl Default for Tail{fn default()->Self{Self{lift:0.0, side:0.0, curlUp:0.0, curlSide:0.0, wave:0.0, phase:0.0, ground:1.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Eyes { pub open: f64, pub lookX: f64, pub lookY: f64, pub happy: f64, pub dizzy: f64, pub phase: f64 }
impl Default for Eyes{fn default()->Self{Self{open:1.0, lookX:0.0, lookY:0.0, happy:0.0, dizzy:0.0, phase:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Mouth { pub open: f64 }
impl Default for Mouth{fn default()->Self{Self{open:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Spinner { pub alpha: f64, pub phase: f64 }
impl Default for Spinner{fn default()->Self{Self{alpha:0.0, phase:0.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Shadow { pub alpha: f64, pub scale: f64 }
impl Default for Shadow{fn default()->Self{Self{alpha:1.0, scale:1.0}}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Fx { pub zzz: f64, pub hearts: f64, pub stars: f64, pub impactL: f64, pub impactR: f64, pub purr: f64, pub meow: f64, pub loud: f64, pub boil: f64, pub phase: f64 }
impl Default for Fx{fn default()->Self{Self{zzz:0.0, hearts:0.0, stars:0.0, impactL:0.0, impactR:0.0, purr:0.0, meow:0.0, loud:1.0, boil:0.0, phase:0.0}}}
#[derive(Debug,Clone,Copy,Default,PartialEq)]
pub struct Pose { pub root: Root, pub pelvis: Body, pub chest: Body, pub head: Head, pub earL: Ear, pub earR: Ear, pub legFL: Leg, pub legFR: Leg, pub legBL: Leg, pub legBR: Leg, pub tail: Tail, pub eyes: Eyes, pub mouth: Mouth, pub spinner: Spinner, pub shadow: Shadow, pub fx: Fx, pub reaction: f64, pub hamCheek: f64, pub hamNose: f64, pub rabTip: f64, pub rabNose: f64, pub devonTailRelaxed:f64 }
#[derive(Debug,Clone,Copy)] struct FootCycle { z:f64, y:f64, curl:f64, swing:f64 }
#[derive(Debug,Clone,Copy)] struct RabbitFoot { z:f64, y:f64, curl:f64 }
struct LegRef<'a>{leg:&'a mut Leg,off:f64,front:bool,left:bool} struct LD{off:f64,duty:f64,front:bool,left:bool,idx:i32} #[derive(Clone,Copy)] struct PugTail{k:&'static str,f:f64,a:f64,w0:f64,w1:f64,hasW:i32}
pub fn pose_to_array(p:&Pose)->[f64;NP]{[p.root.x, p.root.y, p.root.z, p.root.yaw, p.root.pitch, p.root.roll, p.root.pivotY, p.root.squash, p.pelvis.x, p.pelvis.y, p.pelvis.z, p.pelvis.roll, p.chest.x, p.chest.y, p.chest.z, p.chest.roll, p.head.x, p.head.y, p.head.z, p.head.yaw, p.head.pitch, p.head.roll, p.earL.pitch, p.earL.splay, p.earR.pitch, p.earR.splay, p.legFL.x, p.legFL.y, p.legFL.z, p.legFL.curl, p.legFR.x, p.legFR.y, p.legFR.z, p.legFR.curl, p.legBL.x, p.legBL.y, p.legBL.z, p.legBL.curl, p.legBR.x, p.legBR.y, p.legBR.z, p.legBR.curl, p.tail.lift, p.tail.side, p.tail.curlUp, p.tail.curlSide, p.tail.wave, p.tail.phase, p.tail.ground, p.eyes.open, p.eyes.lookX, p.eyes.lookY, p.eyes.happy, p.eyes.dizzy, p.eyes.phase, p.mouth.open, p.spinner.alpha, p.spinner.phase, p.shadow.alpha, p.shadow.scale, p.fx.zzz, p.fx.hearts, p.fx.stars, p.fx.impactL, p.fx.impactR, p.fx.purr, p.fx.meow, p.fx.loud, p.fx.boil, p.fx.phase]}
pub fn array_to_pose(a:&[f64;NP],p:&mut Pose){
p.root.x=a[0];
p.root.y=a[1];
p.root.z=a[2];
p.root.yaw=a[3];
p.root.pitch=a[4];
p.root.roll=a[5];
p.root.pivotY=a[6];
p.root.squash=a[7];
p.pelvis.x=a[8];
p.pelvis.y=a[9];
p.pelvis.z=a[10];
p.pelvis.roll=a[11];
p.chest.x=a[12];
p.chest.y=a[13];
p.chest.z=a[14];
p.chest.roll=a[15];
p.head.x=a[16];
p.head.y=a[17];
p.head.z=a[18];
p.head.yaw=a[19];
p.head.pitch=a[20];
p.head.roll=a[21];
p.earL.pitch=a[22];
p.earL.splay=a[23];
p.earR.pitch=a[24];
p.earR.splay=a[25];
p.legFL.x=a[26];
p.legFL.y=a[27];
p.legFL.z=a[28];
p.legFL.curl=a[29];
p.legFR.x=a[30];
p.legFR.y=a[31];
p.legFR.z=a[32];
p.legFR.curl=a[33];
p.legBL.x=a[34];
p.legBL.y=a[35];
p.legBL.z=a[36];
p.legBL.curl=a[37];
p.legBR.x=a[38];
p.legBR.y=a[39];
p.legBR.z=a[40];
p.legBR.curl=a[41];
p.tail.lift=a[42];
p.tail.side=a[43];
p.tail.curlUp=a[44];
p.tail.curlSide=a[45];
p.tail.wave=a[46];
p.tail.phase=a[47];
p.tail.ground=a[48];
p.eyes.open=a[49];
p.eyes.lookX=a[50];
p.eyes.lookY=a[51];
p.eyes.happy=a[52];
p.eyes.dizzy=a[53];
p.eyes.phase=a[54];
p.mouth.open=a[55];
p.spinner.alpha=a[56];
p.spinner.phase=a[57];
p.shadow.alpha=a[58];
p.shadow.scale=a[59];
p.fx.zzz=a[60];
p.fx.hearts=a[61];
p.fx.stars=a[62];
p.fx.impactL=a[63];
p.fx.impactR=a[64];
p.fx.purr=a[65];
p.fx.meow=a[66];
p.fx.loud=a[67];
p.fx.boil=a[68];
p.fx.phase=a[69];
}
pub fn pose_all_channels(p:&Pose)->[f64;85]{ let mut out=[0.0;85];out[..70].copy_from_slice(&pose_to_array(p));out[70..].copy_from_slice(&[p.earL.fold,p.earL.g[0],p.earL.g[1],p.earL.g[2],p.earL.floor,p.earR.fold,p.earR.g[0],p.earR.g[1],p.earR.g[2],p.earR.floor,p.reaction,p.hamCheek,p.hamNose,p.rabTip,p.rabNose]);out}
#[derive(Clone,Default)]
struct Seq{keys:Vec<f64>,hit:Vec<bool>,vals:Vec<[f64;NP]>,slope:Vec<[f64;NP]>,mi:Vec<[f64;NP]>,mo:Vec<[f64;NP]>,over:[f64;16]}
impl Seq{
 fn add(&mut self,t:f64,p:Pose,isHit:bool){self.keys.push(t);self.hit.push(isHit);self.vals.push(pose_to_array(&p));}
 fn setOver(&mut self,group:i32,v:f64){self.over[group as usize]=v;}
 fn build(&mut self)->&Self {
  let r=self.keys.len();let segs=r-1;self.slope=vec![[0.0;NP];segs];
  for n in 0..segs{let dt=self.keys[n+1]-self.keys[n];for f in 0..NP{self.slope[n][f]=(self.vals[n+1][f]-self.vals[n][f])/dt;}}
  self.mi=vec![[0.0;NP];r];self.mo=vec![[0.0;NP];r];
  for n in 1..r-1{for f in 0..NP{if self.hit[n]{self.mi[n][f]=2.0*self.slope[n-1][f];self.mo[n][f]=0.0;continue;}
  let s0=self.slope[n-1][f];let s1=self.slope[n][f];
  if s0*s1>0.0{let vA=self.keys[n]-self.keys[n-1];let wA=self.keys[n+1]-self.keys[n];let jq=2.0*wA+vA;let yA=wA+2.0*vA;let m=(jq+yA)/(jq/s0+yA/s1);self.mi[n][f]=m;self.mo[n][f]=m;}}}self
 }
 fn eval(&self,P:f64)->Pose{let r=self.keys.len();let mut out=[0.0;NP];for f in 0..NP{let A=self.over[poseGroup(f as i32) as usize];let mut t=P;
 if A!=0.0{t=clamp(P-A*ss(t,0.0,3.0*A)*(1.0-ss(t,1.0-3.0*A,1.0)),0.0,1.0);}
 t=clamp(t,0.0,1.0);let mut z=0;while z<r-2&&t>=self.keys[z+1]{z+=1;}let dt=self.keys[z+1]-self.keys[z];let u=clamp((t-self.keys[z])/dt,0.0,1.0);let u2=u*u;let u3=u2*u;
 out[f]=(2.0*u3-3.0*u2+1.0)*self.vals[z][f]+(u3-2.0*u2+u)*dt*self.mo[z][f]+(3.0*u2-2.0*u3)*self.vals[z+1][f]+(u3-u2)*dt*self.mi[z+1][f];
 }let mut p=Pose::default();array_to_pose(&out,&mut p);p}
}
fn poseSubArr(a:Pose,b:Pose)->Pose{let x=pose_to_array(&a);let y=pose_to_array(&b);let z=std::array::from_fn(|i|x[i]-y[i]);let mut p=Pose::default();array_to_pose(&z,&mut p);p}
fn poseAddScaled(m:&mut Pose,d:Pose,k:f64){if k==0.0{return;}let mut x=pose_to_array(m);let y=pose_to_array(&d);for i in 0..NP{x[i]+=y[i]*k;}array_to_pose(&x,m);}
#[derive(Clone)]
struct PawPoseSet{false0:Seq,true0:Seq,false1:Seq,true1:Seq}
impl Default for PawPoseSet{fn default()->Self{
 let base0=idlePose(0.0);let base1=mirrorPose(idlePose(0.0));Self{false0:build_paw_seq(base0,false),true0:build_paw_seq(base0,true),false1:build_paw_seq(base1,false),true1:build_paw_seq(base1,true)}
}}
impl PawPoseSet{
 fn lerpPose(a:Pose,b:Pose,t:f64)->Pose{let A=pose_to_array(&a);let B=pose_to_array(&b);let O=std::array::from_fn(|f|if matches!(f,3|4|5|19|47){A[f]+wrapAngle(B[f]-A[f])*t}else{A[f]+(B[f]-A[f])*t});let mut p=Pose::default();array_to_pose(&O,&mut p);p}
 fn eval(&self,mirroredBase:bool,t:f64,mix:f64)->Pose{if !mirroredBase{Self::lerpPose(self.false0.eval(t),self.true0.eval(t),mix)}else{Self::lerpPose(self.false1.eval(t),self.true1.eval(t),mix)}}
}
pub fn clamp(mut v: f64, mut a: f64, mut b: f64) -> f64 {
return (if (v < a) { a } else { ((if (v > b) { b } else { v })) });
}
pub fn lerp(mut a: f64, mut b: f64, mut t: f64) -> f64 {
return (a + (((b - a)) * t));
}
pub fn lerpTo(mut target: f64, mut cur: f64, mut r: f64) -> f64 {
return (target + (((cur - target)) * r));
}
pub fn frac(mut v: f64) -> f64 {
return (v - (v).floor());
}
pub fn wrapAngle(mut a: f64) -> f64 {
return ((a).sin()).atan2((a).cos());
}
pub fn sn(mut q: f64) -> f64 {
return ((TAU * q)).sin();
}
pub fn cs(mut q: f64) -> f64 {
return ((TAU * q)).cos();
}
pub fn ss(mut v: f64, mut a: f64, mut b: f64) -> f64 {
let mut t: f64 = clamp((((v - a)) / ((b - a))), 0.0, 1.0);
return ((t * t) * ((3.0 - (2.0 * t))));
}
pub fn bump(mut q: f64, mut at: f64, mut w: f64) -> f64 {
let mut g: f64 = (((q - at)).abs() / w);
return (if (g >= 1.0) { 0.0 } else { (((1.0 + ((g * PI)).cos())) / 2.0) });
}
pub fn win(mut q: f64, mut a: f64, mut b: f64, mut edge: f64) -> f64 {
return (ss(q, a, (a + edge)) * ((1.0 - ss(q, (b - edge), b))));
}
pub fn restPose() -> Pose {
let mut p: Pose = Pose::default();
{ (p).pelvis = Body { x: (0 as f64), y: (25 as f64), z: ((-15) as f64), roll: (0 as f64) }; (p).pelvis };
{ (p).chest = Body { x: (0 as f64), y: (27 as f64), z: (13 as f64), roll: (0 as f64) }; (p).chest };
{ (p).head = Head { x: (0 as f64), y: (50 as f64), z: (22 as f64), yaw: (0 as f64), pitch: (0 as f64), roll: (0 as f64) }; (p).head };
{ (p).legFL = Leg { x: (10 as f64), y: (0 as f64), z: (17 as f64), curl: (0 as f64) }; (p).legFL };
{ (p).legFR = Leg { x: ((-10) as f64), y: (0 as f64), z: (17 as f64), curl: (0 as f64) }; (p).legFR };
{ (p).legBL = Leg { x: (10 as f64), y: (0 as f64), z: ((-17) as f64), curl: (0 as f64) }; (p).legBL };
{ (p).legBR = Leg { x: ((-10) as f64), y: (0 as f64), z: ((-17) as f64), curl: (0 as f64) }; (p).legBR };
{ (p).tail = Tail { lift: ((35 as f64) * DEG), side: (0 as f64), curlUp: ((40 as f64) * DEG), curlSide: (0 as f64), wave: (0 as f64), phase: (0 as f64), ground: (1 as f64) }; (p).tail };
return p;
}
pub fn poseGroup(mut i: i32) -> i32 {
if (i <= 7) { return 0; }
if (i <= 11) { return 1; }
if (i <= 15) { return 2; }
if (i <= 21) { return 3; }
if (i <= 23) { return 4; }
if (i <= 25) { return 5; }
if (i <= 29) { return 6; }
if (i <= 33) { return 7; }
if (i <= 37) { return 8; }
if (i <= 41) { return 9; }
if (i <= 48) { return 10; }
if (i <= 54) { return 11; }
if (i <= 55) { return 12; }
if (i <= 57) { return 13; }
if (i <= 59) { return 14; }
return 15;
}
pub fn footCycle(mut q: f64, mut stride: f64, mut duty: f64, mut lift: f64) -> FootCycle {
q = frac(q);
let mut C: f64 = (((stride * duty)) / 2.0);
if (q < duty) { return FootCycle { z: (C - (stride * q)), y: (0 as f64), curl: (0 as f64), swing: (0 as f64) }; }
let mut w: f64 = (((q - duty)) / ((1.0 - duty)));
let mut L: f64 = (1.0 - duty);
let mut P: f64 = ((-stride) * L);
let mut ea: f64 = (w * w);
let mut z: f64 = (ea * w);
let mut IAz: f64 = (((((((((2 as f64) * z) - ((3 as f64) * ea)) + (1 as f64))) * (-C)) + ((((z - ((2 as f64) * ea)) + w)) * P)) + (((((3 as f64) * ea) - ((2 as f64) * z))) * C)) + (((z - ea)) * P));
let mut zA: f64 = (lift * (((PI * (w).powf(0.85))).sin()).powf(1.25));
return FootCycle { z: IAz, y: zA, curl: (((PI * (w).powf(0.7))).sin()).powf(2.0), swing: ((PI * w)).sin() };
}
pub fn baseLocomotionPose() -> Pose {
let mut p: Pose = restPose();
((p).pelvis).y = (28 as f64);
((p).pelvis).z = (-16.5);
((p).chest).y = 29.5;
((p).chest).z = (14 as f64);
((p).head).y = (53 as f64);
((p).head).z = (23 as f64);
return p;
}
pub fn idleBasePose() -> Pose {
let mut p: Pose = baseLocomotionPose();
((p).tail).lift = ((50 as f64) * DEG);
((p).tail).curlUp = ((55 as f64) * DEG);
((p).tail).side = (0 as f64);
((p).tail).curlSide = (0 as f64);
return p;
}
pub fn idlePose(mut q: f64) -> Pose {
let mut V: Pose = idleBasePose();
let mut r: f64 = (0.5 - (0.5 * cs(((2 as f64) * q))));
((V).chest).y += (0.9 * r);
((V).pelvis).y += (0.5 * r);
((V).head).y += (1.4 * ((0.5 - (0.5 * cs((((2 as f64) * q) - 0.08))))));
((V).head).x += (0.9 * sn(q));
((V).head).yaw += (((6 as f64) * DEG) * bump(q, 0.62, 0.2));
((V).head).roll += (((4 as f64) * DEG) * bump(q, 0.62, 0.22));
((V).pelvis).x += (0.7 * sn(q));
((V).chest).x += (0.7 * sn(q));
((V).tail).side += (((14 as f64) * DEG) * sn(q));
((V).tail).curlSide += (((30 as f64) * DEG) * sn((q - 0.14)));
((V).tail).curlUp += (((8 as f64) * DEG) * sn((((2 as f64) * q) - 0.2)));
((V).eyes).open = ((1 as f64) - bump(q, 0.3, 0.035));
let mut g: f64 = (bump(q, 0.545, 0.022) + (0.7 * bump(q, 0.6, 0.022)));
((V).earL).splay += (((24 as f64) * DEG) * g);
((V).earL).pitch += (((14 as f64) * DEG) * g);
return V;
}
pub fn walkPose(mut q: f64) -> Pose {
let mut V: Pose = baseLocomotionPose();
let mut stride: f64 = (40 as f64);
let mut duty: f64 = 0.62;

let mut legs: [LegRef<'_>; 4] = [LegRef { leg: &mut (V).legBL, off: 0.0, front: false, left: true }, LegRef { leg: &mut (V).legFL, off: 0.25, front: true, left: true }, LegRef { leg: &mut (V).legBR, off: 0.5, front: false, left: false }, LegRef { leg: &mut (V).legFR, off: 0.75, front: true, left: false }];
for mut lr in legs {
let mut g: FootCycle = footCycle((q - (lr).off), stride, duty, (if (lr).front { 10.5 } else { 9.0 }));
let mut sgn: f64 = (if (lr).left { 1.0 } else { (-1.0) });
let mut w: &mut Leg = &mut (*(lr).leg);
((*w)).z += (g).z;
((*w)).y = (g).y;
((*w)).curl = (0.8 * (g).curl);
((*w)).x = (sgn * ((8.6 - (1.4 * (g).swing))));
}
((V).pelvis).y = (27.4 + (1.3 * cs((((2 as f64) * q) - 0.62))));
((V).chest).y = ((29 as f64) + (1.3 * cs(((((2 as f64) * q) - 0.62) - 0.5))));
((V).pelvis).x = (1.6 * cs((q - 0.31)));
((V).chest).x = (1.4 * cs((q - 0.56)));
((V).pelvis).roll = (((6 as f64) * DEG) * cs((q - 0.31)));
((V).chest).roll = (((5 as f64) * DEG) * cs((q - 0.56)));
((V).head).y = ((52 as f64) + (1.2 * cs((((2 as f64) * q) - 1.28))));
((V).head).z = (24.5 + (0.8 * cs((((2 as f64) * q) - 0.3))));
((V).head).x = (1.0 * cs((q - 0.62)));
((V).head).pitch = (((3 as f64) * DEG) + ((2.2 * DEG) * cs((((2 as f64) * q) - 0.2))));
((V).head).roll = ((((-2) as f64) * DEG) * cs((q - 0.6)));
((V).earL).pitch = { ((V).earR).pitch = (((5 as f64) * DEG) + (((3 as f64) * DEG) * cs((((2 as f64) * q) - 0.45)))); ((V).earR).pitch };
((V).tail).lift = (((48 as f64) * DEG) + (((4 as f64) * DEG) * cs((((2 as f64) * q) - 0.8))));
((V).tail).curlUp = (((62 as f64) * DEG) + (((9 as f64) * DEG) * cs((((2 as f64) * q) - 1.05))));
((V).tail).side = (((12 as f64) * DEG) * cs((q - 0.45)));
((V).tail).curlSide = (((30 as f64) * DEG) * cs((q - 0.68)));
return V;
}
pub fn runPose(mut q: f64) -> Pose {
let mut V: Pose = idleBasePose();
let mut stride: f64 = (100 as f64);
let mut duty: f64 = 0.27;

let mut legs: [LegRef<'_>; 4] = [LegRef { leg: &mut (V).legBL, off: 0.0, front: false, left: true }, LegRef { leg: &mut (V).legBR, off: 0.07, front: false, left: false }, LegRef { leg: &mut (V).legFR, off: 0.43, front: true, left: false }, LegRef { leg: &mut (V).legFL, off: 0.51, front: true, left: true }];
for mut lr in legs {
let mut P: FootCycle = footCycle((q - (lr).off), stride, duty, ((if (lr).front { 13 } else { 12 }) as f64));
let mut L: f64 = (if (lr).left { 1.0 } else { (-1.0) });
let mut EA: &mut Leg = &mut (*(lr).leg);
((*EA)).z = ((((if (lr).front { 22 } else { (-16) })) as f64) + (P).z);
((*EA)).y = (P).y;
((*EA)).curl = (0.9 * (P).curl);
((*EA)).x = (L * ((if (lr).front { 7.5 } else { 9.0 })));
}
let mut r: f64 = cs((q - 0.36));
let mut g: f64 = (0.5 + (0.5 * cs((((2 as f64) * q) - 0.74))));
((V).pelvis).y = (((26 as f64) + ((4 as f64) * g)) + (4.5 * cs((q - 0.86))));
((V).chest).y = (((27 as f64) + ((4 as f64) * g)) + ((4 as f64) * cs((q - 0.3))));
((V).pelvis).z = (((-16) as f64) - (4.5 * r));
((V).chest).z = ((14 as f64) + ((5 as f64) * r));
((V).head).y = (((47 as f64) + ((4 as f64) * g)) + (2.6 * cs((q - 0.36))));
((V).head).z = ((27 as f64) + ((5 as f64) * r));
((V).head).pitch = (((7 as f64) * DEG) - (((6 as f64) * DEG) * cs((q - 0.42))));
((V).earL).pitch = { ((V).earR).pitch = (((18 as f64) * DEG) + (((7 as f64) * DEG) * cs((q - 0.62)))); ((V).earR).pitch };
((V).earL).splay = { ((V).earR).splay = ((6 as f64) * DEG); ((V).earR).splay };
((V).tail).lift = (((20 as f64) * DEG) + (((13 as f64) * DEG) * cs((q - 0.16))));
((V).tail).curlUp = (((12 as f64) * DEG) + (((28 as f64) * DEG) * cs((q - 0.42))));
((V).tail).side = (((5 as f64) * DEG) * sn(q));
((V).tail).curlSide = (((10 as f64) * DEG) * sn((q - 0.15)));
((V).tail).wave = 0.1;
((V).tail).phase = ((-TAU) * q);
((V).shadow).scale = ((1 as f64) - (0.1 * g));
((V).shadow).alpha = ((1 as f64) - (0.15 * g));
return V;
}
pub fn sitBasePose() -> Pose {
let mut p: Pose = restPose();
((p).pelvis).y = (14 as f64);
((p).pelvis).z = ((-6) as f64);
((p).chest).y = (33 as f64);
((p).chest).z = 3.5;
((p).head).y = 62.5;
((p).head).z = (12 as f64);
((p).head).yaw = 0.47;
((p).head).roll = 0.15;
((p).head).pitch = (-0.04);
((p).legFL).x = 7.5;
((p).legFL).z = (18 as f64);
((p).legFR).x = (-7.5);
((p).legFR).z = (18 as f64);
((p).legBL).x = (16 as f64);
((p).legBL).z = (8 as f64);
((p).legBR).x = ((-16) as f64);
((p).legBR).z = (8 as f64);
((p).tail).lift = (0 as f64);
((p).tail).side = 2.35;
((p).tail).curlUp = (0 as f64);
((p).tail).curlSide = (-2.1);
return p;
}
pub fn sitPose(mut q: f64) -> Pose {
let mut V: Pose = sitBasePose();
let mut r: f64 = (0.5 - (0.5 * cs(((2 as f64) * q))));
((V).chest).y += (0.9 * r);
((V).head).y += (1.3 * ((0.5 - (0.5 * cs((((2 as f64) * q) - 0.08))))));
((V).head).x += (0.5 * sn(q));
((V).head).roll += (((3 as f64) * DEG) * sn(q));
((V).tail).curlSide += (((16 as f64) * DEG) * sn((q - 0.1)));
((V).tail).side += (((4 as f64) * DEG) * sn(q));
((V).tail).curlUp += (((14 as f64) * DEG) * bump(q, 0.55, 0.13));
((V).eyes).open = ((1 as f64) - bump(q, 0.4, 0.035));
let mut g: f64 = bump(q, 0.7, 0.025);
((V).earR).splay += (((22 as f64) * DEG) * g);
((V).earR).pitch += (((12 as f64) * DEG) * g);
return V;
}
pub fn loadingPose(mut q: f64) -> Pose {
let mut V: Pose = sitBasePose();
let mut r: f64 = (0.5 - (0.5 * cs(((2 as f64) * q))));
((V).chest).y += (0.8 * r);
((V).head).y += (1.3 * ((0.5 - (0.5 * cs((((2 as f64) * q) - 0.08))))));
let mut g: f64 = win(q, 0.12, 0.46, 0.09);
let mut C: f64 = win(q, 0.58, 0.92, 0.09);
((V).head).roll += ((((9 as f64) * DEG) * g) - (((8 as f64) * DEG) * C));
((V).head).x += ((1.6 * g) - (1.4 * C));
((V).earL).splay += (((5 as f64) * DEG) * g);
((V).earR).splay += (((5 as f64) * DEG) * C);
((V).eyes).lookX = (0 as f64);
((V).eyes).open = ((1 as f64) - bump(q, 0.53, 0.03));
((V).tail).curlSide += (((16 as f64) * DEG) * sn((q - 0.1)));
((V).tail).side += (((4 as f64) * DEG) * sn(q));
((V).spinner).alpha = (1 as f64);
((V).spinner).phase = frac((0.75 + ((4 as f64) * q)));
return V;
}
pub fn sleepBasePose() -> Pose {
let mut p: Pose = restPose();
((p).pelvis).x = (6 as f64);
((p).pelvis).y = (12 as f64);
((p).pelvis).z = ((-15) as f64);
((p).chest).x = ((-2) as f64);
((p).chest).y = (12 as f64);
((p).chest).z = (5 as f64);
((p).head).x = (4 as f64);
((p).head).y = (14 as f64);
((p).head).z = (22 as f64);
((p).head).yaw = ((52 as f64) * DEG);
((p).head).pitch = ((10 as f64) * DEG);
((p).head).roll = ((14 as f64) * DEG);
((p).earL).pitch = ((8 as f64) * DEG);
((p).earL).splay = ((6 as f64) * DEG);
((p).earR).pitch = ((8 as f64) * DEG);
((p).earR).splay = ((4 as f64) * DEG);
((p).legFL).x = (13 as f64);
((p).legFL).z = (9 as f64);
((p).legFL).curl = (1 as f64);
((p).legFR).x = ((-4) as f64);
((p).legFR).z = (16 as f64);
((p).legFR).curl = (1 as f64);
((p).legBL).x = (17 as f64);
((p).legBL).z = (1 as f64);
((p).legBL).curl = 0.6;
((p).legBR).x = ((-9) as f64);
((p).legBR).z = ((-10) as f64);
((p).legBR).curl = 0.6;
((p).tail).lift = (((-10) as f64) * DEG);
((p).tail).side = ((84 as f64) * DEG);
((p).tail).curlUp = (0 as f64);
((p).tail).curlSide = ((140 as f64) * DEG);
((p).eyes).open = (0 as f64);
((p).shadow).scale = 1.05;
return p;
}
pub fn sleepPose(mut q: f64) -> Pose {
let mut V: Pose = sleepBasePose();
let mut r: f64 = (0.5 - (0.5 * cs(q)));
((V).root).squash = ((1 as f64) + (0.035 * r));
((V).chest).y += (1.3 * r);
((V).pelvis).y += (1.0 * r);
((V).head).y += (0.7 * ((0.5 - (0.5 * cs((q - 0.08))))));
((V).tail).curlSide += (((5 as f64) * DEG) * r);
let mut g: f64 = (bump(q, 0.72, 0.03) + (0.6 * bump(q, 0.79, 0.03)));
((V).earL).splay += (((14 as f64) * DEG) * g);
((V).fx).zzz = (1 as f64);
((V).fx).phase = q;
return V;
}
pub fn buildSleepSeq() -> Seq {
let mut tV: Pose = sleepPose((0 as f64));
let mut sitB: Pose = sitBasePose();
let mut q0: Pose = sitB;
((q0).eyes).open = (1 as f64);
((q0).head).pitch = ((3 as f64) * DEG);
let mut V: Pose = sitB;
((V).pelvis).y = (11 as f64);
((V).pelvis).z = ((-12) as f64);
((V).chest).y = (12 as f64);
((V).chest).z = (6 as f64);
((V).head).y = (32 as f64);
((V).head).z = (16 as f64);
((V).head).pitch = ((6 as f64) * DEG);
((V).head).yaw = ((8 as f64) * DEG);
((V).legFL).x = (8 as f64);
((V).legFL).z = (24 as f64);
((V).legFR).x = ((-8) as f64);
((V).legFR).z = (24 as f64);
((V).legBL).x = (13 as f64);
((V).legBL).z = ((-5) as f64);
((V).legBR).x = ((-12) as f64);
((V).legBR).z = ((-6) as f64);
((V).tail).side = ((112 as f64) * DEG);
((V).tail).curlSide = (0 as f64);
((V).eyes).open = 0.78;
let mut r: Pose = sleepBasePose();
((r).pelvis).y = (13 as f64);
((r).head).y = (22 as f64);
((r).head).x = (5 as f64);
((r).head).z = (21 as f64);
((r).head).yaw = ((36 as f64) * DEG);
((r).head).roll = ((5 as f64) * DEG);
((r).head).pitch = ((2 as f64) * DEG);
((r).chest).y = (13 as f64);
((r).legFL).z = (19 as f64);
((r).legFL).curl = 0.6;
((r).legFR).z = (19 as f64);
((r).legFR).curl = 0.6;
((r).tail).curlSide = ((100 as f64) * DEG);
((r).eyes).open = 0.08;
let mut g: Pose = tV;
((g).root).squash = 0.95;
((g).head).y = 13.2;
((g).fx).zzz = (0 as f64);
let mut q36: Pose = q0;
((q36).head).y = (61 as f64);
let mut s: Seq = Seq::default();
(s).add(0.0, idlePose((0 as f64)), false);
(s).add(0.26, q0, false);
(s).add(0.36, q36, false);
(s).add(0.58, V, false);
(s).add(0.78, r, false);
(s).add(0.9, g, false);
(s).add(1.0, tV, false);
(s).setOver(10, 0.05);
(s).setOver(4, 0.03);
(s).setOver(5, 0.03);
(s).setOver(3, 0.02);
(s).build();
return s;
}
pub fn wakeTurnPose(mut q: &mut Pose, mut V: f64, mut r: f64, mut g: f64, mut C: f64) {
if ((V <= r) || (V >= g)) { return; }
let mut w: f64 = (((V - r)) / ((g - r)));
let mut L: f64 = (((PI * w)).sin()).powf(1.2);
let mut P: f64 = sn((C * w));
let mut EA: f64 = sn(((C * w) - 0.16));
(((*q)).head).roll += ((((15 as f64) * DEG) * L) * P);
(((*q)).head).yaw += ((((13 as f64) * DEG) * L) * P);
(((*q)).earL).splay += ((((20 as f64) * DEG) * L) * ((0.6 - EA)));
(((*q)).earR).splay += ((((20 as f64) * DEG) * L) * ((0.6 + EA)));
(((*q)).chest).roll += ((((4 as f64) * DEG) * L) * sn(((C * w) - 0.1)));
(((*q)).tail).curlSide -= ((((14 as f64) * DEG) * L) * sn(((C * w) - 0.3)));
(((*q)).eyes).open *= ((1 as f64) - ((0.95 * ss(w, (0 as f64), 0.2)) * (((1 as f64) - ss(w, 0.8, (1 as f64))))));
}
pub fn sleepSeq() -> &'static Seq {
static STATIC_s: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| buildSleepSeq()); let s = &*STATIC_s;
return s;
}
pub fn lieDownPose(mut q: f64) -> Pose {
let mut V: Pose = (sleepSeq()).eval(q);
((V).eyes).open *= ((1 as f64) - bump(q, 0.33, 0.045));
((V).legBL).y += (3.5 * bump(q, 0.12, 0.07));
((V).legBR).y += (3.5 * bump(q, 0.19, 0.07));
((V).legFL).y += ((3 as f64) * bump(q, 0.43, 0.05));
((V).legFR).y += ((3 as f64) * bump(q, 0.5, 0.05));
((V).fx).zzz = ss(q, 0.92, 1.0);
((V).fx).phase = (0 as f64);
return V;
}
pub fn buildWakeSeq() -> Seq {
let mut sleep0: Pose = sleepPose((0 as f64));
let mut wA: Pose = sleepBasePose();
let mut Fq: Pose = idlePose((0 as f64));
let mut a: Pose = wA;
((a).head).y = (24 as f64);
((a).head).x = (8 as f64);
((a).head).yaw = ((26 as f64) * DEG);
((a).head).roll = ((4 as f64) * DEG);
((a).head).pitch = (0 as f64);
((a).eyes).open = 0.55;
((a).fx).zzz = (0 as f64);
let mut b: Pose = Fq;
((b).pelvis).y = (21 as f64);
((b).pelvis).z = ((-14) as f64);
((b).chest).y = (19 as f64);
((b).chest).z = (7 as f64);
((b).head).y = (40 as f64);
((b).head).z = (18 as f64);
((b).head).pitch = ((4 as f64) * DEG);
((b).legFL).z = (20 as f64);
((b).legFR).z = (20 as f64);
((b).tail).lift = ((30 as f64) * DEG);
((b).tail).side = ((20 as f64) * DEG);
((b).tail).curlSide = ((30 as f64) * DEG);
((b).eyes).open = 0.6;
let mut c: Pose = Fq;
((c).pelvis).y = (32 as f64);
((c).pelvis).z = ((-18) as f64);
((c).chest).y = (13 as f64);
((c).chest).z = (7 as f64);
((c).head).y = (27 as f64);
((c).head).z = (21 as f64);
((c).head).pitch = (((-8) as f64) * DEG);
((c).legFL).x = (11 as f64);
((c).legFL).z = (38 as f64);
((c).legFR).x = ((-11) as f64);
((c).legFR).z = (38 as f64);
((c).legBL).x = (11 as f64);
((c).legBL).z = ((-18) as f64);
((c).legBR).x = ((-11) as f64);
((c).legBR).z = ((-18) as f64);
((c).earL).pitch = ((13 as f64) * DEG);
((c).earL).splay = ((10 as f64) * DEG);
((c).earR).pitch = ((13 as f64) * DEG);
((c).earR).splay = ((10 as f64) * DEG);
((c).tail).lift = ((88 as f64) * DEG);
((c).tail).curlUp = ((55 as f64) * DEG);
((c).eyes).open = (0 as f64);
let mut d: Pose = c;
((d).pelvis).y = 33.5;
((d).pelvis).z = ((-19) as f64);
((d).chest).y = 11.5;
((d).head).y = (25 as f64);
((d).head).pitch = (((-14) as f64) * DEG);
((d).legFL).z = (40 as f64);
((d).legFR).z = (40 as f64);
((d).tail).lift = ((96 as f64) * DEG);
((d).tail).curlUp = ((40 as f64) * DEG);
let mut e: Pose = Fq;
((e).pelvis).y = (27 as f64);
((e).chest).y = (31 as f64);
((e).chest).z = (15 as f64);
((e).head).y = (55 as f64);
((e).head).z = (24 as f64);
((e).head).pitch = (((-3) as f64) * DEG);
((e).eyes).open = 0.35;
let mut a2: Pose = a;
((a2).head).y = 24.6;
let mut f9: Pose = Fq;
let mut s: Seq = Seq::default();
(s).add(0.0, sleep0, false);
(s).add(0.13, a, false);
(s).add(0.2, a2, false);
(s).add(0.34, b, false);
(s).add(0.46, c, false);
(s).add(0.6, d, false);
(s).add(0.74, e, false);
(s).add(0.9, f9, false);
(s).add(1.0, Fq, false);
(s).setOver(10, 0.035);
(s).setOver(4, 0.025);
(s).setOver(5, 0.025);
(s).build();
return s;
}
pub fn wakePose(mut q: f64) -> Pose {
static STATIC_wV: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| buildWakeSeq()); let wV = &*STATIC_wV;
let mut V: Pose = (wV).eval(q);
((V).fx).zzz = ((1 as f64) - ss(q, (0 as f64), 0.09));
((V).fx).phase = (0 as f64);
((V).legFL).y += ((((4 as f64) * bump(q, 0.27, 0.05)) + ((3 as f64) * bump(q, 0.4, 0.05))) + ((5 as f64) * bump(q, 0.66, 0.05)));
((V).legFR).y += ((((4 as f64) * bump(q, 0.31, 0.05)) + ((3 as f64) * bump(q, 0.43, 0.05))) + ((5 as f64) * bump(q, 0.7, 0.05)));
let mut r: f64 = (win(q, 0.44, 0.62, 0.05) * ((q * (230 as f64))).sin());
((V).tail).curlSide += (((8 as f64) * DEG) * r);
wakeTurnPose(&mut V, q, 0.76, 0.93, 3.5);
((V).eyes).open *= ((1 as f64) - bump(q, 0.17, 0.03));
return V;
}
pub fn mirrorPose(mut p: Pose) -> Pose {
std::mem::swap(&mut (p).earL, &mut (p).earR);
std::mem::swap(&mut (p).legFL, &mut (p).legFR);
std::mem::swap(&mut (p).legBL, &mut (p).legBR);
let mut neg = |mut v: &mut f64| {
if ((*v) != 0.0) { (*v) = (-(*v)); }
};
neg(&mut ((p).root).x);
neg(&mut ((p).root).yaw);
neg(&mut ((p).root).roll);
neg(&mut ((p).pelvis).x);
neg(&mut ((p).pelvis).roll);
neg(&mut ((p).chest).x);
neg(&mut ((p).chest).roll);
neg(&mut ((p).head).x);
neg(&mut ((p).head).yaw);
neg(&mut ((p).head).roll);
neg(&mut ((p).legFL).x);
neg(&mut ((p).legFR).x);
neg(&mut ((p).legBL).x);
neg(&mut ((p).legBR).x);
neg(&mut ((p).tail).side);
neg(&mut ((p).tail).curlSide);
neg(&mut ((p).eyes).lookX);
std::mem::swap(&mut ((p).fx).impactL, &mut ((p).fx).impactR);
return p;
}
pub fn pawSet() -> &'static PawPoseSet {
static STATIC_s: std::sync::LazyLock<PawPoseSet> = std::sync::LazyLock::new(|| PawPoseSet::default()); let s = &*STATIC_s;
return s;
}
pub fn pawSidePose(mut q: f64, mut yaw: f64, mut r: f64) -> Pose {
let mut V: f64 = (if (r > (0 as f64)) { 1.0 } else { (-1.0) });
let mut mix: f64 = cpp_max(ss(((-V) * (yaw).sin()), (-0.6), 0.6), ss((-(yaw).cos()), (-0.1), 0.6));
let mut ps: &PawPoseSet = pawSet();
let mut g: Pose = (ps).eval((r <= (0 as f64)), q, mix);
let mut C: f64 = (((g).root).yaw).cos();
let mut w: f64 = (((g).root).yaw).sin();
for mut L in [&mut (g).legFR, &mut (g).legBL, &mut (g).legBR] {
let mut EA: f64 = (L).x;
let mut Z: f64 = (L).z;
(L).x = ((EA * C) - (Z * w));
(L).z = ((Z * C) + (EA * w));
}
let mut hitT: f64 = 0.4;
((g).fx).impactL = (if (q < hitT) { (0 as f64) } else { (clamp(((1 as f64) - (((q - hitT)) / 0.36)), 0.0, 1.0)).powf(1.4) });
if (q >= hitT) { ((g).fx).phase = (if (q < (1 as f64)) { clamp((((q - hitT)) / 0.36), 0.0, 1.0) } else { (0 as f64) }); }
return (if (r > (0 as f64)) { g } else { mirrorPose(g) });
}
pub fn pawLeftPose(mut q: f64, mut yaw: f64) -> Pose {
return pawSidePose(q, yaw, (1 as f64));
}
pub fn pawRightPose(mut q: f64, mut yaw: f64) -> Pose {
return pawSidePose(q, yaw, ((-1) as f64));
}
pub fn turnLegsPose(mut q: &mut Pose, mut V: f64, mut r: f64, mut g: f64, mut C: f64, mut w: f64, mut L: [f64; 4]) {
let mut legs: [&mut Leg; 4] = [&mut ((*q)).legFL, &mut ((*q)).legBR, &mut ((*q)).legFR, &mut ((*q)).legBL];
for k in 0..4 {
let mut EA: f64 = frac(((V / r) - (L)[((k as usize)) as usize]));
let mut Z: &mut Leg = &mut (*(legs)[(k) as usize]);
let mut IA: f64;
let mut zA: f64 = (0 as f64);
let mut rq: f64 = (0 as f64);
if (EA < g) {
IA = (r * (((g / (2 as f64)) - EA)));
} else {
let mut WA: f64 = (((EA - g)) / (((1 as f64) - g)));
IA = ((r * g) * ((ss(WA, (0 as f64), (1 as f64)) - 0.5)));
zA = ((PI * WA)).sin();
rq = (zA * zA);
}
IA *= w;
let mut nx: f64 = ((*Z)).x;
let mut nz: f64 = ((*Z)).z;
((*Z)).x = ((nx * (IA).cos()) + (nz * (IA).sin()));
((*Z)).z = ((nz * (IA).cos()) - (nx * (IA).sin()));
((*Z)).y += ((C * w) * zA);
{ ((*Z)).curl = cpp_max(((*Z)).curl, ((0.9 * w) * rq)); ((*Z)).curl };
}
}
pub fn buildPawBothSeq() -> Seq {
let mut mk = |mut L: Pose ,mut P: Leg| {
(L).legFL = P;
(L).legFR = P;
((L).legFR).x = (-(P).x);
return L;
};
let mut Fq: Pose = idlePose((0 as f64));
let mut Vbase: Pose = Fq;
((Vbase).pelvis).y = (22 as f64);
((Vbase).pelvis).z = ((-15) as f64);
((Vbase).chest).y = (25 as f64);
((Vbase).chest).z = (9 as f64);
((Vbase).head).x = (0 as f64);
((Vbase).head).y = (46 as f64);
((Vbase).head).z = (19 as f64);
((Vbase).head).pitch = ((6 as f64) * DEG);
((Vbase).earL).pitch = ((8 as f64) * DEG);
((Vbase).earR).pitch = ((8 as f64) * DEG);
let mut V: Pose = (mk)(Vbase, Leg { x: (11 as f64), y: (4 as f64), z: (19 as f64), curl: 0.5 });
let mut rbase: Pose = Fq;
((rbase).pelvis).x = (0 as f64);
((rbase).pelvis).y = (21 as f64);
((rbase).pelvis).z = ((-13) as f64);
((rbase).chest).x = (0 as f64);
((rbase).chest).y = (43 as f64);
((rbase).chest).z = (0 as f64);
((rbase).head).x = (0 as f64);
((rbase).head).y = (65 as f64);
((rbase).head).z = (6 as f64);
((rbase).head).yaw = (0 as f64);
((rbase).head).pitch = (((-4) as f64) * DEG);
((rbase).head).roll = (0 as f64);
((rbase).earL).pitch = ((10 as f64) * DEG);
((rbase).earL).splay = ((8 as f64) * DEG);
((rbase).earR).pitch = ((10 as f64) * DEG);
((rbase).earR).splay = ((8 as f64) * DEG);
((rbase).tail).lift = ((25 as f64) * DEG);
((rbase).tail).curlUp = ((50 as f64) * DEG);
((rbase).tail).side = (0 as f64);
((rbase).tail).curlSide = (0 as f64);
((rbase).eyes).open = 1.12;
let mut r: Pose = (mk)(rbase, Leg { x: (39 as f64), y: (58 as f64), z: (9 as f64), curl: 0.1 });
let mut gbase: Pose = Fq;
((gbase).pelvis).x = (0 as f64);
((gbase).pelvis).y = (28 as f64);
((gbase).pelvis).z = ((-11) as f64);
((gbase).chest).x = (0 as f64);
((gbase).chest).y = 19.5;
((gbase).chest).z = (18 as f64);
((gbase).head).x = (0 as f64);
((gbase).head).y = (37 as f64);
((gbase).head).z = (26 as f64);
((gbase).head).yaw = (0 as f64);
((gbase).head).pitch = ((16 as f64) * DEG);
((gbase).head).roll = (0 as f64);
((gbase).earL).pitch = ((28 as f64) * DEG);
((gbase).earL).splay = ((10 as f64) * DEG);
((gbase).earR).pitch = ((28 as f64) * DEG);
((gbase).earR).splay = ((10 as f64) * DEG);
((gbase).tail).lift = ((72 as f64) * DEG);
((gbase).tail).side = (0 as f64);
((gbase).tail).curlSide = (0 as f64);
let mut g: Pose = (mk)(gbase, Leg { x: 7.5, y: (0 as f64), z: (40 as f64), curl: (0 as f64) });
let mut C: Pose = g;
((C).chest).y = 18.6;
((C).head).y = 35.5;
let mut wbase: Pose = Fq;
((wbase).chest).y = (28 as f64);
((wbase).chest).z = 14.5;
((wbase).head).x = (0 as f64);
((wbase).head).y = (50 as f64);
((wbase).head).z = 23.5;
((wbase).head).pitch = ((4 as f64) * DEG);
let mut w: Pose = (mk)(wbase, Leg { x: 9.5, y: (6 as f64), z: (25 as f64), curl: 0.5 });
let mut s: Seq = Seq::default();
(s).add(0.0, Fq, false);
(s).add(0.07, V, false);
(s).add(0.27, r, false);
(s).add(0.4, g, true);
(s).add(0.56, C, false);
(s).add(0.78, w, false);
(s).add(1.0, Fq, false);
(s).setOver(10, 0.07);
(s).setOver(4, 0.03);
(s).setOver(5, 0.03);
(s).build();
return s;
}
pub fn pawBothPose(mut q: f64, mut yaw: f64) -> Pose {
static STATIC_seq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| buildPawBothSeq()); let seq = &*STATIC_seq;
let mut r: Pose = (seq).eval(q);
let mut g: f64 = ((((((-38) as f64) * DEG) * (yaw).sin()) * ss(q, 0.04, 0.24)) * (((1 as f64) - ss(q, 0.28, 0.4))));
((r).root).yaw += g;
for mut w in [&mut (r).legBL, &mut (r).legBR] {
let mut L: f64 = (w).x;
let mut P: f64 = (w).z;
(w).x = ((L * (g).cos()) - (P * (g).sin()));
(w).z = ((P * (g).cos()) + (L * (g).sin()));
}
let mut hitT: f64 = 0.4;
let mut v: f64 = (if (q < hitT) { (0 as f64) } else { (clamp(((1 as f64) - (((q - hitT)) / 0.36)), 0.0, 1.0)).powf(1.4) });
((r).fx).impactL = { ((r).fx).impactR = v; ((r).fx).impactR };
if (q >= hitT) { ((r).fx).phase = (if (q < (1 as f64)) { clamp((((q - hitT)) / 0.36), 0.0, 1.0) } else { (0 as f64) }); }
return r;
}
pub fn buildPurrBase() -> Seq {
let mut Fq: Pose = idlePose((0 as f64));
let mut q1: Pose = Fq;
((q1).chest).y = (27 as f64);
((q1).head).y = (49 as f64);
((q1).head).pitch = ((6 as f64) * DEG);
((q1).pelvis).y = (26 as f64);
((q1).tail).lift = ((60 as f64) * DEG);
let mut V: Pose = Fq;
((V).chest).y = (32 as f64);
((V).chest).z = (14 as f64);
((V).pelvis).y = 29.5;
((V).head).y = (57 as f64);
((V).head).z = (22 as f64);
((V).head).pitch = (((-7) as f64) * DEG);
((V).tail).lift = ((90 as f64) * DEG);
((V).tail).curlUp = ((6 as f64) * DEG);
let mut q93: Pose = Fq;
((q93).chest).y = 28.5;
((q93).head).y = (51 as f64);
let mut s: Seq = Seq::default();
(s).add(0.0, Fq, false);
(s).add(0.07, q1, false);
(s).add(0.17, V, false);
(s).add(0.84, V, false);
(s).add(0.93, q93, false);
(s).add(1.0, Fq, false);
(s).setOver(10, 0.03);
(s).setOver(4, 0.02);
(s).setOver(5, 0.02);
(s).build();
return s;
}
pub fn purr360Pose(mut q: f64) -> Pose {
static STATIC_Bq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| buildPurrBase()); let Bq = &*STATIC_Bq;
let mut V: Pose = (Bq).eval(q);
let mut r: f64 = win(q, 0.07, 0.95, 0.1);
let mut g: f64 = clamp((((q - 0.09)) / 0.8), 0.0, 1.0);
let mut C: f64 = 0.16;
let mut w: f64 = (((TAU * ((if (g < C) { (((g * g)) / (((2 as f64) * C))) } else { ((if (g > ((1 as f64) - C)) { (((1 as f64) - C) - ((((((1 as f64) - g)) * (((1 as f64) - g)))) / (((2 as f64) * C)))) } else { (g - (C / (2 as f64))) })) })))) / (((1 as f64) - C)));
((V).root).yaw = (if (q >= 0.89) { TAU } else { w });
let mut L: f64 = (6 as f64);
let mut P: f64 = (((((V).root).yaw / TAU)) * L);
let y_arg=V.root.yaw; turnLegsPose(&mut V, y_arg, (TAU / L), 0.56, (12 as f64), win(q, 0.08, 0.92, 0.07), [(0 as f64), 0.04, 0.5, 0.54]);
let mut EA: f64 = (0.5 - (0.5 * cs((((2 as f64) * P) - 0.05))));
((V).chest).y += ((1.9 * r) * EA);
((V).pelvis).y += ((1.6 * r) * ((0.5 - (0.5 * cs((((2 as f64) * P) - 0.12))))));
((V).head).y += (((2 as f64) * r) * ((0.5 - (0.5 * cs((((2 as f64) * P) - 0.16))))));
((V).head).roll += ((((7 as f64) * DEG) * r) * sn((P - 0.1)));
((V).head).yaw += (((14 as f64) * DEG) * r);
((V).chest).roll += ((((4 as f64) * DEG) * r) * sn(P));
((V).pelvis).roll -= ((((4 as f64) * DEG) * r) * sn(P));
((V).tail).wave += (0.1 * r);
((V).tail).phase = (((-TAU) * (9 as f64)) * q);
((V).tail).curlSide += (((((9 as f64) * DEG) * r) * (((TAU * (17 as f64)) * q)).sin()) - ((((10 as f64) * DEG) * r) * win(q, 0.1, 0.9, 0.15)));
((V).eyes).happy = (ss(q, 0.09, 0.14) * (((1 as f64) - ss(q, 0.9, 0.95))));
((V).fx).purr = r;
((V).fx).hearts = win(q, 0.16, 0.97, 0.1);
((V).fx).phase = (if (q < (1 as f64)) { frac((q * (2 as f64))) } else { (0 as f64) });
return V;
}
pub fn buildSpinSeq() -> Seq {
let mut Fq: Pose = idlePose((0 as f64));
let mut q: Pose = Fq;
{ (q).legFL = Leg { x: (14 as f64), y: (0 as f64), z: (19 as f64), curl: (0 as f64) }; (q).legFL };
{ (q).legFR = Leg { x: ((-14) as f64), y: (0 as f64), z: (19 as f64), curl: (0 as f64) }; (q).legFR };
{ (q).legBL = Leg { x: (14 as f64), y: (0 as f64), z: ((-19) as f64), curl: (0 as f64) }; (q).legBL };
{ (q).legBR = Leg { x: ((-14) as f64), y: (0 as f64), z: ((-19) as f64), curl: (0 as f64) }; (q).legBR };
let mut V: Pose = Fq;
((V).root).yaw = (((-26) as f64) * DEG);
((V).chest).y = (22 as f64);
((V).pelvis).y = (21 as f64);
((V).head).y = (42 as f64);
((V).head).yaw = (((-14) as f64) * DEG);
((V).tail).side = ((20 as f64) * DEG);
((V).tail).curlSide = ((40 as f64) * DEG);
((V).earL).pitch = ((8 as f64) * DEG);
((V).earR).pitch = ((8 as f64) * DEG);
let mut r: Pose = q;
((r).chest).y = (26 as f64);
((r).pelvis).y = (24 as f64);
((r).head).y = (48 as f64);
((r).head).pitch = (((-2) as f64) * DEG);
((r).earL).pitch = ((8 as f64) * DEG);
((r).earL).splay = ((14 as f64) * DEG);
((r).earR).pitch = ((8 as f64) * DEG);
((r).earR).splay = ((14 as f64) * DEG);
((r).tail).lift = ((30 as f64) * DEG);
((r).tail).curlUp = ((10 as f64) * DEG);
((r).tail).side = (((-25) as f64) * DEG);
((r).tail).curlSide = (((-95) as f64) * DEG);
((r).eyes).dizzy = 0.7;
let mut g: Pose = q;
((g).root).roll = (((-10) as f64) * DEG);
((g).chest).x = (6 as f64);
((g).chest).y = (24 as f64);
((g).pelvis).x = (3 as f64);
((g).pelvis).y = (22 as f64);
((g).head).x = (12 as f64);
((g).head).y = (44 as f64);
((g).head).roll = (((-18) as f64) * DEG);
((g).head).pitch = ((4 as f64) * DEG);
((g).tail).lift = ((45 as f64) * DEG);
((g).tail).side = ((25 as f64) * DEG);
((g).tail).curlSide = ((60 as f64) * DEG);
((g).eyes).dizzy = (1 as f64);
{ (g).legFR = Leg { x: ((-14) as f64), y: (9 as f64), z: (21 as f64), curl: 0.3 }; (g).legFR };
((g).legBR).y = (4 as f64);
let mut C: Pose = q;
((C).root).roll = ((13 as f64) * DEG);
((C).root).yaw = (((-10) as f64) * DEG);
((C).chest).x = ((-6) as f64);
((C).chest).y = (25 as f64);
((C).pelvis).x = ((-4) as f64);
((C).pelvis).y = (22 as f64);
((C).head).x = ((-14) as f64);
((C).head).y = (45 as f64);
((C).head).roll = ((20 as f64) * DEG);
((C).head).pitch = (((-6) as f64) * DEG);
((C).tail).lift = ((60 as f64) * DEG);
((C).tail).side = (((-20) as f64) * DEG);
((C).tail).curlSide = (((-50) as f64) * DEG);
((C).eyes).dizzy = (1 as f64);
{ (C).legFL = Leg { x: (18 as f64), y: (17 as f64), z: (22 as f64), curl: 0.2 }; (C).legFL };
((C).legBL).y = (9 as f64);
((C).legBL).x = (17 as f64);
let mut w: Pose = Fq;
((w).root).roll = ((90 as f64) * DEG);
((w).root).yaw = (((-30) as f64) * DEG);
((w).root).x = (24 as f64);
((w).root).z = (6 as f64);
((w).root).y = (7 as f64);
((w).chest).y = (25 as f64);
((w).chest).z = (11 as f64);
((w).pelvis).y = (25 as f64);
((w).head).x = ((-2) as f64);
((w).head).y = (38 as f64);
((w).head).z = (27 as f64);
((w).head).yaw = ((8 as f64) * DEG);
((w).head).pitch = ((40 as f64) * DEG);
{ (w).legFL = Leg { x: (12 as f64), y: ((-6) as f64), z: (18 as f64), curl: (0 as f64) }; (w).legFL };
{ (w).legFR = Leg { x: ((-6) as f64), y: ((-8) as f64), z: (23 as f64), curl: (0 as f64) }; (w).legFR };
{ (w).legBL = Leg { x: (12 as f64), y: ((-6) as f64), z: ((-18) as f64), curl: (0 as f64) }; (w).legBL };
{ (w).legBR = Leg { x: ((-6) as f64), y: ((-8) as f64), z: ((-23) as f64), curl: (0 as f64) }; (w).legBR };
((w).tail).lift = ((25 as f64) * DEG);
((w).tail).side = (((-10) as f64) * DEG);
((w).tail).curlUp = ((25 as f64) * DEG);
((w).tail).curlSide = (0 as f64);
((w).eyes).dizzy = (1 as f64);
let mut L: Pose = w;
((L).root).roll = ((150 as f64) * DEG);
((L).root).yaw = (((-35) as f64) * DEG);
((L).root).x = (12 as f64);
((L).root).z = (9 as f64);
((L).root).y = (9 as f64);
((L).head).y = (34 as f64);
((L).head).yaw = (((-25) as f64) * DEG);
((L).head).pitch = ((62 as f64) * DEG);
{ (L).legFL = Leg { x: (24 as f64), y: ((-13) as f64), z: (13 as f64), curl: (0 as f64) }; (L).legFL };
{ (L).legFR = Leg { x: ((-24) as f64), y: ((-9) as f64), z: (12 as f64), curl: (0 as f64) }; (L).legFR };
((L).legFR).z = (12 as f64);
{ (L).legBL = Leg { x: (26 as f64), y: ((-8) as f64), z: ((-22) as f64), curl: (0 as f64) }; (L).legBL };
{ (L).legBR = Leg { x: ((-18) as f64), y: ((-13) as f64), z: ((-22) as f64), curl: (0 as f64) }; (L).legBR };
((L).tail).side = (0 as f64);
((L).tail).curlUp = (((-20) as f64) * DEG);
((L).tail).curlSide = (((-55) as f64) * DEG);
let mut P: Pose = L;
((P).root).roll = ((162 as f64) * DEG);
((P).root).y = (13 as f64);
((P).head).pitch = ((50 as f64) * DEG);
{ (P).legFL = Leg { x: (28 as f64), y: ((-14) as f64), z: (18 as f64), curl: (0 as f64) }; (P).legFL };
{ (P).legBL = Leg { x: (30 as f64), y: ((-8) as f64), z: ((-28) as f64), curl: (0 as f64) }; (P).legBL };
{ (P).legFR = Leg { x: ((-23) as f64), y: ((-10) as f64), z: (12 as f64), curl: (0 as f64) }; (P).legFR };
{ (P).legBR = Leg { x: ((-21) as f64), y: ((-14) as f64), z: ((-22) as f64), curl: (0 as f64) }; (P).legBR };
((P).tail).curlUp = ((20 as f64) * DEG);
let mut EA: Pose = Fq;
((EA).root).roll = ((34 as f64) * DEG);
((EA).root).yaw = (((-14) as f64) * DEG);
((EA).root).x = (8 as f64);
((EA).root).y = (3 as f64);
((EA).chest).y = (18 as f64);
((EA).pelvis).y = (17 as f64);
((EA).head).x = (5 as f64);
((EA).head).y = (37 as f64);
((EA).head).z = (21 as f64);
((EA).head).pitch = ((14 as f64) * DEG);
((EA).head).roll = (((-16) as f64) * DEG);
((EA).eyes).dizzy = 0.5;
((EA).legFL).x = (15 as f64);
((EA).legFL).z = (20 as f64);
((EA).legFR).x = ((-6) as f64);
((EA).legFR).z = (17 as f64);
((EA).legBL).x = (14 as f64);
((EA).legBR).x = ((-7) as f64);
let mut Z: Pose = q;
((Z).chest).y = (25 as f64);
((Z).pelvis).y = 23.5;
((Z).head).y = (46 as f64);
((Z).head).pitch = ((5 as f64) * DEG);
let mut s: Seq = Seq::default();
(s).add(0.0, Fq, false);
(s).add(0.05, V, false);
(s).add(0.13, r, false);
(s).add(0.34, r, false);
(s).add(0.43, g, false);
(s).add(0.51, C, false);
(s).add(0.57, w, true);
(s).add(0.61, P, false);
(s).add(0.65, L, false);
(s).add(0.82, L, false);
(s).add(0.885, EA, false);
(s).add(0.925, Z, false);
(s).add(1.0, Fq, false);
(s).setOver(10, 0.02);
(s).setOver(4, 0.012);
(s).setOver(5, 0.012);
(s).build();
return s;
}
pub fn spinRA(mut q: f64) -> f64 {
static STATIC_prefix: std::sync::LazyLock<[f64; 201]> = std::sync::LazyLock::new(|| (|| {
let mut r: [f64; 201] = [0.0; 201];
for g in 0..200 {
let mut x: f64 = ((((g as f64) + 0.5)) / 200.0);
let mut V: f64 = (cpp_min(1.0, (x / 0.14)) * ((1.0 - x)).powf(0.75));
(r)[(((g + 1) as usize)) as usize] = ((r)[((g as usize)) as usize] + V);
}
return r;
})()); let prefix = &*STATIC_prefix;
let mut C: f64 = (clamp((((q - 0.05)) / ((0.4 - 0.05))), 0.0, 1.0) * 200.0);
let mut w: f64 = cpp_min(199.0, (C).floor());
let mut wi: i32 = (w as i32);
let mut v: f64 = ((*prefix)[((wi as usize)) as usize] + ((((*prefix)[(((wi + 1) as usize)) as usize] - (*prefix)[((wi as usize)) as usize])) * ((C - w))));
return (((((3 as f64) * TAU) * v)) / (*prefix)[((200 as usize)) as usize]);
}
pub fn spinFallPose(mut q: f64) -> Pose {
static STATIC_seq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| buildSpinSeq()); let seq = &*STATIC_seq;
static STATIC_wq: std::sync::LazyLock<[f64; 4]> = std::sync::LazyLock::new(|| [0.0, 0.04, 0.5, 0.54]); let wq = &*STATIC_wq;
let mut q1: Pose = (seq).eval(q);
{
let mut Vx: f64 = ((q1).root).x;
let mut Vz: f64 = ((q1).root).z;
let mut c: f64 = (((q1).root).roll).cos();
let mut s: f64 = (((q1).root).roll).sin();
((q1).root).x = { ((q1).root).z = (0 as f64); ((q1).root).z };
for mut b in [&mut (q1).pelvis, &mut (q1).chest] {
(b).x += (Vx * c);
(b).y -= (Vx * s);
(b).z += Vz;
}
((q1).head).x += (Vx * c);
((q1).head).y -= (Vx * s);
((q1).head).z += Vz;
for mut l in [&mut (q1).legFL, &mut (q1).legFR, &mut (q1).legBL, &mut (q1).legBR] {
(l).x += (Vx * c);
(l).y -= (Vx * s);
(l).z += Vz;
}
}
let mut V: &mut Pose = &mut q1;
let mut r: f64 = clamp((((q - 0.05)) / ((0.4 - 0.05))), 0.0, 1.0);
let mut g: f64 = spinRA(q);
let mut C: f64 = win(q, 0.07, 0.43, 0.05);
(((*V)).root).yaw += g;
turnLegsPose(&mut (*V), g, (TAU * 0.42), 0.5, (12 as f64), C, *wq);
(((*V)).root).x += ((3.5 * C) * (g).sin());
(((*V)).root).z += ((3.5 * C) * (g).cos());
(((*V)).root).roll += ((((6 as f64) * DEG) * C) * sn((r * (3 as f64))));
(((*V)).head).roll += ((((9 as f64) * DEG) * C) * sn(((r * (3 as f64)) - 0.12)));
let mut w: f64 = win(q, 0.64, 0.85, 0.05);
let mut L: f64 = (((q - 0.64)) / 0.115);
(((*V)).legFL).z += ((3.5 * w) * sn(L));
(((*V)).legBL).z += (((3 as f64) * w) * sn((L - 0.3)));
(((*V)).legFR).z += (((2 as f64) * w) * sn((L - 0.5)));
(((*V)).legBR).y += (((2 as f64) * w) * sn((L - 0.2)));
(((*V)).head).roll += ((((7 as f64) * DEG) * w) * sn((L * 0.5)));
(((*V)).tail).curlUp += (((40 as f64) * DEG) * bump(q, 0.745, 0.05));
(((*V)).eyes).dizzy = (ss(q, 0.12, 0.2) * (((1 as f64) - ss(q, 0.885, 0.9))));
wakeTurnPose(&mut (*V), q, 0.885, 0.985, 3.0);
(((*V)).eyes).phase = (if (q < 0.92) { (((3 as f64) * q) * TAU) } else { (0 as f64) });
(((*V)).fx).stars = (ss(q, 0.52, 0.6) * (((1 as f64) - ss(q, 0.85, 0.9))));
(((*V)).fx).phase = (if (q < 0.95) { frac((q * (3 as f64))) } else { (0 as f64) });
return (*V);
}
pub fn stretchPose(mut q: f64, mut V: f64) -> Pose {
let mut r: f64 = clamp((V / 34.0), 0.0, 1.0);
let mut g: f64 = (0.5 - (0.5 * cs(((2 as f64) * q))));
let mut C: f64 = (0.5 - (0.5 * cs(q)));
let mut w: Pose = idlePose((0 as f64));
((w).pelvis).x = (0 as f64);
((w).pelvis).y = ((32 as f64) - ((2 as f64) * r));
((w).pelvis).z = (((-20) as f64) - (1.5 * C));
((w).chest).x = (0 as f64);
((w).chest).y = ((15.5 + ((8 as f64) * r)) + (0.6 * g));
((w).chest).z = ((11 as f64) - C);
((w).head).x = (0 as f64);
((w).head).y = (((32 as f64) + ((27 as f64) * r)) + (0.8 * g));
((w).head).z = (((21 as f64) - ((9 as f64) * r)) - C);
((w).head).yaw = (0 as f64);
((w).head).roll = (((3 as f64) * DEG) * sn(q));
((w).head).pitch = ((((4 as f64) - ((2 as f64) * r))) * DEG);
((w).earL).pitch = ((14 as f64) * DEG);
((w).earL).splay = ((8 as f64) * DEG);
((w).earR).pitch = ((14 as f64) * DEG);
((w).earR).splay = ((8 as f64) * DEG);
((w).tail).lift = ((74 as f64) * DEG);
((w).tail).curlUp = ((34 as f64) * DEG);
((w).tail).side = (((12 as f64) * DEG) * sn(q));
((w).tail).curlSide = (((34 as f64) * DEG) * sn((q - 0.14)));
for mut L in [1, (-1)] {
let mut P: &mut Leg = (if (L > 0) { &mut (w).legFL } else { &mut (w).legFR });
let mut EA: &mut Leg = (if (L > 0) { &mut (w).legBL } else { &mut (w).legBR });
((*P)).x = ((L as f64) * ((6.5 - r)));
((*P)).y = V;
((*P)).z = (40 as f64);
((*P)).curl = (0 as f64);
((*EA)).z = ((-22) as f64);
}
((w).eyes).open = ((1 as f64) - bump(q, 0.5, 0.05));
return w;
}
pub fn meowPose(mut q: f64) -> Pose {
let mut p: Pose = idlePose((0 as f64));
let mut V: f64 = ((ss(q, 0.03, 0.17) * (((1 as f64) - ss(q, 0.72, 0.95)))) - (0.16 * bump(q, 0.03, 0.05)));
let mut C: f64 = (V * 1.0);
let mut w: f64 = clamp(V, (0 as f64), (1 as f64));
let mut L: f64 = cpp_max(0.0, V);
let mut g: f64 = (q * 1.1);
((p).pelvis).y += ((-1.5) * C);
((p).chest).y += ((3 as f64) * C);
((p).chest).z += (1.5 * C);
((p).head).y += ((6 as f64) * C);
((p).head).z += ((3 as f64) * C);
((p).head).pitch += ((((-19) as f64) * DEG) * C);
((p).earL).pitch += (((20 as f64) * DEG) * C);
((p).earL).splay += (((16 as f64) * DEG) * C);
((p).earR).pitch += (((20 as f64) * DEG) * C);
((p).earR).splay += (((16 as f64) * DEG) * C);
((p).tail).lift += (((16 as f64) * DEG) * C);
((p).tail).curlUp += ((((-22) as f64) * DEG) * C);
{ ((p).mouth).open = cpp_max(((p).mouth).open, ((w * ((0.62 + 0.38))) * (((1 as f64) + (0.07 * ((g * (41 as f64))).sin()))))); ((p).mouth).open };
((p).head).x += ((0.5 * L) * ((g * (67 as f64))).sin());
((p).head).roll += (((1.6 * DEG) * L) * ((g * (53 as f64))).sin());
{ ((p).eyes).happy = cpp_max(((p).eyes).happy, ss(V, 0.3, 0.7)); ((p).eyes).happy };
((p).fx).meow = cpp_max(((p).fx).meow, w);
((p).fx).loud = (1 as f64);
((p).fx).boil = (((((g * (7 as f64))).floor() as i32) % 3) as f64);
return p;
}
pub fn rollPose(mut q: f64) -> Pose {
let mut V: Pose = restPose();
((V).root).pivotY = (22 as f64);
((V).pelvis).y = (18 as f64);
((V).pelvis).z = ((-10) as f64);
((V).chest).y = (26 as f64);
((V).chest).z = (0 as f64);
((V).head).y = (21 as f64);
((V).head).z = (14 as f64);
((V).head).pitch = ((32 as f64) * DEG);
{ (V).legFL = Leg { x: (7 as f64), y: (3 as f64), z: (6 as f64), curl: (1 as f64) }; (V).legFL };
{ (V).legFR = Leg { x: ((-7) as f64), y: (3 as f64), z: (6 as f64), curl: (1 as f64) }; (V).legFR };
{ (V).legBL = Leg { x: (9 as f64), y: (2 as f64), z: ((-2) as f64), curl: (1 as f64) }; (V).legBL };
{ (V).legBR = Leg { x: ((-9) as f64), y: (2 as f64), z: ((-2) as f64), curl: (1 as f64) }; (V).legBR };
((V).tail).lift = (((-115) as f64) * DEG);
((V).tail).curlUp = (((-120) as f64) * DEG);
((V).tail).ground = (0 as f64);
let mut r: f64 = (TAU * q);
((V).root).pitch = r;
let mut g: f64 = ((0.5 + (0.5 * ((r - ((130 as f64) * DEG))).cos()))).powf(1.5);
((V).earL).pitch = { ((V).earR).pitch = ((((10 as f64) + ((85 as f64) * g))) * DEG); ((V).earR).pitch };
((V).root).y = ((2 as f64) * g);
((V).shadow).scale = ((1 as f64) - (0.06 * g));
return V;
}
pub fn applyStylePose(mut coat: &str, mut key: &str, mut t: f64, mut p: &mut Pose) {
if (!(!coat.is_empty())) { return; }
let mut panda: bool = ((if coat == "panda" {0} else {1}) == 0);
if ((!panda) && ((if coat == "maodie" {0} else {1}) != 0)) { return; }
let mut swipe: bool = ((if key.starts_with("paw") {0usize} else {usize::MAX}) == (0 as usize));
let mut sit: bool = (key == "sit");
let mut pulse = |mut a: f64 ,mut b: f64 ,mut c: f64 ,mut d: f64| {
return (ss(t, a, b) * (((1 as f64) - ss(t, c, d))));
};
let mut reaction: f64 = (if swipe { (pulse)(0.02, 0.25, 0.63, 0.97) } else { ((if (sit && (!panda)) { (pulse)(0.04, 0.115, 0.2, 0.294) } else { (0 as f64) })) });
let mut awake: f64 = cpp_min(1.0, ((((*p)).eyes).open * 1.7));
((*p)).reaction = reaction;
if panda {
(((*p)).tail).side += 0.76;
(((*p)).tail).lift *= 0.28;
(((*p)).tail).curlUp *= 0.4;
if sit {
(((*p)).root).yaw += 0.53;
for mut side in [1.0, (-1.0)] {
let mut leg: &mut Leg = (if (side == (1 as f64)) { &mut ((*p)).legFL } else { &mut ((*p)).legFR });
((*leg)).x = (side * (11 as f64));
((*leg)).y = ((14 as f64) + ((2 as f64) * (((t * (12 as f64)) + side)).sin()));
((*leg)).z = (21 as f64);
((*leg)).curl = 0.4;
}
(((*p)).head).roll += (0.07 * ((t * (12 as f64))).sin());
}
} else {
(((*p)).earL).fold = { (((*p)).earR).fold = reaction; (((*p)).earR).fold };
if (key == "idle") { (((*p)).eyes).open *= 0.82; }
if ((((key == "idle") || swipe) || (key == "walk")) || (key == "run")) {
let mut side: f64 = (cpp_max(0.0, ((((*p)).root).yaw).cos())).powf(5.0);
(((*p)).tail).side += (1.92 * side);
(((*p)).tail).lift = (((((*p)).tail).lift * (((1 as f64) - side))) - (0.63 * side));
(((*p)).tail).curlUp *= ((1 as f64) - (0.2 * side));
}
if sit { (((*p)).head).roll *= 0.24; }
}
if ((((((key == "idle") || (key == "sit")) || (key == "walk")) || (key == "run")) || (key == "stretch")) || swipe) {
let mut yaw: f64 = ((((*p)).head).yaw + (((*p)).root).yaw);
let mut turn: f64 = (if swipe { (0.46 + (reaction * 0.42)) } else { ((if (((key == "idle") || sit)) { 0.82 } else { 0.31 })) });
(((*p)).head).yaw -= ((yaw).sin() * turn);
(((*p)).head).pitch -= (awake * ((if swipe { 0.28 } else { ((if (((key == "idle") || sit)) { 0.32 } else { 0.16 })) })));
if (swipe || sit) {
(((*p)).head).pitch += (((if panda { (-0.4) } else { ((-0.585) - (((*p)).head).pitch) })) * reaction);
(((*p)).head).roll += (reaction * ((if panda { 0.26 } else { (-0.035) })));
(((*p)).head).y += (reaction * (((if panda { 3 } else { 6 })) as f64));
}
}
}
pub fn dogTailGA(mut s: &mut Pose, mut t: f64, mut l: f64, mut q: f64) {
(((*s)).tail).side += (q * sn((l * t)));
(((*s)).tail).curlSide += ((q * 1.1) * ((sn(((l * t) - 0.16)) + sn(0.16))));
}
pub fn dogEarPA(mut s: &mut Pose, mut a: f64, mut b: f64, mut p: f64) {
(((*s)).earL).splay += a;
(((*s)).earR).splay += b;
(((*s)).earL).pitch += p;
(((*s)).earR).pitch += p;
}
pub fn dogMouthKA(mut s: &mut Pose, mut t: f64, mut l: f64, mut q: f64) {
{ (((*s)).mouth).open = cpp_max((((*s)).mouth).open, (t * ((0.5 + (0.1 * sn((q * l))))))); (((*s)).mouth).open };
}
pub fn dogTurnPq(mut s: &mut Pose, mut t: f64, mut l: f64, mut q: f64, mut V: f64) {
if ((t <= l) || (t >= q)) { return; }
let mut r: f64 = (((t - l)) / ((q - l)));
let mut g: f64 = (((PI * r)).sin()).powf(1.2);
let mut C: f64 = sn((V * r));
let mut w: f64 = sn(((V * r) - 0.17));
(((*s)).head).roll += ((((17 as f64) * DEG) * g) * C);
(((*s)).head).yaw += ((((14 as f64) * DEG) * g) * C);
(((*s)).chest).roll += ((((6 as f64) * DEG) * g) * sn(((V * r) - 0.1)));
(((*s)).pelvis).roll += ((((5 as f64) * DEG) * g) * sn(((V * r) - 0.22)));
dogEarPA(&mut (*s), (g * ((0.55 - (0.5 * w)))), (g * ((0.55 + (0.5 * w)))), (0 as f64));
(((*s)).tail).side -= ((0.3 * g) * sn(((V * r) - 0.3)));
(((*s)).eyes).open *= ((1 as f64) - ((0.95 * ss(r, (0 as f64), 0.2)) * (((1 as f64) - ss(r, 0.8, (1 as f64))))));
}
pub fn dogScreamEnvelope(mut q: f64) -> f64 {
return ((ss(q, 0.03, 0.17) * (((1 as f64) - ss(q, 0.72, 0.95)))) - (0.16 * bump(q, 0.03, 0.05)));
}
pub fn dogScreamApply(mut q: &mut Pose, mut V: f64, mut amp: f64, mut g: f64) {
let mut C: f64 = (V * ((0.6 + (0.4 * amp))));
let mut w: f64 = (V).abs();
let mut L: f64 = (cpp_max(0.0, V) * amp);
(((*q)).pelvis).y += ((-1.5) * C);
(((*q)).chest).y += ((3 as f64) * C);
(((*q)).chest).z += (1.5 * C);
(((*q)).head).y += ((6 as f64) * C);
(((*q)).head).z += ((3 as f64) * C);
(((*q)).head).pitch += ((((-19) as f64) * DEG) * C);
(((*q)).earL).pitch += (((20 as f64) * DEG) * C);
(((*q)).earL).splay += (((16 as f64) * DEG) * C);
(((*q)).earR).pitch += (((20 as f64) * DEG) * C);
(((*q)).earR).splay += (((16 as f64) * DEG) * C);
(((*q)).tail).lift += (((16 as f64) * DEG) * C);
(((*q)).tail).curlUp += ((((-22) as f64) * DEG) * C);
{ (((*q)).mouth).open = cpp_max((((*q)).mouth).open, ((w * ((0.62 + (0.38 * amp)))) * (((1 as f64) + (0.07 * ((g * (41 as f64))).sin()))))); (((*q)).mouth).open };
(((*q)).head).x += ((0.5 * L) * ((g * (67 as f64))).sin());
(((*q)).head).roll += (((1.6 * DEG) * L) * ((g * (53 as f64))).sin());
{ (((*q)).eyes).happy = cpp_max((((*q)).eyes).happy, ss(V, 0.3, 0.7)); (((*q)).eyes).happy };
(((*q)).fx).meow = cpp_max((((*q)).fx).meow, w);
(((*q)).fx).loud = amp;
(((*q)).fx).boil = (((g * (7 as f64))).floor() % 3.0);
}
pub fn dogSleepBase() -> Pose {
let mut w: Pose = idlePose((0 as f64));
{ (w).pelvis = Body { x: (0 as f64), y: 11.5, z: ((-15) as f64), roll: (0 as f64) }; (w).pelvis };
{ (w).chest = Body { x: (0 as f64), y: (12 as f64), z: (6 as f64), roll: (0 as f64) }; (w).chest };
{ (w).head = Head { x: (3 as f64), y: 21.8, z: (21 as f64), yaw: ((20 as f64) * DEG), pitch: ((9 as f64) * DEG), roll: ((7 as f64) * DEG) }; (w).head };
((w).earL).pitch = { ((w).earL).splay = (0 as f64); ((w).earL).splay };
((w).earR).pitch = { ((w).earR).splay = (0 as f64); ((w).earR).splay };
{ (w).legFL = Leg { x: (13 as f64), y: (0 as f64), z: (45 as f64), curl: (0 as f64) }; (w).legFL };
{ (w).legFR = Leg { x: ((-9) as f64), y: (0 as f64), z: (43 as f64), curl: (0 as f64) }; (w).legFR };
{ (w).legBL = Leg { x: (21 as f64), y: (0 as f64), z: ((-9) as f64), curl: (0 as f64) }; (w).legBL };
{ (w).legBR = Leg { x: ((-20) as f64), y: (0 as f64), z: ((-10) as f64), curl: (0 as f64) }; (w).legBR };
{ (w).tail = Tail { lift: (((-8) as f64) * DEG), side: ((66 as f64) * DEG), curlUp: (0 as f64), curlSide: ((62 as f64) * DEG), wave: (0 as f64), phase: (0 as f64), ground: (1 as f64) }; (w).tail };
((w).eyes).open = (0 as f64);
((w).shadow).scale = 1.05;
return w;
}
pub fn dogBq(mut s: f64) -> Pose {
let mut t: Pose = dogSleepBase();
let mut l: f64 = (0.5 - (0.5 * cs(s)));
((t).root).squash = ((1 as f64) + (0.035 * l));
((t).chest).y += (1.4 * l);
((t).pelvis).y += l;
((t).head).y += (0.6 * ((0.5 - (0.5 * cs((s - 0.08))))));
let mut q: f64 = (bump(s, 0.7, 0.03) + (0.7 * bump(s, 0.77, 0.03)));
((t).earL).splay += (0.25 * q);
((t).tail).curlSide += (((16 as f64) * DEG) * q);
((t).fx).zzz = (1 as f64);
((t).fx).phase = s;
return t;
}
pub fn dogWakeSeq() -> Seq {
let mut ZA: Pose = idlePose((0 as f64));
let mut _dollar_q: Pose = dogBq((0 as f64));
let mut sit0: Pose = sitPose((0 as f64));
let mut s: Pose = sit0;
((s).head).pitch = ((3 as f64) * DEG);
let mut t: Pose = ZA;
((t).pelvis).y = (21 as f64);
((t).pelvis).z = ((-14) as f64);
((t).chest).y = (21 as f64);
((t).chest).z = (11 as f64);
((t).head).y = (38 as f64);
((t).head).z = (21 as f64);
((t).head).yaw = ((16 as f64) * DEG);
((t).head).pitch = ((17 as f64) * DEG);
((t).tail).lift = ((34 as f64) * DEG);
((t).tail).curlUp = ((40 as f64) * DEG);
let mut l: Pose = _dollar_q;
((l).pelvis).y = (13 as f64);
((l).chest).y = 13.5;
((l).chest).z = (6 as f64);
((l).head).x = (1 as f64);
((l).head).y = (33 as f64);
((l).head).z = (23 as f64);
((l).head).yaw = ((12 as f64) * DEG);
((l).head).pitch = ((4 as f64) * DEG);
((l).head).roll = ((2 as f64) * DEG);
((l).eyes).open = 0.6;
((l).fx).zzz = (0 as f64);
let mut q: Pose = _dollar_q;
((q).root).squash = 0.95;
((q).head).y = 20.5;
((q).fx).zzz = (0 as f64);
let mut l81: Pose = l;
((l81).head).y = (32 as f64);
let mut sq: Seq = Seq::default();
(sq).add(0.0, ZA, false);
(sq).add(0.15, s, false);
(sq).add(0.19, s, false);
(sq).add(0.29, t, false);
(sq).add(0.6, t, false);
(sq).add(0.75, l, false);
(sq).add(0.81, l81, false);
(sq).add(0.92, q, false);
(sq).add(1.0, _dollar_q, false);
(sq).setOver(10, 0.03);
(sq).setOver(4, 0.02);
(sq).setOver(5, 0.02);
(sq).setOver(3, 0.015);
(sq).build();
return sq;
}
pub fn dogWakeSeqPose(mut s: f64) -> Pose {
static STATIC_sq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| dogWakeSeq()); let sq = &*STATIC_sq;
return (sq).eval(s);
}
pub fn dogWakeUpSeq() -> Seq {
let mut ZA: Pose = idlePose((0 as f64));
let mut _dollar_q: Pose = dogBq((0 as f64));
let mut s: Pose = _dollar_q;
((s).head).y = (30 as f64);
((s).head).z = (25 as f64);
((s).head).yaw = ((10 as f64) * DEG);
((s).head).pitch = ((2 as f64) * DEG);
((s).head).roll = ((8 as f64) * DEG);
((s).eyes).open = 0.6;
((s).fx).zzz = (0 as f64);
let mut t: Pose = ZA;
((t).pelvis).y = (22 as f64);
((t).pelvis).z = ((-15) as f64);
((t).chest).y = (17 as f64);
((t).chest).z = (7 as f64);
((t).head).y = (37 as f64);
((t).head).z = (20 as f64);
((t).head).pitch = ((4 as f64) * DEG);
((t).legFL).z = (24 as f64);
((t).legFR).z = (24 as f64);
((t).eyes).open = 0.7;
let mut l: Pose = ZA;
((l).pelvis).y = (32 as f64);
((l).pelvis).z = ((-18) as f64);
((l).chest).y = (13 as f64);
((l).chest).z = (7 as f64);
((l).head).y = (30 as f64);
((l).head).z = (20 as f64);
((l).head).pitch = (((-8) as f64) * DEG);
((l).legFL).x = (11 as f64);
((l).legFL).z = (38 as f64);
((l).legFR).x = ((-11) as f64);
((l).legFR).z = (38 as f64);
((l).legBL).x = (11 as f64);
((l).legBL).z = ((-18) as f64);
((l).legBR).x = ((-11) as f64);
((l).legBR).z = ((-18) as f64);
((l).tail).lift = ((70 as f64) * DEG);
((l).eyes).open = (0 as f64);
let mut q: Pose = l;
((q).pelvis).y = 33.5;
((q).pelvis).z = ((-19) as f64);
((q).chest).y = 11.5;
((q).head).y = 28.5;
((q).head).pitch = (((-15) as f64) * DEG);
((q).legFL).z = (40 as f64);
((q).legFR).z = (40 as f64);
((q).mouth).open = 0.75;
let mut V: Pose = ZA;
((V).chest).y = 30.5;
((V).chest).z = (15 as f64);
((V).head).y = (54 as f64);
((V).head).z = (24 as f64);
((V).eyes).open = 0.8;
let mut s2: Pose = s;
((s2).head).y = (31 as f64);
((s2).head).roll = (((-4) as f64) * DEG);
let mut sq: Seq = Seq::default();
(sq).add(0.0, _dollar_q, false);
(sq).add(0.13, s, false);
(sq).add(0.2, s2, false);
(sq).add(0.34, t, false);
(sq).add(0.46, l, false);
(sq).add(0.59, q, false);
(sq).add(0.72, V, false);
(sq).add(0.92, ZA, false);
(sq).add(1.0, ZA, false);
(sq).setOver(10, 0.03);
(sq).setOver(4, 0.02);
(sq).setOver(5, 0.02);
(sq).build();
return sq;
}
pub fn dogWakeUpSeqPose(mut s: f64) -> Pose {
static STATIC_sq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| dogWakeUpSeq()); let sq = &*STATIC_sq;
return (sq).eval(s);
}
pub fn dogWake(mut s: f64) -> Pose {
let mut t: Pose = dogWakeUpSeqPose(s);
((t).fx).zzz = ((1 as f64) - ss(s, (0 as f64), 0.09));
((t).fx).phase = (0 as f64);
((t).legFL).y += ((((4 as f64) * bump(s, 0.27, 0.05)) + ((3 as f64) * bump(s, 0.4, 0.05))) + ((5 as f64) * bump(s, 0.66, 0.05)));
((t).legFR).y += ((((4 as f64) * bump(s, 0.31, 0.05)) + ((3 as f64) * bump(s, 0.43, 0.05))) + ((5 as f64) * bump(s, 0.7, 0.05)));
((t).eyes).open *= ((1 as f64) - bump(s, 0.17, 0.03));
dogTurnPq(&mut t, s, 0.71, 0.9, (4 as f64));
((t).tail).side += (((0.45 * win(s, 0.46, 0.7, 0.06)) * sn((s * (20 as f64)))) + ((0.4 * win(s, 0.88, (1 as f64), 0.05)) * sn((s * (20 as f64)))));
return t;
}
pub fn dogLieDown(mut s: f64) -> Pose {
static STATIC_sq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| dogWakeSeq()); let sq = &*STATIC_sq;
let mut t: Pose = (sq).eval(s);
let mut l: f64 = ((ss(s, 0.22, 0.68) * 0.45) + (clamp((((s - 0.22)) / 0.46), 0.0, 1.0) * 0.55));
let mut q: f64 = (TAU * l);
let mut V: f64 = win(s, 0.21, 0.69, 0.08);
((t).root).yaw = q;
turnLegsPose(&mut t, q, (TAU / (4 as f64)), 0.56, (8 as f64), V, [(0 as f64), 0.04, 0.5, 0.54]);
let mut r: f64 = (((q / TAU)) * (4 as f64));
((t).chest).y += ((1.2 * V) * cs(((2 as f64) * r)));
((t).pelvis).y += ((1.1 * V) * cs((((2 as f64) * r) - 0.2)));
((t).head).y += ((1.5 * V) * cs((((2 as f64) * r) - 0.15)));
((t).pelvis).roll += ((((4 as f64) * DEG) * V) * sn(r));
dogEarPA(&mut t, ((0.12 * V) * (((1 as f64) + cs((((2 as f64) * r) - 0.3))))), ((0.12 * V) * (((1 as f64) + cs((((2 as f64) * r) - 0.3))))), (0 as f64));
let mut bb: f64 = (0.35 * bump(s, 0.91, 0.06));
dogEarPA(&mut t, bb, bb, (0 as f64));
((t).tail).side += ((0.3 * win(s, 0.02, 0.26, 0.06)) * sn((s * (14 as f64))));
((t).fx).zzz = ss(s, 0.93, (1 as f64));
((t).fx).phase = (0 as f64);
return t;
}
pub fn dogStretch(mut s: f64) -> Pose {
let mut V: f64 = clamp((24.0 / 34.0), 0.0, 1.0);
let mut q: Pose = stretchPose(s, (24 as f64));
((q).head).y += (3.5 - ((2 as f64) * V));
((q).head).pitch -= ((9 as f64) * DEG);
((q).head).roll += (((5 as f64) * DEG) * sn(s));
((q).pelvis).y += (1.2 * ((0.5 - (0.5 * cs(((4 as f64) * s))))));
((q).earL).pitch = { ((q).earR).pitch = 0.04; ((q).earR).pitch };
((q).earL).splay = { ((q).earR).splay = (0.08 + (0.06 * cs((((4 as f64) * s) - 0.2)))); ((q).earR).splay };
((q).tail).side = (0 as f64);
((q).tail).curlSide = (0 as f64);
dogTailGA(&mut q, s, (8 as f64), ((34 as f64) * DEG));
((q).pelvis).x += (1.5 * sn((((8 as f64) * s) - 0.1)));
dogMouthKA(&mut q, (1 as f64), s, (8 as f64));
return q;
}
pub fn dogScream(mut s: Pose, mut t: f64, mut amp: f64, mut qph: f64) -> Pose {
let mut r: f64 = (qph / 0.36);
let mut g: f64 = ((0.5 - (0.5 * cs((r - 0.02))))).powf(0.7);
let mut C: f64 = clamp(t, 0.0, 1.0);
let mut w: f64 = ((s).mouth).open;
let mut L: f64 = ((s).eyes).happy;
((s).mouth).open = (0 as f64);
dogScreamApply(&mut s, (t * ((0.3 + (0.7 * g)))), amp, qph);
((s).mouth).open = lerp(w, ((C * ((0.3 + (0.75 * g)))) * ((0.7 + (0.3 * amp)))), ss(C, (0 as f64), 0.3));
((s).fx).meow = cpp_max(((s).fx).meow, C);
{ ((s).eyes).happy = cpp_max(L, ss(C, 0.3, 0.7)); ((s).eyes).happy };
let mut P: f64 = (C * ((0.55 + (0.45 * amp))));
((s).head).pitch -= ((((5 as f64) * DEG) * P) * g);
((s).head).z += ((2.5 * P) * g);
((s).chest).y += ((1.5 * P) * g);
((s).pelvis).y -= (P * g);
((s).earL).pitch = { ((s).earR).pitch = lerp((((((s).earL).pitch + ((s).earR).pitch)) / (2 as f64)), 0.15, C); ((s).earR).pitch };
((s).earL).splay = { ((s).earR).splay = lerp((((((s).earL).splay + ((s).earR).splay)) / (2 as f64)), (0.1 + (0.6 * ((0.5 - (0.5 * cs((r - 0.2))))).powf(0.7))), C); ((s).earR).splay };
return s;
}
pub fn dogIdleClip(mut s: f64, mut base: Pose) -> Pose {
let mut q: Pose = base;
dogTailGA(&mut q, s, (9 as f64), ((24 as f64) * DEG));
((q).head).roll += (((12 as f64) * DEG) * win(s, 0.4, 0.8, 0.09));
((q).head).y -= win(s, 0.4, 0.8, 0.09);
((q).pelvis).x += (0.8 * sn(((9 as f64) * s)));
return q;
}
pub fn dogOwnClip(mut key: &str, mut s: f64, mut base: Pose, mut idle0: Pose) -> Pose {
let mut q: Pose = base;
if (key == "idle") { return dogIdleClip(s, base); }
if (key == "walk") {
dogTailGA(&mut q, s, (2 as f64), ((26 as f64) * DEG));
let mut V: f64 = (0.5 + (0.5 * cs((((2 as f64) * s) - 0.55))));
((q).earL).pitch = { ((q).earR).pitch = 0.05; ((q).earR).pitch };
dogEarPA(&mut q, (0.05 + (0.2 * V)), (0.05 + (0.2 * V)), (0 as f64));
((q).pelvis).roll += (((2 as f64) * DEG) * sn(((2 as f64) * s)));
return q;
}
if (key == "run") {
let mut V: f64 = (0.5 + (0.5 * cs((s - 0.72))));
((q).earL).pitch = { ((q).earR).pitch = (0.75 - (0.35 * V)); ((q).earR).pitch };
((q).earL).splay = { ((q).earR).splay = (0.15 + (0.75 * V)); ((q).earR).splay };
((q).tail).lift += ((12 as f64) * DEG);
((q).tail).curlUp += ((10 as f64) * DEG);
dogMouthKA(&mut q, (1 as f64), s, (1 as f64));
return q;
}
if (key == "sit") {
let mut V: f64 = win(s, 0.05, 0.93, 0.05);
((q).earR).splay = { ((q).earR).pitch = (0 as f64); ((q).earR).pitch };
((q).tail).curlSide = (((-100) as f64) * DEG);
((q).tail).side = ((128 as f64) * DEG);
((q).tail).curlUp = (0 as f64);
dogTailGA(&mut q, s, (10 as f64), ((17 as f64) * DEG));
((q).chest).y += ((0.5 * V) * ((0.5 - (0.5 * cs(((16 as f64) * s))))));
dogMouthKA(&mut q, V, s, (16 as f64));
((q).head).pitch -= (((4 as f64) * DEG) * V);
return q;
}
if (key == "loading") {
let mut V: f64 = win(s, 0.1, 0.48, 0.08);
let mut r: f64 = win(s, 0.56, 0.94, 0.08);
((q).head).roll += ((((3 as f64) * DEG) * V) - (((17 as f64) * DEG) * r));
((q).head).pitch += ((7 as f64) * DEG);
((q).head).x += ((1.5 * V) - ((2 as f64) * r));
((q).head).yaw -= (((8 as f64) * DEG) * r);
((q).earL).splay = { ((q).earR).splay = (0 as f64); ((q).earR).splay };
let mut b: f64 = (0.14 * ((bump(s, 0.19, 0.07) + bump(s, 0.65, 0.07))));
dogEarPA(&mut q, b, b, (0 as f64));
((q).tail).curlSide = (((-100) as f64) * DEG);
((q).tail).side = ((128 as f64) * DEG);
dogTailGA(&mut q, s, (5 as f64), ((13 as f64) * DEG));
return q;
}
if (key == "lieDown") { return dogLieDown(s); }
if (key == "sleep") { return dogBq(s); }
if (key == "wake") { return dogWake(s); }
if (key == "purr360") {
let mut V: f64 = win(s, 0.05, 0.97, 0.09);
let mut r: f64 = (0.5 + (0.5 * cs((((12 as f64) * s) - 0.2))));
((q).fx).purr = (0 as f64);
((q).tail).wave = (0 as f64);
((q).tail).curlSide = (0 as f64);
((q).tail).lift = lerp(((q).tail).lift, ((62 as f64) * DEG), V);
((q).tail).curlUp = lerp(((q).tail).curlUp, ((45 as f64) * DEG), V);
((q).tail).side = (0 as f64);
let mut g: f64 = (V * sn(((12 as f64) * s)));
((q).tail).side += (((42 as f64) * DEG) * g);
((q).tail).curlSide += (((((50 as f64) * DEG) * V) * sn((((12 as f64) * s) - 0.15))) + (((idle0).tail).curlSide * (((1 as f64) - V))));
((q).pelvis).x += (2.6 * g);
((q).pelvis).roll -= (((6 as f64) * DEG) * g);
((q).chest).x -= (1.2 * g);
dogEarPA(&mut q, ((0.1 * V) + ((0.4 * V) * r)), ((0.1 * V) + ((0.4 * V) * r)), (0 as f64));
dogMouthKA(&mut q, win(s, 0.1, 0.92, 0.07), s, (9 as f64));
return q;
}
if (key == "spinFall") {
let mut V: f64 = win(s, 0.07, 0.46, 0.06);
dogEarPA(&mut q, (0.75 * V), (0.75 * V), (0 as f64));
((q).earL).pitch *= ((1 as f64) - V);
((q).earR).pitch *= ((1 as f64) - V);
dogMouthKA(&mut q, win(s, 0.6, 0.87, 0.04), s, (14 as f64));
return q;
}
if (key == "stretch") { return dogStretch(s); }
if (key == "meow") { return dogScream(idle0, dogScreamEnvelope(s), (1 as f64), (s * 1.1)); }
if (key == "roll") {
let mut V: f64 = ((0.5 + (0.5 * (((TAU * s) - ((130 as f64) * DEG))).cos()))).powf(1.5);
((q).root).y = ((2 as f64) * V);
((q).shadow).scale = ((1 as f64) - (0.06 * V));
((q).earL).pitch = { ((q).earR).pitch = (2 as f64); ((q).earR).pitch };
((q).earL).splay = { ((q).earR).splay = (-0.1); ((q).earR).splay };
return q;
}
return q;
}
pub fn dogWrapper(mut coat: &str, mut key: &str, mut t: f64, mut s: &mut Pose) {
let mut pug: bool = (coat == "pug");
let mut dach: bool = (coat == "dachshund");
if pug {

static STATIC_DA: std::sync::LazyLock<[PugTail;9]> = std::sync::LazyLock::new(|| [PugTail { k: "idle", f: (9 as f64), a: 0.34, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "walk", f: (2 as f64), a: 0.3, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "run", f: (2 as f64), a: 0.2, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "sit", f: (10 as f64), a: 0.36, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "loading", f: (5 as f64), a: 0.26, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "stretch", f: (8 as f64), a: 0.5, w0: (0 as f64), w1: (0 as f64), hasW: 0 }, PugTail { k: "purr360", f: (12 as f64), a: 0.6, w0: 0.05, w1: 0.97, hasW: 1 }, PugTail { k: "wake", f: (20 as f64), a: 0.4, w0: 0.46, w1: (1 as f64), hasW: 1 }, PugTail { k: "lieDown", f: (14 as f64), a: 0.3, w0: 0.02, w1: 0.26, hasW: 1 }]); let DA = &*STATIC_DA;
let mut r: f64 = (0 as f64);
let mut g: f64 = (0 as f64);
let mut C: f64 = (0 as f64);
for mut d in *DA { if (key == (d).k) {
r = ((d).a * ((if ((d).hasW != 0) { win(t, (d).w0, (d).w1, 0.06) } else { (1 as f64) })));
g = (sn(((d).f * t)) * r);
C = (((sn((((d).f * t) - 0.12)) - ((if ((d).hasW != 0) { (0 as f64) } else { sn((-0.12)) })))) * r);
} }
(((*s)).tail).lift = 0.05;
(((*s)).tail).curlUp = 5.5;
(((*s)).tail).side = g;
(((*s)).tail).curlSide = (0.12 + (0.5 * C));
(((*s)).tail).wave = (0 as f64);
(((*s)).tail).phase = (0 as f64);
(((*s)).tail).ground = (0 as f64);
if ((key == "sit") || (key == "loading")) {
(((*s)).tail).lift = (0 as f64);
(((*s)).tail).curlUp = 4.4;
}
if (key == "roll") {
(((*s)).tail).lift = 1.4;
(((*s)).tail).curlUp = (6 as f64);
}
if (key == "sit") { (((*s)).head).roll += ((((17 as f64) * DEG) * win(t, 0.2, 0.44, 0.05)) - (((15 as f64) * DEG) * win(t, 0.58, 0.8, 0.05))); }
if ((key == "walk") || (key == "run")) {
let mut q: f64 = (sn((t - 0.1)) * ((if (key == "walk") { (1 as f64) } else { 0.5 })));
(((*s)).pelvis).roll += (((6 as f64) * DEG) * q);
(((*s)).pelvis).x += (1.6 * q);
(((*s)).chest).roll += (((4 as f64) * DEG) * q);
}
} else { if dach {
if (key == "idle") {
let mut q: f64 = win(t, 0.28, 0.92, 0.25);
(((*s)).head).roll -= (((12 as f64) * DEG) * q);
(((*s)).head).y -= ((7 as f64) * q);
(((*s)).head).z += ((2 as f64) * q);
(((*s)).head).pitch += ((DEG * q) * (((17 as f64) + ((4 as f64) * sn(((9 as f64) * t))))));
(((*s)).head).yaw += ((((14 as f64) * DEG) * q) * sn(((4 as f64) * t)));
}
if (key == "roll") {
(((*s)).pelvis).y += (10 as f64);
(((*s)).chest).y += (10 as f64);
(((*s)).head).y += (10 as f64);
(((*s)).pelvis).z += (8 as f64);
(((*s)).chest).z -= (8 as f64);
(((*s)).head).z -= (8 as f64);
(((*s)).head).z -= (4 as f64);
(((*s)).head).pitch += 0.25;
}
} }
}
pub fn applyDogStylePose(mut coat: &str, mut clip: &str, mut t: f64, mut p: &mut Pose) {
if (!(!coat.is_empty())) { return; }
let mut c: &str = coat;
if (((c != "dog") && (c != "pug")) && (c != "dachshund")) { return; }
let mut idle0: Pose = idlePose((0 as f64));
let mut isPugDach: bool = ((c == "pug") || (c == "dachshund"));
if (clip == "meow") {
let mut base: Pose = idle0;
if isPugDach {
{ base = dogOwnClip("idle", (0 as f64), idle0, idle0); base };
dogWrapper(c, "idle", (0 as f64), &mut base);
}
{ (*p) = dogScream(base, dogScreamEnvelope(t), (1 as f64), (t * 1.1)); (*p) };
return;
}
if (clip == "stretch") {
{ (*p) = dogStretch(t); (*p) };
if isPugDach { dogWrapper(c, "stretch", t, &mut (*p)); }
return;
}
{ (*p) = dogOwnClip(clip, t, (*p), idle0); (*p) };
dogWrapper(c, clip, t, &mut (*p));
}
pub fn goldenRetrieverTrait(mut D: &mut Pose, mut K: &str, mut Aq: f64) {
let mut YV = |mut MV: f64 ,mut EV: f64| {
let mut bq: f64 = (EV * sn((MV * Aq)));
(((*D)).pelvis).x += bq;
(((*D)).pelvis).roll -= (0.045 * bq);
(((*D)).chest).x -= (0.4 * bq);
};
if (K != "roll") {
(((*D)).tail).lift = (((((*D)).tail).lift * 0.28) - 0.16);
(((*D)).tail).curlUp *= 0.3;
(((*D)).tail).curlSide *= 0.7;
}
if (K == "idle") { (YV)((9 as f64), 1.8); }
if (K == "walk") { (YV)((2 as f64), 0.9); }
if (K == "sit") {
let mut MV: f64 = win(Aq, 0.05, 0.93, 0.05);
{ (((*D)).mouth).open = cpp_max((((*D)).mouth).open, (MV * ((0.92 + (0.08 * sn(((8 as f64) * Aq))))))); (((*D)).mouth).open };
(((*D)).head).pitch -= (((5 as f64) * DEG) * MV);
(((*D)).eyes).happy = win(Aq, 0.5, 0.86, 0.04);
(((*D)).pelvis).x += (0.9 * sn(((10 as f64) * Aq)));
}
}
pub fn applyRetrieverStylePose(mut clip: &str, mut t: f64, mut p: &mut Pose) {
let mut idle0: Pose = idlePose((0 as f64));
if (clip == "meow") {
let mut base: Pose = dogOwnClip("idle", (0 as f64), idle0, idle0);
goldenRetrieverTrait(&mut base, "idle", (0 as f64));
{ (*p) = dogScream(base, dogScreamEnvelope(t), (1 as f64), (t * 1.1)); (*p) };
return;
}
if (clip == "stretch") {
{ (*p) = dogStretch(t); (*p) };
goldenRetrieverTrait(&mut (*p), "stretch", t);
return;
}
{ (*p) = dogOwnClip(clip, t, (*p), idle0); (*p) };
goldenRetrieverTrait(&mut (*p), clip, t);
}
pub fn hamsterZA(mut m: Pose) -> Pose {
((m).pelvis).y += (2 as f64);
((m).chest).y += (6 as f64);
((m).head).y += (5 as f64);
((m).head).roll -= 0.05;
((m).legFL).x = 5.4;
((m).legFL).y = (21 as f64);
((m).legFL).z = 20.5;
((m).legFL).curl = 0.4;
((m).legFR).x = (-5.4);
((m).legFR).y = (21 as f64);
((m).legFR).z = 20.5;
((m).legFR).curl = 0.4;
return m;
}
pub fn hamsterPA(mut m: Pose) -> Pose {
((m).pelvis).x = (2 as f64);
((m).pelvis).y = (22 as f64);
((m).pelvis).z = ((-7) as f64);
((m).chest).x = (0 as f64);
((m).chest).y = (19 as f64);
((m).chest).z = (3 as f64);
((m).head).x = (3 as f64);
((m).head).y = (8 as f64);
((m).head).z = (7 as f64);
((m).head).yaw = ((38 as f64) * DEG);
((m).head).pitch = ((20 as f64) * DEG);
((m).head).roll = ((8 as f64) * DEG);
((m).legFL).x = (12 as f64);
((m).legFL).z = (6 as f64);
((m).legFL).curl = (0 as f64);
((m).legFR).x = ((-5) as f64);
((m).legFR).z = (9 as f64);
((m).legFR).curl = (0 as f64);
((m).tail).ground = (0 as f64);
((m).legBL).x = (11 as f64);
((m).legBL).z = (2 as f64);
((m).legBR).x = ((-9) as f64);
((m).legBR).z = ((-6) as f64);
return m;
}
pub fn hamsterC(mut m: Pose, mut t: f64, mut a: f64, mut b: f64, mut f: f64) -> Pose {
((m).tail).phase = ((1.5 * win(t, a, b, (((b - a)) * 0.25))) * (((TAU * ((f * ((t - a))))) / ((b - a)))).sin());
return m;
}
pub fn hamsterIdleClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = hamsterC(base, t, 0.08, 0.26, (5 as f64));
if (t > 0.6) { { d = hamsterC(d, t, 0.76, 0.96, (6 as f64)); d }; }
((d).tail).wave = ((0.75 * win(t, 0.36, 0.72, 0.08)) * ((0.85 + (0.15 * cs(((8 as f64) * t))))));
return d;
}
pub fn hamsterSitClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = hamsterC(hamsterZA(base), t, 0.06, 0.34, (9 as f64));
if (t > 0.5) { { d = hamsterC(d, t, 0.62, 0.94, (10 as f64)); d }; }
let mut DA: f64 = (win(t, 0.62, 0.94, 0.08) * sn(((5 as f64) * t)));
let mut n: f64 = win(t, 0.08, 0.36, 0.08);
((d).legFL).y += (1.5 * DA);
((d).legFR).y -= (1.5 * DA);
((d).head).y += (1.5 * n);
((d).head).pitch -= (((7 as f64) * DEG) * n);
return d;
}
pub fn hamsterLoadingClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = hamsterZA(base);
let mut DA: f64 = sn(((4 as f64) * t));
((d).legFL).y += (0.8 * DA);
((d).legFR).y += (0.8 * DA);
((d).head).y += (0.5 * DA);
return hamsterC(d, t, 0.0, 1.0, (16 as f64));
}
pub fn hamsterSleepClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = hamsterPA(base);
let mut DA: f64 = (0.5 - (0.5 * cs(t)));
((d).pelvis).y += ((3 as f64) * DA);
((d).chest).y += ((3 as f64) * DA);
((d).head).y += (1.2 * DA);
return d;
}
pub fn hamsterLieDeltaPose() -> Pose {
let mut s: Pose = sitPose((0 as f64));
return poseSubArr(hamsterZA(s), s);
}
pub fn hamsterSleepDeltaPose() -> Pose {
let mut s: Pose = sleepPose((0 as f64));
return poseSubArr(hamsterPA(s), s);
}
pub fn hamsterLieDownClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
poseAddScaled(&mut d, hamsterLieDeltaPose(), (ss(t, 0.05, 0.24) * (((1 as f64) - ss(t, 0.36, 0.56)))));
poseAddScaled(&mut d, hamsterSleepDeltaPose(), ss(t, 0.56, 0.9));
return d;
}
pub fn hamsterWakeClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
poseAddScaled(&mut d, hamsterSleepDeltaPose(), ((1 as f64) - ss(t, 0.06, 0.32)));
return d;
}
pub fn hamsterWalkClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
((d).pelvis).x += (1.2 * cs((t - 0.31)));
((d).pelvis).y += (1.6 * cs(((4 as f64) * t)));
((d).chest).y += (1.6 * cs((((4 as f64) * t) - 0.3)));
((d).head).y -= 1.5;
return d;
}
pub fn hamsterRunClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
((d).pelvis).y = lerpTo(27.0, ((d).pelvis).y, 0.35);
((d).pelvis).z = lerpTo((-16.5), ((d).pelvis).z, 0.35);
((d).chest).y = lerpTo(26.0, ((d).chest).y, 0.35);
((d).chest).z = lerpTo(15.0, ((d).chest).z, 0.35);
((d).head).y = lerpTo(46.0, ((d).head).y, 0.35);
((d).head).z = lerpTo(29.0, ((d).head).z, 0.35);
let mut n: f64 = (1.6 * cs(((4 as f64) * t)));
((d).pelvis).y += n;
((d).chest).y += n;
((d).head).y += (0.6 * n);
((d).earL).pitch += 0.2;
((d).earR).pitch += 0.2;
return d;
}
pub fn hamsterTurnSeq() -> &'static Seq {
static STATIC_seq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| (|| {
let mut M: Pose = idlePose((0 as f64));
let mut sit0: Pose = sitPose((0 as f64));
((sit0).head).x = (0 as f64);
((sit0).head).z = (13 as f64);
((sit0).head).yaw = (0 as f64);
((sit0).head).roll = (0 as f64);
((sit0).head).pitch = ((6 as f64) * DEG);
((sit0).legBL).x = (13 as f64);
((sit0).legBL).z = (8 as f64);
((sit0).legBR).x = ((-13) as f64);
((sit0).legBR).z = (8 as f64);
(sit0).tail = (M).tail;
let mut A: Pose = hamsterZA(sit0);
let mut B: Pose = M;
((B).pelvis).y = (20 as f64);
((B).chest).y = (24 as f64);
((B).head).y = (44 as f64);
let mut s: Seq = Seq::default();
(s).add((0 as f64), M, false);
(s).add(0.06, B, false);
(s).add(0.2, A, false);
(s).add(0.84, A, false);
(s).add((1 as f64), M, false);
return ((s).build()).clone();
})()); let seq = &*STATIC_seq;
return seq;
}
pub fn hamsterPurrClip(mut t: f64, mut yaw: f64, mut base: Pose) -> Pose {
let mut d: Pose = (hamsterTurnSeq()).eval(t);
let mut DA: Pose = base;
let mut n: f64 = ((-0.9) * wrapAngle(yaw));
let mut Y: f64 = win(t, 0.2, 0.86, 0.08);
let mut s: f64 = ((((6 as f64) * ((t - 0.2)))) / 0.66);
((d).root).yaw = ((n * ss(t, 0.06, 0.2)) * (((1 as f64) - ss(t, 0.86, 0.98))));
let mut tw: f64 = (((bump(t, 0.13, 0.07) + bump(t, 0.92, 0.06))) * cpp_min(1.0, (0.35 + (n).abs())));
((d).root).y = ((9 as f64) * tw);
((d).shadow).scale = ((1 as f64) - (0.1 * tw));
for mut l in [1.0, (-1.0)] {
let mut q: &mut Leg = (if (l > (0 as f64)) { &mut (d).legFL } else { &mut (d).legFR });
let mut V: f64 = sn((s + ((if (l > (0 as f64)) { (0 as f64) } else { 0.08 }))));
((*q)).x += ((l * ((7.5 - (1.5 * V)))) * Y);
((*q)).y += ((((10 as f64) + ((6 as f64) * V))) * Y);
((*q)).z += ((((8 as f64) + ((2 as f64) * V))) * Y);
((*q)).curl = lerpTo(((*q)).curl, 0.3, Y);
}
((d).head).pitch += (((((7 as f64) + ((6 as f64) * sn((s - 0.1))))) * DEG) * Y);
((d).head).roll = ((((5 as f64) * DEG) * Y) * sn((s / (2 as f64))));
((d).head).y -= ((1.5 * Y) * sn(s));
((d).eyes).happy = ((DA).eyes).happy;
(d).fx = (DA).fx;
return d;
}
pub fn hamsterRollBase() -> Pose {
let mut d: Pose = rollPose((0 as f64));
((d).root).pivotY = 20.5;
((d).root).pitch = (0 as f64);
((d).root).y = (0 as f64);
((d).pelvis).y = (26 as f64);
((d).pelvis).z = ((-2) as f64);
((d).chest).y = (26 as f64);
((d).chest).z = (2 as f64);
((d).head).y = (20 as f64);
((d).head).z = (3 as f64);
((d).head).pitch = ((20 as f64) * DEG);
((d).earL).pitch = 1.5;
((d).earL).splay = (0 as f64);
((d).earR).pitch = 1.5;
((d).earR).splay = (0 as f64);
((d).shadow).scale = (1 as f64);
((d).legFL).x = 7.5;
((d).legFL).y = (10 as f64);
((d).legFL).z = (11 as f64);
((d).legFR).x = (-7.5);
((d).legFR).y = (10 as f64);
((d).legFR).z = (11 as f64);
((d).legBL).x = (10 as f64);
((d).legBL).y = (8 as f64);
((d).legBL).z = ((-3) as f64);
((d).legBR).x = ((-10) as f64);
((d).legBR).y = (8 as f64);
((d).legBR).z = ((-3) as f64);
return d;
}
pub fn hamsterRollClip(mut t: f64) -> Pose {
let mut d: Pose = hamsterRollBase();
((d).root).pitch = (TAU * t);
return d;
}
pub fn hamsterSpinFallClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
let mut DA: f64 = (ss(t, 0.5, 0.57) * (((1 as f64) - ss(t, 0.86, 0.91))));
((d).root).pivotY = ((20.5 * ss(t, 0.0, 0.05)) * (((1 as f64) - ss(t, 0.95, 1.0))));
((d).root).y *= ((1 as f64) - DA);
((d).tail).ground = ((1 as f64) - DA);
for mut L in [&mut (d).legFL, &mut (d).legFR, &mut (d).legBL, &mut (d).legBR] {
(L).y = (if ((L).y < (0 as f64)) { (0.45 * (L).y) } else { (L).y });
(L).x *= ((1 as f64) - (0.35 * DA));
(L).z *= ((1 as f64) - (0.2 * DA));
}
return d;
}
pub fn rabbitXq(mut m: &mut Pose) {
(((*m)).pelvis).y += (1 as f64);
(((*m)).chest).y += (1 as f64);
(((*m)).head).y += (1 as f64);
(((*m)).head).roll -= 0.06;
}
pub fn rabbitPq(mut p: &mut Pose, mut t: f64, mut mult: f64) {
(((*p)).tail).wave = (0 as f64);
(((*p)).tail).phase = ((TAU * mult) * t);
}
pub fn rabbitEarPq(mut p: &mut Pose, mut pitch: f64, mut splay: f64) {
(((*p)).earL).pitch += pitch;
(((*p)).earR).pitch += pitch;
(((*p)).earL).splay += splay;
(((*p)).earR).splay += splay;
}
pub fn rabbitFootCycle(mut n: f64, mut Y: f64, mut s: f64) -> RabbitFoot {
let mut wq: f64 = 40.0;
n = frac(n);
let mut t: f64 = (((wq * Y)) / (2 as f64));
if (n < Y) { return RabbitFoot { z: (t - (wq * n)), y: 0.0, curl: 0.0 }; }
let mut l: f64 = ((1 as f64) - Y);
let mut q: f64 = (((n - Y)) / l);
let mut V: f64 = ((-wq) * l);
let mut r: f64 = (q * q);
let mut g: f64 = (r * q);
return RabbitFoot { z: (((((((((2 as f64) * g) - ((3 as f64) * r)) + (1 as f64))) * (-t)) + ((((g - ((2 as f64) * r)) + q)) * V)) + (((((3 as f64) * r) - ((2 as f64) * g))) * t)) + (((g - r)) * V)), y: (s * (((PI * (q).powf(0.85))).sin()).powf(1.25)), curl: (((PI * (q).powf(0.7))).sin()).powf((2 as f64)) };
}
pub fn rabbitIdleClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
rabbitPq(&mut d, t, (14 as f64));
let mut l: f64 = win(t, 0.66, 0.92, 0.06);
((d).earR).splay += (0.3 * l);
((d).earR).pitch += (0.2 * l);
rabbitEarPq(&mut d, (0.04 * (((1 as f64) - cs(t)))), (0 as f64));
return d;
}
pub fn rabbitWalkClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
rabbitPq(&mut d, t, (2 as f64));

let mut defs: [LD; 4] = [LD { off: 0.0, duty: 0.44, front: false, left: true, idx: 2 }, LD { off: 0.02, duty: 0.44, front: false, left: false, idx: 3 }, LD { off: 0.52, duty: 0.4, front: true, left: true, idx: 0 }, LD { off: 0.6, duty: 0.4, front: true, left: false, idx: 1 }];
for mut fd in defs {
let mut r: RabbitFoot = rabbitFootCycle((t - (fd).off), (fd).duty, (if (fd).front { 9.0 } else { 10.0 }));
let mut g: &mut Leg = (if ((fd).idx == 0) { &mut (d).legFL } else { (if ((fd).idx == 1) { &mut (d).legFR } else { (if ((fd).idx == 2) { &mut (d).legBL } else { &mut (d).legBR }) }) });
(g).x = ((((if (fd).left { 1 } else { (-1) })) as f64) * 8.6);
(g).z = ((((if (fd).front { 17 } else { (-17) })) as f64) + (r).z);
(g).y = (r).y;
(g).curl = (0.6 * (r).curl);
}
let mut q: f64 = cs((t - 0.46));
((d).pelvis).x = (0 as f64);
((d).pelvis).y = (27.5 + (5.5 * cs((t - 0.72))));
((d).pelvis).z = ((-15.5) - ((3 as f64) * q));
((d).pelvis).roll = (0 as f64);
((d).chest).x = (0 as f64);
((d).chest).y = (28.5 + ((5 as f64) * cs((t - 0.28))));
((d).chest).z = (13.5 + ((3 as f64) * q));
((d).chest).roll = (0 as f64);
((d).head).x = (0 as f64);
((d).head).y = ((53 as f64) + (5.5 * cs((t - 0.33))));
((d).head).z = ((24 as f64) + ((3 as f64) * q));
((d).head).yaw = (0 as f64);
((d).head).roll = (0 as f64);
((d).head).pitch = (((3 as f64) * DEG) - (((7 as f64) * DEG) * cs((t - 0.24))));
let ear_arg=0.3+0.26*cs(t-0.4)-d.earL.pitch; rabbitEarPq(&mut d, ear_arg, (0 as f64));
((d).earL).splay = { ((d).earR).splay = (-0.16); ((d).earR).splay };
((d).tail).wave = (0.15 + (0.4 * cs((t - 0.52))));
((d).shadow).scale = ((1 as f64) - (0.05 * ((0.5 + (0.5 * q)))));
return d;
}
pub fn rabbitRunClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
rabbitPq(&mut d, t, (2 as f64));
let mut l: f64 = cs((t - 0.36));
let mut q: f64 = (0.5 + (0.5 * cs((((2 as f64) * t) - 0.74))));
((d).pelvis).y = (((25 as f64) + ((5 as f64) * q)) + ((6 as f64) * cs((t - 0.74))));
((d).chest).y = (((26 as f64) + ((5 as f64) * q)) + ((6 as f64) * cs((t - 0.22))));
((d).pelvis).z = (((-16) as f64) - ((5 as f64) * l));
((d).chest).z = ((14 as f64) + ((6 as f64) * l));
((d).head).y = (((47 as f64) + ((5 as f64) * q)) + ((6 as f64) * cs((t - 0.27))));
((d).head).z = ((27 as f64) + ((5 as f64) * l));
((d).head).pitch = (((5 as f64) * DEG) - (((9 as f64) * DEG) * cs((t - 0.2))));
((d).earL).pitch = { ((d).earR).pitch = (0.95 + (0.25 * cs((t - 0.36)))); ((d).earR).pitch };
((d).earL).splay = { ((d).earR).splay = 0.02; ((d).earR).splay };
((d).tail).wave = (0.25 + (0.35 * cs((t - 0.5))));
return d;
}
pub fn rabbitSitClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
rabbitXq(&mut d);
rabbitPq(&mut d, t, (14 as f64));
let mut l: f64 = win(t, 0.14, 0.36, 0.05);
let mut q: f64 = win(t, 0.58, 0.86, 0.05);
((d).earL).splay += (0.45 * l);
((d).earL).pitch += (0.25 * l);
((d).earR).splay += (0.45 * q);
((d).earR).pitch += (0.3 * q);
((d).head).yaw += (((5 as f64) * DEG) * ((l - q)));
return d;
}
pub fn rabbitLoadingClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
rabbitXq(&mut d);
rabbitPq(&mut d, t, (12 as f64));
for mut l in [1.0, (-1.0)] {
let mut q: &mut Ear = (if (l > (0 as f64)) { &mut (d).earL } else { &mut (d).earR });
let mut V: f64 = (((2 as f64) * t) + ((if (l > (0 as f64)) { 0.0 } else { 0.5 })));
((*q)).pitch += (0.38 - (0.38 * cs(V)));
((*q)).splay += (0.1 - (0.1 * cs((V - 0.08))));
}
((d).tail).wave = (0 as f64);
return d;
}
pub fn rabbitSleepClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
let mut l: f64 = (0.5 - (0.5 * cs(t)));
let mut q: f64 = (bump(t, 0.72, 0.03) + (0.6 * bump(t, 0.79, 0.03)));
((d).pelvis).x = (1 as f64);
((d).pelvis).y = (20 as f64);
((d).pelvis).z = ((-11) as f64);
((d).chest).x = (0 as f64);
((d).chest).y = 14.5;
((d).chest).z = (7 as f64);
((d).head).x = (1 as f64);
((d).head).y = (26 as f64);
((d).head).z = (17 as f64);
((d).head).yaw = ((14 as f64) * DEG);
((d).head).pitch = ((7 as f64) * DEG);
((d).head).roll = ((4 as f64) * DEG);
((d).legFL).x = (7 as f64);
((d).legFL).z = (14 as f64);
((d).legFL).curl = 0.4;
((d).legFR).x = ((-6) as f64);
((d).legFR).z = (15 as f64);
((d).legFR).curl = 0.4;
((d).legBL).x = (11 as f64);
((d).legBL).z = ((-1) as f64);
((d).legBL).curl = (0 as f64);
((d).legBR).x = ((-11) as f64);
((d).legBR).z = ((-1) as f64);
((d).legBR).curl = (0 as f64);
((d).earL).pitch = 1.42;
((d).earL).splay = (-0.1);
((d).earR).pitch = 1.42;
((d).earR).splay = (-0.1);
((d).tail).wave = 0.45;
((d).tail).phase = (0 as f64);
((d).pelvis).y += ((2 as f64) * l);
((d).chest).y += ((2 as f64) * l);
((d).head).y += (1.6 * ((0.5 - (0.5 * cs((t - 0.08))))));
((d).earL).pitch -= (0.25 * q);
return d;
}
pub fn rabbitSleepDelta() -> Pose {
static STATIC_rv: std::sync::LazyLock<Pose> = std::sync::LazyLock::new(|| (|| {
let mut b: Pose = sleepPose((0 as f64));
return poseSubArr(rabbitSleepClip((0 as f64), b), b);
})()); let rv = &*STATIC_rv;
return *rv;
}
pub fn rabbitSitDelta() -> Pose {
static STATIC_lv: std::sync::LazyLock<Pose> = std::sync::LazyLock::new(|| (|| {
let mut b: Pose = sitPose((0 as f64));
let mut s: Pose = b;
rabbitXq(&mut s);
return poseSubArr(s, b);
})()); let lv = &*STATIC_lv;
return *lv;
}
pub fn rabbitLieDownClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
poseAddScaled(&mut d, rabbitSitDelta(), (ss(t, 0.05, 0.24) * (((1 as f64) - ss(t, 0.36, 0.56)))));
poseAddScaled(&mut d, rabbitSleepDelta(), ss(t, 0.5, 0.88));
{ ((d).tail).phase = ((TAU * (6 as f64)) * cpp_min(1.0, (t / 0.8))); ((d).tail).phase };
((d).tail).wave = (0.45 * ss(t, 0.5, 0.88));
return d;
}
pub fn rabbitWakeClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
poseAddScaled(&mut d, rabbitSleepDelta(), ((1 as f64) - ss(t, 0.04, 0.3)));
((d).tail).phase = ((TAU * (9 as f64)) * t);
((d).tail).wave = ((0.45 * (((1 as f64) - ss(t, 0.04, 0.3)))) + (0.3 * win(t, 0.4, 0.68, 0.1)));
rabbitEarPq(&mut d, (0.6 * win(t, 0.4, 0.68, 0.1)), (0 as f64));
return d;
}
pub fn rabbitPawClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
((d).tail).wave = (0 as f64);
((d).tail).phase = ((TAU * (2 as f64)) * t);
let mut l: f64 = ((0.35 * bump(t, 0.3, 0.14)) - (0.3 * bump(t, 0.47, 0.1)));
rabbitEarPq(&mut d, l, (0 as f64));
((d).tail).wave = (0.9 * l);
return d;
}
pub fn rabbitStretchSeq() -> &'static Seq {
static STATIC_seq: std::sync::LazyLock<Seq> = std::sync::LazyLock::new(|| (|| {
let mut n: Pose = idlePose((0 as f64));
let mut Y: Pose = n;
((Y).pelvis).y = (19 as f64);
((Y).chest).y = (20 as f64);
((Y).head).y = (41 as f64);
((Y).head).pitch = ((5 as f64) * DEG);
let mut s: Pose = n;
((s).pelvis).y = (31 as f64);
((s).pelvis).z = ((-19) as f64);
((s).chest).y = (33 as f64);
((s).chest).z = (17 as f64);
((s).head).y = (58 as f64);
((s).head).z = (26 as f64);
((s).head).pitch = (((-10) as f64) * DEG);
((s).legFL).y = (7 as f64);
((s).legFL).z = (24 as f64);
((s).legFL).curl = 0.5;
((s).legFR).y = (7 as f64);
((s).legFR).z = (24 as f64);
((s).legFR).curl = 0.5;
((s).legBL).y = (3 as f64);
((s).legBL).z = ((-27) as f64);
((s).legBR).y = (3 as f64);
((s).legBR).z = ((-27) as f64);
let mut td: Pose = sitPose((0 as f64));
rabbitXq(&mut td);
((td).head).x = (0 as f64);
((td).head).yaw = 0.1;
((td).head).roll = (0 as f64);
((td).legBL).x = (11 as f64);
((td).legBL).z = ((-10) as f64);
((td).legBR).x = ((-11) as f64);
((td).legBR).z = ((-10) as f64);
((td).legFL).x = 8.6;
((td).legFL).z = (17 as f64);
((td).legFR).x = (-8.6);
((td).legFR).z = (17 as f64);
((td).pelvis).y = (17 as f64);
((td).pelvis).z = ((-11) as f64);
let mut sq: Seq = Seq::default();
(sq).add(0.0, n, false);
(sq).add(0.09, Y, false);
(sq).add(0.2, s, false);
(sq).add(0.36, Y, false);
(sq).add(0.42, Y, false);
(sq).add(0.53, s, false);
(sq).add(0.69, Y, false);
(sq).add(0.77, td, false);
(sq).add(0.88, td, false);
(sq).add(1.0, n, false);
(sq).build();
return sq;
})()); let seq = &*STATIC_seq;
return seq;
}
pub fn rabbitPurrClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = (rabbitStretchSeq()).eval(t);
let mut V: f64 = (0 as f64);
let mut r: f64 = (0 as f64);
let mut g: f64 = (0 as f64);
for mut w in [0.12, 0.45] {
let mut L: f64 = clamp((((t - w)) / 0.23), 0.0, 1.0);
V += (((4 as f64) * L) * (((1 as f64) - L)));
r += (PI * ss(L, (0 as f64), (1 as f64)));
g += ((((((if (w < 0.3) { 1 } else { (-1) })) as f64) * ((TAU * L)).sin()) * (((if ((L > (0 as f64)) && (L < (1 as f64))) { 1 } else { 0 })) as f64)) * ((PI * L)).sin());
}
((d).root).yaw = r;
((d).root).y = ((27 as f64) * V);
((d).shadow).scale = ((1 as f64) - (0.3 * V));
((d).shadow).alpha = ((1 as f64) - (0.45 * V));
((d).pelvis).roll = (0.5 * g);
((d).chest).roll = ((-0.3) * g);
((d).root).roll = (0.26 * g);
((d).head).roll += (0.35 * g);
((d).legBL).x += ((7 as f64) * g);
((d).legBR).x += ((7 as f64) * g);
let mut Cfn = |mut w: f64| {
let mut L: f64 = (0 as f64);
for mut P in [0.12, 0.45] { L += (((0.55 * bump(w, (P + 0.05), 0.07)) - (0.35 * bump(w, (P + 0.18), 0.07))) + (0.45 * bump(w, (P + 0.27), 0.05))); }
return L;
};
rabbitEarPq(&mut d, ((Cfn)(t) + (0.12 * win(t, 0.74, 0.95, 0.06))), (0.25 * V));
((d).tail).wave = ((1.2 * (Cfn)((t - 0.02))) * win(t, 0.02, 0.98, 0.04));
((d).tail).phase = ((TAU * (8 as f64)) * t);
((d).eyes).happy = ((base).eyes).happy;
(d).fx = (base).fx;
return d;
}
pub fn rabbitSpinFallClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
let mut l: f64 = (ss(t, 0.5, 0.57) * (((1 as f64) - ss(t, 0.86, 0.91))));
let mut q: f64 = win(t, 0.07, 0.46, 0.08);
let mut V: f64 = ((0.3 * sn((((t - 0.64)) / 0.115))) * win(t, 0.62, 0.86, 0.05));
((d).root).pivotY = (((20 as f64) * ss(t, (0 as f64), 0.05)) * (((1 as f64) - ss(t, 0.95, (1 as f64)))));
((d).root).y *= ((1 as f64) - l);
for mut g in [&mut (d).legFL, &mut (d).legFR, &mut (d).legBL, &mut (d).legBR] {
(g).y = (if ((g).y < (0 as f64)) { (0.6 * (g).y) } else { (g).y });
(g).x *= ((1 as f64) - (0.3 * l));
(g).z *= ((1 as f64) - (0.15 * l));
}
rabbitEarPq(&mut d, (((0.35 * q) + (0.5 * l)) + V), (q + (0.25 * l)));
((d).tail).wave = ((0.2 * q) + V);
((d).tail).phase = (0 as f64);
((d).tail).ground = (1 as f64);
return d;
}
pub fn rabbitRollBase() -> Pose {
let mut d: Pose = rollPose((0 as f64));
((d).root).pivotY = (21 as f64);
((d).root).pitch = (0 as f64);
((d).root).y = (0 as f64);
((d).pelvis).y = 23.5;
((d).pelvis).z = ((-4) as f64);
((d).chest).y = 25.5;
((d).chest).z = (3 as f64);
((d).head).y = (24 as f64);
((d).head).z = (5 as f64);
((d).head).pitch = ((22 as f64) * DEG);
((d).earL).pitch = 1.95;
((d).earL).splay = (-0.05);
((d).earR).pitch = 1.95;
((d).earR).splay = (-0.05);
((d).shadow).scale = (1 as f64);
((d).tail).wave = 1.3;
((d).tail).phase = (0 as f64);
((d).tail).ground = (0 as f64);
((d).legFL).x = (7 as f64);
((d).legFL).y = (9 as f64);
((d).legFL).z = (10 as f64);
((d).legFR).x = ((-7) as f64);
((d).legFR).y = (9 as f64);
((d).legFR).z = (10 as f64);
((d).legBL).x = (9 as f64);
((d).legBL).y = (8 as f64);
((d).legBL).z = (0 as f64);
((d).legBR).x = ((-9) as f64);
((d).legBR).y = (8 as f64);
((d).legBR).z = (0 as f64);
return d;
}
pub fn rabbitRollClip(mut t: f64) -> Pose {
let mut d: Pose = rabbitRollBase();
((d).root).pitch = (TAU * t);
return d;
}
pub fn rabbitMeowMouth(mut n: f64, mut V: &mut f64, mut r: &mut f64) {
(*V) = (0 as f64);
(*r) = (0 as f64);
let mut t: i32 = ((((((n - 0.12)) / 0.36)).round() as i64) as i32);
for l in cpp_max(0, (t - 1))..=(t + 1) {
if ((l % 3) == 2) { continue; }
let mut q: f64 = ((n - 0.12) - (0.36 * (l as f64)));
if ((q > (-0.12)) && (q < (0 as f64))) {
if (q < (-0.05)) { (*V) += ss(q, (-0.12), (-0.05)); } else { (*V) += ((1 as f64) - ((((q + 0.05)) / 0.05)).powf((2 as f64))); }
}
if ((q >= (0 as f64)) && (q < 0.24)) { (*r) += ((ss(q, (0 as f64), 0.03) * (((1 as f64) - (q / 0.24))).powf((2 as f64))) * ((q * (26 as f64))).cos()); }
}
}
pub fn rabbitScreamApply(mut q: &mut Pose, mut Y: f64, mut amp: f64, mut time: f64) {
let mut l: f64 = clamp(Y, 0.0, 1.0);
let mut qq: f64 = (ss(Y, (0 as f64), 0.1) * ((0.6 + (0.4 * amp))));
let mut V: f64=0.0;
let mut r: f64=0.0;
rabbitMeowMouth(time, &mut V, &mut r);
(((*q)).pelvis).y += ((((((-2.5) * l) + ((7 as f64) * V)) - (3.5 * r))) * qq);
(((*q)).pelvis).roll += ((0.14 * V) * qq);
(((*q)).chest).y += ((((2.5 * l) - (1.6 * r))) * qq);
(((*q)).head).y += ((((3.5 * l) - (2.4 * r))) * qq);
(((*q)).head).pitch -= ((((5 as f64) * DEG) * l) * qq);
(((*q)).legBL).y += (((22 as f64) * V) * qq);
(((*q)).legBL).z -= (((5 as f64) * V) * qq);
(((*q)).legBL).x += (((3 as f64) * V) * qq);
for mut g in [&mut ((*q)).earL, &mut ((*q)).earR] {
(g).pitch = lerp((g).pitch, (0.02 + ((0.16 * r) * amp)), l);
(g).splay = lerp((g).splay, ((-0.06) + (0.05 * r)), l);
}
(((*q)).tail).wave = lerp((((*q)).tail).wave, ((0.35 * r) * amp), l);
{ (((*q)).eyes).open = cpp_max((((*q)).eyes).open, lerp((((*q)).eyes).open, 1.12, l)); (((*q)).eyes).open };
(((*q)).fx).meow = cpp_max((((*q)).fx).meow, l);
(((*q)).fx).loud = amp;
(((*q)).fx).boil = ((((((time * (7 as f64))).floor() as i32) % 3)) as f64);
}
pub fn rabbitMeowClip(mut t: f64) -> Pose {
let mut d: Pose = idlePose((0 as f64));
let mut env: f64 = ((ss(t, 0.03, 0.17) * (((1 as f64) - ss(t, 0.72, 0.95)))) - (0.16 * bump(t, 0.03, 0.05)));
rabbitScreamApply(&mut d, env, 1.0, (t * 1.1));
((d).tail).phase = ((TAU * (3 as f64)) * t);
return d;
}
pub fn rabbitStretchClip(mut t: f64, mut base: Pose) -> Pose {
let mut d: Pose = base;
((d).pelvis).y -= ((3 as f64) - (2.4 * clamp((24.0 / 32.0), 0.0, 1.0)));
rabbitEarPq(&mut d, ((1.05 - (0.4 * clamp((24.0 / 34.0), 0.0, 1.0))) + (0.05 * sn(t))), (0 as f64));
((d).tail).wave = 0.15;
((d).tail).phase = ((TAU * (10 as f64)) * t);
return d;
}
pub fn applyRabbitStylePose(mut clip: &str, mut t: f64, mut p: &mut Pose) {
if (clip == "idle") { { (*p) = rabbitIdleClip(t, (*p)); (*p) }; } else { if (clip == "walk") { { (*p) = rabbitWalkClip(t, (*p)); (*p) }; } else { if (clip == "run") { { (*p) = rabbitRunClip(t, (*p)); (*p) }; } else { if (clip == "sit") { { (*p) = rabbitSitClip(t, (*p)); (*p) }; } else { if (clip == "loading") { { (*p) = rabbitLoadingClip(t, (*p)); (*p) }; } else { if (clip == "lieDown") { { (*p) = rabbitLieDownClip(t, (*p)); (*p) }; } else { if (clip == "sleep") { { (*p) = rabbitSleepClip(t, (*p)); (*p) }; } else { if (clip == "wake") { { (*p) = rabbitWakeClip(t, (*p)); (*p) }; } else { if (((clip == "pawLeft") || (clip == "pawRight")) || (clip == "pawBoth")) { { (*p) = rabbitPawClip(t, (*p)); (*p) }; } else { if (clip == "purr360") { { (*p) = rabbitPurrClip(t, (*p)); (*p) }; } else { if (clip == "roll") { { (*p) = rabbitRollClip(t); (*p) }; } else { if (clip == "spinFall") { { (*p) = rabbitSpinFallClip(t, (*p)); (*p) }; } else { if (clip == "meow") { { (*p) = rabbitMeowClip(t); (*p) }; } else { if (clip == "stretch") { { (*p) = rabbitStretchClip(t, (*p)); (*p) }; } } } } } } } } } } } } } }
}
pub fn applyHamsterStylePose(mut clip: &str, mut t: f64, mut yaw: f64, mut p: &mut Pose) {
if (clip == "idle") { { (*p) = hamsterIdleClip(t, (*p)); (*p) }; } else { if (clip == "walk") { { (*p) = hamsterWalkClip(t, (*p)); (*p) }; } else { if (clip == "run") { { (*p) = hamsterRunClip(t, (*p)); (*p) }; } else { if (clip == "sit") { { (*p) = hamsterSitClip(t, (*p)); (*p) }; } else { if (clip == "loading") { { (*p) = hamsterLoadingClip(t, (*p)); (*p) }; } else { if (clip == "lieDown") { { (*p) = hamsterLieDownClip(t, (*p)); (*p) }; } else { if (clip == "sleep") { { (*p) = hamsterSleepClip(t, (*p)); (*p) }; } else { if (clip == "wake") { { (*p) = hamsterWakeClip(t, (*p)); (*p) }; } else { if (clip == "purr360") { { (*p) = hamsterPurrClip(t, yaw, (*p)); (*p) }; } else { if (clip == "roll") { { (*p) = hamsterRollClip(t); (*p) }; } else { if (clip == "spinFall") { { (*p) = hamsterSpinFallClip(t, (*p)); (*p) }; } } } } } } } } } } }
}
pub fn build_paw_seq(mut base: Pose, mut flag: bool) -> Seq {
let mut r: Pose = base;
if flag {
((r).root).yaw = ((24 as f64) * DEG);
((r).pelvis).x = (0 as f64);
((r).pelvis).y = (21 as f64);
((r).pelvis).z = ((-13) as f64);
((r).chest).x = ((-4) as f64);
((r).chest).y = (36 as f64);
((r).chest).z = (7 as f64);
((r).chest).roll = ((10 as f64) * DEG);
((r).head).x = ((-9) as f64);
((r).head).y = (57 as f64);
((r).head).z = (14 as f64);
((r).head).yaw = ((2 as f64) * DEG);
((r).head).pitch = ((2 as f64) * DEG);
((r).head).roll = (((-16) as f64) * DEG);
((r).legFL).x = (38 as f64);
((r).legFL).y = (55 as f64);
((r).legFL).z = (10 as f64);
((r).legFL).curl = 0.1;
} else {
((r).root).yaw = (0 as f64);
((r).pelvis).x = (0 as f64);
((r).pelvis).y = (21 as f64);
((r).pelvis).z = ((-15) as f64);
((r).chest).x = ((-4) as f64);
((r).chest).y = (36 as f64);
((r).chest).z = (2 as f64);
((r).chest).roll = ((10 as f64) * DEG);
((r).head).x = ((-9) as f64);
((r).head).y = (57 as f64);
((r).head).z = (6 as f64);
((r).head).yaw = ((4 as f64) * DEG);
((r).head).pitch = ((2 as f64) * DEG);
((r).head).roll = (((-14) as f64) * DEG);
((r).legFL).x = (27 as f64);
((r).legFL).y = (47 as f64);
((r).legFL).z = (26 as f64);
((r).legFL).curl = 0.15;
}
((r).legFR).z = (16 as f64);
((r).earL).pitch = ((10 as f64) * DEG);
((r).earR).pitch = ((10 as f64) * DEG);
((r).tail).side = (((-10) as f64) * DEG);
((r).tail).curlSide = (((-24) as f64) * DEG);
let mut g: Pose = base;
((g).pelvis).x = (0 as f64);
((g).pelvis).y = 26.5;
((g).pelvis).z = ((-12) as f64);
((g).chest).x = (2 as f64);
((g).chest).y = 20.5;
((g).chest).z = (18 as f64);
((g).chest).roll = ((7 as f64) * DEG);
((g).head).x = (0 as f64);
((g).head).y = (39 as f64);
((g).head).z = (25 as f64);
((g).head).yaw = ((6 as f64) * DEG);
((g).head).pitch = ((14 as f64) * DEG);
((g).head).roll = ((5 as f64) * DEG);
((g).legFL).x = (5 as f64);
((g).legFL).y = (0 as f64);
((g).legFL).z = (40 as f64);
((g).legFL).curl = (0 as f64);
((g).legFR).z = (16 as f64);
((g).earL).pitch = ((24 as f64) * DEG);
((g).earL).splay = ((6 as f64) * DEG);
((g).earR).pitch = ((24 as f64) * DEG);
((g).earR).splay = ((6 as f64) * DEG);
((g).tail).lift = ((60 as f64) * DEG);
((g).tail).side = ((4 as f64) * DEG);
((g).tail).curlSide = ((4 as f64) * DEG);
let mut C: Pose = g;
((C).chest).y = 19.8;
((C).head).y = (38 as f64);
((C).legFL).z = 40.6;
let mut w: Pose = base;
((w).chest).y = (28 as f64);
((w).chest).z = 14.5;
((w).head).y = (50 as f64);
((w).head).z = 23.5;
((w).head).pitch = ((4 as f64) * DEG);
((w).legFL).x = (9 as f64);
((w).legFL).y = (7 as f64);
((w).legFL).z = (25 as f64);
((w).legFL).curl = 0.5;
let mut s: Seq = Seq::default();
(s).add(0.0, base, false);
(s).add(0.24, r, false);
(s).add(0.4, g, true);
(s).add(0.55, C, false);
(s).add(0.76, w, false);
(s).add(1.0, base, false);
(s).setOver(10, 0.07);
(s).setOver(4, 0.03);
(s).setOver(5, 0.03);
(s).build();
return s;
}
pub fn rest_pose()->Pose{restPose()}
pub fn make_pose(key:&str,t:f64,yaw:f64,style_coat:Option<&str>)->Pose{
 let mut p=match key{
 "idle"=>idlePose(t),"walk"=>walkPose(t),"run"=>runPose(t),"sit"=>sitPose(t),"loading"=>loadingPose(t),
 "lieDown"=>lieDownPose(t),"sleep"=>sleepPose(t),"wake"=>wakePose(t),"pawLeft"=>pawLeftPose(t,yaw),"pawRight"=>pawRightPose(t,yaw),
 "pawBoth"=>pawBothPose(t,yaw),"spinFall"=>spinFallPose(t),"purr360"=>purr360Pose(t),"stretch"=>stretchPose(t,24.0),"meow"=>meowPose(t),"roll"=>rollPose(t),_=>idlePose(0.0)};
 if let Some(coat)=style_coat {
 if coat=="hamster"{applyHamsterStylePose(key,t,yaw,&mut p);}
 if coat=="rabbit"{applyRabbitStylePose(key,t,&mut p);}
 if matches!(coat,"dog"|"pug"|"dachshund"){applyDogStylePose(coat,key,t,&mut p);}
 if coat=="retriever"{applyRetrieverStylePose(key,t,&mut p);}
 }
 p.root.yaw+=yaw;
 if key=="sleep"{p.fx.phase=t;}
 if let Some(coat)=style_coat{applyStylePose(coat,key,t,&mut p);}
 p
}
pub fn pose_for(key:&str,animal:&str,coat:&str,t:f64,yaw:f64)->Pose{
 let style=if animal=="golden"{"retriever"}else{coat};make_pose(key,t,yaw,Some(style))
}
pub fn make_frame_pose(key:&str,f:u32,n:u32,yaw:f64,style_coat:Option<&str>)->Pose{
 let looping=match key{"idle"|"walk"|"run"|"sit"|"loading"|"sleep"|"stretch"|"roll"=>true,"lieDown"|"wake"|"pawLeft"|"pawRight"|"pawBoth"|"spinFall"|"purr360"|"meow"=>false,_=>return make_pose("idle",0.0,yaw,style_coat)};
 make_pose(key,f as f64/(if looping{n}else{n.saturating_sub(1)}).max(1) as f64,yaw,style_coat)
}
