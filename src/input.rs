//! Local, read-only mouse and precision-touchpad observation. No hooks or injection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent { Move, LeftDown, LeftUp, RightDown, RightUp, MiddleDown, Wheel { delta: i16, horizontal: bool }, TouchScroll }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction { PawLeft, PawRight, PawBoth, DoubleTap, Roll, DragStart, Drop }
#[derive(Debug, Default, PartialEq, Eq)]
pub struct InputEffects { pub dirty: bool, pub actions: Vec<InputAction> }
impl InputEffects { fn action(&mut self,a:InputAction){self.dirty=true;self.actions.push(a);} }

// Only the opt-in interaction mode uses these thresholds. Hold timing is
// independent of the pet's current render interval; spatial thresholds are
// logical pixels at the DPI captured when a press begins.
const HOLD_SECONDS:f64=0.18;
const GRAB_SLOP_DIP:f64=5.;
const DOUBLE_SLOP_DIP:f64=12.;
const DEFAULT_DOUBLE_SECONDS:f64=0.5;
// A key-state probe may observe the release shortly before WM_INPUT delivers
// LeftUp. Give a reserved tap one short grace interval; never synthesize clicks
// from key polling. Already visible grips are released immediately.
const UP_GRACE_SECONDS:f64=0.03;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Press {
    origin:(i32,i32),
    at:f64,
    dpi:f64,
    latest:f64,
    missing_up:Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tap { origin:(i32,i32), at:f64, dpi:f64 }

fn dpi_factor(dpi:f64)->f64 { if dpi.is_finite() && dpi>0. {dpi.clamp(0.5,8.)} else {1.} }
fn double_window(seconds:f64)->f64 { if seconds.is_finite() && seconds>0. {seconds.min(5.)} else {DEFAULT_DOUBLE_SECONDS} }
fn dip_distance2(a:(i32,i32),b:(i32,i32),dpi:f64)->f64 {
    let dx=(f64::from(a.0)-f64::from(b.0))/dpi;
    let dy=(f64::from(a.1)-f64::from(b.1))/dpi;
    dx*dx+dy*dy
}
fn same_dpi(a:f64,b:f64)->bool {(a-b).abs()<=1e-6}

impl InputEvent {
    /// RawInput retains physical Win32 button identities. The enhanced
    /// mode maps them to the logical primary/secondary buttons once.
    pub fn is_left_or_right_button(self)->bool {
        matches!(self,Self::LeftDown|Self::LeftUp|Self::RightDown|Self::RightUp)
    }
    fn primary_buttons(self,swapped:bool)->Self {
        if !swapped{return self;}
        match self {
            Self::LeftDown=>Self::RightDown,
            Self::LeftUp=>Self::RightUp,
            Self::RightDown=>Self::LeftDown,
            Self::RightUp=>Self::LeftUp,
            other=>other,
        }
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct InputState {
    pub held:bool,
    pub dragging:bool,
    pub paused:bool,
    down:Option<(i32,i32)>,
    last_cursor:Option<(i32,i32)>,
    enhanced:bool,
    press:Option<Press>,
    first_tap:Option<Tap>,
}
impl InputState {
    pub fn set_paused(&mut self,paused:bool) {
        self.paused=paused;self.held=false;self.dragging=false;self.down=None;
        self.last_cursor=None;self.press=None;self.first_tap=None;
    }
    pub fn reset(&mut self){self.set_paused(self.paused);}
    /// The host clears its onscreen grip on a real mode change. Reapplying
    /// the same preference must not cancel a live gesture.
    pub fn set_enhanced(&mut self,enabled:bool){
        if self.enhanced!=enabled {self.reset();self.enhanced=enabled;}
    }
    pub fn enhanced(&self)->bool {self.enhanced}
    pub fn cursor_changed(&self,p:(i32,i32))->bool{self.last_cursor!=Some(p)}
    fn cursor(&mut self,p:(i32,i32),e:&mut InputEffects){if self.cursor_changed(p){self.last_cursor=Some(p);e.dirty=true;}}

    // Original input path: preserve the v1.0.1 behavior and polling budget.
    fn release(&mut self,e:&mut InputEffects){if self.held{e.dirty=true;}self.held=false;self.down=None;if self.dragging{self.dragging=false;e.action(InputAction::Drop);}}
    fn maybe_drag(&mut self,p:(i32,i32),e:&mut InputEffects){if !self.held||self.dragging{return;}if let Some(q)=self.down{let dx=f64::from(p.0)-f64::from(q.0);let dy=f64::from(p.1)-f64::from(q.1);if dx*dx+dy*dy>=9.0{self.dragging=true;e.action(InputAction::DragStart);}}}
    fn apply_legacy(&mut self,event:InputEvent,now:f64,cursor:(i32,i32))->InputEffects{
        let mut e=InputEffects::default();if self.paused||event==InputEvent::RightUp{return e;}self.cursor(cursor,&mut e);
        match event{
            InputEvent::Move=>{}, // Original tests drag threshold at the next scheduled render, not every raw packet.
            InputEvent::LeftDown=>{self.held=true;self.down=Some(cursor);e.action(InputAction::PawLeft);},
            InputEvent::LeftUp=>self.release(&mut e),InputEvent::RightDown=>e.action(InputAction::PawRight),InputEvent::RightUp=>{},InputEvent::MiddleDown=>e.action(InputAction::PawBoth),InputEvent::Wheel{delta:0,..}=>{},
            InputEvent::Wheel{..}|InputEvent::TouchScroll=>{if now.is_finite(){e.action(InputAction::Roll);}} // Motion owns the active-roll gate, including interruptions.
        }e
    }
    fn sample_legacy(&mut self,cursor:(i32,i32),left_pressed:Option<bool>)->InputEffects{
        let mut e=InputEffects::default();if self.paused{return e;}self.cursor(cursor,&mut e);
        if left_pressed==Some(false){self.release(&mut e);}else{self.maybe_drag(cursor,&mut e);}e
    }

    /// Guaranteed wake-up for a stationary pending hold, even if the pet
    /// has entered a sleep/idle interval and no ordinary frame is due.
    /// The host must sample the physical primary button when this is due.
    pub fn hold_deadline(&self)->Option<f64>{
        if self.paused||!self.enhanced||!self.held||self.dragging{return None;}
        self.press.map(|p|p.missing_up.map_or(p.at+HOLD_SECONDS,|t|t+UP_GRACE_SECONDS))
    }
    fn abandon(&mut self,e:&mut InputEffects){
        self.first_tap=None;self.press=None;
        self.release(e);
    }
    fn check_press_context(&mut self,now:f64,dpi:f64,e:&mut InputEffects)->bool{
        let Some(p)=self.press else{return !self.held;};
        // An invalid/backwards clock or DPI rebase must not mint a tap,
        // promote a held state, or leave a stale grip on another display.
        if !now.is_finite()||now<p.latest||!same_dpi(dpi,p.dpi){
            self.abandon(e);return false;
        }
        true
    }
    fn maybe_grip(&mut self,cursor:(i32,i32),now:f64,allow_time:bool,e:&mut InputEffects){
        if !self.held||self.dragging{return;}
        let Some(p)=self.press.as_mut() else{return;};
        p.latest=now;
        if p.missing_up.is_some(){return;}
        if dip_distance2(cursor,p.origin,p.dpi)>=GRAB_SLOP_DIP*GRAB_SLOP_DIP||(allow_time&&now>=p.at+HOLD_SECONDS){
            self.dragging=true;self.first_tap=None;e.action(InputAction::DragStart);
        }
    }
    fn finish_press(&mut self,now:f64,cursor:(i32,i32),window:f64,e:&mut InputEffects){
        if !self.held{return;}
        let Some(p)=self.press.take() else{self.abandon(e);return;};
        let short=!self.dragging&&now<p.at+HOLD_SECONDS&&dip_distance2(cursor,p.origin,p.dpi)<GRAB_SLOP_DIP*GRAB_SLOP_DIP;
        self.release(e);
        if !short {
            // A down/up pair can span the slop or time limit entirely
            // between frames. Reject it as a tap, but never publish an
            // artificial one-frame grab/drop if no grip was shown.
            self.first_tap=None;return;
        }
        let double=self.first_tap.is_some_and(|q|same_dpi(q.dpi,p.dpi)&&p.at>=q.at&&p.at<=q.at+window
            &&dip_distance2(p.origin,q.origin,p.dpi)<=DOUBLE_SLOP_DIP*DOUBLE_SLOP_DIP);
        if double {
            self.first_tap=None;e.action(InputAction::DoubleTap);
        }else{
            self.first_tap=Some(Tap{origin:p.origin,at:p.at,dpi:p.dpi});
            e.action(InputAction::PawLeft);
        }
    }
    fn apply_enhanced(&mut self,event:InputEvent,now:f64,cursor:(i32,i32),dpi:f64,window:f64)->InputEffects{
        let mut e=InputEffects::default();
        if self.paused||event==InputEvent::RightUp{return e;}
        self.cursor(cursor,&mut e);
        if !self.check_press_context(now,dpi,&mut e){return e;}
        if !now.is_finite(){self.first_tap=None;return e;}
        // No click history crosses a DPI rebase or a monotonic clock reset.
        if self.first_tap.is_some_and(|q|!same_dpi(q.dpi,dpi)||now<q.at){self.first_tap=None;}
        match event {
            InputEvent::LeftDown=>{
                if !self.held{
                    self.held=true;self.dragging=false;self.down=Some(cursor);
                    self.press=Some(Press{origin:cursor,at:now,dpi,latest:now,missing_up:None});
                    e.dirty=true;
                }
            }
            InputEvent::LeftUp=>self.finish_press(now,cursor,window,&mut e),
            // Only an observed pressed path can promote on movement. Time
            // promotion uses the scheduled button check, not raw motion.
            InputEvent::Move=>self.maybe_grip(cursor,now,false,&mut e),
            InputEvent::RightDown=>{self.first_tap=None;e.action(InputAction::PawRight);},
            InputEvent::MiddleDown=>{self.first_tap=None;e.action(InputAction::PawBoth);},
            InputEvent::RightUp|InputEvent::Wheel{delta:0,..}=>{},
            InputEvent::Wheel{..}|InputEvent::TouchScroll=>{e.action(InputAction::Roll);}
        }
        e
    }
    pub fn apply(&mut self,event:InputEvent,now:f64,cursor:(i32,i32))->InputEffects{
        self.apply_with_context(event,now,cursor,1.,DEFAULT_DOUBLE_SECONDS)
    }
    pub fn apply_with_context(&mut self,event:InputEvent,now:f64,cursor:(i32,i32),dpi:f64,double_click_seconds:f64)->InputEffects{
        self.apply_with_context_buttons(event,now,cursor,dpi,double_click_seconds,false)
    }
    pub fn apply_with_context_buttons(&mut self,event:InputEvent,now:f64,cursor:(i32,i32),dpi:f64,double_click_seconds:f64,swapped:bool)->InputEffects{
        if !self.enhanced{return self.apply_legacy(event,now,cursor);}
        self.apply_enhanced(event.primary_buttons(swapped),now,cursor,dpi_factor(dpi),double_window(double_click_seconds))
    }
    /// Opt-in contextual drag honors the logical primary button even when
    /// legacy click timing is retained. The ordinary/classic path is untouched.
    pub(crate) fn apply_contextual_legacy_buttons(&mut self,event:InputEvent,now:f64,cursor:(i32,i32),swapped:bool)->InputEffects{
        debug_assert!(!self.enhanced);
        self.apply_legacy(event.primary_buttons(swapped),now,cursor)
    }
    pub fn sample_with_context(&mut self,cursor:(i32,i32),now:f64,dpi:f64,left_pressed:Option<bool>)->InputEffects{
        if !self.enhanced{return self.sample_legacy(cursor,left_pressed);}
        let mut e=InputEffects::default();if self.paused{return e;}
        let dpi=dpi_factor(dpi);self.cursor(cursor,&mut e);
        if !self.check_press_context(now,dpi,&mut e){return e;}
        if !now.is_finite(){self.first_tap=None;return e;}
        if self.first_tap.is_some_and(|q|!same_dpi(q.dpi,dpi)||now<q.at){self.first_tap=None;}
        if !self.held{return e;}
        if let Some(p)=self.press.as_mut(){p.latest=now;}
        match left_pressed{
            Some(false)=>{
                if self.dragging{self.abandon(&mut e);}
                else if let Some(p)=self.press.as_mut(){
                    let at=*p.missing_up.get_or_insert(now);
                    if now>=at+UP_GRACE_SECONDS{self.abandon(&mut e);}
                }
            }
            Some(true)=>{
                if let Some(p)=self.press.as_mut(){p.missing_up=None;}
                self.maybe_grip(cursor,now,true,&mut e);
            }
            None=>self.maybe_grip(cursor,now,false,&mut e),
        }
        e
    }
    /// Compatibility entry point intentionally retains the old no-clock
    /// contract. Enhanced hosts should use the context variant for all
    /// scheduled samples (particularly the hold deadline).
    pub fn sample(&mut self,cursor:(i32,i32),left_pressed:Option<bool>)->InputEffects{
        if !self.enhanced{return self.sample_legacy(cursor,left_pressed);}
        let Some(p)=self.press else{
            let mut e=InputEffects::default();if !self.paused{self.cursor(cursor,&mut e);}return e;
        };
        self.sample_with_context(cursor,p.latest,p.dpi,left_pressed)
    }
    /// A raw primary-down is the only way to start a button hold. Sampled
    /// GetAsyncKeyState repairs a missing release and gates drag; it cannot
    /// synthesize a down. Keep the query lazy outside an actual held state.
    pub fn sample_with_context_button_check(&mut self,cursor:(i32,i32),now:f64,dpi:f64,check:impl FnOnce()->bool)->InputEffects{
        let pressed=if !self.paused&&(self.held||self.dragging||self.down.is_some()){Some(check())}else{None};
        self.sample_with_context(cursor,now,dpi,pressed)
    }
    pub fn sample_with_button_check(&mut self,cursor:(i32,i32),check:impl FnOnce()->bool)->InputEffects{
        let pressed=if !self.paused&&(self.held||self.dragging||self.down.is_some()){Some(check())}else{None};
        self.sample(cursor,pressed)
    }
}
#[derive(Debug,Default)]
pub struct TwoFingerScroll{previous:Option<[(f64,f64);2]>,last:f64,start:f64,acc:(f64,f64)}
impl TwoFingerScroll{
    pub fn reset(&mut self){*self=Self::default();}
    pub fn feed(&mut self,contacts:&[(f64,f64)],t:f64)->bool{
        if contacts.len()!=2||!t.is_finite()||contacts.iter().any(|(x,y)|!x.is_finite()||!y.is_finite()){self.reset();return false;}
        let p=[contacts[0],contacts[1]];let Some(q)=self.previous else{self.previous=Some(p);self.last=t;self.start=t;return false;};let d=|a:(f64,f64),b:(f64,f64)|(a.0-b.0).hypot(a.1-b.1);
        if t<self.last||t-self.last>=0.12||t-self.start>0.5{self.previous=Some(p);self.last=t;self.start=t;self.acc=(0.,0.);return false;}
        self.previous=Some(p);self.last=t;let dx=(p[0].0+p[1].0-q[0].0-q[1].0)*0.5;let dy=(p[0].1+p[1].1-q[0].1-q[1].1)*0.5;
        if dx.abs()>=0.25||dy.abs()>=0.25||(d(p[0],p[1])-d(q[0],q[1])).abs()>1.5*dx.hypot(dy)+0.006{self.acc=(0.,0.);self.start=t;return false;}
        self.acc.0+=dx;self.acc.1+=dy;if self.acc.0.abs()>=0.04||self.acc.1.abs()>=0.04{self.acc=(0.,0.);self.start=t;true}else{false}
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn clicks_drag_release_pause(){let mut s=InputState::default();assert_eq!(s.apply(InputEvent::LeftDown,0.,(10,10)).actions,vec![InputAction::PawLeft]);assert_eq!(s.apply(InputEvent::LeftDown,0.01,(10,10)).actions,vec![InputAction::PawLeft]);assert!(s.apply(InputEvent::Move,0.02,(14,10)).actions.is_empty());assert!(s.sample((12,10),Some(true)).actions.is_empty());assert_eq!(s.sample((13,10),Some(true)).actions,vec![InputAction::DragStart]);assert!(s.sample((13,10),None).actions.is_empty());assert!(s.dragging);assert_eq!(s.sample((13,10),Some(false)).actions,vec![InputAction::Drop]);s.set_paused(true);assert!(!s.apply(InputEvent::RightDown,1.,(0,0)).dirty);}
    #[test]fn lazy_button_query_keeps_actions_state_order_and_sample_clock(){
        use InputEvent::*;
        // Each step compares the existing eager sample contract at the same
        // scheduled time; no move/wheel/click event or dirty signal is merged.
        let mut old=InputState::default();let mut new=InputState::default();
        let mut old_calls=0;let mut new_calls=0;let mut dirty=Vec::new();
        let sequence=[
          (0.,(-1920,300),false,None),
          (0.016,(-1910,300),true,Some(Move)), // missed raw down does not synthesize a paw
          (0.032,(-1900,300),false,Some(Wheel{delta:-120,horizontal:true})),
          (0.048,(-1800,300),true,Some(LeftDown)),
          (0.064,(-1799,300),true,Some(Move)), // under threshold
          (0.080,(-1797,300),true,Some(Move)), // exact drag threshold
          (0.096,(100,250),true,Some(Move)), // cross-monitor drag
          (0.112,(120,250),true,Some(RightDown)),
          (0.128,(130,250),true,Some(MiddleDown)),
          (0.144,(140,250),true,Some(Wheel{delta:120,horizontal:false})),
          (0.160,(150,250),false,None), // missed raw release, repaired by polling
          (0.176,(150,250),false,Some(LeftUp)), // redundant release
          (0.192,(151,250),true,Some(LeftDown)),
          (0.208,(152,250),true,Some(Move)),
          (0.224,(153,250),false,Some(LeftUp)), // actual release arrives before sampling
          (0.240,(153,250),false,Some(TouchScroll)),
          (0.256,(153,250),false,Some(Wheel{delta:0,horizontal:false})),
          (0.272,(153,250),true,None)
        ];
        for (t,p,pressed,event) in sequence{
            if let Some(e)=event{let a=old.apply(e,t,p);let b=new.apply(e,t,p);assert_eq!(a,b);dirty.extend(a.actions);assert_eq!(old,new);}
            old_calls+=1;let a=old.sample(p,Some(pressed));let b=new.sample_with_button_check(p,||{new_calls+=1;pressed});assert_eq!(a,b);assert_eq!(old,new);dirty.extend(a.actions);
        }
        assert_eq!((old_calls,new_calls),(18,10));
        assert_eq!(dirty,vec![InputAction::Roll,InputAction::PawLeft,InputAction::DragStart,InputAction::PawRight,InputAction::PawBoth,InputAction::Roll,InputAction::Drop,InputAction::PawLeft,InputAction::Roll]);
        // A pause cancels a pending drag and resets the cursor sample; no
        // synthetic left click can wake a paused pet. Resume samples normally.
        for s in [&mut old,&mut new]{s.set_paused(true);}
        assert_eq!(old.apply(LeftDown,1.,(80,20)),new.apply(LeftDown,1.,(80,20)));
        assert_eq!(old.sample((80,20),Some(true)),new.sample_with_button_check((80,20),||panic!("paused/no hold must not poll")));assert_eq!(old,new);
        for s in [&mut old,&mut new]{s.set_paused(false);}
        assert_eq!(old.sample((81,20),Some(false)),new.sample_with_button_check((81,20),||panic!("resume/no hold must not poll")));assert_eq!(old,new);
        println!("deterministic_input eager_queries={old_calls} lazy_queries={new_calls} action_trace={dirty:?}");
    }
    #[cfg(windows)]
    #[test]
    #[ignore="native GetAsyncKeyState microbenchmark; run alone on a disposable Windows runner"]
    fn native_button_query_microbenchmark(){
        use std::{hint::black_box,time::Instant};
        const N:usize=250_000;
        let measure=|lazy:bool|{
            let mut state=InputState::default();let mut queries=0usize;
            let start=Instant::now();
            for i in 0..N{
                let p=(i as i32%3840-1920,(i as i32*7)%1080);
                let mut query=||{queries+=1;(unsafe{crate::host::GetAsyncKeyState(1)})<0};
                let effects=if lazy{state.sample_with_button_check(black_box(p),query)}else{let pressed=query();state.sample(black_box(p),Some(pressed))};
                black_box(effects);
            }
            let us=start.elapsed().as_secs_f64()*1e6;
            (us,queries)
        };
        // Alternating paired order, keep all rounds. This is call-path timing,
        // not the application-wide CPU gate or evidence of physical input.
        black_box(measure(false));black_box(measure(true));
        let(mut old,mut new)=(Vec::new(),Vec::new());
        for i in 0..8{
            let(a,b)=if i%2==0{(measure(false),measure(true))}else{let b=measure(true);(measure(false),b)};
            assert_eq!(a.1,N);assert_eq!(b.1,0);
            println!("native_button pair={} eager_us={:.3} lazy_us={:.3} eager_queries={} lazy_queries={}",i+1,a.0,b.0,a.1,b.1);old.push(a.0);new.push(b.0);
        }
        old.sort_by(f64::total_cmp);new.sort_by(f64::total_cmp);
        let(a,b)=((old[3]+old[4])*0.5,(new[3]+new[4])*0.5);
        println!("native_button median_eager_us={a:.3} median_lazy_us={b:.3} calls_per_variant={}",N*8);
        assert!(b<a,"no observable redundant-query microbenchmark improvement");
    }
    #[test]fn scroll_intents_and_directions(){let mut s=InputState::default();assert_eq!(s.apply(InputEvent::Wheel{delta:-1,horizontal:true},1.,(0,0)).actions,vec![InputAction::Roll]);assert_eq!(s.apply(InputEvent::TouchScroll,1.1,(0,0)).actions,vec![InputAction::Roll]);assert_eq!(s.apply(InputEvent::TouchScroll,1.7,(0,0)).actions,vec![InputAction::Roll]);assert!(s.apply(InputEvent::Move,1.8,(0,0)).actions.is_empty());}
    #[test]fn ptp_real_motion_and_no_pinch(){let mut p=TwoFingerScroll::default();assert!(!p.feed(&[(0.2,0.3),(0.4,0.3)],1.));assert!(!p.feed(&[(0.2,0.32),(0.4,0.32)],1.02));assert!(p.feed(&[(0.2,0.35),(0.4,0.35)],1.04));p.reset();assert!(!p.feed(&[(0.2,0.3),(0.4,0.3)],2.));assert!(!p.feed(&[(0.1,0.3),(0.5,0.3)],2.02));assert!(!p.feed(&[(0.1,0.5),(0.5,0.5)],2.5));assert!(!p.feed(&[(0.1,0.5)],2.52));}
}

#[cfg(test)]
mod enhanced_primary_tests {
    use super::*;
    fn enabled()->InputState{let mut x=InputState::default();x.set_enhanced(true);x}
    fn raw(x:&mut InputState,event:InputEvent,t:f64,p:(i32,i32),dpi:f64)->InputEffects{
        x.apply_with_context(event,t,p,dpi,0.5)
    }
    #[test]
    fn default_off_and_physical_right_up_are_legacy_compatible(){
        let mut x=InputState::default();
        assert!(!x.enhanced());
        assert_eq!(x.apply_with_context_buttons(InputEvent::LeftDown,1.,(0,0),2.,0.9,true).actions,vec![InputAction::PawLeft]);
        let before=x.last_cursor;
        assert_eq!(x.apply_with_context_buttons(InputEvent::RightUp,1.01,(80,80),2.,0.9,true),InputEffects::default());
        assert_eq!(x.last_cursor,before);
        assert!(x.held);
        assert!(x.hold_deadline().is_none());
        assert_eq!(x.sample_with_context((3,0),1.02,2.,Some(true)).actions,vec![InputAction::DragStart]);
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.03,(3,0),1.).actions,vec![InputAction::Drop]);
    }
    #[test]
    fn click_only_on_release_and_double_down_to_down_window(){
        let mut x=enabled();let p=(100,200);
        let down=raw(&mut x,InputEvent::LeftDown,1.,p,1.);
        assert!(down.dirty&&down.actions.is_empty()&&x.held&&!x.dragging);
        assert_eq!(x.hold_deadline(),Some(1.+HOLD_SECONDS));
        // Duplicate physical Down must not move the timing origin.
        assert!(raw(&mut x,InputEvent::LeftDown,1.025,p,1.).actions.is_empty());
        assert_eq!(x.hold_deadline(),Some(1.+HOLD_SECONDS));
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.05,p,1.).actions,vec![InputAction::PawLeft]);
        assert!(!x.held&&!x.dragging&&x.hold_deadline().is_none());
        assert!(raw(&mut x,InputEvent::LeftUp,1.06,p,1.).actions.is_empty());
        // At the configured boundary, and with an exactly 12 DIP shift.
        assert!(raw(&mut x,InputEvent::LeftDown,1.5,(112,200),1.).actions.is_empty());
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.52,(112,200),1.).actions,vec![InputAction::DoubleTap]);
        // A completed double consumes the pair: a third click is a single.
        raw(&mut x,InputEvent::LeftDown,1.6,p,1.);
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.65,p,1.).actions,vec![InputAction::PawLeft]);
        // Same location beyond the actual system window is not a double.
        raw(&mut x,InputEvent::LeftDown,2.11,p,1.);
        assert_eq!(raw(&mut x,InputEvent::LeftUp,2.13,p,1.).actions,vec![InputAction::PawLeft]);
        // Within time but too far to form a pair.
        raw(&mut x,InputEvent::LeftDown,2.2,(113,200),1.);
        assert_eq!(raw(&mut x,InputEvent::LeftUp,2.23,(113,200),1.).actions,vec![InputAction::PawLeft]);
        // A shorter configured double-click window is honored.
        let mut x=enabled();
        x.apply_with_context(InputEvent::LeftDown,3.,p,1.,0.2);
        x.apply_with_context(InputEvent::LeftUp,3.05,p,1.,0.2);
        x.apply_with_context(InputEvent::LeftDown,3.21,p,1.,0.2);
        assert_eq!(x.apply_with_context(InputEvent::LeftUp,3.24,p,1.,0.2).actions,vec![InputAction::PawLeft]);
    }
    #[test]
    fn stationary_hold_is_timed_not_a_click_and_query_stays_lazy(){
        let mut x=enabled();let p=(300,300);
        assert!(x.sample_with_context_button_check(p,0.,1.,||panic!("idle query")).actions.is_empty());
        raw(&mut x,InputEvent::LeftDown,1.,p,1.);
        let deadline=x.hold_deadline().unwrap();
        assert!(x.sample_with_context_button_check(p,deadline-0.0001,1.,||true).actions.is_empty());
        assert!(x.held&&!x.dragging);
        assert!(x.sample_with_context(p,deadline,1.,None).actions.is_empty());
        let at=x.sample_with_context_button_check(p,deadline,1.,||true);
        assert!(at.dirty&&x.dragging&&x.hold_deadline().is_none());
        assert_eq!(at.actions,vec![InputAction::DragStart]);
        assert!(x.sample_with_context_button_check(p,deadline+0.1,1.,||true).actions.is_empty());
        assert_eq!(raw(&mut x,InputEvent::LeftUp,deadline+0.2,p,1.).actions,vec![InputAction::Drop]);
        assert!(x.sample_with_context_button_check(p,deadline+0.3,1.,||panic!("released query")).actions.is_empty());
        assert!(!x.held&&!x.dragging);
    }
    #[test]
    fn dip_threshold_and_same_frame_down_up_at_five_scales(){
        for dpi in [1.0_f64,1.25,1.5,1.75,2.]{
            let mut x=enabled();let p=(-1700,100);let edge=(5.*dpi).ceil() as i32;
            let before=(p.0+edge-1,p.1);let at=(p.0+edge,p.1);
            raw(&mut x,InputEvent::LeftDown,1.,p,dpi);
            assert!(raw(&mut x,InputEvent::Move,1.025,before,dpi).actions.is_empty(),"dpi {dpi}");
            assert_eq!(raw(&mut x,InputEvent::Move,1.05,at,dpi).actions,vec![InputAction::DragStart],"dpi {dpi}");
            // Coming back to the start cannot turn an observed drag into a click.
            assert_eq!(raw(&mut x,InputEvent::LeftUp,1.06,p,dpi).actions,vec![InputAction::Drop]);
            raw(&mut x,InputEvent::LeftDown,2.,p,dpi);
            assert!(raw(&mut x,InputEvent::LeftUp,2.001,at,dpi).actions.is_empty(),"same frame drag {dpi}");
            assert!(!x.held&&!x.dragging);
            raw(&mut x,InputEvent::LeftDown,3.,p,dpi);
            assert_eq!(raw(&mut x,InputEvent::LeftUp,3.02,before,dpi).actions,vec![InputAction::PawLeft]);
            raw(&mut x,InputEvent::LeftDown,4.,p,dpi);
            assert_eq!(x.sample_with_context(at,4.05,dpi,Some(true)).actions,vec![InputAction::DragStart]);
            assert_eq!(raw(&mut x,InputEvent::LeftUp,4.06,at,dpi).actions,vec![InputAction::Drop]);
            raw(&mut x,InputEvent::LeftDown,5.,p,dpi);
            assert!(raw(&mut x,InputEvent::LeftUp,5.+HOLD_SECONDS,p,dpi).actions.is_empty(),"unsampled long press is not tap");
        }
    }
    #[test]
    fn missing_up_grace_allows_raw_release_but_never_synthesizes_tap(){
        let mut x=enabled();let p=(300,300);
        raw(&mut x,InputEvent::LeftDown,1.,p,1.);
        assert!(x.sample_with_context(p,1.04,1.,Some(false)).actions.is_empty());
        assert!(x.held&&!x.dragging);
        assert_eq!(x.hold_deadline(),Some(1.04+UP_GRACE_SECONDS));
        // Real release message wins the race with the key-state probe.
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.05,p,1.).actions,vec![InputAction::PawLeft]);
        raw(&mut x,InputEvent::LeftDown,1.2,p,1.);
        assert!(x.sample_with_context(p,1.25,1.,Some(false)).actions.is_empty());
        assert!(x.sample_with_context(p,1.25+UP_GRACE_SECONDS,1.,Some(false)).actions.is_empty());
        assert!(!x.held&&!x.dragging&&x.hold_deadline().is_none());
        assert!(raw(&mut x,InputEvent::LeftUp,1.30,p,1.).actions.is_empty());
        // Missed release cleared double-click history, not only held state.
        raw(&mut x,InputEvent::LeftDown,1.4,p,1.);
        assert_eq!(raw(&mut x,InputEvent::LeftUp,1.45,p,1.).actions,vec![InputAction::PawLeft]);
        raw(&mut x,InputEvent::LeftDown,2.,p,1.);
        let d=x.hold_deadline().unwrap();
        assert_eq!(x.sample_with_context(p,d,1.,Some(true)).actions,vec![InputAction::DragStart]);
        assert_eq!(x.sample_with_context(p,d+0.1,1.,Some(false)).actions,vec![InputAction::Drop]);
        assert!(x.sample_with_context(p,d+0.2,1.,Some(true)).actions.is_empty());
        assert!(!x.held&&!x.dragging);
    }
    #[test]
    fn rebase_pause_toggle_and_backwards_clock_clear_contact(){
        let mut x=enabled();let p=(300,300);
        raw(&mut x,InputEvent::LeftDown,1.,p,1.);
        assert!(x.sample_with_context(p,1.02,1.5,Some(true)).actions.is_empty());
        assert!(!x.held&&x.hold_deadline().is_none());
        assert!(raw(&mut x,InputEvent::LeftUp,1.03,p,1.5).actions.is_empty());
        raw(&mut x,InputEvent::LeftDown,2.,p,1.5);
        let d=x.hold_deadline().unwrap();x.sample_with_context(p,d,1.5,Some(true));
        assert!(x.dragging);x.set_enhanced(true);assert!(x.dragging);
        assert_eq!(x.sample_with_context(p,d-0.01,1.5,Some(true)).actions,vec![InputAction::Drop]);
        raw(&mut x,InputEvent::LeftDown,3.,p,1.5);
        let d=x.hold_deadline().unwrap();x.sample_with_context(p,d,1.5,Some(true));
        assert_eq!(x.sample_with_context(p,d+0.01,2.,Some(true)).actions,vec![InputAction::Drop]);
        raw(&mut x,InputEvent::LeftDown,4.,p,2.);
        x.set_paused(true);assert!(x.enhanced());
        assert!(!x.held&&!x.dragging&&x.hold_deadline().is_none());
        assert_eq!(raw(&mut x,InputEvent::LeftUp,4.05,p,2.),InputEffects::default());
        x.set_paused(false);
        raw(&mut x,InputEvent::LeftDown,5.,p,2.);
        assert_ne!(x.hold_deadline(),None);x.set_enhanced(false);
        assert!(!x.held&&!x.dragging&&x.hold_deadline().is_none());
        assert_eq!(raw(&mut x,InputEvent::LeftDown,6.,p,2.).actions,vec![InputAction::PawLeft]);
    }
    #[test]
    fn swapped_primary_and_original_secondary(){
        let mut x=enabled();let p=(300,300);
        let f=|x:&mut InputState,e,t|x.apply_with_context_buttons(e,t,p,1.,0.5,true);
        assert_eq!(f(&mut x,InputEvent::LeftDown,1.).actions,vec![InputAction::PawRight]);
        assert!(!x.held&&x.hold_deadline().is_none());
        assert!(f(&mut x,InputEvent::LeftUp,1.02).actions.is_empty());
        assert!(f(&mut x,InputEvent::RightDown,2.).actions.is_empty()&&x.held);
        assert_eq!(f(&mut x,InputEvent::RightUp,2.03).actions,vec![InputAction::PawLeft]);
        f(&mut x,InputEvent::RightDown,2.2);
        assert_eq!(f(&mut x,InputEvent::RightUp,2.23).actions,vec![InputAction::DoubleTap]);
        assert!(!x.held);
        assert_eq!(f(&mut x,InputEvent::MiddleDown,3.).actions,vec![InputAction::PawBoth]);
    }
}
#[cfg(windows)]mod win{
use super::{InputEvent,TwoFingerScroll};use std::{collections::HashMap,mem::{size_of,offset_of},ptr,slice};
use windows::{core::Result,Win32::{Foundation::{HANDLE,HWND},Devices::HumanInterfaceDevice::*,UI::{Input::*,WindowsAndMessaging::*}}};
const MAX_INPUT:usize=1024*1024;const MAX_PREP:usize=64*1024;
fn words(n:usize)->usize{(n+size_of::<usize>()-1)/size_of::<usize>()}
fn register(hwnd:HWND,page:u16,usage:u16,on:bool)->Result<()>{let flags=if on{RAWINPUTDEVICE_FLAGS(RIDEV_INPUTSINK.0|RIDEV_DEVNOTIFY.0)}else{RIDEV_REMOVE};let d=RAWINPUTDEVICE{usUsagePage:page,usUsage:usage,dwFlags:flags,hwndTarget:if on{hwnd}else{HWND::default()}};unsafe{RegisterRawInputDevices(&[d],size_of::<RAWINPUTDEVICE>() as u32)}}
#[derive(Clone,Copy)]struct Axis{min:i32,max:i32,bits:u16}
impl Axis{fn normalize(self,v:u32)->Option<f64>{let value=if self.min<0&&(1..32).contains(&self.bits){let sh=32-self.bits;((v<<sh) as i32>>sh) as f64}else if self.min<0{f64::from(v as i32)}else{f64::from(v)};let n=(value-f64::from(self.min))/(f64::from(self.max)-f64::from(self.min));if(-0.01..=1.01).contains(&n){Some(n.clamp(0.,1.))}else{None}}}
struct PtpDevice{data:Vec<usize>,links:u16,report_len:usize,x:Axis,y:Axis,scroll:TwoFingerScroll}
impl PtpDevice{
fn new(h:HANDLE)->Option<Self>{if h.is_invalid(){return None;}let mut n=0u32;let r=unsafe{GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,None,&mut n)};if r==u32::MAX||n==0||(n as usize)>MAX_PREP{return None;}let mut data=vec![0usize;words(n as usize)];let got=unsafe{GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,Some(data.as_mut_ptr().cast()),&mut n)};if got==u32::MAX||got==0||(got as usize)>data.len()*size_of::<usize>(){return None;}
let pp=PHIDP_PREPARSED_DATA(data.as_ptr() as isize);let mut caps=HIDP_CAPS::default();if unsafe{HidP_GetCaps(pp,&mut caps)}!=HIDP_STATUS_SUCCESS||caps.UsagePage!=0x0d||caps.Usage!=0x05||caps.NumberLinkCollectionNodes>256||caps.InputReportByteLength==0{return None;}
let mut n=caps.NumberInputValueCaps;if n>2048{return None;}let mut vc=vec![HIDP_VALUE_CAPS::default();usize::from(n)];let mut x=None;let mut y=None;
if n>0&&unsafe{HidP_GetValueCaps(HidP_Input,vc.as_mut_ptr(),&mut n,pp)}==HIDP_STATUS_SUCCESS{for c in vc.iter().take(usize::from(n)){if c.UsagePage!=1||c.LogicalMax<=c.LogicalMin{continue;}let(lo,hi)=unsafe{if c.IsRange.0!=0{(c.Anonymous.Range.UsageMin,c.Anonymous.Range.UsageMax)}else{let u=c.Anonymous.NotRange.Usage;(u,u)}};let a=Axis{min:c.LogicalMin,max:c.LogicalMax,bits:c.BitSize};if lo<=0x30&&hi>=0x30&&x.is_none(){x=Some(a);}if lo<=0x31&&hi>=0x31&&y.is_none(){y=Some(a);}}}
let fallback=Axis{min:0,max:4096,bits:16};Some(Self{data,links:caps.NumberLinkCollectionNodes,report_len:usize::from(caps.InputReportByteLength),x:x.unwrap_or(fallback),y:y.unwrap_or(fallback),scroll:TwoFingerScroll::default()})}
fn report(&mut self,r:&mut[u8],now:f64)->bool{if r.len()!=self.report_len{self.scroll.reset();return false;}let pp=PHIDP_PREPARSED_DATA(self.data.as_ptr() as isize);let mut points=[(0.,0.);2];let mut count=0usize;
for link in 1..self.links{let mut usages=[0u16;16];let mut n=16u32;if unsafe{HidP_GetUsages(HidP_Input,0x0d,link,usages.as_mut_ptr(),&mut n,pp,r)}!=HIDP_STATUS_SUCCESS||!usages.iter().take(n as usize).any(|u|*u==0x42){continue;}let(mut x,mut y)=(0u32,0u32);if unsafe{HidP_GetUsageValue(HidP_Input,1,link,0x30,&mut x,pp,r)}!=HIDP_STATUS_SUCCESS||unsafe{HidP_GetUsageValue(HidP_Input,1,link,0x31,&mut y,pp,r)}!=HIDP_STATUS_SUCCESS{continue;}let(Some(x),Some(y))=(self.x.normalize(x),self.y.normalize(y))else{self.scroll.reset();return false;};if count==2{self.scroll.reset();return false;}points[count]=(x,y);count+=1;}
self.scroll.feed(&points[..count],now)}
}
pub struct RawInput{hwnd:HWND,enabled:bool,mouse_registered:bool,ptp_registered:bool,raw:Vec<usize>,devices:HashMap<usize,Option<PtpDevice>>}
impl RawInput{
pub fn new(hwnd:HWND)->Self{Self{hwnd,enabled:false,mouse_registered:false,ptp_registered:false,raw:Vec::new(),devices:HashMap::new()}}
pub fn touchpad_available(&self)->bool{self.ptp_registered&&self.enabled}
pub fn listen(&mut self,on:bool)->Result<()>{if on{if !self.mouse_registered{register(self.hwnd,1,2,true)?;self.mouse_registered=true;}self.enabled=true;if !self.ptp_registered{self.ptp_registered=register(self.hwnd,0x0d,0x05,true).is_ok();}}else{self.enabled=false;self.devices.clear();self.raw.clear();self.raw.shrink_to_fit();if self.ptp_registered&&register(self.hwnd,0x0d,0x05,false).is_ok(){self.ptp_registered=false;}if self.mouse_registered{register(self.hwnd,1,2,false)?;self.mouse_registered=false;}}Ok(())}
pub fn device_change(&mut self,h:HANDLE){self.devices.remove(&(h.0 as usize));}
pub fn dispatch(&mut self,h:HRAWINPUT,now:f64)->Vec<InputEvent>{let mut events=Vec::new();if !self.enabled{return events;}let hs=size_of::<RAWINPUTHEADER>();let off=offset_of!(RAWINPUT,data);let mut n=0u32;
if unsafe{GetRawInputData(h,RID_INPUT,None,&mut n,hs as u32)}!=0||(n as usize)<hs||(n as usize)>MAX_INPUT{return events;}
self.raw.resize(words(n as usize),0);let got=unsafe{GetRawInputData(h,RID_INPUT,Some(self.raw.as_mut_ptr().cast()),&mut n,hs as u32)};if got==u32::MAX||(got as usize)<hs||(got as usize)>self.raw.len()*size_of::<usize>(){return events;}
let header=unsafe{ptr::read_unaligned(self.raw.as_ptr().cast::<RAWINPUTHEADER>())};let len=header.dwSize as usize;if len<off||len>got as usize{return events;}
let bytes=unsafe{slice::from_raw_parts_mut(self.raw.as_mut_ptr().cast::<u8>(),len)};let payload=&mut bytes[off..];
if header.dwType==RIM_TYPEMOUSE.0{if payload.len()<size_of::<RAWMOUSE>(){return events;}let m=unsafe{ptr::read_unaligned(payload.as_ptr().cast::<RAWMOUSE>())};let b=unsafe{m.Anonymous.Anonymous};let f=u32::from(b.usButtonFlags);
if m.lLastX!=0||m.lLastY!=0||m.usFlags.0&MOUSE_MOVE_ABSOLUTE.0!=0{events.push(InputEvent::Move);}if f&RI_MOUSE_LEFT_BUTTON_DOWN!=0{events.push(InputEvent::LeftDown);}if f&RI_MOUSE_LEFT_BUTTON_UP!=0{events.push(InputEvent::LeftUp);}if f&RI_MOUSE_RIGHT_BUTTON_DOWN!=0{events.push(InputEvent::RightDown);}if f&RI_MOUSE_RIGHT_BUTTON_UP!=0{events.push(InputEvent::RightUp);}if f&RI_MOUSE_MIDDLE_BUTTON_DOWN!=0{events.push(InputEvent::MiddleDown);}if f&RI_MOUSE_WHEEL!=0{events.push(InputEvent::Wheel{delta:b.usButtonData as i16,horizontal:false});}if f&RI_MOUSE_HWHEEL!=0{events.push(InputEvent::Wheel{delta:b.usButtonData as i16,horizontal:true});}
}else if header.dwType==RIM_TYPEHID.0&&self.ptp_registered{let start=offset_of!(RAWHID,bRawData);if payload.len()<start{return events;}let size=u32::from_ne_bytes(payload[..4].try_into().unwrap()) as usize;let count=u32::from_ne_bytes(payload[4..8].try_into().unwrap()) as usize;if size==0||count==0||count>256{return events;}let Some(end)=size.checked_mul(count).and_then(|s|s.checked_add(start))else{return events;};if end>payload.len(){return events;}let key=header.hDevice.0 as usize;let dev=self.devices.entry(key).or_insert_with(||PtpDevice::new(header.hDevice));if let Some(dev)=dev{for report in payload[start..end].chunks_exact_mut(size){if dev.report(report,now){events.push(InputEvent::TouchScroll);}}}}
events}
}
impl Drop for RawInput{fn drop(&mut self){let _=self.listen(false);}}
}
#[cfg(windows)]pub use win::RawInput;
