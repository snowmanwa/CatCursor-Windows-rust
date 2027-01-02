//! Original wall stretch for the verified black and orange standard-cat rigs.
//! Fixed wall/ground contacts are solved against the same native paw
//! ellipsoids and articulation used by production. No root squash, sprite
//! stretch, texture, or synthetic shadow is introduced.
use super::{foot_support,inverse_vector,smooth,bell};
use crate::{pose::{self,Leg,Pose},rig_engine::{self as re,AnimalSpec,Skeleton,Vec3,v3,len3,norm3}};
use std::f64::consts::{PI,TAU};

pub const WALL_PLANE_UNITS:f64=41.;
pub const APPROACH_END:f64=0.24;
const STRETCH_START:f64=0.31;
const STRETCH_FULL:f64=0.46;
const STRETCH_HOLD_END:f64=0.63;
const UNWIND_END:f64=0.71;
const DOWN_START:f64=0.735;
const DOWN_END:f64=0.85;
pub const RESET_START:f64=0.88;
const WALL_GAP:f64=0.06;
fn pose_from(q:&[f64;70])->Pose{let mut p=Pose::default();pose::array_to_pose(q,&mut p);p}
fn node(sk:&Skeleton,j:usize)->re::LegNode{match j{0=>sk.legFL,1=>sk.legFR,2=>sk.legBL,_=>sk.legBR}}
fn get(p:&Pose,j:usize)->Leg{match j{0=>p.legFL,1=>p.legFR,2=>p.legBL,_=>p.legBR}}
fn set(p:&mut Pose,j:usize,l:Leg){match j{0=>p.legFL=l,1=>p.legFR=l,2=>p.legBL=l,_=>p.legBR=l}}
fn lerp(a:Vec3,b:Vec3,u:f64)->Vec3{a+(b-a)*u}
fn angle(a:f64,b:f64)->f64{(b-a+PI).rem_euclid(TAU)-PI}
fn settle(q:&mut[f64;70],to:&[f64;70],u:f64){
 for j in 8..26{q[j]+=(to[j]-q[j])*u;}
 for j in 42..56{q[j]+=(to[j]-q[j])*u;}
}
fn relative_leg(p:&Pose,spec:&AnimalSpec,j:usize)->Vec3{
 let sk=re::solveSkeleton(p,spec,None);let l=node(&sk,j);
 inverse_vector(&sk.F,l.paw-l.hip)
}
fn surface(sk:&Skeleton,leg:usize,spec:&AnimalSpec,n:Vec3)->Vec3{
 let l=node(sk,leg);l.foot-foot_support(sk,&l,spec,n)
}
// The ellipsoid's actual tangent point, not its center, meets the plane.
// This solver is limited to the real limb reach certified in the QA below.
fn contact(p:&mut Pose,spec:&AnimalSpec,j:usize,target:Vec3,n:Vec3,curl:f64){
 let mut l=get(p,j);l.curl=curl;set(p,j,l);
 for k in 0..12{
  let sk=re::solveSkeleton(p,spec,None);let nd=node(&sk,j);
  let center=target+foot_support(&sk,&nd,spec,n)+n*WALL_GAP;
  if k==0{let v=inverse_vector(&sk.F,center-sk.F.pt(v3(0.,0.,0.)));l.x=v.x;l.y=v.y-4.6;l.z=v.z;}
  else{let vw=center-nd.foot;if len3(vw)<0.007{break;}let v=inverse_vector(&sk.F,vw)*0.84;l.x+=v.x;l.y+=v.y;l.z+=v.z;}
  l.x=l.x.clamp(-42.,42.);l.y=l.y.clamp(-5.,105.);l.z=l.z.clamp(-48.,65.);
  set(p,j,l);
 }
}
fn reach_rel(p:&mut Pose,spec:&AnimalSpec,j:usize,v:Vec3,curl:f64,wall:Option<i8>){
 let sk=re::solveSkeleton(p,spec,None);let nd=node(&sk,j);let hip=inverse_vector(&sk.F,nd.hip-sk.F.pt(v3(0.,0.,0.)));
 let max_len=if j<2{spec.upper+spec.fore}else{spec.thigh+spec.shin};
 let v=v*(max_len*1.002/len3(v).max(max_len*1.002));let mut c=hip+v;
 if let Some(side)=wall{
  let side=f64::from(side);let limit=p.root.x+side*(WALL_PLANE_UNITS-7.0);
  let mut target=sk.F.pt(c);
  if side*(target.x-limit)>0.{target.x=limit;c=inverse_vector(&sk.F,target-sk.F.pt(v3(0.,0.,0.)));}
  let d=c-hip;c=hip+d*(max_len*1.002/len3(d).max(max_len*1.002));
 }
 set(p,j,Leg{x:c.x,y:c.y-4.6,z:c.z,curl});
}
// A shoulder-relative, length-preserving forearm sweep through the forward
// direction. It avoids making two opposing endpoint vectors collapse into
// a point at mid-swing, and cannot create an elastic limb.
fn arm_swing(p:&mut Pose,spec:&AnimalSpec,j:usize,a:&Pose,b:&Pose,u:f64,side:i8){
 let va=relative_leg(a,spec,j);let vb=relative_leg(b,spec,j);let ua=norm3(va,v3(0.,-1.,0.));let ub=norm3(vb,v3(0.,1.,0.));
 let s=if j%2==0{1.}else{-1.};
 let via=norm3(v3(0.10*s,-0.04,1.),v3(0.,0.,1.));
 let d=if u<0.5{norm3(lerp(ua,via,smooth(u*2.)),via)}else{norm3(lerp(via,ub,smooth((u-0.5)*2.)),via)};
 let k=smooth(u);let len=len3(va)+(len3(vb)-len3(va))*k;
 reach_rel(p,spec,j,d*len,get(a,j).curl+(get(b,j).curl-get(a,j).curl)*k,Some(side));
}
pub(super) fn phase(t:f64)->&'static str{
 if t<0.10{"approach / turn"}else if t<0.30{"rear support / reach"}else if t<STRETCH_START{"double grip"}else if t<STRETCH_FULL{"extend shoulders / hips"}
 else if t<STRETCH_HOLD_END{"supported stretch hold"}else if t<0.70{"relax under grip"}else if t<DOWN_START{"release near forepaw"}else if t<RESET_START{"lower / forepaws return"}else{"recover normal stance"}
}
fn fore_window(j:usize,side:i8)->(f64,f64,f64,f64){
 let near=(side>0&&j==1)||(side<0&&j==0);
 if near{(0.135,0.30,0.70,0.86)}else{(0.10,0.28,0.735,0.88)}
}
fn wall_point(base:&[f64;70],side:i8,j:usize)->Vec3{
 let s=f64::from(side);let local_x=if j==0{17.0}else{-17.0};let z=-s*local_x;
 v3(base[0]+s*WALL_PLANE_UNITS,base[1]+81.,base[2]+z)
}
fn rear_point(base:&[f64;70],side:i8,j:usize)->Vec3{
 let s=f64::from(side);let local_x=if j==2{10.1}else{-10.1};
 v3(base[0]-s*3.,base[1],base[2]-s*local_x)
}
fn body(q:&mut[f64;70],py:f64,pz:f64,cy:f64,cz:f64,hy:f64,hz:f64,pitch:f64){
 q[8]=0.;q[9]=py;q[10]=pz;q[11]=0.;
 q[12]=0.;q[13]=cy;q[14]=cz;q[15]=0.;
 // Chin hangs between the two raised forelimbs, instead of a head
 // pasted above a rigid vertical torso. Ears remain original geometry.
 q[16]=0.;q[17]=hy;q[18]=hz;q[19]=0.;q[20]=pitch;q[21]=0.;
 q[22]=0.12;q[24]=0.12;
 q[42]=0.06;q[43]=0.0;q[44]=0.40;q[45]=0.04;q[46]=0.0;q[48]=1.0;
}
struct Plan{neutral:[f64;70],grip:[f64;70],apex:[f64;70],landing:[f64;70],p0:Pose,pg:Pose,pl:Pose,front_floor:[Vec3;2]}
fn plan(base:&[f64;70],spec:&AnimalSpec,side:i8)->Plan{
 let mut neutral=*base;neutral[3]=f64::from(side)*PI/2.;neutral[4]=0.;neutral[5]=0.;
 let p0=pose_from(&neutral);let sk0=re::solveSkeleton(&p0,spec,None);let g=v3(0.,1.,0.);let n=v3(-f64::from(side),0.,0.);
 let mut floor=[surface(&sk0,0,spec,g),surface(&sk0,1,spec,g)];for f in &mut floor{f.y=base[1];}
 let mut grip=neutral;
 body(&mut grip,26.,2.,65.,18.,44.,22.,0.79);
 // Face stays visibly forward of the sloping rib cage, slightly toward the reader.
 grip[19]=-f64::from(side)*0.33;
 let mut apex=neutral;
 // First reach and grasp; only afterwards move the rump away from the
 // fixed forefeet, pull the rib cage up, and lengthen the spine axis.
 body(&mut apex,26.,-12.,66.,16.,45.,23.,0.86);
 apex[19]=-f64::from(side)*0.33;
 let mut landing=neutral;landing[9]=26.;landing[10]=-10.;
 let mut pg=pose_from(&grip);let mut pl=pose_from(&landing);
 for j in 0..4{
  if j<2{contact(&mut pg,spec,j,wall_point(base,side,j),n,0.08);contact(&mut pl,spec,j,floor[j],g,0.);}
  else{let r=rear_point(base,side,j);contact(&mut pg,spec,j,r,g,0.);contact(&mut pl,spec,j,r,g,0.);}
 }
 Plan{neutral,grip,apex,landing,p0,pg,pl,front_floor:floor}
}
pub fn pose_on_wall(base:&[f64;70],coat:u8,t:f64,side:i8)->Option<[f64;70]>{
 if !(coat==0 || coat==1)||!matches!(side,-1|1)||!t.is_finite()||!base.iter().all(|v|v.is_finite()){return None;}
 if t<=0.||t>=1.{return Some(*base);}
 let spec=crate::animals_gen::skin_at(coat as usize)?.spec;
 let plan=plan(base,&spec,side);
 let raise=smooth((t-0.11)/0.18);
 let extend=smooth((t-STRETCH_START)/(STRETCH_FULL-STRETCH_START))*smooth((UNWIND_END-t)/(UNWIND_END-STRETCH_HOLD_END));
 let down=smooth((t-DOWN_START)/(DOWN_END-DOWN_START));
 let reset=smooth((t-RESET_START)/(1.-RESET_START));
 let mut q=*base;
 settle(&mut q,&plan.grip,raise);
 settle(&mut q,&plan.apex,extend);
 settle(&mut q,&plan.landing,down);
 settle(&mut q,base,reset);
 let turn=smooth(t/0.18)*(1.-reset);
 q[3]=base[3]+angle(base[3],plan.neutral[3])*turn;
 q[4]=base[4]*(1.-turn);q[5]=base[5]*(1.-turn);
 // Root translation/size unchanged. All upward progress comes from chest,
 // pelvis, neck, and articulated limbs, not geometric sprite scaling.
 q[7]=base[7];
 // A vertical wall interrupts the cast floor shadow. Use the original
 // rig's existing shadow-only scale, never alter body size or clip pixels.
 let near_wall=smooth(t/APPROACH_END)*(1.-reset);
 q[59]=base[59]*(1.-0.44*near_wall);
 // Tail shows a faint independent settling motion, not a body-scale effect.
 q[44]+=0.08*bell(t,0.31,0.48,0.63);q[42]+=0.07*bell(t,0.63,0.73,0.82);
 let mut p=pose_from(&q);
 let n=v3(-f64::from(side),0.,0.);let g=v3(0.,1.,0.);
 for j in 0..2{
  let (rise,grasp,release,land)=fore_window(j,side);
  if t<rise{
   // Before leaving the floor, the front pair alternate a small stance
   // step as the face turns toward the support.
   let old=get(&plan.p0,j);let mut v=relative_leg(&plan.p0,&spec,j);
   let a=if j==0{0.0}else{0.024};v.y+=2.2*bell(t,a,a+0.035,a+0.073);
   reach_rel(&mut p,&spec,j,v,old.curl,None);
  }else if t<grasp{
   arm_swing(&mut p,&spec,j,&plan.p0,&plan.pg,(t-rise)/(grasp-rise),side);
  }else if t<=release{
   contact(&mut p,&spec,j,wall_point(base,side,j),n,0.08);
  }else if t<land{
   arm_swing(&mut p,&spec,j,&plan.pg,&plan.pl,(t-release)/(land-release),side);
  }else if t<=RESET_START{
   contact(&mut p,&spec,j,plan.front_floor[j],g,0.);
  }else{
   // Brief step out of the four-legged landing posture; the root anchor
   // stays fixed until the ordinary locomotion controller resumes.
   let a=get(&plan.pl,j);let b=get(&pose_from(base),j);let k=reset;
   let mut v=lerp(relative_leg(&plan.pl,&spec,j),relative_leg(&pose_from(base),&spec,j),k);
   v.y+=2.0*bell(t,RESET_START+j as f64*0.018,0.93+j as f64*0.012,0.98);
   reach_rel(&mut p,&spec,j,v,a.curl+(b.curl-a.curl)*k,None);
  }
 }
 for j in 2..4{
  let foot=rear_point(base,side,j);
  let start=if j==2{0.020}else{0.045};let end=if j==2{0.215}else{APPROACH_END};
  if t<end{
   let a=get(&plan.p0,j);let b=get(&plan.pg,j);
   let k=smooth((t-start)/(end-start));
   // Rear feet step forward into a compressed launch stance, before
   // settling on the same absolute ground support used during the hold.
   let mut v=lerp(relative_leg(&plan.p0,&spec,j),relative_leg(&plan.pg,&spec,j),k);
   v.y+=3.4*bell(t,start,(start+end)*0.5,end);
   reach_rel(&mut p,&spec,j,v,a.curl+(b.curl-a.curl)*k,None);
  }else if t<=RESET_START{
   contact(&mut p,&spec,j,foot,g,0.);
  }else{
   let a=get(&plan.pl,j);let b=get(&pose_from(base),j);let k=reset;
   let mut v=lerp(relative_leg(&plan.pl,&spec,j),relative_leg(&pose_from(base),&spec,j),k);
   v.y+=2.6*bell(t,0.884+(j-2)as f64*0.018,0.932+(j-2)as f64*0.01,0.995);
   reach_rel(&mut p,&spec,j,v,a.curl+(b.curl-a.curl)*k,None);
  }
 }
 Some(pose::pose_to_array(&p))
}
pub fn wall_contact_x(base:&[f64;70],coat:u8,t:f64,side:i8,scale:f64)->Option<[f64;2]>{
 if !scale.is_finite()||scale<=0.||scale>4.64{return None;}
 let q=pose_on_wall(base,coat,t,side)?;let spec=crate::animals_gen::skin_at(coat as usize)?.spec;
 let sk=re::solveSkeleton(&pose_from(&q),&spec,None);let n=v3(-f64::from(side),0.,0.);
 Some([surface(&sk,0,&spec,n).x*2.*scale,surface(&sk,1,&spec,n).x*2.*scale])
}
#[cfg(test)]
pub(crate) fn proof(base:&[f64;70],q:&[f64;70],spec:&AnimalSpec,t:f64,side:i8)->serde_json::Value{
 let sk=re::solveSkeleton(&pose_from(q),spec,None);let sk0=re::solveSkeleton(&pose_from(base),spec,None);
 let g=v3(0.,1.,0.);let n=v3(-f64::from(side),0.,0.);
 let ear_top=re::project(sk.earL.tip).y.min(re::project(sk.earR.tip).y);
 let arm_top=(0..2).map(|j|{let nd=node(&sk,j);let up=v3(0.,re::CE,-re::SE);re::project(nd.foot+foot_support(&sk,&nd,spec,up)).y}).fold(f64::NEG_INFINITY,f64::max);
 let feet=(0..4).map(|j|{
  let nd=node(&sk,j);let (grasp,release,land)={let(_,a,b,c)=fore_window(j.min(1),side);(a,b,c)};
  let hold=j<2&&t>=grasp&&t<=release;
  let floor=j>=2&&t>=APPROACH_END&&t<=RESET_START||j<2&&t>=land&&t<=RESET_START;
  let target=if hold{wall_point(base,side,j)}else if j>=2{rear_point(base,side,j)}else{let p=plan(base,spec,side);p.front_floor[j]};
  let normal=if hold{n}else{g};let contact=surface(&sk,j,spec,normal);let err=len3(contact-target);
  let reach=len3(inverse_vector(&sk.F,nd.paw-nd.hip))/(if j<2{spec.upper+spec.fore}else{spec.thigh+spec.shin});
  serde_json::json!({"index":j,"wall":hold,"floor":floor,"contact":[contact.x,contact.y,contact.z],"projected":[re::project(contact).x,re::project(contact).y],"goal":[target.x,target.y,target.z],
   "contact_error":err,"reach":reach,"hip":[nd.hip.x,nd.hip.y,nd.hip.z],"paw":[nd.paw.x,nd.paw.y,nd.paw.z],"knee":[nd.knee.x,nd.knee.y,nd.knee.z]})
 }).collect::<Vec<_>>();
 serde_json::json!({"u":t,"phase":phase(t),"torso":len3(sk.chest-sk.pelvis),"torso_ratio":len3(sk.chest-sk.pelvis)/len3(sk0.chest-sk0.pelvis),
  "chest":[sk.chest.x,sk.chest.y,sk.chest.z],"pelvis":[sk.pelvis.x,sk.pelvis.y,sk.pelvis.z],"head":[sk.head.x,sk.head.y,sk.head.z],
  "projected_forepaws_above_ears":ear_top-arm_top,
  "forepaw_contact_vertical_separation":(re::project(surface(&sk,0,spec,n)).y-re::project(surface(&sk,1,spec,n)).y).abs(),"feet":feet})
}
#[cfg(test)]
#[test]
fn wall_stretch_native_geometry(){
 crate::initialize_asset_runtime().unwrap();
 let caps=crate::m2::render::supported_capabilities();
 for side in [-1i8,1]{
  for yaw in [f64::from(side)*PI/2.,f64::from(side)*PI/4.,-f64::from(side)*PI/4.]{
   let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,yaw,0.5);
   let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();let mut max_hold_error=0.0f64;let mut max_hold_reach=0.0f64;let mut max_swing_reach=0.0f64;
   let mut grab=0.0f64;let mut apex=0.0f64;let mut min_above=f64::INFINITY;let mut min_separation=f64::INFINITY;
   for i in 0..=168{let t=i as f64/168.;
    let q=pose_on_wall(&base,0,t,side).unwrap();
    assert!(q.iter().all(|v|v.is_finite()));assert_eq!(q[7].to_bits(),base[7].to_bits());assert_eq!(q[1].to_bits(),base[1].to_bits());
    if i==0||i==168{assert_eq!(q.map(f64::to_bits),base.map(f64::to_bits));}
    let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();let pose=pose::pose_to_array(&actual.raw_pose);let report=proof(&base,&pose,&actual.spec,t,side);
    for f in report["feet"].as_array().unwrap(){
     let reach=f["reach"].as_f64().unwrap();let attached=f["floor"].as_bool().unwrap()||f["wall"].as_bool().unwrap();
     if attached{max_hold_error=max_hold_error.max(f["contact_error"].as_f64().unwrap());max_hold_reach=max_hold_reach.max(reach);}
     else{max_swing_reach=max_swing_reach.max(reach);}
    }
    if (0.300..=0.310).contains(&t){grab=grab.max(report["torso"].as_f64().unwrap());}
    if (0.46..=0.63).contains(&t){apex=apex.max(report["torso"].as_f64().unwrap());min_above=min_above.min(report["projected_forepaws_above_ears"].as_f64().unwrap());min_separation=min_separation.min(report["forepaw_contact_vertical_separation"].as_f64().unwrap());}
   }
   println!("WALL_STRETCH_GEOMETRY side={side} yaw={yaw:.3} grab={grab:.4} apex={apex:.4} post_grip_extension={:.4} attached_error={max_hold_error:.5} attached_reach={max_hold_reach:.5} free_reach={max_swing_reach:.5} both_paw_tops_above_ears={min_above:.4} paw_contact_vertical_separation={min_separation:.4}",apex/grab);
   assert!(apex/grab>1.12&&min_above>1.0&&min_separation>10.0,"supported stretch/forelimb silhouette failed");
   assert!(max_hold_error<=0.30&&max_hold_reach<=1.015,"real support / anatomical reach failed");
   assert!(max_swing_reach<=1.10,"free transfer has elastic limbs; review failed phases");
  }
 }
}
