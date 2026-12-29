#[path="../src/render.rs"] mod render;
#[path="../src/cache.rs"] mod cache;
use std::time::{Instant,Duration};
fn main(){
 let t=Instant::now();let mut c=cache::FrameCache::new();c.set_baked(true);c.set_target(3,0.39);
 let id=render::sprite_id(3,render::Clip::Walk,0.6,0.3);
 let first=c.frame(id,0.39).unwrap();assert!(!first.pixels.is_empty());let mut old=-1;
 loop{let s=c.poll();if s.done/500!=old{println!("bake progress {}/{} state={}",s.done,s.total,s.state);old=s.done/500;}if s.state==2{assert_eq!(s.done,1698);break;}assert_ne!(s.state,3,"cache bake failed");assert!(t.elapsed()<Duration::from_secs(90));std::thread::sleep(Duration::from_millis(40));}
 c.clear();
 let mut count=0;let mut diff=0;let mut maxdiff=0u8;
 for i in render::frame_ids(3).into_iter().step_by(11){let a=c.frame(i,0.39).unwrap();let b=render::render(i,0.39).unwrap();assert_eq!((a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y));for (x,y) in a.pixels.iter().zip(&b.pixels){let d=x.abs_diff(*y);if d>0{diff+=1;maxdiff=maxdiff.max(d);}}count+=1;}
 println!("ready 1698/1698; sampled {} cached frames; differing bytes={} max channel difference={}; elapsed {:?}",count,diff,maxdiff,t.elapsed());
 assert_eq!(diff,0,"cached premultiplied BGRA differs");
}
