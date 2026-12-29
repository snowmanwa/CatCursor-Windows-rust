#![allow(dead_code,non_snake_case)]
#[path="../src/draw_sink.rs"]mod draw_sink;
#[path="../src/pose.rs"]mod pose;
#[path="../src/rig_engine.rs"]mod rig_engine;
#[path="../src/rig_draw.rs"]mod rig_draw;
#[path="../src/standard_paint.rs"]mod standard_paint;
#[path="../src/animals_gen.rs"]mod animals_gen;
#[path="../src/animal_hooks.rs"]mod animal_hooks;
#[path="../src/species_hooks.rs"]mod species_hooks;
#[path="../src/panda_hooks.rs"]mod panda_hooks;
#[path="../src/dog_exact.rs"]mod dog_exact;
#[path="../src/retriever_exact.rs"]mod retriever_exact;
#[path="../src/small_exact.rs"]mod small_exact;
#[path="../src/clip_index.rs"]mod clip_index;
#[path="../src/yarn_draw.rs"]mod yarn_draw;
use std::io::{Write,BufWriter};
use rig_engine::{Skeleton,Vec3};
fn vv(out:&mut Vec<f64>,p:Vec3){out.extend([p.x,p.y,p.z]);}
fn sk(k:&Skeleton)->Vec<f64>{let mut a=Vec::new();for p in [k.root,k.pelvis,k.spine,k.chest,k.neck,k.mid,k.neckCtl,k.back,k.head,k.hx,k.hy,k.hz]{vv(&mut a,p)}a.extend([k.up,k.sl,k.chestAt,k.tailR0,k.tailR1,k.tailN as f64]);for p in k.tail.iter().take(k.tailN as usize+1){vv(&mut a,*p)}for e in [k.earL,k.earR]{vv(&mut a,e.base);vv(&mut a,e.tip);}for l in [k.legFL,k.legFR,k.legBL,k.legBR]{for p in [l.hip,l.knee,l.paw,l.foot,l.toe,l.dir,l.floor]{vv(&mut a,p)}a.extend([l.side as f64,l.front as u8 as f64]);}let r=k.F;a.extend([r.lift,r.kx,r.sq,r.cy,r.sy,r.cp,r.sp,r.cr,r.sr,r.px,r.py,r.pz,r.pivotY]);a}
fn write_data<W:Write>(o:&mut W,tag:&str,t:u32,len:usize,obytes:&[u8]){o.write_all(&(tag.len() as u32).to_le_bytes()).unwrap();o.write_all(tag.as_bytes()).unwrap();o.write_all(&t.to_le_bytes()).unwrap();o.write_all(&(len as u32).to_le_bytes()).unwrap();o.write_all(obytes).unwrap();}
fn wr<W:Write>(o:&mut W,tag:&str,v:&[f64]){write_data(o,tag,1,v.len(),&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>());}
fn wf<W:Write>(o:&mut W,tag:&str,v:&[f32]){write_data(o,tag,2,v.len(),&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>());}
fn wu<W:Write>(o:&mut W,tag:&str,v:&[u32]){write_data(o,tag,3,v.len(),&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>());}
fn main(){let a:Vec<String>=std::env::args().collect();assert_eq!(a.len(),7,"coat kind dir frame scale output");let c=a[1].parse::<usize>().unwrap();let k=a[2].parse::<usize>().unwrap();let d=a[3].parse::<u32>().unwrap();let f=a[4].parse::<u32>().unwrap();let scale=a[5].parse::<f64>().unwrap();let m=clip_index::META[k];assert!(c<12&&k<18&&d<m.dirs&&f<m.count&&scale>0.&&scale<=4.64);let mut e=rig_engine::RigEngine::new();let mut sink=draw_sink::DrawSink::new();let mut o=BufWriter::new(std::fs::File::create(&a[6]).unwrap());o.write_all(b"CCGOLD01").unwrap();for n in [c,k,d as usize,f as usize]{o.write_all(&(n as u32).to_le_bytes()).unwrap();}o.write_all(&scale.to_le_bytes()).unwrap();
 if k>=16{assert_eq!(c,0);sink.reset(300.,300.,2.*scale);yarn_draw::draw_yarn(&mut sink,f as i32,32,k==17)}else{let s=animals_gen::skin_at(c).unwrap();let h=animal_hooks::hooks_for_skin(s).unwrap();let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*d as f64/m.dirs as f64};let style=if s.family=="canine_upstream"{"retriever"}else{s.coat};let q=pose::make_frame_pose(m.key,f,m.count,yaw,Some(style));let kscale=2.*scale*if s.animalScale>0.{s.animalScale}else if s.spec.scale>0.{s.spec.scale}else{1.};e.setSpec(&s.spec,Some(h));sink.reset(300.,300.,kscale);e.draw(&mut sink,q,kscale);
 wr(&mut o,"pose.raw",&pose::pose_all_channels(&q));wr(&mut o,"skeleton",&sk(&e.sk));wr(&mut o,"grid",&[e.Z as f64,e.FA as f64,e.pA as f64,e.uq,e.mq,e.qV,kscale]);wr(&mut o,"surface.parts",&e.partOf[..e.Z].iter().map(|&v|v as f64).collect::<Vec<_>>());wr(&mut o,"surface.segs",&e.segs.iter().flat_map(|s|[s.part as f64,s.a as f64,s.b as f64,s.rim as f64]).collect::<Vec<_>>());
 macro_rules! outs{($($x:ident),*)=>{$(wr(&mut o,stringify!($x),&e.$x[..e.Z]);)*}}outs!(kA_,PA_,pq_,Uq_,Bq_,qsh_,xq_,wq_,lV_,RV_,eV_,MV_,M_,min_,Pq_,shX_,shZ_,shDA_,shN_,shY_,shS_);
 let mut proj=Vec::new();for i in 0..e.Z{for j in (0..48).step_by(if kscale>3.{1}else{2}){let u=i*48+j;proj.extend([e.vr[u],e.vg[u],e.vC[u]]);}}wr(&mut o,"surface.projected",&proj);let nn=e.FA*e.pA;wf(&mut o,"sdf.final",&e.xA[..nn]);wf(&mut o,"sdf.beforeSmooth",&e.eA[..nn]);for j in 0..9{if e.partUsed[j]{wf(&mut o,&format!("sdf.part{j}"),&e.fld[j][..nn]);}}
 let mut depths=Vec::new();for y in (-100..=40).step_by(10){for x in (-60..=60).step_by(10){depths.push(e.hq(x as f64,y as f64,0));}}wr(&mut o,"projected.depth",&depths);}
 wr(&mut o,"commands",&sink.buf);wr(&mut o,"images",&[sink.images.len() as f64]);for (i,img) in sink.images.iter().enumerate(){wr(&mut o,&format!("image.{i}.dimensions"),&[img.w as f64,img.h as f64]);wu(&mut o,&format!("image.{i}.pixels"),&img.pixels);}o.write_all(&0u32.to_le_bytes()).unwrap();o.flush().unwrap();}
