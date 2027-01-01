//! Conservative screen-edge placement for the existing exact sprite geometry.
//! This module translates an anchor only: no pose, clip, cache key or hotspot
//! changes. The caller supplies the historical clearance result untouched.
use super::super::Screen;

type P=(f64,f64);
type Side=(i8,i8);

#[derive(Debug,Clone,Copy,PartialEq)]
pub(crate) struct Placement{
    pub anchor:P,
    pub side:Side,
    /// False means no safe full-footprint placement was found; the original
    /// cursor-safe anchor is retained rather than clipping into the hotspot.
    pub fully_visible:bool,
}

#[derive(Debug,Clone,Copy)]
pub(crate) struct Footprint{
    pub(crate) left:f64,
    pub(crate) top:f64,
    pub(crate) right:f64,
    pub(crate) bottom:f64,
}
impl Footprint{
    /// The crop is a conservative rectangle, including any transparent border.
    pub(crate) fn from_frame(x:i32,y:i32,width:u32,height:u32)->Option<Self>{
        if width==0||height==0{return None;}
        let left=f64::from(x);let top=f64::from(y);
        Some(Self{left,top,right:left+f64::from(width),bottom:top+f64::from(height)})
    }
    pub(super) fn from_point(x:f32,y:f32)->Self{
        let x=f64::from(x);let y=f64::from(y);
        // Boundary samples are pixel/geometry centres. Include the visible
        // half-pixel on each side in the conservative screen constraint.
        Self{left:x-0.5,top:y-0.5,right:x+0.5,bottom:y+0.5}
    }
    pub(super) fn include(&mut self,x:f32,y:f32){
        let q=Self::from_point(x,y);
        self.left=self.left.min(q.left);self.top=self.top.min(q.top);
        self.right=self.right.max(q.right);self.bottom=self.bottom.max(q.bottom);
    }
    fn valid(self)->bool{
        [self.left,self.top,self.right,self.bottom].iter().all(|v|v.is_finite())
            &&self.left<=self.right&&self.top<=self.bottom
    }
    fn cursor_clear(self,a:P,p:P,r2:f64)->bool{
        // Sufficient clearance: every actual contour point is inside this
        // rectangle, so a separated rectangle cannot obscure the hotspot.
        let dx=(a.0+self.left-p.0).max(p.0-a.0-self.right).max(0.);
        let dy=(a.1+self.top-p.1).max(p.1-a.1-self.bottom).max(0.);
        dx*dx+dy*dy>=r2
    }
}

#[derive(Debug,Clone,Copy)]
struct Limits{x0:f64,y0:f64,x1:f64,y1:f64}
impl Limits{
    fn new(f:Footprint,top:f64,min_top:f64,s:Screen)->Option<Self>{
        if !f.valid()||!top.is_finite()||!min_top.is_finite(){return None;}
        // The native layer rounds the anchor to physical pixels. An integer
        // feasible interval is exact for that contract, even with negative
        // monitor origins and fractional-DPI hulls.
        let q=Self{
            x0:(f64::from(s.left)-f.left).ceil(),
            x1:(f64::from(s.right)-f.right).floor(),
            y0:(f64::from(s.top)-f.top).max(min_top-top).ceil(),
            y1:(f64::from(s.bottom)-f.bottom).floor(),
        };
        (q.x0<=q.x1&&q.y0<=q.y1).then_some(q)
    }
    fn contains(self,a:P)->bool{
        a.0>=self.x0&&a.0<=self.x1&&a.1>=self.y0&&a.1<=self.y1
    }
    fn interior(self,a:P,band:f64)->bool{
        a.0-self.x0>=band&&self.x1-a.0>=band&&a.1-self.y0>=band&&self.y1-a.1>=band
    }
    fn project(self,a:P)->P{
        (a.0.round().clamp(self.x0,self.x1),a.1.round().clamp(self.y0,self.y1))
    }
    fn quadrant(self,p:P,s:Side)->Option<Self>{
        let mut q=self;
        if s.0<0{q.x1=q.x1.min(p.0.floor());}else{q.x0=q.x0.max(p.0.ceil());}
        if s.1<0{q.y1=q.y1.min(p.1.floor());}else{q.y0=q.y0.max(p.1.ceil());}
        (q.x0<=q.x1&&q.y0<=q.y1).then_some(q)
    }
    fn corners(self)->[P;4]{
        [(self.x0,self.y0),(self.x0,self.y1),(self.x1,self.y0),(self.x1,self.y1)]
    }
    fn ray(self,p:P,u:P)->Option<(f64,f64)>{
        let(mut lo,mut hi)=(0.0f64,f64::INFINITY);
        for (p,u,l,h) in [(p.0,u.0,self.x0,self.x1),(p.1,u.1,self.y0,self.y1)]{
            if u.abs()<1e-12{
                if p<l||p>h{return None;}
            }else{
                let a=(l-p)/u;let b=(h-p)/u;
                lo=lo.max(a.min(b));hi=hi.min(a.max(b));
            }
        }
        (lo<=hi&&hi.is_finite()).then_some((lo,hi))
    }
}

fn side(p:P,a:P,prior:Option<Side>)->Side{
    // An exactly centred axis has no meaningful sign. Retain the last choice
    // rather than oscillating sign when a one-pixel correction rounds to zero.
    let sign=|d:f64,old:i8|if d.abs()<0.5{old}else if d<0.{-1}else{1};
    let old=prior.unwrap_or((1,-1));
    (sign(a.0-p.0,old.0),sign(a.1-p.1,old.1))
}
fn dist(a:P,b:P)->f64{(a.0-b.0).hypot(a.1-b.1)}
fn round(a:P)->P{(a.0.round(),a.1.round())}
fn between(a:P,b:P,u:f64)->P{(a.0+(b.0-a.0)*u,a.1+(b.1-a.1)*u)}
fn unit(a:P)->Option<P>{let n=a.0.hypot(a.1);(n>1e-9&&n.is_finite()).then_some((a.0/n,a.1/n))}
fn delta(a:P,b:P)->P{(a.0-b.0,a.1-b.1)}

#[derive(Clone,Copy)]
struct Choice{a:P,d:f64,side:Side}
struct Choices{
    desired:P,p:P,prior:Option<Side>,band:f64,
    best:Option<Choice>,same:Option<Choice>,
}
impl Choices{
    fn new(desired:P,p:P,prior:Option<Side>,band:f64)->Self{
        Self{desired,p,prior,band,best:None,same:None}
    }
    fn add(&mut self,a:P){
        let q=Choice{a,d:dist(a,self.desired),side:side(self.p,a,self.prior)};
        let score=|q:Choice|q.d-if Some(q.side)==self.prior{self.band}else{0.};
        if self.best.is_none_or(|old|score(q)<score(old)){
            self.best=Some(q);
        }
        if Some(q.side)==self.prior&&self.same.is_none_or(|old|q.d<old.d){
            self.same=Some(q);
        }
    }
}

/// Find cheap, fully visible candidates outside the expanded footprint.
/// No allocation or silhouette walk on this common boundary path.
fn rectangle_candidates(c:&mut Choices,l:Limits,f:Footprint,p:P,radius:f64,legacy:P){
    let r2=radius*radius;let q=l.project(legacy);
    let mut add=|a:P|{
        let a=l.project(a);
        if f.cursor_clear(a,p,r2){c.add(a);}
    };
    add(q);
    // Four axis-separated alternatives; use the smallest movement along
    // that axis while keeping the other coordinate close to the old anchor.
    let right=(p.0+radius-f.left).ceil();
    if right<=l.x1{add((q.0.max(right),q.1));}
    let left=(p.0-radius-f.right).floor();
    if left>=l.x0{add((q.0.min(left),q.1));}
    let down=(p.1+radius-f.top).ceil();
    if down<=l.y1{add((q.0,q.1.max(down)));}
    let up=(p.1-radius-f.bottom).floor();
    if up>=l.y0{add((q.0,q.1.min(up)));}
    // Diagonal alternatives include cases in which neither axis alone can
    // supply the required radius. If any point of the legal rectangle is
    // separated from the footprint, some corner is (distance to a convex
    // rectangle is convex). Approach it from the nearest visible old anchor.
    for corner in l.corners(){
        if !f.cursor_clear(corner,p,r2){continue;}
        // Also retain the corner as a feasible option for side hysteresis.
        add(corner);
        if f.cursor_clear(q,p,r2){continue;}
        let(mut low,mut high)=(0.,1.);let mut safe=corner;
        for _ in 0..18{
            let mid=(low+high)*0.5;let probe=l.project(between(q,corner,mid));
            if f.cursor_clear(probe,p,r2){safe=probe;high=mid;}else{low=mid;}
        }
        add(safe);
    }
}

fn contour_clear_edge(edge:&[(f32,f32)],p:P,a:P,radius:f64)->bool{
    let r2=radius*radius;
    edge.iter().all(|&(x,y)|{let x=a.0+f64::from(x)-p.0;let y=a.1+f64::from(y)-p.1;x*x+y*y>=r2})
}

/// A rare narrow-monitor fallback: when the conservative rectangle cannot
/// fit, use the existing dense contour samples and a radial exit constraint.
/// Unlike merely checking the nearest edge, moving beyond every intersecting
/// edge interval cannot leave the hotspot inside the body. The small guard
/// accounts for rounding a native-window anchor to an integer pixel.
fn contour_candidates(c:&mut Choices,l:Limits,edge:&[(f32,f32)],p:P,radius:f64,legacy:P){
    let mut dirs=[(0.,0.);14];
    dirs[0]=delta(legacy,p);
    dirs[1]=delta(((l.x0+l.x1)*0.5,(l.y0+l.y1)*0.5),p);
    for (i,corner) in l.corners().into_iter().enumerate(){dirs[i+2]=delta(corner,p);}
    dirs[6..].copy_from_slice(&[(1.,0.),(-1.,0.),(0.,1.),(0.,-1.),(1.,1.),(1.,-1.),(-1.,1.),(-1.,-1.)]);
    let guard=radius+1.;let r2=guard*guard;
    for dir in dirs{
        let Some(u)=unit(dir) else{continue;};
        let Some((mut lo,hi))=l.ray(p,u) else{continue;};
        // λ must lie beyond the outermost intersection with the guarded
        // circle, not merely in any gap between sampled contours.
        for &(x,y) in edge{
            let(x,y)=(f64::from(x),f64::from(y));
            let b=u.0*x+u.1*y;let perp=(x*x+y*y-b*b).max(0.);
            if perp<r2{lo=lo.max(-b+(r2-perp).sqrt());}
        }
        if lo>hi{continue;}
        let d=delta(legacy,p);let wanted=(d.0*u.0+d.1*u.1).clamp(lo,hi);
        let a=l.project((p.0+u.0*wanted,p.1+u.1*wanted));
        if contour_clear_edge(edge,p,a,radius){c.add(a);}
    }
}

/// The historical anchor already satisfies the existing contour/hotspot and
/// top-fence contract. Return it bit-for-bit whenever there is no screen-edge
/// conflict. Never re-clamp a known cursor-safe anchor into the pointer.
pub(crate) fn resolve_bounded(
    edge:&[(f32,f32)],footprint:Footprint,top:f64,p:P,legacy:P,radius:f64,min_top:f64,screen:Screen,prior:Option<Side>
)->Placement{
    let old_side=side(p,legacy,prior);
    let fallback=Placement{anchor:legacy,side:old_side,fully_visible:false};
    if edge.is_empty()||![p.0,p.1,legacy.0,legacy.1,radius].iter().all(|v|v.is_finite())||radius<=0.{
        return fallback;
    }
    let Some(l)=Limits::new(footprint,top,min_top,screen) else{return fallback;};
    let fits=l.contains(round(legacy));
    // Require a modest DPI-scaled distance from the boundary before
    // relinquishing a feasible alternate quadrant, avoiding one-pixel flips.
    let band=6.*screen.dpi.clamp(0.5,8.);
    let hold=fits&&prior.is_some_and(|s|s!=old_side)&&!l.interior(round(legacy),band);
    if fits&&!hold{return Placement{anchor:legacy,side:old_side,fully_visible:true};}
    let mut candidates=Choices::new(legacy,p,prior,band);
    if fits{candidates.add(legacy);}
    rectangle_candidates(&mut candidates,l,footprint,p,radius,legacy);
    // A remembered quadrant opposite both axes can otherwise see only a
    // distant screen corner while the nearby diagonal is equally feasible.
    // Search that restricted rectangle too, never teleport to keep a sign.
    if hold{if let Some(q)=prior.and_then(|s|l.quadrant(p,s)){
        rectangle_candidates(&mut candidates,q,footprint,p,radius,legacy);
    }}
    let max_hold=2.*(footprint.right-footprint.left).hypot(footprint.bottom-footprint.top)+2.*radius+band;
    if candidates.best.is_none()||hold&&candidates.same.is_none_or(|q|q.d>max_hold){
        contour_candidates(&mut candidates,l,edge,p,radius,legacy);
    }
    // Only keep an alternate while in the small boundary band and while a
    // safe full-footprint solution exists. In the interior the old output
    // remains exact even if the remembered side is different.
    let choice=if hold{candidates.same.filter(|q|q.d<=max_hold).or(candidates.best)}else{candidates.best};
    choice.map_or(fallback,|q|Placement{anchor:q.a,side:q.side,fully_visible:true})
}

#[cfg(test)]
mod tests{
    use super::*;
    fn screen()->Screen{Screen{key:1,left:0,top:0,right:120,bottom:120,dpi:1.}}
    fn square()->(Footprint,[(f32,f32);4]){
        (Footprint{left:-10.,top:-10.,right:10.,bottom:10.},[(-10.,-10.),(-10.,10.),(10.,10.),(10.,-10.)])
    }
    #[test]
    fn bounded_inner_legacy_is_bitwise_unchanged(){
        let(f,e)=square();let old=(85.125,60.875);let p=(60.,60.);
        let q=resolve_bounded(&e,f,-10.,p,old,12.5,0.,screen(),Some((-1,1)));
        assert!(q.fully_visible);
        assert_eq!((q.anchor.0.to_bits(),q.anchor.1.to_bits()),(old.0.to_bits(),old.1.to_bits()));
    }
    #[test]
    fn bounded_hysteresis_releases_only_after_margin(){
        let(f,e)=square();let p=(75.,60.);let old=(109.,60.);let prior=Some((-1,1));
        let q=resolve_bounded(&e,f,-10.,p,old,12.5,0.,screen(),prior);
        assert!(q.fully_visible);assert_eq!(q.side,(-1,1));
        assert!(f.cursor_clear(q.anchor,p,12.5f64.powi(2)));
        let q2=resolve_bounded(&e,f,-10.,p,old,12.5,0.,screen(),Some(q.side));
        assert_eq!(q2,q);
        let old=(90.,60.);let q=resolve_bounded(&e,f,-10.,(55.,60.),old,12.5,0.,screen(),prior);
        assert_eq!(q.anchor,old);
    }
    #[test]
    fn bounded_hysteresis_does_not_teleport_to_far_corner(){
        let(f,e)=square();
        let s=Screen{key:4,left:0,top:0,right:1000,bottom:1000,dpi:1.};
        let p=(40.,40.);let old=(10.,10.);
        let q=resolve_bounded(&e,f,-10.,p,old,12.5,0.,s,Some((1,1)));
        assert!(q.fully_visible);assert_eq!(q.side,(1,1));
        assert!(f.cursor_clear(q.anchor,p,12.5f64.powi(2)));
        assert!(dist(q.anchor,old)<64.,"{q:?}");
    }
    #[test]
    fn bounded_narrow_diamond_can_use_contour_not_box(){
        // Full anchor space is [10,14]^2. The nearest possible bounding
        // box corner is only sqrt(4²+4²) away, but a diamond's true contour
        // leaves room for the cursor in that corner.
        let s=Screen{key:2,left:0,top:0,right:24,bottom:24,dpi:1.};
        let f=Footprint{left:-10.,top:-10.,right:10.,bottom:10.};
        let mut e=Vec::new();
        for i in 0..=10{let x=i as f32;let y=10.-x;for sign in [-1.,1.]{e.push((x*sign,y));e.push((x*sign,-y));}}
        let old=(24.,24.);let p=(0.,0.);
        let q=resolve_bounded(&e,f,-10.,p,old,7.,0.,s,None);
        assert!(q.fully_visible,"{q:?}");
        assert!(Limits::new(f,-10.,0.,s).unwrap().contains(q.anchor));
        assert!(!f.cursor_clear(q.anchor,p,49.));
        assert!(contour_clear_edge(&e,p,q.anchor,7.));
    }
    #[test]
    fn bounded_impossible_retains_original_cursor_safe_anchor(){
        let(f,e)=square();let s=Screen{key:3,left:-9,top:-9,right:9,bottom:9,dpi:1.};
        let p=(0.,0.);let old=(30.25,44.5);
        let q=resolve_bounded(&e,f,-10.,p,old,12.5,44.,s,None);
        assert!(!q.fully_visible);assert_eq!(q.anchor,old);
        assert!(contour_clear_edge(&e,p,q.anchor,12.5));
        assert!(Footprint::from_frame(0,0,0,1).is_none());
    }
}
