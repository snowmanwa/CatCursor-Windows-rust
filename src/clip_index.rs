//! Exact upstream sprite identities and clip metadata (MIT).
//! Runtime clip metadata and poses come from the validated v1.0 CCPACK,
//! matching upstream v1.9.0 host scheduling. Host enum IDs, direction grids,
//! procedural ball props, and transition policy remain stable. No old rest
//! frame arrays are compiled into the production binary.
use std::{f64::consts::TAU,sync::{Arc,OnceLock},collections::HashMap};
use crate::m2::{embedded::embedded_pack,pack::{Pack,Skin,Frame}};

#[repr(u8)] #[derive(Debug,Clone,Copy,Eq,PartialEq,Hash)]
pub enum Clip{Idle,Walk,Run,Sit,Loading,LieDown,Sleep,Wake,PawLeft,PawRight,PawBoth,SpinFall,Purr360,Stretch,Meow,Roll,Ball,BallFlip,NkPushIdle,NkIdle,NkSlowWalk,NkLastStep,NkPushLastStep,NkPushSlowWalk,NkPushWalk,NkPushRun,NkCircle,NkSitDown,NkSit,NkLieDown,NkEarFlickLeft,NkEarFlickRight,NkDoze,NkSleep,NkSleepTurn,NkSleepOnBack,NkWake,NkWakeFromBack,NkWakeRearStretch,NkRoll,NkSpinFall,NkProne,NkLookLeft,NkLookRight,NkLowerChin,NkChinDown,NkFollowFromSit,NkFollowFromProne,NkFollowFromChinDown,NkJumpAfterWake,NkSleep0,NkSleep1,NkSleep2,NkTurn0,NkTurn1,NkTurn2,NkWake0,NkWake1,NkWake2,NkRecover0,NkRecover1,NkRecover2,NkStretchRear0,NkStretchRear1,NkStretchRear2,NkRearRecover0,NkRearRecover1,NkRearRecover2}
pub const CLIPS:[Clip;18]=[Clip::Idle,Clip::Walk,Clip::Run,Clip::Sit,Clip::Loading,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip];
pub const ALL_CLIPS:[Clip;68]=[Clip::Idle,Clip::Walk,Clip::Run,Clip::Sit,Clip::Loading,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip,Clip::NkPushIdle,Clip::NkIdle,Clip::NkSlowWalk,Clip::NkLastStep,Clip::NkPushLastStep,Clip::NkPushSlowWalk,Clip::NkPushWalk,Clip::NkPushRun,Clip::NkCircle,Clip::NkSitDown,Clip::NkSit,Clip::NkLieDown,Clip::NkEarFlickLeft,Clip::NkEarFlickRight,Clip::NkDoze,Clip::NkSleep,Clip::NkSleepTurn,Clip::NkSleepOnBack,Clip::NkWake,Clip::NkWakeFromBack,Clip::NkWakeRearStretch,Clip::NkRoll,Clip::NkSpinFall,Clip::NkProne,Clip::NkLookLeft,Clip::NkLookRight,Clip::NkLowerChin,Clip::NkChinDown,Clip::NkFollowFromSit,Clip::NkFollowFromProne,Clip::NkFollowFromChinDown,Clip::NkJumpAfterWake,Clip::NkSleep0,Clip::NkSleep1,Clip::NkSleep2,Clip::NkTurn0,Clip::NkTurn1,Clip::NkTurn2,Clip::NkWake0,Clip::NkWake1,Clip::NkWake2,Clip::NkRecover0,Clip::NkRecover1,Clip::NkRecover2,Clip::NkStretchRear0,Clip::NkStretchRear1,Clip::NkStretchRear2,Clip::NkRearRecover0,Clip::NkRearRecover1,Clip::NkRearRecover2];
#[derive(Clone,Copy,Debug)] pub struct ClipMeta{pub key:&'static str,pub dirs:u32,pub count:u32,pub nominal_seconds:f64,pub looping:bool}
pub const META:[ClipMeta;18]=[
 ClipMeta{key:"idle",dirs:16,count:6,nominal_seconds:4.,looping:true},
 ClipMeta{key:"walk",dirs:16,count:24,nominal_seconds:0.72,looping:true},
 ClipMeta{key:"run",dirs:16,count:20,nominal_seconds:0.44,looping:true},
 ClipMeta{key:"sit",dirs:1,count:18,nominal_seconds:4.,looping:true},
 ClipMeta{key:"loading",dirs:1,count:18,nominal_seconds:3.2,looping:true},
 ClipMeta{key:"lieDown",dirs:1,count:40,nominal_seconds:2.1,looping:false},
 ClipMeta{key:"sleep",dirs:1,count:36,nominal_seconds:3.6,looping:true},
 ClipMeta{key:"wake",dirs:1,count:26,nominal_seconds:2.8,looping:false},
 ClipMeta{key:"pawLeft",dirs:8,count:15,nominal_seconds:0.42,looping:false},
 ClipMeta{key:"pawRight",dirs:8,count:15,nominal_seconds:0.42,looping:false},
 ClipMeta{key:"pawBoth",dirs:8,count:18,nominal_seconds:0.52,looping:false},
 ClipMeta{key:"spinFall",dirs:1,count:74,nominal_seconds:3.6,looping:false},
 ClipMeta{key:"purr360",dirs:1,count:56,nominal_seconds:2.6,looping:false},
 ClipMeta{key:"stretch",dirs:16,count:8,nominal_seconds:2.8,looping:true},
 ClipMeta{key:"meow",dirs:1,count:28,nominal_seconds:1.1,looping:false},
 ClipMeta{key:"roll",dirs:1,count:26,nominal_seconds:0.64,looping:true},
 ClipMeta{key:"ball",dirs:1,count:32,nominal_seconds:0.,looping:true},
 ClipMeta{key:"ballFlip",dirs:1,count:32,nominal_seconds:0.,looping:true},
];

pub const fn supports_rest_cycle(coat:u8)->bool {matches!(coat,0|1|12|13|14)}
impl Clip{
    pub fn from_kind(kind:u32)->Option<Self>{ALL_CLIPS.get(kind as usize).copied()}
    /// Historical API for original 18 clips. Rest cycles must use meta_for().
    pub fn meta(self)->ClipMeta{META[self as usize]}
    pub fn meta_for(self,coat:u8)->Option<ClipMeta>{
        if coat>=15{return None;}
        let kind=self as usize;
        if matches!(kind,16|17){return Some(META[kind]);}
        runtime_index().ok()?.clips[coat as usize][kind].map(|c|c.meta)
    }
}
/// Equivalent to upstream Clip::at: signed half ties round away from zero;
/// clamp frame index BEFORE packing. Invalid rest clip for a coat returns an
/// invalid sprite ID that the renderer rejects rather than selecting unrelated motion.
pub fn sprite_id(coat:u8,clip:Clip,yaw:f64,progress:f64)->u32{
 let coat=coat.min(14);
 let Some(meta)=clip.meta_for(coat) else{return u32::MAX;};
 let signed=if yaw.is_finite(){(yaw*meta.dirs as f64/TAU).round()}else{0.};
 let d=if meta.dirs>1&&signed.is_finite(){signed.rem_euclid(meta.dirs as f64)as u32}else{0};
 let f=if progress.is_finite(){(progress*meta.count as f64).trunc().clamp(0.,(meta.count-1)as f64)as u32}else{0};
 ((clip as u32)<<16)|((if matches!(clip,Clip::Ball|Clip::BallFlip){0}else{coat as u32})<<12)|(d*meta.count+f)
}
/// Upstream v1.9 SpriteSupply::frameIds: classic and eligible rest clips in
/// numeric kind order, then interleaved procedural prop frames.
pub fn frame_ids(coat:u8)->Vec<u32>{
 if coat>=15{return vec![];}
 let mut ids=Vec::with_capacity(if supports_rest_cycle(coat){5554}else{1698});
 let Ok(index)=runtime_index()else{return vec![];};
 for (kind,c) in index.clips[coat as usize].iter().enumerate(){
    if let Some(c)=c{let m=c.meta;for local in 0..m.dirs*m.count{ids.push((kind as u32)<<16|(coat as u32)<<12|local);}}
 }
 for f in 0..32{ids.push(16<<16|f);ids.push(17<<16|f);} ids
}
// The state machine addresses numeric coat/clip IDs, which are a host ABI.
// Resolve those IDs explicitly against the official pack rather than trusting
// incidental pack sort order or guessing a direction count from frame count.
pub const SKIN_KEYS:[&str;15]=["black","orange","calico","golden","panda","maodie","dog","pug","dachshund","retriever","hamster","rabbit","silver","devon","longhair"];
fn host_dirs(kind:usize)->u32{
    if kind<18 {META[kind].dirs}
    else if (18..=25).contains(&kind){16}
    else if kind==39||kind==40{8}
    else{1}
}
fn packed_meta(kind:usize,c:&crate::m2::pack::Clip)->Result<ClipMeta,String>{
    let dirs=host_dirs(kind);
    let count=u32::try_from(c.frame_count).map_err(|_|"clip frame count out of range")?;
    if count==0||count%dirs!=0||count>4096{return Err(format!("invalid host frame grid for {}",c.id))}
    Ok(ClipMeta{
        key:if kind<18{META[kind].key}else{clip_contract(kind as u32).name},
        dirs,count:count/dirs,nominal_seconds:c.duration,looping:c.looped,
    })
}
#[derive(Clone,Copy)]struct IndexedClip{meta:ClipMeta,gait_start:Option<usize>}
// Immutable, lossless compact rows: retain only columns whose exact f32
// payload bits vary anywhere in the validated gait pool. Constant columns
// are widened once with the same conversion used by the former dense row.
// Contiguous varying runs keep row-major access without dictionary lookups
// or decompression in the live transition path.
#[derive(Clone,Copy)]struct GaitRun{start:u8,len:u8}
struct GaitRows{base:[f64;70],runs:Box<[GaitRun]>,values:Box<[f32]>,width:usize,len:usize}
impl GaitRows{
 fn empty()->Self{Self{base:[0.;70],runs:Vec::new().into_boxed_slice(),values:Vec::new().into_boxed_slice(),width:0,len:0}}
 fn from_rows<'a,I>(rows:I,len:usize)->Result<Self,String>
 where I:Iterator<Item=&'a [f32;70]>+Clone{
  if len==0{if rows.count()!=0{return Err("gait pool length mismatch".into())}return Ok(Self::empty())}
  let first=*rows.clone().next().ok_or("empty gait pool")?;let bits=first.map(f32::to_bits);
  let mut varying=[false;70];let mut actual=0usize;
  for row in rows.clone(){actual+=1;for i in 0..70{varying[i]|=row[i].to_bits()!=bits[i];}}
  if actual!=len{return Err("gait pool length mismatch".into())}
  let mut runs=Vec::new();let mut width=0;
  let mut i=0;while i<70{if !varying[i]{i+=1;continue}let start=i;while i<70&&varying[i]{i+=1}let n=i-start;runs.push(GaitRun{start:start as u8,len:n as u8});width+=n;}
  let total=len.checked_mul(width).ok_or("gait pool length overflow")?;
  let mut values=Vec::with_capacity(total);
  for row in rows{for run in &runs{let start=run.start as usize;values.extend_from_slice(&row[start..start+run.len as usize]);}}
  if values.len()!=total{return Err("gait pool packed length mismatch".into())}
  Ok(Self{base:first.map(f64::from),runs:runs.into_boxed_slice(),values:values.into_boxed_slice(),width,len})
 }
 #[inline]fn row(&self,index:usize)->Option<[f64;70]>{
  if index>=self.len{return None}
  let start=index.checked_mul(self.width)?;let values=self.values.get(start..start+self.width)?;
  let mut pose=self.base;let mut off=0;
  for run in self.runs.iter(){let begin=run.start as usize;let n=run.len as usize;
   for (dst,&src) in pose[begin..begin+n].iter_mut().zip(&values[off..off+n]){*dst=f64::from(src);}
   off+=n;
  }
  Some(pose)
 }
 fn heap_bytes(&self)->usize{self.values.len()*std::mem::size_of::<f32>()+self.runs.len()*std::mem::size_of::<GaitRun>()}
}
struct RuntimeIndex{
    // Only scheduler metadata and precisely widened f32 gait samples remain
    // resident when a baked cache is ready. No retained full decoded pack.
    clips:[[Option<IndexedClip>;68];15],
    scales:[f64;15],
    gait_rows:GaitRows,
    smoothed_metadata:crate::m2::eval::SmoothedMetadata,
}
static RUNTIME_INDEX:OnceLock<Result<RuntimeIndex,String>>=OnceLock::new();

fn role_name(r:ClipRole)->&'static str{match r{
 ClipRole::Unknown=>"unknown",ClipRole::Idle=>"idle",ClipRole::Locomotion=>"locomotion",
 ClipRole::Push=>"push",ClipRole::Rest=>"rest",ClipRole::Sleep=>"sleep",ClipRole::Wake=>"wake",
 ClipRole::Recovery=>"recovery",ClipRole::Gesture=>"gesture",ClipRole::Action=>"action",ClipRole::Prop=>"prop",
}}
fn placement_name(p:PlacementClass)->&'static str{match p{
 PlacementClass::StableEnvelope=>"stable_envelope",PlacementClass::ExactSilhouette=>"exact_silhouette",PlacementClass::Interactive=>"interactive",
}}
fn family_name(f:GaitFamily)->&'static str{match f{GaitFamily::None=>"none",GaitFamily::FollowGait=>"follow_gait"}}
impl RuntimeIndex{
 fn from_pack(pack:&Pack)->Result<Self,String>{
    // Host policies are defined by the upstream controller; verify these
    // static IDs/semantics against the pack contract table. A mismatched host
    // and pack fails closed instead of silently changing scheduler behavior.
    for host in CONTRACTS.iter(){
        let p=pack.contracts.iter().find(|c|c.id==host.name).ok_or_else(||format!("missing host contract {}",host.name))?;
        let transition=if host.blend_tau>0.{"blend"}else{"cut"};
        if p.role!=role_name(host.role)||p.placement!=placement_name(host.placement)||p.gait_family!=family_name(host.family)||p.transition!=transition{
            return Err(format!("host contract mismatch {}",host.name));
        }
    }
    let mut index=Self{clips:[[None;68];15],scales:[0.;15],gait_rows:GaitRows::empty(),smoothed_metadata:crate::m2::eval::SmoothedMetadata::from_verified_pack(pack)?};
    let mut gait_ranges=Vec::<(usize,usize)>::new();let mut gait_len=0usize;
    let mut seen=HashMap::<(usize,usize),usize>::new();
    let mut skin_count=0usize;
    for (coat,key) in SKIN_KEYS.iter().enumerate(){
      let skin=pack.skin(key).ok_or_else(||format!("missing host skin {key}"))?;skin_count+=1;
      let scale=if skin.animal_scale>0.{skin.animal_scale}else{1.};
      if !scale.is_finite(){return Err(format!("invalid scale {key}"));}
      index.scales[coat]=scale;
      for kind in 0..68 {
        if matches!(kind,16|17)||kind>=18&&!supports_rest_cycle(coat as u8){continue;}
        let name=clip_contract(kind as u32).name;
        let Some(c)=pack.clip(skin,name)else{
          if kind<16{return Err(format!("missing host classic {key}/{name}"));}
          continue;
        };
        let meta=packed_meta(kind,c)?;
        let gait_start=if is_stable_gait(kind as u32){
          let frame_key=(c.frame_start,c.frame_count);
          if let Some(&old)=seen.get(&frame_key){Some(old)}
          else{
            let rows=pack.frames.get(c.frame_start..c.frame_start+c.frame_count).ok_or("gait frame range out of bounds")?;
            // The stable envelope contract requires no prop/placement or
            // tail overrides; v1 production samples satisfy this invariant.
            if rows.iter().any(|r|r.board!=0.||r.height!=0.||r.fold!=0.||r.tail_index>=0){None}
            else{
              let first=gait_len;gait_len=gait_len.checked_add(rows.len()).ok_or("gait pool length overflow")?;
              gait_ranges.push(frame_key);
              seen.insert(frame_key,first);Some(first)
            }
          }
        }else{None};
        index.clips[coat][kind]=Some(IndexedClip{meta,gait_start});
      }
    }
    if skin_count!=15{return Err("required 15 host skins missing".into());}
    // Two passes over the existing verified pack, no duplicate dense pool
    // or decompression. Logical row indices are unchanged.
    let poses=gait_ranges.iter().flat_map(move |&(start,count)|pack.frames[start..start+count].iter().map(|r|&r.pose));
    index.gait_rows=GaitRows::from_rows(poses,gait_len)?;
    Ok(index)
 }
}
/// Initialize with the already validated production pack at application startup.
pub fn initialize_runtime(pack:&Pack)->Result<(),String>{
 RUNTIME_INDEX.get_or_init(||RuntimeIndex::from_pack(pack)).as_ref().map(|_|()).map_err(Clone::clone)
}
fn runtime_index()->Result<&'static RuntimeIndex,String>{
 RUNTIME_INDEX.get_or_init(||embedded_pack().and_then(|p|RuntimeIndex::from_pack(&p))).as_ref().map_err(Clone::clone)
}
pub(crate) fn smoothed_metadata()->Result<&'static crate::m2::eval::SmoothedMetadata,String>{
 Ok(&runtime_index()?.smoothed_metadata)
}
pub fn skin_scale(coat:u8)->Result<f64,String>{
 runtime_index()?.scales.get(coat as usize).copied().ok_or("invalid host coat".into())
}
/// Compact immutable stable gait lookup; no rasterizer or full decoded pack.
pub fn gait_pose(id:u32)->Result<[f64;70],String>{
 let kind=(id>>16)as usize;let coat=((id>>12)&15)as usize;let local=(id&4095)as usize;
 let index=runtime_index()?;
 let c=index.clips.get(coat).and_then(|a|a.get(kind)).copied().flatten().ok_or("invalid gait id")?;
 let first=c.gait_start.ok_or("clip has no stable gait pose")?;
 if local>=(c.meta.dirs*c.meta.count)as usize{return Err("gait frame out of bounds".into())}
 index.gait_rows.row(first+local).ok_or_else(||"gait row out of bounds".into())
}
/// Diagnostics report the exact immutable gait allocation, not whole process RSS.
pub fn retained_gait_bytes()->Result<usize,String>{
 Ok(runtime_index()?.gait_rows.heap_bytes())
}
pub struct FrameRef<'a>{
 pub skin:&'a Skin,pub frame:Frame,pub meta:ClipMeta,pub kind:usize,pub coat:u8,pub local:u32,
}
/// Typed selection for foreground and bake rendering using their retained Arc.
pub fn frame_for_id(pack:&Pack,id:u32)->Result<FrameRef<'_>,String>{
 let kind=(id>>16)as usize;let coat=((id>>12)&15)as u8;let local=id&4095;
 let key=SKIN_KEYS.get(coat as usize).ok_or("invalid host coat")?;
 if kind>=68||matches!(kind,16|17)||kind>=18&&!supports_rest_cycle(coat){return Err("unsupported animal frame kind".into())}
 let skin=pack.skin(key).ok_or("skin missing from asset pack")?;
 let name=clip_contract(kind as u32).name;
 let clip=pack.clip(skin,name).ok_or("clip missing from asset pack")?;
 let meta=packed_meta(kind,clip)?;
 if local>=meta.dirs*meta.count{return Err("local frame out of range".into())}
 let frame=pack.frames.get(clip.frame_start+local as usize).ok_or("frame index out of range")?;
 Ok(FrameRef{skin,frame:frame.widen(),meta,kind,coat,local})
}

/// Dense frame dispatch for an owning production session. The retained Arc
/// makes these offsets authoritative for this exact immutable Pack object,
/// not just its hash. The generic selector above remains available for
/// independently parsed, cloned, mutated, and diagnostic packs.
#[derive(Clone,Copy)]
struct FrameSlot{nominal_seconds:f64,frame_start:u32,count:u16,looping:bool}
impl FrameSlot{
 fn meta(self,kind:usize)->ClipMeta{
  ClipMeta{key:if kind<18{META[kind].key}else{clip_contract(kind as u32).name},dirs:host_dirs(kind),count:self.count as u32,nominal_seconds:self.nominal_seconds,looping:self.looping}
 }
}
pub struct ProductionFrameIndex{
 pack:Arc<Pack>,
 skin_offsets:[Option<usize>;15],
 slots:Box<[[Option<FrameSlot>;68];15]>,
}
impl ProductionFrameIndex{
 pub fn new(pack:Arc<Pack>)->Result<Self,String>{
  let mut skin_offsets=[None;15];
  let mut slots=Box::new([[None;68];15]);
  for (coat,key) in SKIN_KEYS.iter().enumerate(){
   let Some((skin_offset,skin))=pack.skins.iter().enumerate().find(|(_,s)|s.key==*key)else{continue;};
   if skin.clip_start.checked_add(skin.clip_count).is_none_or(|end|end>pack.clips.len()){
    return Err("clip range out of bounds".into());
   }
   skin_offsets[coat]=Some(skin_offset);
   for (kind,slot) in slots[coat].iter_mut().enumerate(){
    if matches!(kind,16|17)||kind>=18&&!supports_rest_cycle(coat as u8){continue;}
    let Some(c)=pack.clip(skin,clip_contract(kind as u32).name)else{continue;};
    let meta=packed_meta(kind,c)?;
    if c.frame_start.checked_add(c.frame_count).is_none_or(|end|end>pack.frames.len()){
     return Err("frame index out of range".into());
    }
    *slot=Some(FrameSlot{frame_start:u32::try_from(c.frame_start).map_err(|_|"frame offset out of range")?,count:u16::try_from(meta.count).map_err(|_|"frame count out of range")?,nominal_seconds:meta.nominal_seconds,looping:meta.looping});
   }
  }
  Ok(Self{pack,skin_offsets,slots})
 }
 pub fn pack(&self)->&Pack{&self.pack}
 pub fn matches(&self,pack:&Arc<Pack>)->bool{Arc::ptr_eq(&self.pack,pack)}
 pub fn frame_for_id(&self,id:u32)->Result<FrameRef<'_>,String>{
  let kind=(id>>16)as usize;let coat=((id>>12)&15)as u8;let local=id&4095;
  let skin_offset=self.skin_offsets.get(coat as usize).ok_or("invalid host coat")?;
  if kind>=68||matches!(kind,16|17)||kind>=18&&!supports_rest_cycle(coat){return Err("unsupported animal frame kind".into())}
  let skin=self.pack.skins.get(skin_offset.ok_or("skin missing from asset pack")?).ok_or("skin missing from asset pack")?;
  let s=self.slots[coat as usize][kind].ok_or("clip missing from asset pack")?;
  let meta=s.meta(kind);
  if local>=meta.dirs*meta.count{return Err("local frame out of range".into())}
  let frame=self.pack.frames.get(s.frame_start as usize+local as usize).ok_or("frame index out of range")?;
  Ok(FrameRef{skin,frame:frame.widen(),meta,kind,coat,local})
 }
 pub fn allocated_index_bytes(&self)->usize{std::mem::size_of_val(self.slots.as_ref())}
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)] pub enum ClipRole{Unknown,Idle,Locomotion,Push,Rest,Sleep,Wake,Recovery,Gesture,Action,Prop}
#[derive(Clone,Copy,Debug,Eq,PartialEq)] pub enum PlacementClass{StableEnvelope,ExactSilhouette,Interactive}
#[derive(Clone,Copy,Debug,Eq,PartialEq)] pub enum GaitFamily{None,FollowGait}
#[derive(Clone,Copy,Debug)] pub struct ClipContract{pub role:ClipRole,pub placement:PlacementClass,pub family:GaitFamily,pub blend_tau:f64,pub name:&'static str}
const fn contract(role:ClipRole,placement:PlacementClass,family:GaitFamily,blend_tau:f64,name:&'static str)->ClipContract{ClipContract{role,placement,family,blend_tau,name}}
const CONTRACTS:[ClipContract;68]=[
    contract(ClipRole::Idle,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"clip.idle"),
    contract(ClipRole::Locomotion,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"clip.walk"),
    contract(ClipRole::Locomotion,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"clip.run"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.sit"),
    contract(ClipRole::Action,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.loading"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.lieDown"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.sleep"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.wake"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.pawLeft"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.pawRight"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.pawBoth"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.spinFall"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.purr360"),
    contract(ClipRole::Action,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"clip.stretch"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.meow"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.roll"),
    contract(ClipRole::Prop,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.ball"),
    contract(ClipRole::Prop,PlacementClass::Interactive,GaitFamily::None,0.0,"clip.ballFlip"),
    contract(ClipRole::Push,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.pushIdle"),
    contract(ClipRole::Idle,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"nk.idle"),
    contract(ClipRole::Locomotion,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"nk.slowWalk"),
    contract(ClipRole::Locomotion,PlacementClass::StableEnvelope,GaitFamily::FollowGait,0.035,"nk.lastStep"),
    contract(ClipRole::Push,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.pushLastStep"),
    contract(ClipRole::Push,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.pushSlowWalk"),
    contract(ClipRole::Push,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.pushWalk"),
    contract(ClipRole::Push,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.pushRun"),
    contract(ClipRole::Action,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.circle"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sitDown"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sit"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.lieDown"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.earFlickLeft"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.earFlickRight"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.doze"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleep"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleepTurn"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleepOnBack"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wake"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wakeFromBack"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wakeRearStretch"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.roll"),
    contract(ClipRole::Gesture,PlacementClass::Interactive,GaitFamily::None,0.0,"nk.spinFall"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.prone"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.lookLeft"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.lookRight"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.lowerChin"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.chinDown"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.followFromSit"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.followFromProne"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.followFromChinDown"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.jumpAfterWake"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleep0"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleep1"),
    contract(ClipRole::Sleep,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.sleep2"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.turn0"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.turn1"),
    contract(ClipRole::Rest,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.turn2"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wake0"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wake1"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.wake2"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.recover0"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.recover1"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.recover2"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.stretchRear0"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.stretchRear1"),
    contract(ClipRole::Wake,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.stretchRear2"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.rearRecover0"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.rearRecover1"),
    contract(ClipRole::Recovery,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"nk.rearRecover2"),
];
const INVALID:ClipContract=contract(ClipRole::Unknown,PlacementClass::ExactSilhouette,GaitFamily::None,0.0,"invalid");
pub fn clip_contract(kind:u32)->&'static ClipContract{CONTRACTS.get(kind as usize).unwrap_or(&INVALID)}
pub fn is_stable_gait(kind:u32)->bool{
 let c=clip_contract(kind);c.placement==PlacementClass::StableEnvelope&&c.family==GaitFamily::FollowGait
}
pub fn is_gesture(kind:u32)->bool{clip_contract(kind).role==ClipRole::Gesture}
/// std::remainder(d, TAU), including round-to-nearest-even quotient at a
/// half-period. Preserve the shortest root-yaw arc across the seam.
fn yaw_remainder(d:f64)->f64 {
    let r=d%TAU; let half=TAU*0.5;
    if r.abs()>half || (r.abs()==half && (d/TAU).trunc()%2.0!=0.0){ r-r.signum()*TAU }else{r}
}
pub fn advance_gait_pose(smooth:&mut[f64;70],target:&[f64;70],alpha:f64){
    for i in 0..70 {let d=target[i]-smooth[i];let d=if i==3{yaw_remainder(d)}else{d};smooth[i]+=d*alpha;}
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn negative_direction_half_ties(){assert_eq!(sprite_id(0,Clip::Walk,-TAU/32.,0.)&4095,15*24);assert_eq!(sprite_id(0,Clip::Walk,TAU/32.,0.)&4095,24);assert_eq!(sprite_id(0,Clip::PawLeft,-TAU/16.,0.)&4095,7*15)}
 #[test]fn complete_ids(){
    let expected=[5192,5192,1698,1698,1698,1698,1698,1698,1698,1698,1698,1698,5554,5531,5520];
    for coat in 0..15 {let ids=frame_ids(coat);let n=expected[coat as usize];assert_eq!(ids.len(),n);assert_eq!(ids.iter().filter(|v|**v>>16==4).count(),18);assert_eq!(ids[n-64],16<<16);assert_eq!(ids[n-63],17<<16);assert_eq!(ids[n-1],17<<16|31);assert_eq!(ids.iter().copied().collect::<std::collections::HashSet<_>>().len(),n);
        if supports_rest_cycle(coat){assert_eq!(ids[1634]>>16,Clip::NkPushIdle as u32);}else{assert_eq!(ids[1634]>>16,16);}
        for id in ids{ let c=Clip::from_kind(id>>16).unwrap(); let m=c.meta_for(coat).unwrap();assert!((id&4095)<m.count*m.dirs); }
    }
 }
 #[test]fn metadata_coat_specific_and_contracts(){
    assert_eq!(Clip::NkSitDown.meta_for(12).unwrap().count,15);
    assert_eq!(Clip::NkSitDown.meta_for(13).unwrap().count,14);
    assert_eq!(Clip::NkSitDown.meta_for(0).unwrap().count,16);
    assert_eq!(Clip::NkSleep.meta_for(2).is_none(),true);
    assert_eq!(Clip::NkSleep2.meta_for(13).is_none(),true);
    assert!(Clip::NkSleep2.meta_for(14).is_some());
    for c in ALL_CLIPS{assert_ne!(clip_contract(c as u32).role,ClipRole::Unknown);}
    assert!(is_stable_gait(Clip::NkLastStep as u32));
    assert!(!is_stable_gait(Clip::NkPushWalk as u32));
 }
 #[test]fn gait_shortest_yaw_path(){
    let mut a=[0.;70];let mut b=[2.;70];a[3]=TAU-0.125;b[3]=0.125;
    advance_gait_pose(&mut a,&b,0.5);assert_eq!(a[0],1.);assert_eq!(a[69],1.);assert_eq!(a[3],TAU);
    assert_eq!(yaw_remainder(TAU*0.5),TAU*0.5);
    assert_eq!(yaw_remainder(TAU*1.5),-TAU*0.5);
    assert_eq!(yaw_remainder(-TAU*1.5),TAU*0.5);
 }
 #[test]fn compact_gait_preserves_signed_zeros_and_extreme_finite_bits(){
  let mut a=[0.;70];a[0]=-0.;a[1]=f32::from_bits(1);a[2]=f32::MAX;a[3]=-f32::MAX;
  let mut b=a;b[0]=0.;b[69]=-0.;let mut c=a;c[4]=f32::MIN_POSITIVE;c[67]=-1.;
  let rows=[a,b,c];let packed=GaitRows::from_rows(rows.iter(),rows.len()).unwrap();
  for (i,row) in rows.iter().enumerate(){assert_eq!(packed.row(i).unwrap().map(f64::to_bits),row.map(f64::from).map(f64::to_bits));}
  assert!(packed.row(rows.len()).is_none());assert!(GaitRows::from_rows(rows.iter(),4).is_err());
  let constant=GaitRows::from_rows([a,a].iter(),2).unwrap();assert_eq!(constant.width,0);assert_eq!(constant.heap_bytes(),0);assert_eq!(constant.row(1).unwrap().map(f64::to_bits),a.map(f64::from).map(f64::to_bits));
  let empty:GaitRows=GaitRows::from_rows(std::iter::empty::<&[f32;70]>(),0).unwrap();assert!(empty.row(0).is_none());
 }
 #[test]fn pack_frame_dispatch_and_compact_gait(){
   let p=embedded_pack().expect("validated official production pack");
   initialize_runtime(&p).unwrap();
   let compact=&runtime_index().unwrap().gait_rows;
   assert_eq!((compact.len,compact.width,compact.runs.len()),(7600,46,4));
   assert_eq!(retained_gait_bytes().unwrap(),1_398_408);
   let mut seen=0usize; let mut stable=0usize;let mut unique_rows=std::collections::HashSet::new();
   for coat in 0..15u8{
      for id in frame_ids(coat){
         let kind=id>>16;if matches!(kind,16|17){continue;}
         let f=frame_for_id(&p,id).unwrap();
         let m=Clip::from_kind(kind).unwrap().meta_for(coat).unwrap();
         assert_eq!((m.dirs,m.count,m.nominal_seconds.to_bits(),m.looping),(f.meta.dirs,f.meta.count,f.meta.nominal_seconds.to_bits(),f.meta.looping));
         if is_stable_gait(kind){assert_eq!(gait_pose(id).unwrap().map(f64::to_bits),f.frame.pose.map(f64::to_bits));let c=runtime_index().unwrap().clips[coat as usize][kind as usize].unwrap();unique_rows.insert(c.gait_start.unwrap()+(id&4095) as usize);stable+=1;}
         seen+=1;
      }
   }
   assert_eq!(seen, 2*5192+10*1698+5554+5531+5520-15*64);assert!(stable>10_000);assert_eq!(unique_rows.len(),7600);
   assert!(frame_for_id(&p,u32::MAX).is_err());
   assert!(gait_pose(sprite_id(0,Clip::NkSit,0.,0.)).is_err());
 }

 #[test]fn session_index_matches_every_frame_and_never_trusts_digest(){
   let p=embedded_pack().unwrap();initialize_runtime(&p).unwrap();
   let index=ProductionFrameIndex::new(p.clone()).unwrap();assert!(index.matches(&p));
   let equal=|a:FrameRef<'_>,b:FrameRef<'_>|{
     assert_eq!((a.kind,a.coat,a.local,a.skin.key.as_str()),(b.kind,b.coat,b.local,b.skin.key.as_str()));
     assert_eq!((a.meta.key,a.meta.dirs,a.meta.count,a.meta.nominal_seconds.to_bits(),a.meta.looping),(b.meta.key,b.meta.dirs,b.meta.count,b.meta.nominal_seconds.to_bits(),b.meta.looping));
     assert_eq!(a.frame.pose.map(f64::to_bits),b.frame.pose.map(f64::to_bits));
     assert_eq!([a.frame.board,a.frame.height,a.frame.fold].map(f64::to_bits),[b.frame.board,b.frame.height,b.frame.fold].map(f64::to_bits));
     assert_eq!(a.frame.tail_index,b.frame.tail_index);
   };
   let mut count=0;for coat in 0..15u8{for id in frame_ids(coat){if matches!(id>>16,16|17){continue;}
      equal(frame_for_id(&p,id).unwrap(),index.frame_for_id(id).unwrap());count+=1;
   }}assert_eq!(count,43009);
   for bad in [u32::MAX,16<<16,15<<12,(Clip::NkIdle as u32)<<16|2<<12,4095]{assert_eq!(frame_for_id(&p,bad).err(),index.frame_for_id(bad).err());}
   // Same stored digest is not identity; cloned mutable metadata must build
   // its own independently indexed dispatch rather than reuse these offsets.
   let mut changed=(*p).clone();let skin=changed.skin("black").unwrap();let start=skin.clip_start;
   changed.clips.swap(start,start+1);let c=changed.clips.iter_mut().find(|c|c.id=="black.clip.walk").unwrap();c.duration+=0.25;
   let changed=Arc::new(changed);assert_eq!(changed.sha256,p.sha256);assert!(!index.matches(&changed));
   let other=ProductionFrameIndex::new(changed.clone()).unwrap();let id=1<<16|7;
   equal(frame_for_id(&changed,id).unwrap(),other.frame_for_id(id).unwrap());assert_ne!(index.frame_for_id(id).unwrap().meta.nominal_seconds.to_bits(),other.frame_for_id(id).unwrap().meta.nominal_seconds.to_bits());
 }

}
