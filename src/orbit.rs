//! Host-side circular gesture recognition and recovery.
//! All input and state are local; no asset, image, cursor or cache changes.
//! Circle detection is geometry of the pointer, never the moving pet.
use std::{collections::hash_map::RandomState, f64::consts::{PI, TAU}, hash::BuildHasher};

const CAPACITY: usize = 192;
const MIN_INTERVAL: f64 = 1.0 / 160.0;
const MIN_LAP: f64 = 0.20;
const MAX_LAP: f64 = 1.20;
const PAUSE: f64 = 0.20;
const FULL_TURN_EPS: f64 = 1e-8;

type Point = (f64, f64);
#[inline]
fn finite(p: Point) -> bool { p.0.is_finite() && p.1.is_finite() }
#[inline]
fn dist2(a: Point, b: Point) -> f64 { let x = a.0-b.0; let y = a.1-b.1; x*x+y*y }
#[inline]
fn sub(a: Point, b: Point) -> Point { (a.0-b.0, a.1-b.1) }
#[inline]
fn turn(a: Point, b: Point) -> f64 { (a.0*b.1-a.1*b.0).atan2(a.0*b.0+a.1*b.1) }

#[derive(Clone,Copy,Default,Debug)]
struct Sample { point: Point, time: f64 }

/// Single stack/inline ring. No allocation during input collection.
struct Trace { points: [Sample; CAPACITY], head: usize, len: usize }
impl Default for Trace {
    fn default() -> Self { Self { points: [Sample::default(); CAPACITY], head: 0, len: 0 } }
}
impl Trace {
    fn clear(&mut self) { self.len=0; self.head=0; }
    fn at(&self,i:usize)->Sample { debug_assert!(i<self.len); self.points[(self.head+i)%CAPACITY] }
    fn last(&self)->Option<Sample> { self.len.checked_sub(1).map(|i|self.at(i)) }
    fn discard(&mut self,n:usize) { debug_assert!(n<=self.len); self.head=(self.head+n)%CAPACITY; self.len-=n; }
    fn push(&mut self,p:Sample) {
        if self.len==CAPACITY { self.discard(1); }
        self.points[(self.head+self.len)%CAPACITY]=p;
        self.len+=1;
    }
    fn cut_at(&mut self, crossing: usize, boundary: Sample) {
        // Keep actual samples *after* the crossing. The fractional boundary
        // prevents a frame of overshoot being lost on every counted lap.
        self.discard(crossing);
        if boundary.time < self.at(0).time {
            debug_assert!(self.len<CAPACITY);
            self.head=(self.head+CAPACITY-1)%CAPACITY;
            self.points[self.head]=boundary;
            self.len+=1;
        }
    }
}

#[derive(Clone,Copy,Debug)]
struct Crossing { index: usize, sample: Sample }
#[derive(Clone,Copy,Debug)]
struct Fit { clockwise: bool, center: Point, crossing: Crossing }

/// Test bounded closed suffixes; reject straight or nearly straight paths,
/// self-crossings through the center, spirals and angular backtracking.
/// Center is independent of the moving companion. Whitening a covariance
/// ellipse makes phase measurement tolerant of rotated/flattened ovals.
fn closed_lap(trace:&Trace, from:usize, size:f64, fixed_center:Option<Point>)->Option<Fit> {
    if trace.len-from<7 { return None; }
    let begin=trace.at(from); let end=trace.last()?;
    let age=end.time-begin.time;
    if !(MIN_LAP..=MAX_LAP).contains(&age) || dist2(end.point,begin.point)>(size*1.52+12.).powi(2) { return None; }

    // Work relative to the start, which avoids cancellation in coordinates
    // on a far-offset monitor. Accumulate bounds and second moments.
    let mut lo=(0.0_f64,0.0_f64); let mut hi=lo;
    let (mut sx,mut sy,mut xx,mut xy,mut yy)=(0.,0.,0.,0.,0.);
    let mut path=0.; let mut previous=begin.point;
    for i in from..trace.len {
        let p=trace.at(i).point; let (x,y)=sub(p,begin.point);
        lo.0=lo.0.min(x); lo.1=lo.1.min(y); hi.0=hi.0.max(x); hi.1=hi.1.max(y);
        sx+=x; sy+=y; xx+=x*x; xy+=x*y; yy+=y*y;
        path+=dist2(p,previous).sqrt(); previous=p;
    }
    let radii=((hi.0-lo.0)*0.5,(hi.1-lo.1)*0.5);
    let major=radii.0.max(radii.1); let minor=radii.0.min(radii.1);
    if major<(size*0.15).max(8.) || major>size*2.+12.
        || minor<(size*0.065).max(4.5) || minor<major*0.21
        || path/age<size*0.68 {
        return None;
    }
    let n=(trace.len-from) as f64; let mx=sx/n; let my=sy/n;
    let a=(xx/n-mx*mx).max(0.); let b=xy/n-mx*my; let c=(yy/n-my*my).max(0.);
    let anisotropy=(a-c).hypot(2.*b);
    let long=(a+c+anisotropy)*0.5; let short=(a+c-anisotropy)*0.5;
    if !long.is_finite() || short<long*0.065 || short<=0. { return None; }
    let angle=0.5*(2.*b).atan2(a-c);
    let (sn,cs)=angle.sin_cos();
    let (u,v)=(long.sqrt(),short.sqrt());
    let local_center=(begin.point.0+(lo.0+hi.0)*0.5,begin.point.1+(lo.1+hi.1)*0.5);
    // One center/ray reference from the first qualifying revolution. A
    // different center fit on every lap can shift the crossing a few
    // degrees each time. Small hand drift is admissible; excessive shift
    // invalidates the run instead of silently creating angular progress.
    let center=fixed_center.unwrap_or(local_center);
    if dist2(center,local_center)>(major*0.43).max(4.).powi(2){return None}
    let normalized=|p:Point| { let (x,y)=sub(p,center); ((cs*x+sn*y)/u,(-sn*x+cs*y)/v) };
    let first_ray=normalized(begin.point);
    let mut prior=first_ray;
    let mut prior_sample=begin;
    let mut min_r=dist2(prior,(0.,0.)); let mut max_r=min_r;
    let mut phase=0.; let mut travel=0.;
    let mut positive=None; let mut negative=None;
    for i in from+1..trace.len {
        let s=trace.at(i); let ray=normalized(s.point);
        let r=dist2(ray,(0.,0.)); min_r=min_r.min(r); max_r=max_r.max(r);
        let step=turn(prior,ray);
        // A segment passing close to the center must not contribute a large
        // invented turn. Fast normal mouse circles still fit at 30 Hz.
        if step.abs()>PI*0.78 { return None; }
        let next=phase+step;
        let boundary=|direction:f64| {
            // Intersect the Cartesian chord with the original ray.
            // Angle interpolation along a chord is not linear and accumulates
            // small errors across laps at arbitrary display rates.
            let before=first_ray.0*prior.1-first_ray.1*prior.0;
            let after=first_ray.0*ray.1-first_ray.1*ray.0;
            let denominator=before-after;
            let f=if denominator.abs()>1e-12{(before/denominator).clamp(0.,1.)}
                else{((direction*TAU-phase)/step).clamp(0.,1.)};
            let p=(prior_sample.point.0+(s.point.0-prior_sample.point.0)*f,
                   prior_sample.point.1+(s.point.1-prior_sample.point.1)*f);
            let time=prior_sample.time+(s.time-prior_sample.time)*f;
            Crossing{index:i,sample:Sample{point:p,time}}
        };
        if positive.is_none() && step>0. && phase<TAU-FULL_TURN_EPS && next>=TAU-FULL_TURN_EPS {
            positive=Some(boundary(1.));
        }
        if negative.is_none() && step<0. && phase> -TAU+FULL_TURN_EPS && next<= -TAU+FULL_TURN_EPS {
            negative=Some(boundary(-1.));
        }
        phase=next; travel+=step.abs(); prior=ray; prior_sample=s;
    }
    if min_r<0.12 || min_r<max_r*0.14 || phase.abs()<TAU-FULL_TURN_EPS
        || phase.abs()>TAU*1.28 || phase.abs()<travel*0.87 {
        return None;
    }
    let clockwise=phase>0.; // screen y grows downward
    let crossing=if clockwise{positive?}else{negative?};
    // A complete loop has no uncertainty from overlapping partial windows.
    // Do not accept one that crossed well before the current sample.
    if end.time-crossing.sample.time>0.080
        || dist2(crossing.sample.point,begin.point)>(major*0.34).max(4.).powi(2) { return None; }
    Some(Fit{clockwise,center,crossing})
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum OrbitSignal { None, Tracking, Trigger{clockwise:bool,laps:u8} }

struct Count {
    target:u8, laps:u8, clockwise:bool, center:Point, backtrack:f64, phase:f64,
}
pub(crate) struct OrbitDetector {
    trace:Trace,
    count:Option<Count>,
    size:Option<f64>,
    last_seen:Option<f64>,
    last_move:Option<f64>,
    random:RandomState,
    nonce:u64,
    #[cfg(test)] forced:Option<u8>,
}
impl Default for OrbitDetector {
    fn default() -> Self { Self { trace:Trace::default(),count:None,size:None,last_seen:None,last_move:None,
        random:RandomState::new(),nonce:0,#[cfg(test)]forced:None } }
}
impl OrbitDetector {
    /// For a deterministic trajectory fixture, target exactly 3/4/5 without
    /// modifying production random selection.
    #[cfg(test)]
    pub(crate) fn with_target(laps:u8)->Self {
        assert!((3..=5).contains(&laps));
        Self{forced:Some(laps),..Self::default()}
    }
    fn choose_target(&mut self)->u8 {
        #[cfg(test)] if let Some(n)=self.forced{return n}
        // RandomState supplies a session-local seed; one hash per verified
        // first lap, no RNG or heap activity per frame. Rejection of the
        // single excess u64 value avoids even a theoretical modulo bias.
        loop {
            self.nonce=self.nonce.wrapping_add(1);
            let n=self.random.hash_one(self.nonce);
            if n!=u64::MAX { return 3+(n%3) as u8; }
        }
    }
    /// Cancel geometry at lifecycle/monitor/press boundaries. Retain the
    /// session random state, not an in-progress random target.
    pub(crate) fn reset(&mut self) {
        self.trace.clear(); self.count=None; self.size=None;
        self.last_seen=None; self.last_move=None;
    }
    fn seed(&mut self,p:Sample,size:f64) {
        self.reset(); self.size=Some(size); self.last_seen=Some(p.time);
        self.last_move=Some(p.time); self.trace.push(p);
    }
    fn status(&self)->OrbitSignal { if self.count.is_some(){OrbitSignal::Tracking}else{OrbitSignal::None} }
    fn first_fit(&self,size:f64)->Option<Fit> {
        let end=self.trace.last()?;
        if self.trace.len<7{return None}
        // Most ordinary movements are rejected by the cheap endpoint test.
        // Keep the closest bounded set of plausible starting samples; a
        // high-Hz partial arc cannot crowd out the actual closing point.
        // Whole-trace cheap rejection cannot remove a valid suffix: an
        // actual closed orbit needs spatial extent along both axes and
        // departure from a straight line. Avoid repeated fits for the
        // common pointer tracking / straight shake cases.
        let first=self.trace.at(0).point;
        let mut lo=first;let mut hi=first;
        let ray=sub(end.point,first);let ray2=dist2(ray,(0.,0.));
        let mut max_cross=0.0_f64;
        for i in 1..self.trace.len{
            let p=self.trace.at(i).point;
            lo.0=lo.0.min(p.0);lo.1=lo.1.min(p.1);
            hi.0=hi.0.max(p.0);hi.1=hi.1.max(p.1);
            let q=sub(p,first);max_cross=max_cross.max((ray.0*q.1-ray.1*q.0).abs());
        }
        if (hi.0-lo.0).min(hi.1-lo.1)<(size*0.065).max(4.5)*2.
            || (ray2>1.&&(max_cross*max_cross)<ray2*1.0) {return None}
        let near=(size*1.52+12.).powi(2);
        let mut candidates=[(f64::INFINITY,usize::MAX);8];
        for i in (0..=self.trace.len-7).rev() {
            let p=self.trace.at(i); let age=end.time-p.time;
            if age<MIN_LAP {continue}
            if age>MAX_LAP {break}
            let d=dist2(p.point,end.point);
            if d>near {continue}
            if let Some(j)=candidates.iter().position(|&(other,_)|d<other) {
                candidates.copy_within(j..7,j+1);
                candidates[j]=(d,i);
            }
        }
        for (_,i) in candidates{
            if i==usize::MAX{break}
            if let Some(fit)=closed_lap(&self.trace,i,size,None){return Some(fit)}
        }
        None
    }
    /// now: monotonically increasing seconds, point and size: logical
    /// desktop pixels. The host must reset on monitor/DPI, pause, button,
    /// wheel and coat changes. A normal stationary sample may cancel a run.
    pub(crate) fn sample(&mut self,point:Point,now:f64,size:f64)->OrbitSignal {
        if !finite(point)||!now.is_finite()||!size.is_finite()||!(10.0..=500.0).contains(&size) {
            self.reset();return OrbitSignal::None;
        }
        let incoming=Sample{point,time:now};
        if self.size!=Some(size)||self.last_seen.is_none_or(|t|now<t||now-t>PAUSE) {
            self.seed(incoming,size);return OrbitSignal::None;
        }
        self.last_seen=Some(now);
        let Some(last)=self.trace.last() else {self.seed(incoming,size);return OrbitSignal::None};
        let movement=dist2(point,last.point);
        let fine_close=self.count.as_ref().is_some_and(|c|c.phase>TAU*0.87)&&movement>1e-8;
        if movement<0.65*0.65&&!fine_close {
            if self.last_move.is_some_and(|t|now-t>=PAUSE) {
                self.trace.clear();self.trace.push(incoming);self.count=None;self.last_move=None;
            }
            return self.status();
        }
        // A motion following a pause begins a fresh trace at the new point,
        // not a fictitious chord spanning the previous stopped orbit.
        if self.last_move.is_none() {
            self.seed(incoming,size);return OrbitSignal::None;
        }
        if movement>(size*3.+24.).powi(2) {
            self.seed(incoming,size);return OrbitSignal::None;
        }
        self.last_move=Some(now);
        if now-last.time<MIN_INTERVAL {return self.status();}

        if let Some(c)=self.count.as_mut() {
            let angle=turn(sub(last.point,c.center),sub(point,c.center));
            // Small hand jitter can backtrack briefly. A sustained reversal
            // cancels the entire run (never count the opposite direction).
            let along=if c.clockwise{angle}else{-angle};
            c.backtrack=(c.backtrack-along).max(0.);
            c.phase+=along;
            if c.backtrack>0.46 || angle.abs()>PI*0.78
                || now-self.trace.at(0).time>MAX_LAP {
                self.seed(incoming,size);return OrbitSignal::None;
            }
        }
        if self.count.is_some()&&self.trace.len==CAPACITY{
            // Never drop the previous crossing while counting a lap.
            self.seed(incoming,size);return OrbitSignal::None;
        }
        self.trace.push(incoming);
        if self.count.is_none(){
            while self.trace.len>1&&now-self.trace.at(0).time>MAX_LAP{self.trace.discard(1)}
        }
        let fit=if let Some(c)=self.count.as_ref(){
            if c.phase<TAU*0.75{return OrbitSignal::Tracking;}
            closed_lap(&self.trace,0,size,Some(c.center))
        }else{self.first_fit(size)};
        let Some(fit)=fit else {return self.status()};
        if let Some(c)=self.count.as_mut() {
            if c.clockwise!=fit.clockwise {self.seed(incoming,size);return OrbitSignal::None;}
            c.laps+=1; c.center=fit.center; c.backtrack=0.; c.phase=0.;
            if c.laps==c.target {
                let result=OrbitSignal::Trigger{clockwise:c.clockwise,laps:c.laps};
                self.seed(incoming,size);
                return result;
            }
        }else{
            let target=self.choose_target();
            self.count=Some(Count{target,laps:1,clockwise:fit.clockwise,center:fit.center,backtrack:0.,phase:0.});
        }
        self.trace.cut_at(fit.crossing.index,fit.crossing.sample);
        if let Some(c)=self.count.as_mut(){
            let residual=turn(sub(fit.crossing.sample.point,c.center),sub(point,c.center));
            c.phase=if c.clockwise{residual}else{-residual};
        }
        OrbitSignal::Tracking
    }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) enum OrbitPhase {
    Idle,
    Tumble{anchor:Point,progress:f64},
    Rejoin{gain:f64},
}
#[derive(Clone,Copy,Debug,Default)]
enum Recovery {
    #[default] Idle,
    Tumble{anchor:Point,start:f64,duration:f64},
    Rejoin{start:f64,duration:f64},
}
#[derive(Debug,Default)]
pub(crate) struct OrbitRecovery { state:Recovery,last:Option<f64> }
impl OrbitRecovery {
    /// Anchor is the currently displayed companion root, physical pixels.
    /// The duration belongs to the chosen, existing SpinFall/NkSpinFall.
    /// Do not restart or retarget an already active fall.
    pub(crate) fn begin(&mut self,anchor:Point,now:f64,tumble_seconds:f64) {
        if self.active(){return}
        if !finite(anchor)||!now.is_finite()||!tumble_seconds.is_finite()||!(0.1..=10.).contains(&tumble_seconds){self.cancel();return}
        self.state=Recovery::Tumble{anchor,start:now,duration:tumble_seconds};
        self.last=Some(now);
    }
    pub(crate) fn cancel(&mut self){self.state=Recovery::Idle;self.last=None;}
    pub(crate) fn active(&self)->bool{!matches!(self.state,Recovery::Idle)}
    /// Read-only query, before computing the later ordinary follow target.
    pub(crate) fn tumble(&self,now:f64)->Option<(Point,f64)> {
        if let Recovery::Tumble{anchor,start,duration}=self.state{
            if now.is_finite()&&now>=start&&self.last.is_none_or(|last|now>=last)&&now-start<duration {
                return Some((anchor,((now-start)/duration).clamp(0.,1.)));
            }
        }
        None
    }
    /// Called by the frame controller after normal target selection.
    /// Tumble never follows the moving cursor; rejoin eases only the
    /// ordinary position step. No recorded mouse trajectory is replayed.
    pub(crate) fn phase(&mut self,now:f64,target:Point,size:f64)->OrbitPhase{
        if !now.is_finite()||!finite(target)||!size.is_finite()||size<=0.
            || self.last.is_some_and(|last|now<last) {
            self.cancel();return OrbitPhase::Idle;
        }
        self.last=Some(now);
        match self.state{
            Recovery::Idle=>OrbitPhase::Idle,
            Recovery::Tumble{anchor,start,duration}=>{
                if now-start<duration {return OrbitPhase::Tumble{anchor,progress:((now-start)/duration).clamp(0.,1.)}}
                // Distance affects the recovery interval, not the anchor.
                // Start at *this* frame, so even a stalled message pump
                // cannot skip the zero-velocity rejoin boundary.
                let seconds=(0.26+0.046*dist2(anchor,target).sqrt()/size).clamp(0.26,1.28);
                self.state=Recovery::Rejoin{start:now,duration:seconds};
                OrbitPhase::Rejoin{gain:0.}
            }
            Recovery::Rejoin{start,duration}=>{
                let t=((now-start)/duration).clamp(0.,1.);
                if t>=1.{self.cancel();return OrbitPhase::Idle}
                let gain=t*t*(3.-2.*t);
                OrbitPhase::Rejoin{gain}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn oval(laps:f64,size:f64,dir:f64,aspect:f64,rotation:f64,origin:Point,drift:f64,quantized:bool)->Point{
        let a=dir*laps*TAU+0.37;let (s,c)=a.sin_cos();let (r,k)=rotation.sin_cos();
        let radius=0.54*size;let x=c*radius;let y=s*radius*aspect;
        let p=(origin.0+k*x-r*y+drift*laps,origin.1+r*x+k*y-0.3*drift*laps);
        if quantized{(p.0.round(),p.1.round())}else{p}
    }
    #[test]
    fn full_turn_threshold_matrix(){
        let mut cases=0; let(mut earliest,mut latest)=(f64::INFINITY,0.0_f64);
        for target in 3..=5 {for size in [55.,78.,116.] {for hz in [30.,60.,120.,144.,240.] {
        for dir in [-1.,1.] {for period in [0.31,0.48,0.73,0.94] {
        for (aspect,rot,quantized) in [(1.,0.,false),(0.63,0.71,true),(0.43,1.24,false)] {
            let mut d=OrbitDetector::with_target(target);let mut trigger=None;
            let count=((f64::from(target)+0.45)*period*hz).ceil() as usize;
            for k in 0..=count{
                let t=k as f64/hz;let laps=t/period;
                let p=oval(laps,size,dir,aspect,rot,(-1720.,270.),1.1,quantized);
                if let OrbitSignal::Trigger{clockwise,laps:got}=d.sample(p,t,size){
                    assert_eq!(clockwise,dir>0.);assert_eq!(got,target);
                    trigger=Some(laps);break
                }
            }
            let detail=format!("target={target} size={size} hz={hz} dir={dir} period={period} aspect={aspect} rotation={rot} quantized={quantized}");
            let lap=trigger.unwrap_or_else(||panic!("missed: {detail}"));
            // A drifting (open) parametric ellipse doesn't have a unique
            // mathematical lap boundary. The detector counts full signed
            // turns around the first fitted center. Keep the measured
            // difference to the generator's phase small and explicit.
            assert!(lap>=f64::from(target)-0.075,"drift phase {lap}: {detail}");
            assert!(lap<=f64::from(target)+0.45,"late {lap}: {detail}");
            earliest=earliest.min(lap-f64::from(target));latest=latest.max(lap-f64::from(target));cases+=1;
        }}}}}}
        println!("orbit matrix {cases} routes, target-relative trigger range {earliest:.6}..{latest:.6} laps");
    }

    #[test]
    fn exact_closed_mathematical_loops_never_early_or_missed(){
        let(mut cases,mut early,mut missed)=(0usize,0usize,0usize);
        for target in 3..=5{for size in [55.,78.,116.]{for hz in [30.,60.,120.,144.,240.]{
        for dir in [-1.,1.]{for period in [0.31,0.48,0.73,0.94]{for (aspect,rot) in [(1.,0.),(0.63,0.71),(0.43,1.24)]{
            let mut d=OrbitDetector::with_target(target); let mut trigger=None;
            let count=((f64::from(target)+0.1)*period*hz).ceil() as usize;
            for k in 0..=count{
                let t=k as f64/hz;let lap=(t/period).min(f64::from(target));
                let p=oval(lap,size,dir,aspect,rot,(-1720.,270.),0.,false);
                if let OrbitSignal::Trigger{clockwise,laps}=d.sample(p,t,size){
                    assert_eq!(clockwise,dir>0.);assert_eq!(laps,target);trigger=Some(lap);break
                }
            }
            if trigger.is_none(){missed+=1}else if trigger.unwrap()<f64::from(target)-1e-10{early+=1}
            cases+=1;
            assert!(trigger.is_some_and(|lap|lap>=f64::from(target)-1e-10),
                "exact target failure: {target}, size {size}, hz {hz}, direction {dir}, period {period}, aspect {aspect}, trigger {trigger:?}");
        }}}}}}
        println!("exact stopped loops: {cases} routes, early {early}, missed {missed}");
        assert_eq!((cases,early,missed),(1080,0,0));
    }
    #[test]
    fn fixed_center_quantized_loops_keep_one_sample_boundary(){
        let mut cases=0;let(mut earliest,mut latest)=(f64::INFINITY,0.0_f64);
        for target in 3..=5{for size in [55.,78.,116.]{for hz in [30.,60.,120.,144.,240.]{
        for dir in [-1.,1.]{for period in [0.31,0.48,0.73,0.94]{for (aspect,rot) in [(1.,0.),(0.63,0.71),(0.43,1.24)]{
            let mut d=OrbitDetector::with_target(target); let mut trigger=None;
            let count=((f64::from(target)+0.45)*period*hz).ceil() as usize;
            for k in 0..=count{
                let t=k as f64/hz;let lap=t/period;
                let p=oval(lap,size,dir,aspect,rot,(-1720.,270.),0.,true);
                if let OrbitSignal::Trigger{clockwise,laps}=d.sample(p,t,size){
                    assert_eq!(clockwise,dir>0.);assert_eq!(laps,target);trigger=Some(lap);break
                }
            }
            let lap=trigger.unwrap_or_else(||panic!("integer cursor missed {target}, {size}, {hz}, {dir}, {period}, {aspect}"));
            let offset=lap-f64::from(target);
            // Integer pixels can move the apparent ray by a small angle.
            assert!(offset>=-0.025&&offset<=0.21,"integer cursor phase {offset}");
            earliest=earliest.min(offset);latest=latest.max(offset);cases+=1;
        }}}}}}
        println!("integer fixed-center circles: {cases} routes, relative trigger {earliest:.6}..{latest:.6} laps");
        assert_eq!(cases,1080);
    }
    #[test]
    fn rejects_non_orbit_and_interrupted_routes(){
        for hz in [30.,60.,120.,240.] { for scenario in 0..9 {
            let mut d=OrbitDetector::with_target(3); let mut trigger=false;
            for i in 0..=(hz*8.) as usize{
                let t=i as f64/hz;
                let p=match scenario {
                    0=>(-1000.+150.*t,400.+30.*t), // line
                    1=>(100.+80.*(t*TAU*3.).sin(),100.), // shake
                    2=>(100.+80.*(t*TAU*3.).sin(),100.+80.*(t*TAU*3.).sin()), // diagonal shake
                    3=>(100.+45.*(t*TAU*2.).sin(),100.+30.*(t*TAU*4.).sin()), // figure eight
                    4=>oval((t*2.).min(2.85),78.,1.,1.,0.,(300.,300.),0.,false), // fewer than 3
                    5=>oval(if t%4.<1.4{(t%4.)*2.}else{2.8},78.,1.,1.,0.,(300.,300.),0.,false), // pause
                    6=>oval(if t%2.6<=1.3{t%2.6*2.}else{(2.6-t%2.6)*2.},78.,1.,1.,0.,(300.,300.),0.,false), // reverse
                    7=>oval(t*0.25,78.,1.,1.,0.,(300.,300.),0.,false), // too slow
                    _=>{let a=t*TAU*3.;(300.+2.*a.sin(),300.+2.*a.cos())}, // tiny tremor
                };
                if matches!(d.sample(p,t,78.),OrbitSignal::Trigger{..}){trigger=true;break}
            }
            assert!(!trigger,"false orbit scenario={scenario} hz={hz}");
        }}
    }
    #[test]
    fn resets_lifecycle_and_size_changes(){
        let mut d=OrbitDetector::with_target(3);
        for i in 0..=65{
            let t=i as f64/60.;let p=oval(t/0.4,78.,1.,1.,0.,(300.,300.),0.,false);
            assert!(!matches!(d.sample(p,t,78.),OrbitSignal::Trigger{..}));
        }
        assert_eq!(d.status(),OrbitSignal::Tracking);
        assert_eq!(d.sample((12.,24.),1.10,116.),OrbitSignal::None); // size/DPI policy reset
        assert!(d.count.is_none());
        d.reset(); // caller's button, drag, pause or display event
        assert_eq!(d.sample((0.,0.),5.,78.),OrbitSignal::None);
        assert_eq!(d.sample((1.,1.),4.,78.),OrbitSignal::None); // time moved backward
        assert_eq!(d.sample((f64::NAN,0.),6.,78.),OrbitSignal::None);
        assert!(d.trace.len==0);
        for i in 0..10_000 {let t=i as f64/240.;let _=d.sample((t*70.,123.),t,55.);assert!(d.trace.len<=CAPACITY);}
        assert!(std::mem::size_of::<OrbitDetector>()<6*1024);
    }
    #[test]
    fn recovered_anchor_and_gain_are_clocked_not_cursor_driven(){
        let mut a=OrbitRecovery::default();
        assert_eq!(a.phase(0.,(0.,0.),78.),OrbitPhase::Idle);
        a.begin((-200.,120.),1.,2.2);
        assert!(a.active());
        assert_eq!(a.tumble(1.),Some(((-200.,120.),0.)));
        a.begin((900.,900.),1.1,1.); // cannot restart
        for i in 0..120 {
            let t=1.+i as f64/60.;
            let OrbitPhase::Tumble{anchor,progress}=a.phase(t,(900.+i as f64*8.,40.),78.)else{panic!("fall interrupted")};
            assert_eq!(anchor,(-200.,120.));assert!(progress>=0.&&progress<1.);
        }
        // Arbitrary pointer movement or a slow pump cannot jump the recovery.
        assert_eq!(a.tumble(4.),None);
        assert_eq!(a.phase(4.,(1500.,-60.),78.),OrbitPhase::Rejoin{gain:0.});
        let mut previous=0.;
        for i in 1..=100{
            let phase=a.phase(4.+i as f64/60.,(100.+i as f64,0.),78.);
            if let OrbitPhase::Rejoin{gain}=phase{assert!(gain>=previous&&gain<=1.);previous=gain;}else{assert_eq!(phase,OrbitPhase::Idle);break}
        }
        assert!(!a.active());
        a.begin((0.,0.),7.,2.2);a.cancel(); // deliberate action cancels
        assert_eq!(a.phase(7.1,(700.,200.),78.),OrbitPhase::Idle);
        a.begin((0.,0.),10.,2.2);assert_eq!(a.phase(9.9,(0.,0.),78.),OrbitPhase::Idle);
    }
    #[test]
    fn random_target_draws_are_only_on_first_valid_completed_lap(){
        let mut d=OrbitDetector::default();
        for k in 0..30{let t=k as f64/60.;let _=d.sample((t*100.,80.),t,78.);}
        assert_eq!(d.nonce,0);
        d.reset(); let mut targets=[0usize;3];
        for i in 0..1200 {
            let start=2.+i as f64*8.;
            for k in 0..=48 {
                let t=k as f64/60.;let p=oval(t/0.5,78.,1.,1.,0.,(120.,180.),0.,false);
                let _=d.sample(p,start+t,78.);
                if let Some(c)=d.count.as_ref(){targets[(c.target-3) as usize]+=1;break}
            }
            d.reset();
        }
        assert_eq!(targets.iter().sum::<usize>(),1200);
        for n in targets{assert!(n>250&&n<550,"target distribution outside broad sanity bound");}
        println!("3/4/5 target draws: {targets:?}");
    }
}
