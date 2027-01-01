//! Original ChasePaw experimental cat cursor art; no external assets or Win32 calls.
//! Top-down rows of 0xAARRGGBB words with premultiplied channels (BGRA bytes on Windows).
//! Drawn on a 32-unit vector canvas with 4x area sampling at the requested resolution.
//! The transparent margin and light keyline keep every silhouette usable on dark desktops.
pub const ROLE_COUNT: usize = 17;
pub const ANIMATION_FRAMES: usize = 8;
const MIN_SIZE: i32 = 16;
const MAX_SIZE: i32 = 256;
const SS: usize = 4;
type Pt = (f64, f64);

const INK: u32 = 0xff28262b;
const LIGHT: u32 = 0xfffcfaf4;
const HALO: u32 = 0xfffffdf8;
const GOLD: u32 = 0xffffba19;
const PALE_GOLD: u32 = 0xffffe29a;
const CORAL: u32 = 0xffef6a42;
const PEACH: u32 = 0xffffb38b;

// Canonical pointer tips or centers, in the same order as the 17 role IDs.
// The arrows in Location/Person are real pointers rather than decorative marks.
const HOT: [Pt; ROLE_COUNT] = [
    (3.2, 3.0), (12.2, 3.0), (16., 16.), (3.2, 3.0),
    (3.2, 3.0), (16., 16.), (16., 16.), (3.2, 3.0),
    (3.8, 28.8), (16., 3.2), (16., 16.), (16., 16.),
    (16., 16.), (16., 16.), (16., 16.), (19.9, 18.1), (18.8, 17.3),
];

fn valid(role: usize, n: i32) -> bool {
    role < ROLE_COUNT && (MIN_SIZE..=MAX_SIZE).contains(&n)
}

/// Pixel containing the geometric tip/center. Invalid inputs return (0,0).
pub fn hotspot(role: usize, n: i32) -> (u32, u32) {
    if !valid(role, n) { return (0, 0); }
    let f = f64::from(n) / 32.;
    let (x,y) = HOT[role];
    ((x * f).floor() as u32, (y * f).floor() as u32)
}

struct Canvas {
    side: usize,
    scale: f64,
    shift: Pt,
    samples: Vec<u32>,
}
impl Canvas {
    fn new(n: usize, role: usize) -> Self {
        let side = n * SS;
        let f=n as f64/32.;
        let (hx,hy)=hotspot(role,n as i32);
        // Snap the geometric hotspot to the center of its actual output pixel.
        // This is especially important for a one-pixel I-beam or crosshair on an even grid.
        let shift=((f64::from(hx)+0.5)/f-HOT[role].0,(f64::from(hy)+0.5)/f-HOT[role].1);
        Self { side, scale: side as f64 / 32., shift, samples: vec![0; side * side] }
    }

    // All coordinates are in the 32-unit canvas. Pixel centers, not pixel corners,
    // are sampled. Clip each primitive to the canvas before indexing.
    fn index(&self, edge: f64, shift: f64) -> usize {
        (((edge+shift)*self.scale - 0.5).ceil() as isize).clamp(0, self.side as isize) as usize
    }
    fn span(&mut self, y: usize, l: f64, r: f64, color: u32) {
        let (a,b) = (self.index(l,self.shift.0),self.index(r,self.shift.0));
        if a < b { self.samples[y*self.side+a..y*self.side+b].fill(color); }
    }
    fn poly(&mut self, pts: &[Pt], color: u32) {
        if pts.len() < 3 { return; }
        #[cfg(test)]
        for &(x,y) in pts {
            assert!((0.0..=32.0).contains(&(x+self.shift.0)) &&
                (0.0..=32.0).contains(&(y+self.shift.1)), "vector polygon clipped: {x}/{y}, shift {:?}",self.shift);
        }
        let ymin = pts.iter().map(|p|p.1).fold(f64::INFINITY, f64::min);
        let ymax = pts.iter().map(|p|p.1).fold(f64::NEG_INFINITY, f64::max);
        let mut hits=Vec::with_capacity(pts.len());
        for j in self.index(ymin,self.shift.1)..self.index(ymax,self.shift.1) {
            let y=(j as f64+0.5)/self.scale-self.shift.1;
            hits.clear();
            for i in 0..pts.len() {
                let (a,b)=(pts[i],pts[(i+1)%pts.len()]);
                if (a.1 <= y && b.1 > y) || (b.1 <= y && a.1 > y) {
                    hits.push(a.0+(b.0-a.0)*(y-a.1)/(b.1-a.1));
                }
            }
            hits.sort_unstable_by(f64::total_cmp);
            for pair in hits.chunks_exact(2) { self.span(j,pair[0],pair[1],color); }
        }
    }
    fn ellipse(&mut self, (cx,cy): Pt, rx: f64, ry: f64, color: u32) {
        if rx<=0. || ry<=0. { return; }
        #[cfg(test)]
        assert!(cx-rx+self.shift.0>=0. && cx+rx+self.shift.0<=32. &&
            cy-ry+self.shift.1>=0. && cy+ry+self.shift.1<=32.,
            "vector ellipse clipped: center {cx}/{cy}, radius {rx}/{ry}, shift {:?}",self.shift);
        for j in self.index(cy-ry,self.shift.1)..self.index(cy+ry,self.shift.1) {
            let dy=((j as f64+0.5)/self.scale-self.shift.1-cy)/ry;
            let dx=rx*(1.-dy*dy).max(0.).sqrt();
            self.span(j,cx-dx,cx+dx,color);
        }
    }
    fn disk(&mut self, p: Pt, r: f64, color: u32) { self.ellipse(p,r,r,color); }

    // Rectangular segment bodies and circular joints form a round-ended stroke.
    fn stroke(&mut self, pts: &[Pt], width: f64, color: u32, closed: bool) {
        if pts.is_empty() { return; }
        let r = width*0.5;
        let edges = if closed { pts.len() } else { pts.len()-1 };
        for i in 0..edges {
            let (a,b)=(pts[i],pts[(i+1)%pts.len()]);
            let (dx,dy)=(b.0-a.0,b.1-a.1);
            let len=dx.hypot(dy);
            if len>1e-10 {
                let (u,v)=(-dy*r/len,dx*r/len);
                self.poly(&[(a.0+u,a.1+v),(b.0+u,b.1+v),(b.0-u,b.1-v),(a.0-u,a.1-v)],color);
            }
        }
        for &p in pts { self.disk(p,r,color); }
    }
    fn outlined_poly(&mut self, pts: &[Pt], fill: u32, width: f64) {
        self.poly(pts,fill);
        self.stroke(pts,width+1.05,HALO,true);
        self.stroke(pts,width,INK,true);
    }
    fn ink_line(&mut self, pts: &[Pt], width: f64) {
        self.stroke(pts,width+1.05,HALO,false);
        self.stroke(pts,width,INK,false);
    }
    fn colored_line(&mut self, pts: &[Pt], width: f64, color: u32) {
        self.stroke(pts,width+1.55,HALO,false);
        self.stroke(pts,width+0.70,INK,false);
        self.stroke(pts,width,color,false);
    }
    fn finish(&self, n: usize, out: &mut [u32]) {
        // The subpixel buffer is solid ink or transparent. Average premultiplied
        // channels directly, so partially covered edges never retain hidden RGB.
        let den=(SS*SS) as u32;
        for y in 0..n {
            for x in 0..n {
                let mut sum=[0u32;4];
                for sy in 0..SS { for sx in 0..SS {
                    let c=self.samples[(y*SS+sy)*self.side+x*SS+sx];
                    for (k,v) in sum.iter_mut().enumerate() { *v+=(c>>(8*k))&255; }
                }}
                out[y*n+x]=sum.iter().enumerate().fold(0,|c,(k,&s)| c|(((s+den/2)/den)<<(8*k)));
            }
        }
    }
}

fn offset_scaled(pts: &[Pt], (x,y): Pt, s: f64) -> Vec<Pt> {
    pts.iter().map(|&(a,b)| (x+a*s,y+b*s)).collect()
}
fn arrow(c: &mut Canvas, tip: Pt, s: f64) {
    // Pointer notch and lower diagonal are preserved when a themed badge is added.
    let p=offset_scaled(&[(0.,0.),(18.2,14.5),(10.9,15.8),(15.0,23.1),
        (11.0,25.45),(6.6,18.0),(0.,23.0)],tip,s);
    c.outlined_poly(&p,LIGHT,2.05*s.max(0.76));
}
fn static_arrow(c:&mut Canvas,tip:Pt,s:f64) {
    // Slightly slimmer charcoal edge and a deliberately crisp pointer silhouette.
    let p=offset_scaled(&[(0.,0.),(18.15,14.5),(10.8,15.9),(14.95,23.1),
        (11.,25.42),(6.5,18.05),(0.,23.0)],tip,s);
    c.outlined_poly(&p,LIGHT,1.82*s.max(0.76));
}
fn paw(c: &mut Canvas, (x,y): Pt, r: f64, color: u32) {
    c.ellipse((x,y+r*0.22),r*0.54,r*0.43,color);
    for (a,b) in [(-0.70,-0.18),(-0.28,-0.64),(0.28,-0.64),(0.70,-0.18)] {
        c.ellipse((x+a*r,y+b*r),r*0.22,r*0.28,color);
    }
}
fn cat(c:&mut Canvas,center:Pt,r:f64) {
    // At pointer size, the mark is a simple cat-ear silhouette: no tiny
    // inner-ear texture, nose, whiskers or ringed pupils.
    let mut p=vec![(-0.97,0.12),(-0.90,-0.45),(-0.67,-0.98),(-0.26,-0.64)];
    cubic(&mut p,(-0.08,-0.69),(0.08,-0.69),(0.26,-0.64));
    p.extend_from_slice(&[(0.67,-0.98),(0.90,-0.45),(0.97,0.12)]);
    cubic(&mut p,(0.99,0.58),(0.62,0.83),(0.0,0.85));
    cubic(&mut p,(-0.62,0.83),(-0.99,0.58),(-0.97,0.12));
    let p=offset_scaled(&p,center,r);
    c.poly(&p,INK);
    c.stroke(&p,0.95,HALO,true);
    c.stroke(&p,0.21,INK,true);
    if c.side >= 24*SS {
        for side in [-1.,1.] { c.disk((center.0+side*r*0.37,center.1+r*0.08),r*0.158,GOLD); }
    }
}
fn smooth(t: f64) -> f64 { let t=t.clamp(0.,1.); t*t*(3.-2.*t) }
fn mix_opaque(a:u32,b:u32,t:f64)->u32 {
    let t=t.clamp(0.,1.);
    [0,8,16].iter().fold(0xff000000,|v,&s|{
        let x=((a>>s)&255) as f64;
        let y=((b>>s)&255) as f64;
        v|(((x+(y-x)*t).round() as u32)<<s)
    })
}
fn spinner(c: &mut Canvas, (cx,cy): Pt, radius: f64, width: f64, frame: usize) {
    // A continuous, softly beveled gold annulus. Its light is a single moving
    // rounded sweep with a short leading cap and a long fading tail, never
    // outlined black links. The opacity/geometry stays fixed in all 8 frames.
    const K:f64=std::f64::consts::FRAC_1_SQRT_2;
    const HEAD:[Pt;8]=[(0.,-1.),(K,-K),(1.,0.),(K,K),(0.,1.),(-K,K),(-1.,0.),(-K,-K)];
    let (hx,hy)=HEAD[frame%8];
    let half=width*0.5;
    let extent=radius+half+0.30;
    #[cfg(test)]
    assert!(cx-extent+c.shift.0>=0. && cx+extent+c.shift.0<=32.
        && cy-extent+c.shift.1>=0. && cy+extent+c.shift.1<=32.,
        "spinner vector clipped");
    let s=c.scale;
    for y in c.index(cy-extent,c.shift.1)..c.index(cy+extent,c.shift.1) {
        let dy=(y as f64+0.5)/s-c.shift.1-cy;
        for x in c.index(cx-extent,c.shift.0)..c.index(cx+extent,c.shift.0) {
            let dx=(x as f64+0.5)/s-c.shift.0-cx;
            let d=(dx*dx+dy*dy).sqrt();
            let delta=(d-radius).abs();
            if delta>half+0.30 { continue; }
            let color=if delta>half {
                HALO
            } else {
                let r=delta/half;
                let bevel=smooth((r-0.38)/0.62)*0.82;
                let track=mix_opaque(PALE_GOLD,0xffbc923d,bevel);
                let gold=mix_opaque(0xffffad08,0xffb97910,bevel);
                // Dot and signed perpendicular product give an angular taper
                // with no trigonometric evaluation or hard sector boundaries.
                let dot=((dx*hx+dy*hy)/d).clamp(-1.,1.);
                let cross=hx*dy-hy*dx;
                let lead=0.88+0.065*r*r;
                let light=if cross>0. {smooth((dot-lead)/(1.-lead))}
                    else {smooth((dot+0.76)/1.76)};
                mix_opaque(track,gold,light)
            };
            c.samples[y*c.side+x]=color;
        }
    }
}

fn cubic(pts:&mut Vec<Pt>, b:Pt, c:Pt, d:Pt) {
    let a=*pts.last().unwrap();
    for k in 1..=8 {
        let t=k as f64/8.;
        let s=1.-t;
        pts.push((s*s*s*a.0+3.*s*s*t*b.0+3.*s*t*t*c.0+t*t*t*d.0,
                  s*s*s*a.1+3.*s*s*t*b.1+3.*s*t*t*c.1+t*t*t*d.1));
    }
}
fn busy_cat(c:&mut Canvas, center:Pt, r:f64) {
    // A smaller curved face, leaving negative space between ears and gold ring.
    // Separate from the normal pointer's existing cat so that role is unchanged.
    let mut p=vec![(-0.98,0.06)];
    cubic(&mut p,(-1.02,-0.22),(-0.93,-0.43),(-0.88,-0.60));
    cubic(&mut p,(-0.84,-0.81),(-0.82,-1.00),(-0.67,-0.98));
    cubic(&mut p,(-0.53,-0.98),(-0.44,-0.74),(-0.28,-0.66));
    cubic(&mut p,(-0.08,-0.71),(0.08,-0.71),(0.28,-0.66));
    cubic(&mut p,(0.44,-0.74),(0.53,-0.98),(0.67,-0.98));
    cubic(&mut p,(0.82,-1.00),(0.84,-0.81),(0.88,-0.60));
    cubic(&mut p,(0.93,-0.43),(1.02,-0.22),(0.98,0.06));
    cubic(&mut p,(0.98,0.47),(0.80,0.70),(0.46,0.79));
    cubic(&mut p,(0.18,0.89),(-0.18,0.89),(-0.46,0.79));
    cubic(&mut p,(-0.80,0.70),(-0.98,0.47),(-0.98,0.06));
    let p=offset_scaled(&p,center,r);
    c.poly(&p,INK);
    c.stroke(&p,0.62,HALO,true);
    c.stroke(&p,0.21,INK,true);
    for side in [-1.,1.] {
        c.poly(&offset_scaled(&[(side*0.65,-0.82),(side*0.45,-0.58),(side*0.74,-0.51)],center,r),0xffc58368);
        let eye=(center.0+side*r*0.40,center.1+r*0.10);
        c.ellipse(eye,r*0.235,r*0.25,GOLD);
        c.ellipse(eye,r*0.118,r*0.14,INK);
    }
    c.ellipse((center.0,center.1+r*0.44),r*0.09,r*0.05,PEACH);
}
fn hand(c:&mut Canvas) {
    // Rounded glove built as bespoke curves. The index tip stays at (12.2,3).
    let mut p=vec![(9.82,16.4),(9.82,5.5)];
    cubic(&mut p,(9.82,4.02),(10.66,3.0),(12.2,3.0));
    cubic(&mut p,(13.7,3.0),(14.46,4.02),(14.46,5.5));
    p.push((14.46,12.8));
    cubic(&mut p,(14.75,10.2),(16.2,9.90),(17.5,10.75));
    cubic(&mut p,(18.5,11.43),(18.47,12.65),(18.52,14.0));
    cubic(&mut p,(18.97,11.85),(20.35,11.60),(21.62,12.51));
    cubic(&mut p,(22.56,13.12),(22.60,14.11),(22.60,15.01));
    cubic(&mut p,(23.12,13.32),(25.1,13.07),(26.31,14.45));
    cubic(&mut p,(27.35,15.73),(27.25,17.31),(27.1,19.20));
    cubic(&mut p,(26.99,22.00),(25.28,24.04),(24.23,25.66));
    cubic(&mut p,(23.74,26.42),(23.66,27.42),(23.54,28.01));
    cubic(&mut p,(20.59,29.23),(16.26,29.41),(12.20,28.64));
    cubic(&mut p,(10.45,28.17),(10.32,26.75),(10.15,25.34));
    p.extend_from_slice(&[(7.17,20.91),(4.20,16.38)]);
    cubic(&mut p,(3.10,14.64),(4.33,12.96),(5.98,13.17));
    cubic(&mut p,(7.24,13.31),(8.49,15.00),(9.82,16.4));
    c.outlined_poly(&p,LIGHT,1.86);
    paw(c,(18.05,20.98),3.63,GOLD);
    for p in [[(19.5,5.8),(21.18,3.32)],[(22.10,7.82),(25.18,6.60)]] {
        c.stroke(&p,1.50,CORAL,false);
    }
}
fn no_badge(c:&mut Canvas) {
    let p=(23.0,23.1);
    const ALERT:u32=0xffd93e35;
    c.disk(p,7.35,HALO);
    c.disk(p,6.80,INK);
    c.disk(p,6.25,ALERT);
    c.disk(p,3.93,0xfffff7ee);
    c.stroke(&[(19.94,20.0),(26.06,26.2)],2.45,ALERT,false);
}
fn crosshair(c:&mut Canvas) {
    // Four unmistakable guide arms; the central optical target is untouched.
    // A tiny pair of angular cat-ear joints lives at the outer upper endpoint.
    for (a,b) in [((3.,16.),(12.05,16.)),((19.95,16.),(29.,16.)),
        ((16.,6.2),(16.,12.05)),((16.,19.95),(16.,29.))] {
        c.ink_line(&[a,b],1.86);
    }
    let ears=[(13.45,6.75),(13.58,3.12),(16.,5.50),(18.42,3.12),(18.55,6.75),(16.,7.55)];
    c.outlined_poly(&ears,LIGHT,1.14);
    for side in [-1.,1.] {
        c.poly(&[(16.+side*1.67,4.30),(16.+side*0.52,5.90),(16.+side*1.63,6.35)],GOLD);
    }
    c.disk((16.,16.),2.10,HALO);
    c.disk((16.,16.),1.14,INK);
}
fn ibeam(c:&mut Canvas) {
    // Connected gold-lined ears on the *ends* of the top bar, not the center.
    for s in [-1.,1.] {
        let p=[(16.+s*5.00,8.9),(16.+s*7.20,3.55),(16.+s*9.70,8.9)];
        c.outlined_poly(&p,LIGHT,1.45);
        c.poly(&[(16.+s*7.20,5.67),(16.+s*6.36,8.04),(16.+s*8.30,8.04)],GOLD);
    }
    c.ink_line(&[(16.,8.9),(16.,27.6)],1.95);
    c.ink_line(&[(9.65,8.9),(22.35,8.9)],1.95);
    c.ink_line(&[(10.2,27.6),(21.8,27.6)],1.95);
}
fn question(c: &mut Canvas) {
    let p=[(18.9,21.4),(19.2,19.6),(20.7,18.2),(23.2,17.5),(25.8,18.1),
        (27.2,19.8),(27.1,21.9),(25.6,23.6),(23.75,24.8),(23.5,26.05)];
    c.colored_line(&p,2.2,GOLD);
    c.disk((23.5,29.0),2.20,HALO);
    c.disk((23.5,29.0),1.72,INK);
    c.disk((23.5,29.0),1.08,GOLD);
}
fn pen(c:&mut Canvas) {
    // A bespoke fountain stylus, not a stock pencil. The cat-ear cap and paw
    // barrel frame a faceted nib whose actual geometric apex is HOT[8].
    let map=|(t,v):Pt| (HOT[8].0+t*0.657+v*0.754,HOT[8].1-t*0.754+v*0.657);
    let outline=[(0.,0.),(8.2,-4.35),(24.65,-4.45),(28.58,-4.45),(30.05,-3.65),
        (27.05,-0.82),(27.05,0.82),(30.05,3.65),(28.58,4.45),(24.65,4.45),(8.2,4.35)];
    let shape:Vec<_>=outline.iter().map(|&p|map(p)).collect();
    c.outlined_poly(&shape,GOLD,1.86);
    let nib=[(0.,0.),(8.2,-4.35),(8.2,4.35)];
    c.poly(&nib.map(map),LIGHT);
    c.poly(&[(0.,0.),(3.55,-1.76),(3.55,1.76)].map(map),INK);
    c.stroke(&[map((3.55,0.)),map((6.42,0.))],0.90,INK,false);
    c.ink_line(&[map((8.2,-4.35)),map((8.2,4.35))],1.10);
    let cap=[(22.35,-4.35),(24.65,-4.45),(28.58,-4.45),(30.05,-3.65),
        (27.05,-0.82),(27.05,0.82),(30.05,3.65),(28.58,4.45),(24.65,4.45),(22.35,4.35)];
    c.outlined_poly(&cap.map(map),CORAL,1.36);
    // Larger distinct outer ears plus a bright inner-ear fold make the cap
    // read as a tiny cat accessory rather than a broken eraser.
    for s in [-1.,1.] {
        c.poly(&[(28.32,s*3.60),(26.39,s*1.92),(26.73,s*3.60)].map(map),PEACH);
    }
    c.stroke(&[map((21.1,-2.95)),map((21.1,2.95))],1.0,PALE_GOLD,false);
    paw(c,map((15.25,0.)),2.83,INK);
    c.ink_line(&[(9.75,29.36),(23.80,28.32)],1.42);
}
fn up(c:&mut Canvas) {
    let p=[(16.,3.2),(25.4,15.1),(19.55,15.1),(19.55,28.5),
        (12.45,28.5),(12.45,15.1),(6.6,15.1)];
    c.outlined_poly(&p,LIGHT,1.8);
    // At 32px give the paw a real five-pixel silhouette instead of
    // four indistinct tiny toes. At 24px and below omit it entirely.
    // Keep the approved 33px+ artwork byte-identical.
    if c.side > 32*SS {
        paw(c,(16.,21.2),2.45,GOLD);
    } else if c.side > 24*SS {
        const SMALL_GOLD:u32=0xffd78d08;
        c.ellipse((16.,22.12),1.63,1.16,SMALL_GOLD);
        for (x,y) in [(14.30,20.17),(16.,19.66),(17.70,20.17)] {
            c.ellipse((x,y),0.77,0.83,SMALL_GOLD);
        }
    }
}
fn resize_ears(c:&mut Canvas, tip:Pt, (ux,uy):Pt) {
    // Two small amber inner-ear facets inside each pointed arrowhead. The
    // outline, direction and empty central resize stem remain standard.
    for s in [-1.,1.] {
        let local=[(-4.60,s*2.43),(-2.70,s*1.10),(-4.60,s*0.40)];
        let p=local.map(|(x,y)|(tip.0+x*ux-y*uy,tip.1+x*uy+y*ux));
        c.poly(&p,GOLD);
    }
}
fn small_arrow_ear(c:&mut Canvas,tip:Pt,(ux,uy):Pt,wide:bool) {
    // One solid triangular inner-ear facet replaces tiny paired specks.
    // The functional arrow head remains a sharp black / white silhouette.
    let span=if wide{2.55}else{1.72};
    let base=if wide{-4.83}else{-4.30};
    let p=[(base,-span),(-2.2,0.),(base,span)]
        .map(|(x,y)|(tip.0+x*ux-y*uy,tip.1+x*uy+y*ux));
    c.poly(&p,0xffd78d08);
}
fn resize(c:&mut Canvas,(ux,uy):Pt) {
    let len=if ux.abs()>0.1 && uy.abs()>0.1 {15.6} else {12.85};
    let shoulder=len-6.0;
    let p=[(-len,0.),(-shoulder,-5.1),(-shoulder,-1.83),(shoulder,-1.83),
        (shoulder,-5.1),(len,0.),(shoulder,5.1),(shoulder,1.83),
        (-shoulder,1.83),(-shoulder,5.1)];
    let p:Vec<Pt>=p.iter().map(|&(x,y)|(16.+x*ux-y*uy,16.+x*uy+y*ux)).collect();
    c.outlined_poly(&p,LIGHT,1.80);
    for sign in [-1.,1.] {
        let tip=(16.+sign*len*ux,16.+sign*len*uy);
        let axis=(sign*ux,sign*uy);
        if ux==0. && uy==1. && c.side<=32*SS {
            // Only the Vertical role gets this compact 32px treatment.
            if c.side>24*SS {small_arrow_ear(c,tip,axis,true);}
        } else {
            resize_ears(c,tip,axis);
        }
    }
}
fn move_all(c:&mut Canvas) {
    if c.side<=32*SS {
        // Wider, cleaner central cross and one simple amber facet per head
        // (no doubled tiny gold traces). All sizes above 32 are frozen.
        let p=[(16.,3.0),(21.0,8.8),(18.10,8.8),(18.10,13.90),(23.2,13.90),
            (23.2,11.),(29.,16.),(23.2,21.),(23.2,18.10),(18.10,18.10),
            (18.10,23.2),(21.,23.2),(16.,29.),(11.,23.2),(13.90,23.2),
            (13.90,18.10),(8.8,18.10),(8.8,21.),(3.,16.),(8.8,11.),
            (8.8,13.90),(13.90,13.90),(13.90,8.8),(11.,8.8)];
        c.outlined_poly(&p,LIGHT,1.58);
        if c.side>24*SS {
            for (ux,uy) in [(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)] {
                small_arrow_ear(c,(16.+13.*ux,16.+13.*uy),(ux,uy),false);
            }
        }
        return;
    }
    let p=[(16.,3.0),(21.0,8.8),(17.7,8.8),(17.7,14.3),(23.2,14.3),
        (23.2,11.),(29.,16.),(23.2,21.),(23.2,17.7),(17.7,17.7),
        (17.7,23.2),(21.,23.2),(16.,29.),(11.,23.2),(14.3,23.2),
        (14.3,17.7),(8.8,17.7),(8.8,21.),(3.,16.),(8.8,11.),
        (8.8,14.3),(14.3,14.3),(14.3,8.8),(11.,8.8)];
    c.outlined_poly(&p,LIGHT,1.80);
    for (ux,uy) in [(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)] {
        resize_ears(c,(16.+13.*ux,16.+13.*uy),(ux,uy));
    }
}
fn pin(c:&mut Canvas) {
    // Cat-eared droplet locator. The paw aperture is its own graphic;
    // the small explicit foreground arrow still carries the same click tip.
    let mut p=vec![(13.65,27.9),(7.3,20.60)];
    cubic(&mut p,(3.57,16.72),(2.94,13.63),(3.25,10.16));
    p.extend_from_slice(&[(4.22,7.40),(4.95,3.20),(8.85,5.90)]);
    cubic(&mut p,(11.61,5.10),(15.06,5.10),(17.75,5.90));
    p.extend_from_slice(&[(21.20,3.20),(22.45,7.42)]);
    cubic(&mut p,(24.67,11.80),(23.04,16.80),(19.65,20.60));
    p.push((13.65,27.9));
    c.outlined_poly(&p,CORAL,1.86);
    paw(c,(13.40,12.85),4.05,LIGHT);
    static_arrow(c,HOT[15],0.43);
}
fn person(c:&mut Canvas) {
    // Human bust in a tiny cat-eared hoodie, rather than an abstract stock
    // account symbol. Face clearance and explicit shoulder silhouette preserve
    // recognition. Clicking still uses the foreground arrow.
    let mut shoulders=vec![(2.96,25.76)];
    cubic(&mut shoulders,(3.20,19.82),(6.21,16.12),(10.67,16.09));
    cubic(&mut shoulders,(15.57,15.35),(19.44,18.75),(21.15,25.76));
    c.outlined_poly(&shoulders,LIGHT,1.86);
    paw(c,(11.85,21.60),2.50,GOLD);
    let mut head=vec![(5.95,8.05),(6.83,2.73),(10.20,4.81)];
    cubic(&mut head,(11.40,4.51),(12.75,4.51),(14.01,4.81));
    head.extend_from_slice(&[(17.29,2.73),(18.27,8.05)]);
    cubic(&mut head,(20.49,13.03),(16.65,16.59),(12.08,16.59));
    cubic(&mut head,(7.58,16.59),(3.72,13.03),(5.95,8.05));
    c.outlined_poly(&head,INK,1.13);
    // Round human face opening inside the cat hood, distinct from a pet avatar.
    c.ellipse((12.08,10.55),4.78,4.62,LIGHT);
    c.poly(&[(7.48,4.51),(9.03,5.73),(7.12,6.69)],PEACH);
    c.poly(&[(16.65,4.51),(15.10,5.73),(17.01,6.69)],PEACH);
    static_arrow(c,HOT[16],0.46);
}
/// Render one of the 17 independent cursor roles into the first n*n output
/// words. All integer sizes 16..=256 are supported. Only WAIT (2) and
/// APPSTARTING (3) animate; their frame numbers wrap modulo eight.
/// On argument errors the output is not modified. Extra words are untouched.
pub fn rasterize(role: usize, n: i32, frame: usize, pixels: &mut [u32]) -> Result<(),String> {
    if !valid(role,n) { return Err("invalid cat cursor role or size".into()); }
    let size=n as usize;
    if pixels.len()<size*size { return Err("cat cursor pixel buffer too small".into()); }
    let mut c=Canvas::new(size,role);
    let frame=frame%ANIMATION_FRAMES;
    match role {
        0 => { static_arrow(&mut c,HOT[role],1.); cat(&mut c,(23.1,24.8),6.20); }
        1 => hand(&mut c),
        2 => { spinner(&mut c,(16.,16.),12.0,2.55,frame); busy_cat(&mut c,(16.,16.5),6.25); }
        3 => { arrow(&mut c,HOT[role],1.); spinner(&mut c,(23.4,24.3),5.50,2.03,frame); }
        4 => { static_arrow(&mut c,HOT[role],1.); no_badge(&mut c); }
        5 => crosshair(&mut c),
        6 => ibeam(&mut c),
        7 => { static_arrow(&mut c,HOT[role],1.); question(&mut c); }
        8 => pen(&mut c),
        9 => up(&mut c),
        10 => resize(&mut c,(0.,1.)),
        11 => resize(&mut c,(1.,0.)),
        12 => resize(&mut c,(std::f64::consts::FRAC_1_SQRT_2,std::f64::consts::FRAC_1_SQRT_2)),
        13 => resize(&mut c,(std::f64::consts::FRAC_1_SQRT_2,-std::f64::consts::FRAC_1_SQRT_2)),
        14 => move_all(&mut c),
        15 => pin(&mut c),
        16 => person(&mut c),
        _ => unreachable!(),
    }
    c.finish(size,pixels);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argument_errors_do_not_modify_pixels() {
        let mut p=vec![0x12345678;256];
        for (role,n) in [(17,16),(usize::MAX,16),(0,-1),(0,15),(0,257),(0,17)] {
            assert!(rasterize(role,n,0,&mut p).is_err());
            assert!(p.iter().all(|&v|v==0x12345678));
        }
        assert_eq!(hotspot(ROLE_COUNT,32),(0,0));
        assert_eq!(hotspot(1,257),(0,0));
    }
    #[test]
    fn all_roles_have_visible_hotspots_and_premultiplied_transparent_edges() {
        for n in [16,17,24,31,32,33,48,63,64,95,96,128,255,256] {
            let side=n as usize;
            for role in 0..ROLE_COUNT {
                let mut p=vec![0x12345678;side*side+1];
                rasterize(role,n,0,&mut p).unwrap();
                assert_eq!(p[side*side],0x12345678);
                let pix=&p[..side*side];
                let (x,y)=hotspot(role,n);
                assert!(x<n as u32 && y<n as u32);
                assert!(pix[y as usize*side+x as usize]>>24>=160,"invisible hotspot {role}/{n}");
                assert!(pix.iter().any(|v| v>>24==255),"no solid alpha {role}/{n}");
                assert!(pix.iter().any(|v| v>>24==0));
                for &v in pix {
                    let a=v>>24;
                    assert!(v&255<=a && (v>>8)&255<=a && (v>>16)&255<=a);
                }
                for &i in &[0,side-1,side*(side-1),side*side-1] { assert_eq!(pix[i],0,"corner {role}/{n}"); }
            }
        }
        for n in MIN_SIZE..=MAX_SIZE {
            for r in 0..ROLE_COUNT {
                let (x,y)=hotspot(r,n);
                assert!(x<n as u32 && y<n as u32);
            }
        }
    }
    #[test]
    fn exactly_eight_distinct_busy_frames_and_static_nonbusy() {
        for n in [16,24,32,48,64,96] {
            for r in 0..ROLE_COUNT {
                let render=|f|{let mut p=vec![0;(n*n) as usize];rasterize(r,n,f,&mut p).unwrap();p};
                let base=render(0);
                if matches!(r,2|3) {
                    let frames:Vec<_>=(0..8).map(render).collect();
                    for i in 0..8 {
                        for j in 0..i { assert_ne!(frames[i],frames[j],"duplicate {r}/{n}/{i}/{j}"); }
                    }
                    assert_eq!(base,render(8));
                    assert_eq!(frames[7],render(usize::MAX));
                } else {
                    assert_eq!(base,render(5));
                    assert_eq!(base,render(usize::MAX));
                }
            }
        }
    }
    #[test]
    fn all_integer_sizes_keep_geometry_inside_canvas() {
        for n in MIN_SIZE..=MAX_SIZE {
            let mut p=vec![0;(n*n) as usize];
            for r in 0..ROLE_COUNT { rasterize(r,n,0,&mut p).unwrap(); }
        }
    }
    #[test]
    fn expected_functional_32_pixel_hotspots() {
        let expected=[(3,3),(12,3),(16,16),(3,3),(3,3),(16,16),(16,16),(3,3),
            (3,28),(16,3),(16,16),(16,16),(16,16),(16,16),(16,16),(19,18),(18,17)];
        for (r,xy) in expected.into_iter().enumerate() { assert_eq!(hotspot(r,32),xy); }
    }
}

