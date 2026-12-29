//! Exact upstream runtime sprite identities and clip metadata (MIT).
//! Keep nominal rig duration distinct from Pet's actual interactive durations.
use std::f64::consts::TAU;
#[repr(u8)] #[derive(Debug,Clone,Copy,Eq,PartialEq,Hash)]
pub enum Clip{Idle,Walk,Run,Sit,Loading,LieDown,Sleep,Wake,PawLeft,PawRight,PawBoth,SpinFall,Purr360,Stretch,Meow,Roll,Ball,BallFlip}
pub const CLIPS:[Clip;18]=[Clip::Idle,Clip::Walk,Clip::Run,Clip::Sit,Clip::Loading,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip];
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
impl Clip{pub fn meta(self)->ClipMeta{META[self as usize]}}
/// Equivalent to upstream Clip::at for every valid runtime yaw/progress.
/// Round the signed direction BEFORE modulo; negative half ties round away from zero.
pub fn sprite_id(coat:u8,clip:Clip,yaw:f64,progress:f64)->u32{
 let meta=clip.meta();let signed=if yaw.is_finite(){(yaw*meta.dirs as f64/TAU).round()}else{0.};
 let d=if meta.dirs>1&&signed.is_finite(){signed.rem_euclid(meta.dirs as f64)as u32}else{0};
 let f=if progress.is_finite(){(progress*meta.count as f64).trunc().clamp(0.,(meta.count-1)as f64)as u32}else{0};
 ((clip as u32)<<16)|((if clip as u8>=16{0}else{coat.min(11)as u32})<<12)|(d*meta.count+f)
}
/// Upstream SpriteSupply::frameIds order, including all 18 loading frames and
/// the two yarn variants alternating by frame. Ball frames are coat-independent.
pub fn frame_ids(coat:u8)->Vec<u32>{if coat>=12{return Vec::new()}let mut ids=Vec::with_capacity(1698);for kind in 0..16{let m=META[kind];for local in 0..m.dirs*m.count{ids.push((kind as u32)<<16|(coat as u32)<<12|local);}}for f in 0..32{ids.push(16<<16|f);ids.push(17<<16|f);}ids}
#[cfg(test)]mod tests{use super::*;
 #[test]fn negative_direction_half_ties(){assert_eq!(sprite_id(0,Clip::Walk,-TAU/32.,0.)&4095,15*24);assert_eq!(sprite_id(0,Clip::Walk,TAU/32.,0.)&4095,24);assert_eq!(sprite_id(0,Clip::PawLeft,-TAU/16.,0.)&4095,7*15)}
 #[test]fn complete_ids(){for coat in 0..12{let i=frame_ids(coat);assert_eq!(i.len(),1698);assert_eq!(i.iter().filter(|v|**v>>16==4).count(),18);assert_eq!(i[1634],16<<16);assert_eq!(i[1635],17<<16);assert_eq!(i[1697],17<<16|31);assert_eq!(i.iter().copied().collect::<std::collections::HashSet<_>>().len(),1698);}}
}
