//! Exact motion state-machine port from libook/CatCursor-Windows
//! bd5ee05331306d9ee756cff795179d7a9453f1e2, src/pet.h,
//! src/animation_contract.h. MIT; inherited from ICLiuLi/CatCursor4Win.
use super::*;
use Clip::*;
const REST_DELAY:f64=5.;
const STOP_SWAY:f64=2.4;
const SIT_DOWN:f64=0.45;const SIT_SECONDS:f64=15.;const STAND_UP:f64=0.4;
const FIRST_SWAY:f64=2.5;const SECOND_SWAY:f64=9.1;const SWAY_SECONDS:f64=3.4;
const EAR_SECONDS:f64=0.6;const CIRCLE_SECONDS:f64=2.1;const LIE_SECONDS:f64=1.45;
const WAKE_SECONDS:f64=1.5;const SLOW_WAKE_SECONDS:f64=3.4;const STRETCH_HOLD:f64=0.6;
const FRONT_PEAK:f64=0.64;const FRONT_RELEASE:f64=0.80;
const REAR_PEAK:f64=0.42;const REAR_RELEASE:f64=0.62;const REAR_CLIP:f64=2.7;
const REAR_HOLD_AT:f64=REAR_PEAK*REAR_CLIP*1.5;
const REAR_RECOVER:f64=REAR_CLIP*1.5;
const REAR_SECONDS:f64=REAR_HOLD_AT+STRETCH_HOLD+(1.-REAR_RELEASE)*REAR_RECOVER;
const FAST_LAUNCH:f64=1.;const FOLLOW_STEP:f64=0.16;
const LYING_SECONDS:f64=20.;const DOZE_SECONDS:f64=1.1;const SLEEP_LOOP:f64=1.;const TURN_SECONDS:f64=2.1;
const FAST_CURSOR_SPEED:f64=200.;const FAST_CURSOR_DISTANCE:f64=360.;const SLOW_WAKE_SPEED:f64=150.;
const STOP_SPEED:f64=4.;const SLOW_WALK_SPEED:f64=30.;const WALK_SPEED:f64=90.;const RUN_SPEED:f64=265.;
const SILVER_SLOW_FRONT:f64=1.56;const SILVER_HOLD:f64=0.6;
const DEVON_EXIT_X:f64=10.6949;const DEVON_EXIT_Y:f64=18.47;const DEVON_APPROACH:f64=0.315222;

pub(super) fn supports(coat:u8)->bool{matches!(coat,0|1|12|13|14)}
fn is_breed(coat:u8)->bool{matches!(coat,12..=14)}
fn stable(clip:Clip)->bool{crate::clip_index::is_stable_gait(clip as u32)}
fn gesture(clip:Clip)->bool{crate::clip_index::is_gesture(clip as u32)}
fn push_or_prop(clip:Clip)->bool{matches!(clip,NkPushIdle|NkPushLastStep|NkPushSlowWalk|NkPushWalk|NkPushRun|Ball|BallFlip)}
fn ease(t:f64)->f64{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn turn_angle(from:f64,to:f64,progress:f64)->f64{wrap(from+wrap(to-from)*progress)}
fn rest_yaw()->f64{-PI/4.}
fn clip_by_kind(kind:u32)->Clip{Clip::from_kind(kind).expect("upstream registered kind")}
fn dur(coat:u8,clip:Clip)->f64{clip.meta_for(coat).map_or(0.,|c|c.nominal_seconds)}
fn board(coat:u8)->bool{coat==13}
fn sleep_count(coat:u8)->usize{if coat==13{2}else{3}}
fn board_approach(coat:u8)->f64{if board(coat){DEVON_APPROACH}else{0.25}}
fn sleep_clip(kind:u32,index:usize)->Clip{clip_by_kind(kind+index as u32)}
fn is_available(coat:u8,clip:Clip)->bool{clip.meta_for(coat).is_some()}
fn seated_sway(t:f64)->f64{let start=if t<SECOND_SWAY{FIRST_SWAY}else{SECOND_SWAY};((t-start)/SWAY_SECONDS).clamp(0.,1.)}

// Upstream uses mt19937 seeded from random_device. The production seed is obtained
// from Rust's OS-seeded RandomState; tests seed explicitly. The core engine is MT19937.
struct Mt19937{state:[u32;624],index:usize}
impl Mt19937{
 fn new(seed:u32)->Self{let mut state=[0u32;624];state[0]=seed;for i in 1..624{state[i]=1812433253u32.wrapping_mul(state[i-1]^(state[i-1]>>30)).wrapping_add(i as u32);}Self{state,index:624}}
 fn next(&mut self)->u32{if self.index>=624{for i in 0..624{let y=(self.state[i]&0x8000_0000)|(self.state[(i+1)%624]&0x7fff_ffff);self.state[i]=self.state[(i+397)%624]^(y>>1)^if y&1!=0{0x9908_b0df}else{0};}self.index=0;}let mut y=self.state[self.index];self.index+=1;y^=y>>11;y^=(y<<7)&0x9d2c_5680;y^=(y<<15)&0xefc6_0000;y^(y>>18)}
 fn unit(&mut self)->f64{let lo=self.next()as f64;let hi=self.next()as f64;((lo+hi*4294967296.)/18446744073709551616.).min(1.-f64::EPSILON/2.)}
 fn range(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.unit()}
 fn sleep_loops(&mut self)->u32{let cutoff=u32::MAX-u32::MAX%25;loop{let x=self.next();if x<cutoff{return 30+x%25}}}
}
impl Default for Mt19937{fn default()->Self{use std::hash::{BuildHasher,Hasher};let mut h=std::collections::hash_map::RandomState::new().build_hasher();h.write_u64(std::process::id()as u64);Self::new(h.finish()as u32)}}

#[derive(Clone,Copy,PartialEq,Eq)]enum BreedAction{None,RestLeadIn,Follow,SleepTurn,FrontStretch,Recover,RearStretch,RearHold,RearRecover,Jump}
pub(super) struct RestState{
 pub(super) push_speed:f64,pub(super) push_phase:f64,
 travel_speed:f64,stopped_at:f64,follow_after:f64,wake_cursor_speed:f64,wake_sample_time:f64,wake_progress:f64,wake_frame_time:f64,wake_hold_until:f64,
 rejoining:bool,slow_wake_follow:bool,fast_wake_launch:bool,
 rest_start:f64,rest_x:f64,rest_y:f64,rest_angle:f64,approach_yaw:f64,approach_seconds:f64,
 walk_home:bool,sleeping:bool,seated:bool,lying_down:bool,rest_progress:f64,sleep_roll:f64,sleep_pose_start:f64,rest_still_until:f64,
 rest_clip:Option<Clip>,rise_lead_in:Option<Clip>,rise_progress:f64,rise_lead_seconds:f64,rise_lead_from:f64,rise_lead_to:f64,
 sleep_loops:u32,sleeping_on_back:bool,first_ear_flick:f64,ear_pause:f64,first_ear_left:bool,random:Mt19937,
 last_turn:f64,direction:i32,turns:u32,breed_action:BreedAction,breed_sleep_index:usize,breed_lead_from:f64,breed_lead_to:f64,
 breed_follow_clip:Option<Clip>,breed_follow_seconds:f64,jump_to_slow:bool,step_into_follow:bool,immediate_board_follow:bool,
 wake_cursor:(i32,i32),prepared_at:Option<f64>,accepted_pointer:Option<(i32,i32)>,prepared_pointer:(i32,i32),landing_pending:bool,landing_presented:bool,pending_stop:bool,last_action_time:f64
}
impl Default for RestState{fn default()->Self{Self{push_speed:0.,push_phase:0.,travel_speed:0.,stopped_at:-1.,follow_after:-10.,wake_cursor_speed:0.,wake_sample_time:-1.,wake_progress:0.,wake_frame_time:0.,wake_hold_until:0.,rejoining:false,slow_wake_follow:false,fast_wake_launch:false,rest_start:-1.,rest_x:0.,rest_y:0.,rest_angle:rest_yaw(),approach_yaw:rest_yaw(),approach_seconds:0.,walk_home:false,sleeping:false,seated:false,lying_down:false,rest_progress:0.,sleep_roll:0.,sleep_pose_start:-1.,rest_still_until:-1.,rest_clip:None,rise_lead_in:None,rise_progress:0.,rise_lead_seconds:0.,rise_lead_from:0.,rise_lead_to:0.,sleep_loops:0,sleeping_on_back:false,first_ear_flick:0.,ear_pause:0.,first_ear_left:false,random:Mt19937::default(),last_turn:-10.,direction:0,turns:0,breed_action:BreedAction::None,breed_sleep_index:0,breed_lead_from:0.,breed_lead_to:0.,breed_follow_clip:None,breed_follow_seconds:0.,jump_to_slow:false,step_into_follow:false,immediate_board_follow:false,wake_cursor:(0,0),prepared_at:None,accepted_pointer:None,prepared_pointer:(0,0),landing_pending:false,landing_presented:false,pending_stop:false,last_action_time:-10.}}}

pub(super) struct GaitMix{pose:[f64;70],mixing:bool,until:f64,last_id:Option<u32>,last_kind:Option<Clip>}
impl Default for GaitMix{fn default()->Self{Self{pose:[0.;70],mixing:false,until:-1.,last_id:None,last_kind:None}}}
impl GaitMix{
 pub(super) fn present<F:MotionFrames>(&mut self,clip:Clip,id:u32,interactive:bool,scale:f64,t:f64,dt:f64,supply:&mut F)->Result<(Rc<Frame>,bool),String>{
  // Avoid fetching the target bitmap if the successfully mixed pose is
  // shown instead. Ordinary lookup still precedes native session release.
  let ordinary=|supply:&mut F|->Result<(Rc<Frame>,bool),String>{let target=supply.frame(id,scale)?;supply.end_transition();Ok((target,false))};
  if interactive||!stable(clip){self.mixing=false;self.until=-1.;self.last_kind=if interactive{None}else{Some(clip)};self.last_id=Some(id);return ordinary(supply);}
  if self.last_kind!=Some(clip){
   if self.last_kind.is_some_and(stable)&&!self.mixing{if let Some(prev)=self.last_id{if let Ok(pose)=supply.gait_pose(prev,scale){self.pose=pose;self.mixing=true;}}}
   self.last_kind=Some(clip);if self.mixing{self.until=self.until.max(t+0.12f64.max(5.*0.035));}
  }
  if !self.mixing{self.last_id=Some(id);return ordinary(supply);}
  let Ok(pose)=supply.gait_pose(id,scale)else{self.mixing=false;self.until=-1.;self.last_id=Some(id);return ordinary(supply)};
  let step=if dt>0.{dt}else{1./60.};let alpha=(1.-(-step/0.035).exp()).max(0.);
  crate::clip_index::advance_gait_pose(&mut self.pose,&pose,alpha);self.last_id=Some(id);
  if t>=self.until{self.mixing=false;self.until=-1.;return ordinary(supply);}
  match supply.smoothed_frame(id,&self.pose,scale){Ok(f)=>Ok((f,true)),Err(_)=>{self.mixing=false;self.until=-1.;ordinary(supply)}}
 }

 // Frozen v1.0.0 eager path used only by the actual native comparison.
 #[cfg(test)]
 pub(super) fn present_eager_v100<F:MotionFrames>(&mut self,clip:Clip,id:u32,target:Rc<Frame>,interactive:bool,scale:f64,t:f64,dt:f64,supply:&mut F)->(Rc<Frame>,bool){
  if interactive||!stable(clip){self.mixing=false;self.until=-1.;self.last_kind=if interactive{None}else{Some(clip)};self.last_id=Some(id);supply.end_transition();return(target,false);}
  if self.last_kind!=Some(clip){
   if self.last_kind.is_some_and(stable)&&!self.mixing{if let Some(prev)=self.last_id{if let Ok(pose)=supply.gait_pose(prev,scale){self.pose=pose;self.mixing=true;}}}
   self.last_kind=Some(clip);if self.mixing{self.until=self.until.max(t+0.12f64.max(5.*0.035));}
  }
  if !self.mixing{self.last_id=Some(id);supply.end_transition();return(target,false);}
  let Ok(pose)=supply.gait_pose(id,scale)else{self.mixing=false;self.until=-1.;self.last_id=Some(id);supply.end_transition();return(target,false)};
  let step=if dt>0.{dt}else{1./60.};let alpha=(1.-(-step/0.035).exp()).max(0.);
  crate::clip_index::advance_gait_pose(&mut self.pose,&pose,alpha);self.last_id=Some(id);
  if t>=self.until{self.mixing=false;self.until=-1.;supply.end_transition();return(target,false);}
  match supply.smoothed_frame(id,&self.pose,scale){Ok(f)=>(f,true),Err(_)=>{self.mixing=false;self.until=-1.;supply.end_transition();(target,false)}}
 }
}
impl Motion{
 pub(super) fn state_rejoining(&self)->bool{self.state.rejoining}
  pub(super) fn mix_mixing(&self)->bool{self.mix.mixing}
  pub(super) fn fun_base_ready(&self,_action:crate::fun_pose::Action)->bool{self.mix.last_kind==Some(NkIdle)}
  pub(super) fn last_fun_base(&self)->Option<u32>{self.mix.last_id}
  pub(crate) fn rest_observed(&self)->bool{self.state.seated||self.state.lying_down||self.state.rest_start>=0.||self.state.sleeping}
 /// Settled animated rest is distinct from the legacy suspended scheduler.
 /// Matches upstream pet.sleeping; breathing/turn frames continue to render.
 pub(crate) fn deep_sleep(&self)->bool{supports(self.coat)&&self.state.sleeping}
 pub(super) fn clear_orbit_turns(&mut self){self.state.turns=0;self.state.last_turn=-10.;}
 pub(super) fn display_position(&mut self,clip:Clip,frame:&Frame,interactive:bool,screen:Screen,p:(f64,f64),scale:f64)->(f64,f64){
  let a=(self.x,self.y);if interactive||gesture(clip)||push_or_prop(clip)||(self.enhanced&&self.orbit_recovery.active()){return a;}
  let radius=12.*self.pointer_dpi(screen)+0.5;let min_top=self.display_fence(screen);
  if stable(clip){self.envelope.update(self.coat,scale);if self.enhanced&&!self.crossing{if let Some(q)=self.envelope.place_bounded(p,a,radius,min_top,screen,self.placement_side){self.placement_side=Some(q.side);return q.anchor;}}else if let Some(q)=self.envelope.place(p,a,radius,min_top){return q;}}
  self.display_exact_frame(frame,screen,p,false)
 }
 // Fixed lateral wall contact, verified against actual native crop and
 // the real hotspot. Only the optional action may use this path.
 pub(super) fn safe_wall_goal(&self,frame:&Frame,x:f64,origin:(f64,f64),p:(f64,f64),screen:Screen)->Option<(f64,f64)>{
  let f=gait_envelope::Footprint::from_frame(frame.x,frame.y,frame.width,frame.height)?;
  let (edge,top)=frame.placement_geometry();let radius=12.*self.pointer_dpi(screen)+0.5;let top_limit=(screen.top as f64+44.*self.dpi-f64::from(top)).max(screen.top as f64-f.top).ceil();let bottom_limit=(screen.bottom as f64-f.bottom).floor();
  let xr=x.round();
  if xr+f.left<screen.left as f64||xr+f.right>screen.right as f64||top_limit>bottom_limit{return None;}
  let ys=[origin.1.clamp(top_limit,bottom_limit),(p.1-radius-f.bottom-2.).floor().clamp(top_limit,bottom_limit),(p.1+radius-f.top+2.).ceil().clamp(top_limit,bottom_limit)];
  let mut best=None;let mut cost=f64::INFINITY;
  for y in ys{let yr=y.round();let nearest=edge.iter().map(|&(u,v)|(xr+f64::from(u)-p.0).hypot(yr+f64::from(v)-p.1)).fold(f64::INFINITY,f64::min);
   let dx=(xr+f.left-p.0).max(p.0-xr-f.right).max(0.);let dy=(yr+f.top-p.1).max(p.1-yr-f.bottom).max(0.);
   let dist=(x-origin.0).hypot(y-origin.1);
   if nearest.is_finite()&&nearest>=radius+0.75&&dx.hypot(dy)>=radius+0.75&&dist<=160.*self.dpi&&dist<cost{best=Some((x,y));cost=dist;}
  }
  best
 }
 fn safe_fun_display(&mut self,frame:&Frame,screen:Screen,p:(f64,f64),t:f64)->Option<(f64,f64)>{
  let fun=self.fun?;let radius=12.*self.pointer_dpi(screen)+0.5;let min_top=self.display_fence(screen);let a=(self.x,self.y);
  let f=gait_envelope::Footprint::from_frame(frame.x,frame.y,frame.width,frame.height)?;
  let(edge,top)=frame.placement_geometry();let legacy=render::place(frame,p,a,radius,min_top);
  let q=gait_envelope::resolve_bounded(edge,f,f64::from(top),p,legacy,radius,min_top,screen,self.placement_side);
  let progress=(t-fun.start)/fun.action.duration();
  if let Some(path)=fun.trajectory{
   let expected=path.path_at(progress).draw_anchor_px;
   // Foot plants are locked to exact ROUNDED native origin. Never correct
   // a custom world path behind the solver's back; reject the frame.
   if !q.fully_visible||(q.anchor.0.round(),q.anchor.1.round())!=expected{return None;}
   self.placement_side=Some(q.side);return Some(a);
  }
  let wall_contact=fun.wall_side!=0&&progress>=crate::fun_pose::wall_pose::APPROACH_END;
  if wall_contact{
   // No compensating subpixel or integer slide behind a planted paw.
   // If safety would require moving the floor or wall, cancel instead.
   if !q.fully_visible||(q.anchor.0.round(),q.anchor.1.round())!=(a.0.round(),a.1.round()){return None;}
   self.placement_side=Some(q.side);return Some(a);
  }
  if !q.fully_visible||(q.anchor.0-a.0).hypot(q.anchor.1-a.1)>8.*self.dpi{return None;}
  self.placement_side=Some(q.side);Some(q.anchor)
 }
 fn display_exact_frame(&mut self,frame:&Frame,screen:Screen,p:(f64,f64),force_bounded:bool)->(f64,f64){
  let a=(self.x,self.y);let radius=12.*self.pointer_dpi(screen)+0.5;let min_top=self.display_fence(screen);
  let legacy=render::place(frame,p,a,radius,min_top);if !force_bounded&&(!self.enhanced||self.crossing){return legacy;}
   let (edge,top)=frame.placement_geometry();let Some(footprint)=gait_envelope::Footprint::from_frame(frame.x,frame.y,frame.width,frame.height)else{return legacy};
   let placement=gait_envelope::resolve_bounded(edge,footprint,f64::from(top),p,legacy,radius,min_top,screen,self.placement_side);self.placement_side=Some(placement.side);placement.anchor
 }
 pub(super) fn reset_rest(&mut self,t:f64){
  let r=&mut self.state;
  // Preserve random engine, last direction, turns and configured options exactly across coats.
  r.sleeping=false;r.seated=false;r.lying_down=false;r.rejoining=false;r.slow_wake_follow=false;r.fast_wake_launch=false;r.step_into_follow=false;
  r.breed_action=BreedAction::None;r.breed_sleep_index=0;r.breed_lead_from=0.;r.breed_lead_to=0.;
  r.rest_start=-1.;r.stopped_at=-1.;r.rest_progress=0.;r.sleep_roll=0.;r.sleep_pose_start=-1.;r.travel_speed=0.;r.push_speed=0.;r.push_phase=0.;
  r.wake_cursor_speed=0.;r.wake_sample_time=-1.;r.wake_progress=0.;r.wake_frame_time=t;r.wake_hold_until=0.;
  r.rest_clip=None;r.rise_lead_in=None;r.breed_follow_clip=None;r.last_action_time=-10.;r.prepared_at=None;r.accepted_pointer=None;r.landing_pending=false;r.landing_presented=false;r.pending_stop=false;
  self.action=None;self.last_move=t;self.vx=0.;self.vy=0.;self.released=-10.;self.wake=-10.;self.wake_full=false;self.rest_anchor=None;self.pointer_samples=0;self.screen=None;
 }
 pub(crate) fn confirm_presented(&mut self){
  if let Some(anchor)=self.pending_display.take(){self.last_display=Some(anchor);}
  if self.state.landing_pending{self.state.landing_presented=true;}
  if let Some(fun)=&mut self.fun{if let Some(sample)=fun.pending_path.take(){fun.confirmed_path=Some(sample);if sample.progress>=1.{fun.terminal_confirmed=true;}}}
 }
  pub(super) fn holds_position(&self,t:f64)->bool{self.state.rejoining&&(t<self.state.follow_after||self.state.landing_pending&&!self.state.landing_presented)}
 fn tracks_during(&self,clip:Clip)->bool{clip==NkRoll||(clip==NkSpinFall&&self.tight.enabled&&self.tight.dizzy)}
 fn skip_rest_recovery(&self)->bool{
   let r=&self.state;if r.sleeping{return self.tight.enabled&&self.tight.wake}if r.seated{return self.tight.enabled&&self.tight.sit}r.lying_down&&self.tight.enabled&&self.tight.prone
 }
 fn finish_recovery(&mut self){let r=&mut self.state;r.rejoining=false;r.slow_wake_follow=false;r.fast_wake_launch=false;r.step_into_follow=false;r.breed_action=BreedAction::None;r.landing_pending=false;r.landing_presented=false;}
 fn resume_tracking(&mut self,t:f64){self.continuity=true;self.finish_recovery();let r=&mut self.state;r.sleeping=false;r.seated=false;r.lying_down=false;r.rest_clip=None;r.rest_start=-1.;r.stopped_at=-1.;r.last_action_time=-10.;self.action=None;self.last_move=t;}
 fn start_sleep_pose(&mut self,t:f64){self.state.sleep_pose_start=t;self.state.sleep_loops=self.state.random.sleep_loops();}
 fn set_action(&mut self,clip:Clip,t:f64,duration:f64){self.state.last_action_time=t;self.action=Some(Action{clip,start:t,duration});}
 fn breed_set_action(&mut self,kind:BreedAction,clip:Clip,t:f64,seconds:f64){self.state.breed_action=kind;self.state.follow_after=t+seconds;self.set_action(clip,t,seconds);}
 fn start_breed_wake(&mut self,t:f64){let i=self.state.breed_sleep_index;self.state.wake_progress=0.;self.state.wake_frame_time=t;self.state.wake_hold_until=0.;self.breed_set_action(BreedAction::FrontStretch,sleep_clip(56,i),t,SILVER_SLOW_FRONT);}
 fn start_board_exit(&mut self,t:f64,slow:bool){let quick=self.tight.enabled&&self.tight.board;self.state.jump_to_slow=slow&&!quick;self.state.immediate_board_follow|=quick;self.breed_set_action(BreedAction::Jump,NkJumpAfterWake,t,dur(self.coat,NkJumpAfterWake)*if quick{0.5}else{1.});}
 fn interrupt_breed_rest(&mut self,t:f64){
  let skip_recovery=self.skip_rest_recovery();let r=&self.state;let on_board=board(self.coat)&&!r.seated&&(r.rest_clip!=Some(NkLieDown)||r.rest_progress>=board_approach(self.coat));
  if skip_recovery&&!on_board{self.resume_tracking(t);return;}
  let quick=on_board&&self.tight.enabled&&self.tight.board;
  let r=&mut self.state;r.immediate_board_follow=on_board&&(skip_recovery||quick);r.rejoining=true;r.slow_wake_follow=false;r.fast_wake_launch=false;self.last_move=t;r.rest_start=-1.;r.stopped_at=-1.;r.travel_speed=0.;r.wake_cursor_speed=0.;r.wake_sample_time=-1.;
  let clip=r.rest_clip.expect("breed rest clip");let progress=r.rest_progress;
  if r.sleeping{
   // A sleeping Devon cannot start the standing jump directly.
    if clip==sleep_clip(53,r.breed_sleep_index){self.state.breed_lead_from=progress;self.breed_set_action(BreedAction::SleepTurn,clip,t,(1.-progress)*dur(self.coat,clip));}
   else{self.start_breed_wake(t);}
  }else{
   let mut from_sit=r.seated;let mut from_chin=is_available(self.coat,NkChinDown)&&clip==NkChinDown;let mut lead=0.;
   match clip{
    NkSitDown=>{r.breed_lead_from=progress;r.breed_lead_to=1.;lead=(1.-progress)*dur(self.coat,NkSitDown);}
    NkSit=>{r.breed_lead_from=progress;r.breed_lead_to=progress.round();lead=0.48*(r.breed_lead_to-progress).abs();}
    NkLieDown=>{r.breed_lead_from=progress;from_sit=progress<board_approach(self.coat);r.breed_lead_to=if from_sit{0.}else{1.};lead=(r.breed_lead_to-progress).abs()*if board(self.coat){dur(self.coat,NkLieDown)}else{0.65};}
    NkLowerChin if is_available(self.coat,NkLowerChin)=>{r.breed_lead_from=progress;from_chin=progress>=0.5;r.breed_lead_to=if from_chin{1.}else{0.};lead=(r.breed_lead_to-progress).abs()*0.55;}
    NkDoze=>{from_chin=is_available(self.coat,NkChinDown);r.breed_lead_from=progress;r.breed_lead_to=0.;lead=progress*0.3;}
    NkLookLeft|NkLookRight if is_available(self.coat,NkLookLeft)=>{r.breed_lead_from=progress;r.breed_lead_to=progress.round();lead=(r.breed_lead_to-progress).abs()*0.52;}
    _=>{}
   }
   let next=if from_sit{NkFollowFromSit}else if from_chin{NkFollowFromChinDown}else{NkFollowFromProne};
   r.breed_follow_clip=Some(next);r.breed_follow_seconds=dur(self.coat,next);if quick{lead*=0.5;r.breed_follow_seconds*=0.5;}
   let seconds=r.breed_follow_seconds;
   if lead>0.{self.breed_set_action(BreedAction::RestLeadIn,clip,t,lead)}else{self.breed_set_action(BreedAction::Follow,next,t,seconds)}
  }
  let r=&mut self.state;r.sleeping=false;r.seated=false;r.lying_down=false;
 }
 fn measure_wake_cursor(&mut self,p:(i32,i32),t:f64){let r=&mut self.state;if r.wake_sample_time>=0.&&t>r.wake_sample_time{let dt=t-r.wake_sample_time;let speed=(p.0 as f64-r.wake_cursor.0 as f64).hypot(p.1 as f64-r.wake_cursor.1 as f64)/(self.dpi*dt);r.wake_cursor_speed+=(speed-r.wake_cursor_speed)*(1.-(-dt/0.12).exp());}r.wake_sample_time=t;r.wake_cursor=p;}
 fn resume_breed_pursuit(&mut self,t:f64,slow:bool,connect_step:bool){self.continuity=true;let r=&mut self.state;r.slow_wake_follow=slow;r.fast_wake_launch=!slow;r.step_into_follow=connect_step;if connect_step{self.phase=0.25;}r.breed_action=BreedAction::None;r.immediate_board_follow=false;self.action=None;r.follow_after=t;r.landing_pending=false;r.landing_presented=false;}
 fn land_off_board(&mut self,size:u16){let s=self.dpi*f64::from(size)/100.;self.x+=DEVON_EXIT_X*s;self.y+=DEVON_EXIT_Y*s;self.angle=rest_yaw();self.follow_velocity=(0.,0.);self.continuity=true;}
  fn board_landing_ready(&mut self)->bool{if !self.state.landing_presented{self.state.landing_pending=true;false}else{self.state.landing_pending=false;self.state.landing_presented=false;true}}
 fn sample_breed_wake(&mut self,p:(i32,i32),t:f64,size:u16){
  if !self.state.rejoining{return;}self.measure_wake_cursor(p,t);
  let fast=self.state.immediate_board_follow||(p.0 as f64-self.x).hypot(p.1 as f64-self.y)>=FAST_CURSOR_DISTANCE*self.dpi||self.state.wake_cursor_speed>1.25*SLOW_WAKE_SPEED;
  let i=self.state.breed_sleep_index;
  let fast_front=dur(self.coat,NkWake0);let fast_front=if fast_front>0.{fast_front}else{1.08};
  let due=t>=self.state.follow_after;
  match self.state.breed_action{
   BreedAction::RestLeadIn=>{if due{self.breed_set_action(BreedAction::Follow,self.state.breed_follow_clip.expect("breed follow clip"),t,self.state.breed_follow_seconds);}}
   BreedAction::SleepTurn=>{if due{self.state.breed_sleep_index=(i+1)%sleep_count(self.coat);self.start_breed_wake(t);}}
   BreedAction::FrontStretch=>{
    let seconds=if fast{fast_front}else{SILVER_SLOW_FRONT};let quick=self.state.immediate_board_follow;let seconds=seconds*if quick{0.5}else{1.};let hold=if quick{0.}else{SILVER_HOLD};let r=&mut self.state;
    if r.wake_progress<1.{let reached_at=r.wake_frame_time+(1.-r.wake_progress)*seconds;if t<reached_at{r.wake_progress+=(t-r.wake_frame_time)/seconds;r.follow_after=reached_at+hold;}else{r.wake_progress=1.;r.wake_hold_until=reached_at+hold;r.follow_after=r.wake_hold_until;}r.wake_frame_time=t;}
    if r.wake_progress>=1.&&t>=r.wake_hold_until{let (action,clip)=if fast{(BreedAction::Recover,sleep_clip(59,i))}else{(BreedAction::RearStretch,sleep_clip(62,i))};self.breed_set_action(action,clip,t,dur(self.coat,clip)*if quick{0.5}else{1.});}
   }
   BreedAction::Follow|BreedAction::Recover|BreedAction::RearRecover=>{
    if due{let from_follow=self.state.breed_action==BreedAction::Follow;let slow=self.state.breed_action==BreedAction::RearRecover&&!fast;
     if !from_follow&&board(self.coat){self.start_board_exit(t,slow);}
     else{if from_follow&&board(self.coat)&&self.action.is_some_and(|a|a.clip==NkFollowFromProne){if !self.board_landing_ready(){return;}self.land_off_board(size);}
     self.resume_breed_pursuit(t,slow,from_follow&&!fast);}
    }
   }
   BreedAction::RearStretch=>{if due{self.breed_set_action(BreedAction::RearHold,sleep_clip(62,i),t,SILVER_HOLD);}}
   BreedAction::RearHold=>{if due{let clip=sleep_clip(65,i);self.breed_set_action(BreedAction::RearRecover,clip,t,dur(self.coat,clip));}}
   BreedAction::Jump=>{if fast{self.state.jump_to_slow=false;}if due&&self.board_landing_ready(){self.land_off_board(size);let slow=self.state.jump_to_slow;self.resume_breed_pursuit(t,slow,true);}}
   BreedAction::None=>{if self.state.slow_wake_follow&&fast{self.state.slow_wake_follow=false;self.state.fast_wake_launch=true;self.state.follow_after=t;self.continuity=true;}}
  }
 }
 pub(super) fn play_rest(&mut self,mut clip:Clip,mut seconds:f64,t:f64){
  if clip==Roll{clip=NkRoll;}else if clip==SpinFall{clip=NkSpinFall;}
  if self.holds_position(t){return;}
  if is_breed(self.coat)&&self.state.rest_clip.is_some()&&(self.state.seated||self.state.lying_down||self.state.sleeping){self.interrupt_breed_rest(t);return;}
  if self.skip_rest_recovery(){self.resume_tracking(t);return;}
  let r=&mut self.state;
  if r.sleeping{if r.sleep_roll>0.&&r.sleep_roll<1.{clip=NkSleepTurn;seconds=0.9*r.sleep_roll.min(1.-r.sleep_roll);}else{clip=if r.sleep_roll==1.{NkWakeFromBack}else{NkWake};seconds=WAKE_SECONDS;}
   r.sleeping=false;r.wake_cursor_speed=0.;r.wake_sample_time=-1.;r.wake_progress=0.;r.wake_frame_time=t;r.wake_hold_until=0.;
  }else if r.seated||r.lying_down{
   r.rise_lead_in=r.rest_clip;r.rise_lead_from=r.rest_progress;r.rise_lead_to=0.;r.rise_lead_seconds=0.;r.rise_progress=1.;
   if r.seated{if r.rest_clip==Some(NkSitDown){r.rise_progress=r.rest_progress;}else{r.rise_lead_to=r.rest_progress.round();r.rise_lead_seconds=0.48*(r.rise_lead_to-r.rest_progress).abs();}clip=NkSitDown;}
   else if r.rest_clip==Some(NkLieDown){r.rise_progress=r.rest_progress;}
   else if r.rest_clip==Some(NkDoze){r.rise_lead_seconds=0.25*r.rest_progress;}
   else{r.rise_lead_to=(r.rest_progress*2.).round()*0.5;r.rise_lead_seconds=EAR_SECONDS*(r.rise_lead_to-r.rest_progress).abs();}
   if !r.seated{clip=NkLieDown;}seconds=r.rise_lead_seconds+if r.seated{STAND_UP}else{0.5}*r.rise_progress.max(0.05);
   r.seated=false;r.lying_down=false;
  }
  self.last_move=t;r.rest_start=-1.;r.breed_action=BreedAction::None;r.stopped_at=-1.;self.set_action(clip,t,seconds);
  if self.tracks_during(clip){self.finish_recovery();return;}
  let resume_after=matches!(clip,NkSpinFall|NkLieDown|NkSitDown);
  if resume_after||matches!(clip,NkWake|NkWakeFromBack|NkSleepTurn){let r=&mut self.state;r.follow_after=t+seconds;r.rejoining=true;r.slow_wake_follow=false;r.fast_wake_launch=resume_after;r.travel_speed=0.;if let Some(meta)=clip.meta_for(self.coat){if meta.dirs>1{let step=TAU/meta.dirs as f64;self.angle=(self.angle/step).round()*step;}}}
 }
 fn rise_frame(&self,t:f64,mut clip:Clip,mut progress:f64)->(Clip,f64){
  let r=&self.state;let Some(a)=self.action else{return(clip,progress)};let elapsed=t-a.start;
  if elapsed<r.rise_lead_seconds{clip=r.rise_lead_in.unwrap_or(clip);progress=r.rise_lead_from+(r.rise_lead_to-r.rise_lead_from)*elapsed/r.rise_lead_seconds;}
  else{progress=r.rise_progress*(1.-(elapsed-r.rise_lead_seconds)/(a.duration-r.rise_lead_seconds));}(clip,progress)
 }
 fn advance_front_stretch(&mut self,t:f64,seconds:f64){let r=&mut self.state;
  if r.wake_progress<FRONT_PEAK{let reached_at=r.wake_frame_time+(FRONT_PEAK-r.wake_progress)*seconds;if t<reached_at{r.wake_progress+=(t-r.wake_frame_time).max(0.)/seconds;r.follow_after=reached_at+STRETCH_HOLD+(1.-FRONT_RELEASE)*seconds;r.wake_frame_time=t;return;}r.wake_progress=FRONT_PEAK;r.wake_hold_until=reached_at+STRETCH_HOLD;}
  if t>=r.wake_hold_until{let resume=r.wake_frame_time.max(r.wake_hold_until);r.wake_progress=(r.wake_progress.max(FRONT_RELEASE)+(t-resume)/seconds).min(1.);}
  r.follow_after=t.max(r.wake_hold_until)+(1.-r.wake_progress.max(FRONT_RELEASE))*seconds;r.wake_frame_time=t;
 }
 fn rear_stretch_progress(elapsed:f64)->f64{if elapsed<REAR_HOLD_AT{return REAR_PEAK*elapsed/REAR_HOLD_AT;}let after=elapsed-REAR_HOLD_AT-STRETCH_HOLD;if after<0.{return REAR_PEAK;}(REAR_RELEASE+after/REAR_RECOVER).min(1.)}
 fn sample_wake_cursor(&mut self,p:(i32,i32),t:f64,size:u16){
  if is_breed(self.coat)&&(self.state.breed_action!=BreedAction::None||self.state.slow_wake_follow){self.sample_breed_wake(p,t,size);return;}
  let stretching=self.action.is_some_and(|a|matches!(a.clip,NkWake|NkWakeFromBack));let rolling=self.action.is_some_and(|a|a.clip==NkSleepTurn);
  if !self.state.rejoining||(!stretching&&!rolling&&!self.state.slow_wake_follow){return;}
  self.measure_wake_cursor(p,t);let far=(p.0 as f64-self.x).hypot(p.1 as f64-self.y)>=FAST_CURSOR_DISTANCE*self.dpi;
  if rolling{if t>=self.state.follow_after{let clip=if self.state.sleep_roll>0.5{NkWakeFromBack}else{NkWake};self.state.wake_frame_time=t;let duration=if far||self.state.wake_cursor_speed>=FAST_CURSOR_SPEED{WAKE_SECONDS}else{SLOW_WAKE_SECONDS};self.set_action(clip,t,duration);self.advance_front_stretch(t,duration);}return;}
  let fast=far||if stretching{self.state.wake_cursor_speed>=FAST_CURSOR_SPEED}else{self.state.wake_cursor_speed>1.25*SLOW_WAKE_SPEED};
  if stretching{let duration=if fast{WAKE_SECONDS}else{SLOW_WAKE_SECONDS};if let Some(a)=&mut self.action{a.duration=duration;}self.advance_front_stretch(t,duration);if self.state.wake_progress<1.{return;}
   if !fast{self.set_action(NkWakeRearStretch,t,REAR_SECONDS);self.state.follow_after=t+REAR_SECONDS;self.state.slow_wake_follow=true;}else{self.action=None;self.state.fast_wake_launch=true;}
  }else if t>=self.state.follow_after&&fast{self.state.slow_wake_follow=false;self.state.fast_wake_launch=true;self.state.follow_after=t;self.continuity=true;}
 }
 fn gait(speed:f64,pushing:bool)->Clip{if speed>RUN_SPEED{if pushing{NkPushRun}else{Run}}else if speed>WALK_SPEED{if pushing{NkPushWalk}else{Walk}}else if speed>SLOW_WALK_SPEED{if pushing{NkPushSlowWalk}else{NkSlowWalk}}else if speed>STOP_SPEED{if pushing{NkPushLastStep}else{NkLastStep}}else if pushing{NkPushIdle}else{NkIdle}}
 fn bound(screen:Screen,x:f64,y:f64,s:f64)->(f64,f64){let w=(screen.right-screen.left)as f64;let h=(screen.bottom-screen.top)as f64;let xmargin=(32.*s).min(w/2.);let top=(80.*s).min(h/2.);let bottom=(12.*s).min(h/2.);(bounded(x,screen.left as f64+xmargin,screen.right as f64-xmargin),bounded(y,screen.top as f64+top,screen.bottom as f64-bottom))}
 fn rest_home(&self,p:(i32,i32),s:f64,screen:Screen)->(f64,f64){
  let on_board=board(self.coat);let clearance=12.*self.dpi+4.;let(px,py)=(p.0 as f64,p.1 as f64);
  let above=py-22.*s-clearance;let right=px+55.*s+clearance;let left=px-90.*s-clearance;
  let w=(screen.right-screen.left)as f64;let h=(screen.bottom-screen.top)as f64;let top=screen.top as f64+(80.*s).min(h/2.);
  let minx=screen.left as f64+(32.*s).min(w/2.);let maxx=screen.right as f64-(32.*s).min(w/2.);
  if self.tight.enabled&&self.tight.rest&&!on_board{
   let (x,y)=if self.state.rest_start>=0.{(self.state.rest_x,self.state.rest_y)}else{(self.x,self.y)};let (x,y)=Self::bound(screen,x,y,s);
   if y<=above||x>=right||x<=left{return(x,y);}
   let mut best=f64::INFINITY;let mut clear=(x,y);let mut consider=|nx:f64,ny:f64|{let dist=(nx-x).hypot(ny-y);if dist<best{best=dist;clear=(nx,ny);}};
   if above>=top{consider(x,above);}if right<=maxx{consider(right,y);}if left>=minx{consider(left,y);}if best.is_finite(){return clear;}
  }
  let(mut x,mut y)=(px-36.*s*rest_yaw().sin(),py-36.*s*0.42*rest_yaw().cos());
  if on_board{(x,y)=Self::bound(screen,x,y,s);x=x.min(screen.right as f64-(130.*s).min(w/2.));y=y.max(screen.top as f64+(204.5*s).min(h/2.));return(x,y);}
  x+=3f64.max(4.*s);y-=if self.coat==0{7f64.max(10.*s)}else{15f64.max(18.*s)};let preferred=(x,y);(x,y)=Self::bound(screen,x,y,s);if x>=preferred.0&&y<=preferred.1{return(x,y);}
  if above>=top{y=y.min(above);}else{x=if right<=maxx{x.max(right)}else{minx.max(left)};}(x,y)
 }
 pub(super) fn prepare_rest_screen(&mut self,p:(i32,i32),t:f64,size:u16){
  if self.state.prepared_at==Some(t){return;}self.state.prepared_at=Some(t);
  let anchor=self.state.accepted_pointer.unwrap_or(self.last);let settled=self.state.sleeping||self.state.seated||self.state.lying_down;
  // Only settled five-cat rest. Slow intentional motion accumulates from
  // this accepted anchor; never apply the dead zone to active following.
  let accepted=if settled&&!self.drag&&!self.crossing&&self.screen.is_some()&&(f64::from(p.0)-f64::from(anchor.0)).hypot(f64::from(p.1)-f64::from(anchor.1))<=2.*self.dpi{anchor}else{p};
  self.state.prepared_pointer=accepted;
  if self.screen.is_some()&&settled&&accepted!=anchor{let cue=self.play(NkWake,WAKE_SECONDS,t);self.state.pending_stop|=cue.stop_happy;}
  if self.state.rejoining&&self.action.is_some_and(|a|self.tracks_during(a.clip)){self.finish_recovery();}
  self.sample_wake_cursor(p,t,size);
 }
 fn view_rest_screen(&mut self,p:(i32,i32),t:f64,screen:Screen,size:u16){
  let initial=self.screen.is_none();let moved=self.screen!=Some(screen);let old_dpi=self.dpi;let dpi=screen.dpi.clamp(0.5,8.);self.crossing_velocity_scale(dpi);self.screen=Some(screen);self.dpi=dpi;
  if !initial&&moved{let ratio=old_dpi/dpi;self.state.travel_speed*=ratio;self.state.push_speed*=ratio;self.state.wake_cursor_speed*=ratio;}
  if initial{
   let s=self.dpi*f64::from(size)/100.;self.x=p.0 as f64+36.*s;self.y=p.1 as f64-10.*s;self.last=p;self.last_move=t;(self.x,self.y)=Self::bound(screen,self.x,self.y,s);
   let r=&mut self.state;r.sleeping=false;r.seated=false;r.lying_down=false;self.released=-10.;r.stopped_at=-1.;self.vx=0.;self.vy=0.;r.travel_speed=0.;r.push_speed=0.;
   if r.rejoining{r.rejoining=false;r.slow_wake_follow=false;r.fast_wake_launch=false;r.step_into_follow=false;if let Some(a)=&mut self.action{a.duration=0.;}}
   r.breed_action=BreedAction::None;r.rest_clip=None;r.accepted_pointer=Some(p);r.prepared_pointer=p;r.landing_pending=false;r.landing_presented=false;
   if initial||!self.action.is_some_and(|a|self.tracks_during(a.clip)&&t-a.start<a.duration){self.action=None;}
  }
  if moved&&!self.state.rejoining{self.state.rest_start=-1.;}
 }
}

impl Motion {
 fn schedule_seated_rest(&mut self,elapsed:f64,seated_at:f64){let seated_time=elapsed-seated_at;if seated_time<FIRST_SWAY{self.wait_rest(seated_at+FIRST_SWAY);}else if seated_time>=FIRST_SWAY+SWAY_SECONDS&&seated_time<SECOND_SWAY{self.wait_rest(seated_at+SECOND_SWAY);}else if seated_time>=SECOND_SWAY+SWAY_SECONDS{self.wait_rest(seated_at+SIT_SECONDS);}}
 fn wait_rest(&mut self,elapsed:f64){self.state.rest_still_until=self.state.rest_start+elapsed;}
 fn lie_down_end(&self)->f64{self.state.approach_seconds+SIT_DOWN+SIT_SECONDS+STAND_UP+CIRCLE_SECONDS+LIE_SECONDS}
 fn rest_breed(&mut self,t:f64,elapsed:f64)->(Clip,f64,f64){
  let coat=self.coat;let sit_down=dur(coat,NkSitDown);let seated_at=self.state.approach_seconds+sit_down;let lie_at=seated_at+SIT_SECONDS;
  let lie_seconds=dur(coat,NkLieDown);let prone_at=lie_at+lie_seconds;let chin_at=prone_at+LYING_SECONDS/2.;let doze_at=prone_at+LYING_SECONDS;
  let mut hz=30.;
  if elapsed<seated_at{return(NkSitDown,(elapsed-self.state.approach_seconds)/sit_down,hz);}
  if elapsed<lie_at{let progress=seated_sway(elapsed-seated_at);self.schedule_seated_rest(elapsed,seated_at);if progress==0.||progress==1.{hz=10.;}return(NkSit,progress,hz);}
  if elapsed<prone_at{return(NkLieDown,(elapsed-lie_at)/lie_seconds,hz);}
  if elapsed<doze_at{
   let mut clip=NkProne;let mut progress=0.;hz=10.;self.wait_rest(doze_at);
   if is_available(coat,NkLowerChin){
    let chin_seconds=dur(coat,NkLowerChin);
    if elapsed<chin_at{self.wait_rest(chin_at);}else if elapsed<chin_at+chin_seconds{clip=NkLowerChin;progress=(elapsed-chin_at)/chin_seconds;hz=30.;self.state.rest_still_until=-1.;}else{clip=NkChinDown;}
   }else if is_available(coat,NkLookLeft){
    let look_seconds=dur(coat,NkLookLeft);let period=look_seconds+self.state.ear_pause;let since_first=elapsed-prone_at-self.state.first_ear_flick;
    let index=if since_first<0.{0}else{(since_first/period)as i32};let start=prone_at+self.state.first_ear_flick+index as f64*period;let local=elapsed-start;
    if local>=0.&&local<look_seconds&&start+look_seconds<=doze_at{clip=if self.state.first_ear_left==(index%2==0){NkLookLeft}else{NkLookRight};progress=local/look_seconds;hz=30.;self.state.rest_still_until=-1.;}
    else{let next=if local<0.{start}else{start+period};if next+look_seconds<=doze_at{self.wait_rest(next);}}
   }
   return(clip,progress,hz);
  }
  let doze_duration=dur(coat,NkDoze);
  if elapsed<doze_at+doze_duration{return(NkDoze,(elapsed-doze_at)/doze_duration,hz);}
  if self.state.sleep_pose_start<0.{self.start_sleep_pose(t);}let mut pose_time=t-self.state.sleep_pose_start;
  let change_time=self.state.sleep_loops as f64*SLEEP_LOOP;
  let mut i=self.state.breed_sleep_index;
  if pose_time>=change_time+dur(coat,sleep_clip(53,i)){i=(i+1)%sleep_count(coat);self.state.breed_sleep_index=i;self.start_sleep_pose(t);pose_time=0.;}
  self.state.sleeping=true;
  if pose_time>=change_time{let clip=sleep_clip(53,i);(clip,(pose_time-change_time)/dur(coat,clip),hz)}
  else{(sleep_clip(50,i),(pose_time/SLEEP_LOOP)%1.,10.)}
 }
 fn rest_pose(&mut self,t:f64,s:f64,home:(f64,f64),screen:Screen)->(Clip,f64,f64){
  let mut hz=30.;if self.state.rest_start<0.{
   let r=&mut self.state;r.rest_start=t;r.rest_x=self.x;r.rest_y=self.y;r.rest_angle=self.angle;
   r.sleep_pose_start=-1.;r.sleep_roll=0.;r.sleeping_on_back=false;r.breed_sleep_index=0;
   r.first_ear_flick=r.random.range(2.5,3.5);r.ear_pause=r.random.range(2.6,3.3);r.first_ear_left=r.random.unit()<0.5;
   let distance=(home.0-self.x).hypot(home.1-self.y);r.walk_home=distance>2.*s;
   r.approach_yaw=if r.walk_home{(home.0-self.x).atan2((home.1-self.y)/0.55)}else{rest_yaw()};
   r.approach_seconds=0.4+0.45f64.min(distance/(90.*s));
  }
  let elapsed=t-self.state.rest_start;
  if elapsed<self.state.approach_seconds{
   let r=&self.state;let u=elapsed/r.approach_seconds;let walk=ease((u-0.15)/0.7);
   self.x=r.rest_x+(home.0-r.rest_x)*walk;self.y=r.rest_y+(home.1-r.rest_y)*walk;
   self.angle=turn_angle(r.rest_angle,r.approach_yaw,ease(u/0.25));self.angle=turn_angle(self.angle,rest_yaw(),ease((u-0.72)/0.28));
   if r.walk_home&&walk>0.&&walk<1.{return(if u<0.28||u>0.72{NkLastStep}else{NkSlowWalk},(walk*1.5)%1.,hz);}return(NkIdle,0.5,hz);
  }
  self.x=home.0;self.y=home.1;self.angle=rest_yaw();
  if is_breed(self.coat){return self.rest_breed(t,elapsed);}
  let sit_down_end=self.state.approach_seconds+SIT_DOWN;let sit_end=sit_down_end+SIT_SECONDS;
  let stand_end=sit_end+STAND_UP;let circle_end=stand_end+CIRCLE_SECONDS;let lie_end=self.lie_down_end();
  if elapsed<sit_down_end{return(NkSitDown,(elapsed-self.state.approach_seconds)/SIT_DOWN,hz);}
  if elapsed<sit_end{self.schedule_seated_rest(elapsed,sit_down_end);return(NkSit,seated_sway(elapsed-sit_down_end),hz);}
  if elapsed<stand_end{return(NkSitDown,1.-(elapsed-sit_end)/STAND_UP,hz);}
  if elapsed<circle_end{
   let progress=(elapsed-stand_end)/CIRCLE_SECONDS;let yaw=rest_yaw()+TAU*ease(progress);
   if !(self.tight.enabled&&self.tight.rest){self.x+=13.*s*(rest_yaw().cos()-yaw.cos());self.y+=13.*s*0.55*(yaw.sin()-rest_yaw().sin());}
   self.angle=wrap(yaw);(self.x,self.y)=Self::bound(screen,self.x,self.y,s);return(NkCircle,progress,hz);
  }
  if elapsed<lie_end{return(NkLieDown,(elapsed-circle_end)/LIE_SECONDS,24.);}
  if elapsed<lie_end+LYING_SECONDS{
   let mut clip=NkLieDown;let mut progress=1.;hz=10.;let lying_time=elapsed-lie_end;let since_first=lying_time-self.state.first_ear_flick;
   self.wait_rest(lie_end+LYING_SECONDS);
   if since_first>=0.{let period=EAR_SECONDS+self.state.ear_pause;let flick=(since_first/period)as i32;let start=self.state.first_ear_flick+flick as f64*period;let age=lying_time-start;
    if age<EAR_SECONDS&&start+EAR_SECONDS<=LYING_SECONDS{clip=if self.state.first_ear_left==(flick%2==0){NkEarFlickLeft}else{NkEarFlickRight};progress=age/EAR_SECONDS;hz=30.;self.state.rest_still_until=-1.;}
    else if start+period+EAR_SECONDS<=LYING_SECONDS{self.wait_rest(lie_end+start+period);}
   }else if self.state.first_ear_flick+EAR_SECONDS<=LYING_SECONDS{self.wait_rest(lie_end+self.state.first_ear_flick);}
   return(clip,progress,hz);
  }
  if elapsed<lie_end+LYING_SECONDS+DOZE_SECONDS{return(NkDoze,(elapsed-lie_end-LYING_SECONDS)/DOZE_SECONDS,24.);}
  if self.state.sleep_pose_start<0.{self.start_sleep_pose(t);}let mut pose_time=t-self.state.sleep_pose_start;let change_time=self.state.sleep_loops as f64*SLEEP_LOOP;
  if pose_time>=change_time+TURN_SECONDS{self.state.sleeping_on_back=!self.state.sleeping_on_back;self.start_sleep_pose(t);pose_time=0.;}
  if pose_time>=change_time{let u=(pose_time-change_time)/TURN_SECONDS;let p=if self.state.sleeping_on_back{1.-u}else{u};self.state.sleep_roll=p;(NkSleepTurn,p,24.)}
  else{self.state.sleep_roll=if self.state.sleeping_on_back{1.}else{0.};(if self.state.sleeping_on_back{NkSleepOnBack}else{NkSleep},(pose_time/SLEEP_LOOP)%1.,10.)}
 }
 pub(super) fn tick_rest<F:MotionFrames>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,size:u16,opacity:u8,voice:bool,frames:&mut F)->Result<Step,String>{
  self.prepare_rest_screen(p,t,size);self.view_rest_screen(p,t,screen,size);self.state.rest_still_until=-1.;
  let s=self.dpi*f64::from(size)/100.;let scale=s/2.;let(px,py)=(p.0 as f64,p.1 as f64);let target_screen=self.target_screen_for(screen);let accepted=self.state.prepared_pointer;let prev=self.state.accepted_pointer.unwrap_or(self.last);let dx=f64::from(accepted.0)-f64::from(prev.0);let dy=f64::from(accepted.1)-f64::from(prev.1);self.state.accepted_pointer=Some(accepted);
  let mut cues=SoundCue{stop_happy:self.state.pending_stop,start_happy:false};self.state.pending_stop=false;
  if dx!=0.||dy!=0.{
   self.last_move=t;
   if self.crossing||(self.enhanced&&(self.orbit_tracking||self.orbit_recovery.active())){self.clear_orbit_turns();}
    else if !self.drag&&!self.holds_position(t)&&dx.abs()>360.*self.dpi*dt{
    let sign=if dx>0.{1}else{-1};
    if sign!=self.state.direction{
      self.state.turns=if t-self.state.last_turn<0.19{self.state.turns+1}else{1};self.state.direction=sign;self.state.last_turn=t;
      if self.state.turns>=6&&t-self.state.last_action_time>2.{cues.stop_happy|=self.play(NkSpinFall,2.2,t).stop_happy;self.state.turns=0;}
    }
   }
   if !self.drag&&!self.crossing&&(!self.enhanced||!self.orbit_recovery.active()){
    let(lx,ly,ms)=(px/self.dpi,py/self.dpi,t*1000.);
    if let Some((gx,gy,gt))=self.gesture{if (lx-gx).hypot(ly-gy)>150.&&ms-gt>70.{self.shake.reset();}}
    self.gesture=Some((lx,ly,ms));if self.shake.add(lx,ly,ms){
      let r=self.shake.read(ms);let spinning=active(self.action,t)&&self.action.is_some_and(|a|a.clip==NkSpinFall);let purring=active(self.action,t)&&self.action.is_some_and(|a|a.clip==Purr360);
      if r!=Kind::None&&t>=self.gesture_ready&&!(r==Kind::Hard&&spinning)&&!(r==Kind::Soft&&purring){
       self.gesture_ready=t+1.2;match r{Kind::Hard=>{cues.stop_happy|=self.play(NkSpinFall,2.2,t).stop_happy;},Kind::Soft=>{cues.stop_happy|=self.play(Purr360,2.6,t).stop_happy;if voice{self.turn_sound=true;cues.start_happy=true;}},Kind::None=>{}}
       self.shake.reset();self.gesture=None;
      }
    }
   }else{self.shake.reset();self.gesture=None;}
  }
  if self.turn_sound&&!(active(self.action,t)&&self.action.is_some_and(|a|a.clip==Purr360)){self.turn_sound=false;cues.stop_happy=true;}
  self.last=p;if self.crossing{self.last_move=t;}let quiet=t-self.last_move;let mut clip=NkIdle;let mut progress=0.5;let mut hz=self.cap_hz.clamp(1.,120.);
  let breed=is_breed(self.coat);let ball_drag=self.ball_drag();let(aimx,aimy)=self.aim_point((px,py),target_screen,t);let(pre_x,pre_y)=(self.x,self.y);let(mut target_x,mut target_y)=(self.x,self.y);let mut follow_branch=false;
  let interactive=self.drag||self.action.is_some_and(|a|a.duration>0.&&t-a.start<a.duration&&gesture(a.clip));
  if breed{self.state.sleeping=false;}
  if self.holds_position(t){
   self.follow_velocity=(0.,0.);
   if let Some(a)=self.action{clip=a.clip;progress=if a.duration>0.{(t-a.start)/a.duration}else{0.};
    match self.state.breed_action{BreedAction::FrontStretch=>progress=self.state.wake_progress,BreedAction::RearHold=>progress=1.,BreedAction::RestLeadIn=>progress=self.state.breed_lead_from+(self.state.breed_lead_to-self.state.breed_lead_from)*progress,BreedAction::SleepTurn=>progress=self.state.breed_lead_from+(1.-self.state.breed_lead_from)*progress,_=>{}}
    if !breed&&matches!(clip,NkSitDown|NkLieDown){(clip,progress)=self.rise_frame(t,clip,progress);}
    if matches!(clip,NkWake|NkWakeFromBack){progress=self.state.wake_progress;}
    if clip==NkWakeRearStretch{progress=Self::rear_stretch_progress(t-a.start);}
    if clip==NkSleepTurn{progress=self.state.sleep_roll+((if self.state.sleep_roll>0.5{1.}else{0.})-self.state.sleep_roll)*progress;hz=24.;}
    if self.state.landing_pending{progress=1.;}
   }
  }else if !self.drag&&!self.state.rejoining&&!active(self.action,t)&&quiet>=REST_DELAY&&(self.state.rest_start>=0.||self.state.travel_speed<STOP_SPEED){
   let home=self.rest_home(accepted,s,screen);(clip,progress,hz)=self.rest_pose(t,s,home,screen);self.follow_velocity=((self.x-pre_x)/dt,(self.y-pre_y)/dt);
  }else{
   self.state.rest_start=-1.;follow_branch=true;let(ax,ay)=(aimx-self.x,aimy-self.y);
   if (dx!=0.||dy!=0.||self.drag||self.state.rejoining||aimx!=px||aimy!=py)&&ax.hypot(ay)>6.*s&&(!self.state.step_into_follow||t-self.state.follow_after>=1./60.){
    let yaw=ax.atan2(ay/0.55);self.angle=wrap(self.angle+wrap(yaw-self.angle).clamp(-14.*dt,14.*dt));
   }
   let gap=if ball_drag{48.}else{36.}*s;let(mut tx,mut ty)=(aimx-gap*self.angle.sin(),aimy-gap*0.42*self.angle.cos());
   let(ex,ey)=(self.angle.sin(),0.42*self.angle.cos());let el=ex.hypot(ey);let(nx,ny)=(ex/el,ey/el);
   let ball_dist=if ball_drag{20.4*s+12.*self.dpi+1.5}else{0.};let(bcx,bcy)=(px-ball_dist*nx,py-ball_dist*ny);
   if ball_drag{tx=bcx-48.*s*ex;ty=bcy-48.*s*ey;}
   (tx,ty)=Self::bound(target_screen,tx,ty,s);
   if !interactive{if self.enhanced{(tx,ty)=self.target_position(self.coat,scale,target_screen,(px,py),(tx,ty),12.*self.pointer_dpi(screen)+0.5,target_screen.top as f64+44.*self.pointer_dpi(screen));}else{self.envelope.update(self.coat,scale);if let Some(q)=self.envelope.place((px,py),(tx,ty),12.*self.pointer_dpi(screen)+0.5,target_screen.top as f64+44.*self.pointer_dpi(screen)){(tx,ty)=q;}}}
   (tx,ty)=self.pursuit_target(screen,(tx,ty),size);target_x=tx;target_y=ty;
   let response=if self.drag{28.}else if self.tight.enabled{32.}else{15.};let mut follow=1.-(-dt*response).exp();if self.enhanced&&self.orbit_recovery.active(){follow*=self.recovery_gain(t,(tx,ty),f64::from(size)*self.dpi);}
   let limit=if self.state.slow_wake_follow{SLOW_WAKE_SPEED*self.dpi}else{1400.*s};
   if self.state.fast_wake_launch{self.continuity=true;}
   let r=&mut self.state;
   if r.fast_wake_launch{let launch=ease((t-r.follow_after)/FAST_LAUNCH);if launch>=1.{r.rejoining=false;r.fast_wake_launch=false;self.last_move=t;}}
   else if r.rejoining{let distance=(tx-self.x).hypot(ty-self.y);let ramp=ease((t-r.follow_after)/0.22);let limit=if r.slow_wake_follow{SLOW_WAKE_SPEED*self.dpi}else{1100.*s};if distance>0.{follow=follow.min(limit*dt/distance)*ramp;}
    let caught=if r.slow_wake_follow{distance<=6.*s&&r.wake_cursor_speed<=STOP_SPEED}else{distance<=60.*s};if ramp>=1.&&caught{r.rejoining=false;r.slow_wake_follow=false;self.last_move=t;}
   }
   self.advance_follow((tx,ty),follow,dt,s,limit,screen,t);let r=&mut self.state;
   if ball_drag{r.push_speed+=(dx.hypot(dy)/(s*dt)-r.push_speed)*(1.-(-dt*23.).exp());clip=Self::gait(r.push_speed,true);if r.push_speed>STOP_SPEED{r.push_phase=(r.push_phase+dt*(r.push_speed/95.).clamp(0.6,2.27))%1.;progress=r.push_phase;}}
   else if self.drag{clip=Stretch;progress=(t/2.8).rem_euclid(1.);}
   else if let Some(a)=self.action.filter(|a|a.duration>0.&&t-a.start<a.duration){clip=a.clip;progress=(t-a.start)/a.duration;}
   else if r.step_into_follow{clip=NkSlowWalk;self.phase=(0.25+(t-r.follow_after))%1.;progress=self.phase;}
   else if r.travel_speed>STOP_SPEED{let speed=if r.slow_wake_follow{r.travel_speed.min(WALK_SPEED)}else{r.travel_speed};clip=Self::gait(speed,false);self.phase=(self.phase+dt*(speed/95.).clamp(0.6,2.27))%1.;progress=self.phase;}
   else if !r.rejoining&&dx==0.&&dy==0.{if r.stopped_at<0.{r.stopped_at=t;}let elapsed=t-r.stopped_at;let cycle=(elapsed/STOP_SWAY+0.25)%1.;let sway=0.5-(2.*cycle-1.).abs();let weight=ease(elapsed/0.24)*ease((REST_DELAY-quiet)/0.55);progress=0.5+sway*weight;hz=30.;}
  }
  let r=&mut self.state;
  if clip!=NkIdle||dx!=0.||dy!=0.{r.stopped_at=-1.;}
  if breed{r.seated=r.rest_start>=0.&&matches!(clip,NkSit|NkSitDown);
   r.lying_down=r.rest_start>=0.&&(matches!(clip,NkLieDown|NkProne|NkDoze)||(is_available(self.coat,NkLowerChin)&&matches!(clip,NkLowerChin|NkChinDown))||(is_available(self.coat,NkLookLeft)&&matches!(clip,NkLookLeft|NkLookRight)));}
  else{r.sleeping=!r.rejoining&&matches!(clip,NkSleep|NkSleepOnBack|NkSleepTurn);r.seated=r.rest_start>=0.&&matches!(clip,NkSit|NkSitDown);r.lying_down=r.rest_start>=0.&&matches!(clip,NkLieDown|NkDoze|NkEarFlickLeft|NkEarFlickRight);}
  if r.seated||r.lying_down||r.sleeping{r.rest_clip=Some(clip);r.rest_progress=progress;}
  if !is_available(self.coat,clip){return Err(format!("upstream-selected absent clip {:?} for coat {}",clip,self.coat));}
  if self.fun.is_some(){clip=NkIdle;progress=0.5;}
  let mut id=render::sprite_id(self.coat,clip,self.angle,progress);
  let custom=self.fun_frame(clip,id,scale,t,screen,(px,py),frames);
  let (f,transient,show)=if let Some(f)=custom{
   if let Some(show)=self.safe_fun_display(&f,screen,(px,py),t){hz=self.cap_hz;(f,true,show)}
   else{self.cancel_fun_action();frames.end_transition();id=render::sprite_id(self.coat,clip,self.angle,progress);let(f,tr)=self.mix.present(clip,id,interactive,scale,t,dt,frames)?;let a=self.display_position(clip,&f,interactive,screen,(px,py),scale);(f,tr,a)}
  }else{id=render::sprite_id(self.coat,clip,self.angle,progress);let(f,tr)=self.mix.present(clip,id,interactive,scale,t,dt,frames)?;let a=self.display_position(clip,&f,interactive,screen,(px,py),scale);(f,tr,a)};
  let(show_x,show_y)=show;
  let alpha=((u32::from(opacity.clamp(10,100))*255+50)/100)as u8;let cat=Draw{id,scale,frame:f,x:show_x,y:show_y,alpha,transient};
  let r=&mut self.state;
  if self.fun.is_some(){r.travel_speed=0.;r.stopped_at=-1.;}
  else if follow_branch&&dt>0.{let raw=(self.x-pre_x).hypot(self.y-pre_y)/(s*dt);
   if !self.drag&&!r.rejoining&&!r.step_into_follow&&!self.continuity&&!self.crossing&&self.fun.is_none()&&!active(self.action,t)&&(!self.enhanced||!self.orbit_recovery.active())&&raw<STOP_SPEED{self.x=target_x;self.y=target_y;r.travel_speed*=(-dt/0.02).exp();if r.travel_speed<STOP_SPEED{r.travel_speed=0.;}}
   else{r.travel_speed+=(raw-r.travel_speed)*(1.-(-dt*18.).exp());}
   if r.step_into_follow&&(t-r.follow_after>=FOLLOW_STEP||r.travel_speed>WALK_SPEED){r.step_into_follow=false;}
  }
  let yarn=if ball_drag||t-self.released<0.9{
   if ball_drag{
    self.vx=ball_velocity(self.vx,dx,dt,1100.*s);self.vy=ball_velocity(self.vy,dy,dt,1100.*s);
    let(ex,ey)=(self.angle.sin(),0.42*self.angle.cos());let el=ex.hypot(ey);let(nx,ny)=(ex/el,ey/el);let distance=20.4*s+12.*self.dpi+1.5;
    self.ball_x=px-distance*nx;self.ball_y=py-distance*ny+15.75*s;
    if self.angle.sin()>0.08{self.flipped=true;}else if self.angle.sin()< -0.08{self.flipped=false;}
   }else{self.vx*=(-5.*dt).exp();self.vy*=(-5.*dt).exp();self.ball_x+=self.vx*dt;self.ball_y+=self.vy*dt;}
   self.spin=(self.spin+self.vx.hypot(self.vy)*dt/(TAU*17.*s))%1.;
   let a=if ball_drag{255}else{(255.*(1f64.min((0.9-t+self.released)*2.)))as u32};let a=((a*u32::from(alpha)+127)/255)as u8;
   let clip=if self.flipped{BallFlip}else{Ball};let id=render::sprite_id(0,clip,0.,self.spin);let f=frames.frame(id,scale)?;
   hz=hz.max(self.cap_hz.clamp(1.,120.));Some(Draw{id,scale,frame:f,x:self.ball_x,y:self.ball_y,alpha:a,transient:false})
  }else{None};
  let hz=hz.min(self.cap_hz.max(1.));let period=if self.state.rest_still_until>t{self.state.rest_still_until-t}else{1./hz.max(1.)};
  Ok(Step{cat,yarn,period,clip,cues})
 }
}

#[cfg(test)]mod v18_tests{
 use super::*;
 fn sc()->Screen{Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.}}
 fn frame()->Rc<Frame>{Rc::new(Frame::from_pixels(1,1,0,0,vec![0,0,0,0]).unwrap())}
 fn tick(m:&mut Motion,coat:u8,p:(i32,i32),t:f64)->Step{m.tick(p,t,1./30.,sc(),coat,55,100,false,|_,_|Ok(frame())).unwrap()}
 #[test]fn shared_gait_boundaries(){
  for (v,normal,push) in [(0.,NkIdle,NkPushIdle),(4.,NkIdle,NkPushIdle),(4.01,NkLastStep,NkPushLastStep),(30.,NkLastStep,NkPushLastStep),(30.01,NkSlowWalk,NkPushSlowWalk),(90.,NkSlowWalk,NkPushSlowWalk),(90.01,Walk,NkPushWalk),(265.,Walk,NkPushWalk),(265.01,Run,NkPushRun)]{assert_eq!(Motion::gait(v,false),normal);assert_eq!(Motion::gait(v,true),push);}
 }
 #[test]fn mt19937_reference_engine(){let mut rng=Mt19937::new(5489);assert_eq!([rng.next(),rng.next(),rng.next(),rng.next()],[3499211612,581869302,3890346734,3586334585]);}
 #[test]fn five_new_and_ten_legacy_rest_cycles(){
   use std::collections::HashSet;
   for coat in 0..15 {let mut m=Motion::default();let mut clips=HashSet::new();
    for i in 0..2700{let t=i as f64/30.;let q=tick(&mut m,coat,(950,520),t);clips.insert(q.clip);}
    if supports(coat){assert!(clips.contains(&NkSitDown),"coat={coat} {clips:?}");assert!(clips.contains(&NkLieDown));assert!(clips.contains(&NkDoze));assert!(m.state.sleeping,"coat={coat} {clips:?}");assert!(if is_breed(coat){clips.contains(&NkSleep0)}else{clips.contains(&NkSleep)});}
    else{assert!(clips.contains(&Sit));assert!(clips.contains(&LieDown));assert!(clips.contains(&Sleep));assert!(!clips.contains(&NkSitDown));}
   }
 }
 #[test]fn tight_sit_skip_and_legacy_mask(){
  let mut m=Motion::default();m.configure(0,TightFollow{enabled:true,..TightFollow::default()});
  for i in 0..300{tick(&mut m,0,(950,520),i as f64/30.);}
  assert!(m.state.seated);let q=tick(&mut m,0,(1200,520),10.);assert!(!m.state.rejoining);assert!(!matches!(q.clip,NkSitDown|NkSit));m.configure(2,TightFollow{enabled:true,..TightFollow::default()});assert!(!m.tight.enabled);
 }
 #[test]fn slow_and_fast_wake_all_five(){
  for coat in [0,1,12,13,14] {for fast in [false,true] {
   let mut m=Motion::default();
   for i in 0..1800{tick(&mut m,coat,(950,520),i as f64/30.);}
   assert!(m.state.sleeping,"coat={coat}");
   let p=if fast{(1500,520)}else{(953,520)};
   let _=tick(&mut m,coat,p,60.);assert!(m.state.rejoining);
   let mut wake=false;let mut prone=false;
   for i in 1..450{let q=tick(&mut m,coat,p,60.+i as f64/30.);wake|=matches!(q.clip,NkWake|NkWakeFromBack|NkWake0|NkWake1|NkWake2);prone|=matches!(q.clip,NkWakeRearStretch|NkStretchRear0|NkStretchRear1|NkStretchRear2);}
   assert!(wake,"coat={coat} fast={fast}");assert_eq!(prone,!fast,"coat={coat} fast={fast}");
  }}
 }
 #[test]fn stable_gait_placement_is_nonmutating(){
   let mut m=Motion::default();m.coat=13;m.x=0.;m.y=0.;m.dpi=2.;let screen=Screen{dpi:2.,..sc()};
   let a=m.display_position(NkIdle,&frame(),false,screen,(0.,0.),0.55);
   assert_eq!((m.x,m.y),(0.,0.));assert!(a.1>=88.);let b=m.envelope.place((0.,0.),a,24.5,88.).unwrap();assert!((a.0-b.0).abs()<1e-9);assert!((a.1-b.1).abs()<1e-9);
 }
 #[test]fn lazy_transition_matches_eager_v100_command_bits(){
  use crate::{rig_render::LiveRig,draw_sink::DrawSink,clip_index};
  struct Commands{rig:LiveRig,last:Option<DrawSink>,ordinary:usize,smoothed:usize}
  impl Commands{fn new()->Self{Self{rig:LiveRig::new(),last:None,ordinary:0,smoothed:0}}}
  // Use actual packed-asset command generation, not a replacement renderer.
  // The dummy Frame is only a carrier for the mix selection in this Linux
  // unit test; native tests separately compare the real output pixels.
  impl MotionFrames for Commands{
   fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{self.ordinary+=1;self.last=Some(self.rig.command_buffer(id,scale)?);Ok(frame())}
   fn gait_pose(&mut self,id:u32,_:f64)->Result<[f64;70],String>{LiveRig::gait_pose(id)}
   fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{self.smoothed+=1;self.last=Some(self.rig.smoothed_command_buffer(id,pose,scale)?);Ok(frame())}
  }
  let pack=crate::m2::embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&pack).unwrap();
  let mut samples=0;let mut avoided=0;
  for coat in 0..15u8{for scale in [0.275,0.6825]{
   let mut old=Commands::new();let mut new=Commands::new();let mut eager=GaitMix::default();let mut lazy=GaitMix::default();let mut clock=0.;
   for clip in [Idle,Walk,Run,NkIdle,NkSlowWalk,NkLastStep,Walk,Idle].into_iter().filter(|&c|stable(c)&&c.meta_for(coat).is_some()){
    let m=clip.meta_for(coat).unwrap();
    for (i,gap) in [0.01,0.02,0.02,0.18].into_iter().enumerate(){
     clock+=gap;let id=(clip as u32)<<16|((coat as u32)<<12)|((m.dirs/3)*m.count+((i as u32*7+3)%m.count));
     let target=old.frame(id,scale).unwrap();let (_,ap)=eager.present_eager_v100(clip,id,target,false,scale,clock,gap,&mut old);
     let (_,bp)=lazy.present(clip,id,false,scale,clock,gap,&mut new).unwrap();
     assert_eq!(ap,bp);
     let a=old.last.as_ref().unwrap();let b=new.last.as_ref().unwrap();
     assert_eq!(a.buf.len(),b.buf.len(),"coat {coat} scale {scale} clip {clip:?} sample {i}");
     for (j,(a,b)) in a.buf.iter().zip(&b.buf).enumerate(){assert_eq!(a.to_bits(),b.to_bits(),"command divergence coat {coat} scale {scale} clip {clip:?} sample {i} scalar {j}");}
     assert_eq!(a.images.len(),b.images.len());for (a,b) in a.images.iter().zip(&b.images){assert_eq!((a.w,a.h),(b.w,b.h));assert!(a.pixels==b.pixels,"image command divergence coat {coat} clip {clip:?}");}
     samples+=1;
    }
   }
   assert_eq!(old.smoothed,new.smoothed);assert!(new.smoothed>0);assert_eq!(old.ordinary-new.ordinary,new.smoothed);
   avoided+=old.ordinary-new.ordinary;
  }}
  println!("eager/lazy packed command-bit parity: {samples} exact samples, {avoided} discarded target generations avoided");
 }
 #[test]fn pose_transition_generates_only_while_mixing(){
   struct Fake{ordinary:usize,smoothed:usize,ended:usize,fail_mix:bool}
   impl MotionFrames for Fake{fn frame(&mut self,_:u32,_:f64)->Result<Rc<Frame>,String>{self.ordinary+=1;Ok(frame())}fn gait_pose(&mut self,id:u32,_:f64)->Result<[f64;70],String>{Ok([id as f64;70])}fn smoothed_frame(&mut self,_:u32,pose:&[f64;70],_:f64)->Result<Rc<Frame>,String>{assert!(pose[0]>1.&&pose[0]<2.);self.smoothed+=1;if self.fail_mix{Err("injected mixing failure".into())}else{Ok(frame())}}fn end_transition(&mut self){self.ended+=1;}}
   let mut src=Fake{ordinary:0,smoothed:0,ended:0,fail_mix:false};let mut mix=GaitMix::default();
   assert!(!mix.present(Idle,1,false,0.5,0.,1./60.,&mut src).unwrap().1);
   assert!(mix.present(Walk,2,false,0.5,0.01,1./60.,&mut src).unwrap().1);
   assert!(mix.present(Walk,2,false,0.5,0.02,1./60.,&mut src).unwrap().1);
   assert!(!mix.present(Walk,2,false,0.5,0.2,1./60.,&mut src).unwrap().1);
   assert_eq!(src.smoothed,2);assert_eq!(src.ordinary,2);assert!(src.ended>=2);
   let mut mix=GaitMix::default();src.fail_mix=true;
   assert!(!mix.present(Idle,1,false,0.5,1.,1./60.,&mut src).unwrap().1);
   assert!(!mix.present(Walk,2,false,0.5,1.01,1./60.,&mut src).unwrap().1);
   assert_eq!(src.ordinary,4);assert_eq!(src.smoothed,3);assert!(!mix.mixing);
 }
}

#[cfg(all(test,windows))]
mod native_runtime_contract{
 use super::*;
 use crate::cache::FrameCache;
 fn screen(dpi:f64)->Screen{Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi}}
 fn real_step(m:&mut Motion,c:&mut FrameCache,coat:u8,p:(i32,i32),t:f64,dt:f64,dpi:f64,size:u16)->Step{
  m.tick_with_frames(p,t,dt,screen(dpi),coat,size,100,false,c).unwrap_or_else(|e|panic!("coat={coat}, t={t}: {e}"))
 }
 fn verify_geometry(q:&Step,p:(i32,i32),dpi:f64,coat:u8){
   assert!(!gesture(q.clip)&&!push_or_prop(q.clip));
   let f=&q.cat.frame;let mut nearest=f64::INFINITY;let mut top=f64::INFINITY;
   for j in 0..f.height{for i in 0..f.width{if f.pixels[((j*f.width+i)*4+3)as usize]>=16{
     let x=q.cat.x+f.x as f64+i as f64+0.5;let y=q.cat.y+f.y as f64+j as f64+0.5;
     nearest=nearest.min((x-p.0 as f64).hypot(y-p.1 as f64));top=top.min(y-0.5);
   }}}
   assert!(nearest.is_finite()&&top.is_finite(),"empty real silhouette coat={coat} {:?}",q.clip);
   assert!(nearest+0.05>=12.*dpi+0.5,"pointer clearance coat={coat} {:?}: {nearest:.6}",q.clip);
   assert!(top+0.05>=44.*dpi,"top fence coat={coat} {:?}: {top:.6}",q.clip);
 }
 fn moving_gait(k:Clip)->bool{matches!(k,Walk|Run|NkSlowWalk|NkLastStep)}
 fn settled(trace:&[(Clip,f64,f64)],coat:u8){
   assert!(!trace.is_empty());
   for &(clip,_,_)in trace{assert!(!moving_gait(clip),"unstable {:?} coat {coat}",clip);if supports(coat){assert_eq!(clip,NkIdle,"unstable new idle coat={coat}");}}
   if supports(coat){let (mut lo_x,mut hi_x,mut lo_y,mut hi_y)=(f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::NEG_INFINITY);
     for &(_,x,y) in trace{lo_x=lo_x.min(x);hi_x=hi_x.max(x);lo_y=lo_y.min(y);hi_y=hi_y.max(y);}
     assert!((hi_x-lo_x).max(hi_y-lo_y)<=0.2,"settle jitter coat={coat}: {}",(hi_x-lo_x).max(hi_y-lo_y));
   }
 }
 #[test]
 fn lazy_transition_matches_eager_v100_native_pixels(){
  use crate::{rig_render::{LiveRig,RenderSession},clip_index};
  struct Direct{session:RenderSession,ordinary:usize,smoothed:usize,last_pose:Option<[u64;70]>}
  impl Direct{fn new()->Self{Self{session:RenderSession::new().unwrap(),ordinary:0,smoothed:0,last_pose:None}}}
  impl MotionFrames for Direct{
   fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{self.ordinary+=1;self.session.render(id,scale).map(Rc::new)}
   fn gait_pose(&mut self,id:u32,_:f64)->Result<[f64;70],String>{LiveRig::gait_pose(id)}
   fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{self.smoothed+=1;self.last_pose=Some(pose.map(f64::to_bits));self.session.render_smoothed_gait(id,pose,scale).map(Rc::new)}
  }
  let pack=crate::m2::embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&pack).unwrap();
  let mut samples=0usize;let mut avoided=0usize;
  for coat in 0..15u8{for scale in [0.275,0.6825]{
   let mut old=Direct::new();let mut new=Direct::new();let mut eager=GaitMix::default();let mut lazy=GaitMix::default();let mut clock=0.;
   for clip in [Idle,Walk,Run,NkIdle,NkSlowWalk,NkLastStep,Walk,Idle].into_iter().filter(|&c|stable(c)&&c.meta_for(coat).is_some()){
    let m=clip.meta_for(coat).unwrap();
    for (i,gap) in [0.01,0.02,0.02,0.18].into_iter().enumerate(){
     clock+=gap;
     let id=(clip as u32)<<16|((coat as u32)<<12)|((m.dirs/3)*m.count+((i as u32*7+3)%m.count));
     let target=old.frame(id,scale).unwrap();
     let (a,ap)=eager.present_eager_v100(clip,id,target,false,scale,clock,gap,&mut old);
     let (b,bp)=lazy.present(clip,id,false,scale,clock,gap,&mut new).unwrap();
     assert_eq!((a.x,a.y,a.width,a.height,ap),(b.x,b.y,b.width,b.height,bp),"coat {coat} scale {scale} clip {clip:?} sample {i}");
     assert!(a.pixels==b.pixels,"BGRA mismatch coat {coat} scale {scale} clip {clip:?} sample {i}");
     assert_eq!(old.last_pose,new.last_pose,"f64 mixing channels changed");
     samples+=1;
    }
   }
   assert_eq!(old.smoothed,new.smoothed,"transition count changed coat {coat}");assert!(new.smoothed>0);
   assert_eq!(old.ordinary-new.ordinary,new.smoothed,"one hidden render skipped per successful transition frame");
   avoided+=old.ordinary-new.ordinary;
  }}
  println!("eager/lazy native transition parity: {samples} exact crop/BGRA samples; {avoided} unused ordinary renders avoided, all 15 coats and two scales");
 }
 #[test]
 fn actual_native_all_15_pointer_top_fence_rest_wake_and_stop(){
  const DT:f64=1./30.;let center=(960,540);let moved=(960,460);let mut blended=0u32;
  for coat in 0..15{
   let mut c=FrameCache::new();
   // Follow 14 pointer steps, validating actual raster silhouette on each.
   let mut m=Motion::default();
   for i in 0..14{let p=(center.0+i*6,center.1+(i%3)*2);let q=real_step(&mut m,&mut c,coat,p,i as f64*DT,DT,1.,55);verify_geometry(&q,p,1.,coat);blended+=u32::from(q.cat.transient);}
   // Exercise top fence on two actual geometry scales, not synthetic screenshots.
   for dpi in [1.,2.]{let mut m=Motion::default();let p=(center.0,4);for i in 0..6{let q=real_step(&mut m,&mut c,coat,p,i as f64*DT,DT,dpi,55);verify_geometry(&q,p,dpi,coat);}}
   // Stationary then move-to-stop, matching upstream verifySettled windows.
   let mut m=Motion::default();let frames=if supports(coat){135}else{90};let from=if supports(coat){100}else{50};let mut trace=Vec::new();
   for i in 0..frames{let q=real_step(&mut m,&mut c,coat,center,i as f64*DT,DT,1.,78);if i%10==0{verify_geometry(&q,center,1.,coat);}trace.push((q.clip,q.cat.x,q.cat.y));blended+=u32::from(q.cat.transient);}
   settled(&trace[from..],coat);
   let mut m=Motion::default();let holds=if supports(coat){30}else{20};let mut trace=Vec::new();let mut coat_blended=0;
   for i in 0..(25+holds){let p=if i<10{center}else{moved};let q=real_step(&mut m,&mut c,coat,p,i as f64*DT,DT,1.,78);if i%5==0{verify_geometry(&q,p,1.,coat);}if i>=25{trace.push((q.clip,q.cat.x,q.cat.y));}coat_blended+=u32::from(q.cat.transient);}
   settled(&trace[8..],coat);blended+=coat_blended;
   // Smooth horizontal move then stop at 60 Hz, directly following pinned upstream test.
   let mut m=Motion::default();let hold=if supports(coat){40}else{21};let mut motion_trace=Vec::new();
   for i in 0..(60+hold){let p=if i<30{center}else if i<60{(center.0-(i as i32-29)*5,center.1)}else{(center.0-150,center.1)};let q=real_step(&mut m,&mut c,coat,p,i as f64/60.,1./60.,1.,78);verify_geometry(&q,p,1.,coat);
     motion_trace.push((q.clip,q.cat.x,q.cat.y,m.x,m.y,q.cat.transient));}
   let idle=if supports(coat){NkIdle}else{Idle};let mut previous=motion_trace[59].1;
   for row in &motion_trace[60..]{assert!(row.1<=previous+0.08,"display anchor backtracked coat={coat} {previous:.6}->{:.6}",row.1);previous=row.1;}
   let first_idle=(60..motion_trace.len()).find(|&i|motion_trace[i].0==idle).unwrap_or_else(||panic!("never idle coat={coat}"));
   for row in &motion_trace[first_idle..]{assert_eq!(row.0,idle,"left idle coat={coat}");assert!((row.1-row.3).hypot(row.2-row.4)<=0.1,"hidden displacement coat={coat}");}
   let stopped=(62..motion_trace.len()-1).find(|&i|{let a=motion_trace[i-1];let b=motion_trace[i];let c=motion_trace[i+1];(a.1-b.1).hypot(a.2-b.2)<0.15&&(b.1-c.1).hypot(b.2-c.2)<0.15}).unwrap_or_else(||panic!("no stable stop coat={coat}"));
   assert!(first_idle<=stopped+8,"stride-in-place after stop coat={coat}");
   let mut transition_count=0;for i in 60..motion_trace.len(){let prev=motion_trace[i-1].0;let now=motion_trace[i].0;if prev!=now&&stable(prev)&&stable(now){transition_count+=1;assert!(motion_trace[i].5,"switch bypassed actual pose mix coat={coat} {prev:?}->{now:?}");assert!(i+1==motion_trace.len()||motion_trace[i+1].5,"pose mix snapped off coat={coat}");}}
   assert!(transition_count>=if supports(coat){2}else{1},"gait key switches not exercised coat={coat}, {transition_count}");
   assert!(!motion_trace.last().unwrap().5,"pose mix never returned to cache coat={coat}");
   // Rest->interrupted recovery at the original native test times.
   let mut m=Motion::default();let mut saw_rest=false;
   for i in 0..6{let q=real_step(&mut m,&mut c,coat,center,i as f64*0.1,0.1,1.,55);verify_geometry(&q,center,1.,coat);}
   for i in 0..=21{let q=real_step(&mut m,&mut c,coat,center,8.1+i as f64*0.1,0.1,1.,55);verify_geometry(&q,center,1.,coat);saw_rest|=m.state.seated||m.state.lying_down||m.state.rest_start>=0.||m.state.sleeping||q.period==0.;}
   assert!(saw_rest,"rest never reached coat={coat}");let p=(center.0+20,center.1);let mut saw_wake=false;
   for i in 0..10{let q=real_step(&mut m,&mut c,coat,p,10.3+i as f64*0.1,0.1,1.,55);verify_geometry(&q,p,1.,coat);saw_wake|=m.wake>=0.||m.state.rejoining||m.state.breed_action!=BreedAction::None;}
   assert!(saw_wake,"wake never reached coat={coat}");println!("native runtime coat={coat} top/follow/move-settle/rest/wake pass, transition raster calls={coat_blended}");
  }
  assert!(blended>0);println!("passed native motion contracts for 15 coats; transient pose render samples={blended}");
 }
}
