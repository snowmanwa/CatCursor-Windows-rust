//! M2 v1 adapter software rendering. No reference pixels, golden fixtures,
//! legacy animation-frame lookup, or foreign runtime are inputs to this path.
//!
//! The v1 contract differentiates a canonical CCIR hook trace from a complete
//! animal scene. Known rig families still require the native base drawing
//! engine (as in the pinned reference adapter), driven by decoded pack pose,
//! pack geometry, and independently executed CCIR capability markers.
use super::{eval::{self, Evaluation}, pack::Pack};
use crate::{
    animal_hooks::{ccpack_paint, hooks_for_skin},
    animals_gen::{self, SkinDef},
    draw_sink::{DrawSink, GradStop},
    pose,
    rig_engine::{AnimalHooks, AnimalSpec, Ear, HookEar, HookLump, HookSkullLump, Pose, RigEngine, Skeleton, Vec3, CE, project},
};
use serde_json::Value;
use std::sync::OnceLock;

const CAPS: [&str; 7] = [
    "cc.raster.coat-calico.v1",
    "cc.raster.coat-mask.v1",
    "cc.raster.fur-shade.v1",
    "cc.raster.leg-shade.v1",
    "cc.raster.ear-lining.v1",
    "cc.raster.tail-material.v1",
    "cc.vector.canine-paint.v1",
];
const CALICO: u8 = 1;
const MASK: u8 = 2;
const FUR: u8 = 4;
const LEGS: u8 = 8;
const EARS: u8 = 16;
const TAIL: u8 = 32;
const CANINE: u8 = 64;

pub fn supported_capabilities() -> Vec<String> {
    CAPS.iter().map(|c| (*c).to_owned()).collect()
}

#[derive(Clone, Copy)]
struct FilteredHooks {
    base: &'static dyn AnimalHooks,
    mask: u8,
}
impl FilteredHooks {
    fn enabled(&self, mask: u8) -> bool { self.mask & mask != 0 }
}
impl AnimalHooks for FilteredHooks {
    fn family(&self) -> &'static str { self.base.family() }
    fn supports(&self) -> u32 { self.base.supports() }
    fn pose(&self, p: &mut Pose, s: &AnimalSpec) { self.base.pose(p, s) }
    fn ears(&self, side: i32, p: &Ear, hi: bool, s: &AnimalSpec) -> Option<Vec<HookEar>> {
        self.base.ears(side, p, hi, s)
    }
    fn skull(&self, p: &Pose, s: &AnimalSpec) -> Option<Vec<Vec<HookSkullLump>>> {
        self.base.skull(p, s)
    }
    fn lumps(&self, sk: &Skeleton, p: &Pose, s: &AnimalSpec) -> Option<Vec<Vec<HookLump>>> {
        self.base.lumps(sk, p, s)
    }
    fn paint(&self, e: &mut RigEngine, g: &mut DrawSink, p: &Pose, hi: bool) -> bool {
        let whole = match self.family() {
            "calico" => CALICO,
            "panda" | "maodie" => MASK,
            "canine_upstream" => FUR,
            "canine" => CANINE,
            _ => 0,
        };
        if whole != 0 && !self.enabled(whole) { return true; }
        if let Some(out) = ccpack_paint(self.family(), e, g, p, self.enabled(LEGS), self.enabled(EARS)) {
            return out;
        }
        self.base.paint(e, g, p, hi)
    }
    #[allow(non_snake_case)]
    fn faceUnder(&self, e: &mut RigEngine, g: &mut DrawSink, p: &Pose, f: f64, hi: bool) -> bool {
        self.base.faceUnder(e, g, p, f, hi)
    }
    fn face(&self, e: &mut RigEngine, g: &mut DrawSink, p: &Pose, f: f64, hi: bool) -> bool {
        self.base.face(e, g, p, f, hi)
    }
    #[allow(non_snake_case)]
    fn tailRadius(&self) -> Option<fn(f64) -> f64> { self.base.tailRadius() }
    #[allow(non_snake_case)]
    fn tailShape(&self, sk: &mut Skeleton, p: &Pose, s: &AnimalSpec) -> bool {
        self.base.tailShape(sk, p, s)
    }
    #[allow(non_snake_case)]
    fn tailPaint(&self, e: &mut RigEngine, g: &mut DrawSink, p: &Pose) {
        if self.family() != "silver" || self.enabled(TAIL) { self.base.tailPaint(e, g, p); }
    }
}

// RigEngine's baseline hook reference is static. Use a bounded immutable cache
// of all skin+mask combinations, not a leaked per-render wrapper or global
// mutable capability state. Independent processes/threads cannot cross-talk.
fn filter_for_skin(s: &SkinDef, mask: u8) -> Result<&'static dyn AnimalHooks, String> {
    static FILTERS: OnceLock<Vec<Option<FilteredHooks>>> = OnceLock::new();
    let index = animals_gen::all_skins().iter().position(|skin| skin.key == s.key)
        .ok_or("unknown native skin")?;
    let filters = FILTERS.get_or_init(|| {
        animals_gen::all_skins().iter().flat_map(|skin| {
            let base = hooks_for_skin(skin);
            (0..128u8).map(move |mask| base.map(|base| FilteredHooks { base, mask }))
        }).collect()
    });
    filters[index * 128 + usize::from(mask)].as_ref()
        .map(|f| f as &dyn AnimalHooks).ok_or_else(|| format!("native hook unavailable for {}", s.key))
}

/// Production rendering uses the same optional effect implementation as the
/// independent M2 adapter. The active IDs come only from actual CCIR execution.
pub(crate) fn native_hooks(skin:&SkinDef, active:&[String])->Result<&'static dyn AnimalHooks,String>{
    let mask=active.iter().filter_map(|id|CAPS.iter().position(|c|*c==id)).fold(0u8,|mask,i|mask|1<<i);
    filter_for_skin(skin,mask)
}

fn capability_mask(cmds: &[Value], capabilities: &[String]) -> u8 {
    cmds.iter().filter(|c| c["op"] == "capability").filter_map(|c| c["capability"].as_str())
        .filter(|id| capabilities.iter().any(|c| c == id))
        .filter_map(|id| CAPS.iter().position(|c| *c == id))
        .fold(0u8, |mask, i| mask | 1 << i)
}

fn require_number(v: &Value, key: &str) -> Result<f64, String> {
    v.get(key).and_then(Value::as_f64).filter(|v| v.is_finite())
        .ok_or_else(|| format!("missing or nonfinite number {key}"))
}
fn optional_number(v: &Value, key: &str, fallback: f64) -> Result<f64, String> {
    if v.get(key).is_some() { require_number(v,key) } else { Ok(fallback) }
}

fn argb(v: &Value) -> Result<u32, String> {
    let s = v.as_str().ok_or("expected #RRGGBBAA")?;
    if s.len()!=9 || !s.starts_with('#') || !s.is_ascii() { return Err("expected #RRGGBBAA".into()) }
    let rgba = u32::from_str_radix(&s[1..],16).map_err(|_| "malformed #RRGGBBAA")?;
    Ok(rgba.rotate_right(8))
}
fn gradient_rect(sink:&mut DrawSink, rect:[f64;4], g:&Value)->Result<(),String> {
    let [x,y,w,h]=rect;
    let stops_v=g["stops"].as_array().ok_or("gradient missing stops")?;
    if stops_v.len()>4096 { return Err("too many gradient stops".into()) }
    let mut stops=Vec::new();
    for e in stops_v {stops.push(GradStop {
        t:require_number(e,"offset")?.clamp(0.,1.),
        argb:argb(&e["color"])?,
    })}
    // Canvas empty gradients paint transparency; stable sort by offset
    // preserves repeated-offset insertion order.
    if stops.is_empty() {return Ok(())}
    stops.sort_by(|a,b|a.t.total_cmp(&b.t));
    if stops.len()==1 {
        let previous=sink.st.fill; sink.setFill(stops[0].argb);
        sink.fillRect(x,y,w,h); sink.setFill(previous); return Ok(())
    }
    let x0=require_number(g,"x0")?; let y0=require_number(g,"y0")?;
    let x1=require_number(g,"x1")?; let y1=require_number(g,"y1")?;
    match g["type"].as_str(){
        Some("linear")=>{
            if x0==x1 && y0==y1 {return Ok(())}
            sink.fillRectLinear(x,y,w,h,x0,y0,x1,y1,&stops);
        }
        Some("radial")=>{
            let r0=require_number(g,"r0")?;let r1=require_number(g,"r1")?;
            if r0<0.||r1<0. {return Err("negative gradient radius".into())}
            if r1==0. || (r0==r1 && x0==x1 && y0==y1){return Ok(())}
            // Existing D2D focal brush takes outer circle center first.
            sink.fillRectRadialFocal(x,y,w,h,x1,y1,x0,y0,r0,r1,&stops);
        }
        _=>return Err("unknown gradient type".into()),
    }
    Ok(())
}

// Non-native/synthetic packs: execute all data-driven 2D primitives with
// explicit state and clipping; an active native raster marker needs a native
// geometry context instead (fail closed rather than inventing a bitmap).
fn replay_ccir(cmds:&[Value], sink:&mut DrawSink, viewport:[f64;4])->Result<(),String>{
    let mut stack:Vec<Option<Value>>=Vec::new();
    let mut grad:Option<Value>=None;
    for c in cmds {
        let op=c["op"].as_str().ok_or("draw command has no op")?;
        let n=|k:&str| require_number(c,k);
        match op {
            "save"=>{sink.save();stack.push(grad.clone())},
            "restore"=>{grad=stack.pop().ok_or("draw restore underflow")?;sink.restore()},
            "begin_path"=>sink.beginPath(),
            "close_path"=>sink.closePath(),
            "move_to"=>sink.moveTo(n("x")?,n("y")?),
            "line_to"=>sink.lineTo(n("x")?,n("y")?),
            "quad_to"=>sink.quadraticCurveTo(n("cx")?,n("cy")?,n("x")?,n("y")?),
            "arc"=>{
                let r=n("radius")?;
                if r<0.{return Err("negative arc radius".into())}
                sink.arc(n("x")?,n("y")?,r,n("startAngle")?,n("endAngle")?,c["counterclockwise"].as_bool().unwrap_or(false));
            },
            "set_fill"=>{sink.setFill(argb(&c["color"])?);grad=None;},
            "set_stroke"=>sink.setStroke(argb(&c["color"])?),
            "set_line_width"=>sink.st.lw=n("width")?,
            "set_alpha"=>sink.st.alpha=n("alpha")?.clamp(0.,1.),
            "set_fill_gradient"=>grad=Some(c.get("gradient").ok_or("missing gradient")?.clone()),
            "clip"=>sink.clip(false),
            "fill"|"stroke"|"fill_rect"=>{
                sink.st.alpha=optional_number(c,"alpha",sink.st.alpha)?.clamp(0.,1.);
                if op=="stroke" {
                    if let Some(color)=c.get("color"){sink.setStroke(argb(color)?);}
                    sink.st.lw=optional_number(c,"lineWidth",sink.st.lw)?;
                    sink.stroke();continue
                }
                let gradient=if c.get("color").is_some(){c.get("gradient")}else{c.get("gradient").or(grad.as_ref())};
                if let Some(color)=c.get("color"){
                    sink.setFill(argb(color)?);
                }
                if op=="fill_rect"{
                    let rect=[n("x")?,n("y")?,n("width")?,n("height")?];
                    if let Some(g)=gradient {gradient_rect(sink,rect,g)?} else {sink.fillRect(rect[0],rect[1],rect[2],rect[3]);}
                } else if let Some(g)=gradient {
                    // Fill current path via a geometry mask across the visible
                    // logical canvas; save/restore does not alter current path.
                    sink.save();sink.clip(false);
                    gradient_rect(sink,viewport,g)?;
                    sink.restore();
                } else {sink.fill()}
            }
            "capability"=>return Err(format!("capability {} needs native geometry context",c["capability"])),
            _=>return Err(format!("unsupported CCIR draw command {op}")),
        }
    }
    if !stack.is_empty(){return Err("unbalanced draw state".into())}
    Ok(())
}

// Same board geometry as existing Rust realtime path. This is not the
// production crop allocator: official pixels occupy a fixed output canvas.
fn draw_board(ctx:&mut DrawSink, amount:f64){
    if amount<=0.{return}
    let c=project(Vec3{x:51.,y:113.,z:9.});
    ctx.save();
    ctx.translate(c.x,c.y);
    ctx.st.alpha*=amount;
    ctx.st.join=1;
    ctx.beginPath();
    ctx.moveTo(-44.,-11.);ctx.lineTo(-21.,9.);ctx.lineTo(37.,0.);ctx.lineTo(21.,-17.);ctx.closePath();
    ctx.setStroke(0xFFF6F6F3);ctx.st.lw=2.;ctx.stroke();
    ctx.setFill(0xFFA68A76);ctx.fill();
    ctx.beginPath();
    ctx.moveTo(-44.,-11.);ctx.lineTo(-21.,9.);ctx.lineTo(37.,0.);ctx.lineTo(37.,5.);ctx.lineTo(-21.,14.);ctx.lineTo(-44.,-6.);ctx.closePath();
    ctx.setFill(0xFF776052);ctx.fill();
    ctx.setStroke(0xFFE5DED5);ctx.st.lw=1.2;ctx.stroke();
    ctx.restore();
}

fn dimensions(req:&Value)->Result<(usize,usize),String>{
    let dim=|key:&str| {
        let n=optional_number(req,key,600.)?;
        if n.fract()!=0.||!(1. ..=2048.).contains(&n){return Err(format!("invalid render dimension {key}"))}
        Ok(n as usize)
    };
    Ok((dim("width")?,dim("height")?))
}

/// Build a fresh native vector/image command buffer from the evaluated pack
/// sample. The reference's 70 packed channels omit the temporary panda face
/// decal scalar; derive ONLY this scalar as documented by the reference.
pub(crate) fn command_sink(pack:&Pack,request:&Value,evaluation:&Evaluation,capabilities:&[String])->Result<DrawSink,String>{
    let (width,height)=dimensions(request)?;
    let res=&evaluation.result;
    let geo=res.get("geometry").ok_or("render missing evaluated geometry")?;
    let anchor=geo["anchor"].as_array().ok_or("render missing evaluated anchor")?;
    if anchor.len()!=2 {return Err("render anchor length mismatch".into())}
    let ax=anchor[0].as_f64().ok_or("invalid anchor x")?*width as f64/600.;
    let ay=anchor[1].as_f64().ok_or("invalid anchor y")?*height as f64/600.;
    let scale=require_number(geo,"scale")?*width as f64/600.;
    if !ax.is_finite()||!ay.is_finite()||!(0. < scale && scale <= 100.) {
        return Err("invalid geometry for native canvas".into())
    }
    let cmds=res["drawCommands"].as_array().ok_or("render missing evaluated draw commands")?;
    let mut sink=DrawSink::new();
    sink.reset(ax,ay,scale);
    let key=res["skinKey"].as_str().ok_or("missing evaluated skin key")?;
    if let Some(skin)=animals_gen::find_skin(key) {
        let ev=eval::frame_eval(pack,request)?;
        if ev.skin.hook_family != skin.family { return Err("native key and packed hook family disagree".into()) }
        let mut q=ev.raw_pose;
        if skin.family=="panda"||skin.family=="maodie" {
            let clip_id=request["clipId"].as_str().ok_or("missing clipId")?;
            let id=clip_id.strip_prefix("clip.").unwrap_or(clip_id);
            if let Some(m)=crate::clip_index::META[..16].iter().find(|m|m.key==id){
                let yaw_index=optional_number(request,"yawIndex",0.)?;
                let frame_num=optional_number(request,"frame",0.)? as u32;
                let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*yaw_index/m.dirs as f64};
                q.reaction=pose::make_frame_pose(m.key,frame_num,m.count,yaw,Some(skin.coat)).reaction;
            }
        }
        let mask=capability_mask(cmds,capabilities);
        let filter=filter_for_skin(skin,mask)?;
        let mut engine=RigEngine::new();
        engine.setSpec(&ev.spec,Some(filter));
        // v1 reference draws the base rig using packed pose and board/height.
        // Tail/fold are available in L1 metadata and are intentionally not
        // extra overdraws when matching v1.0 L2 contract.
        let frame=&geo["frame"];
        draw_board(&mut sink,optional_number(frame,"board",0.)?);
        sink.save();
        let h=optional_number(frame,"height",0.)?;
        if h!=0. {sink.translate(0.,-CE*h);}
        engine.draw(&mut sink,q,scale);
        sink.restore();
    } else {
        replay_ccir(cmds,&mut sink,[-ax/scale,-ay/scale,width as f64/scale,height as f64/scale])?;
    }
    Ok(sink)
}

/// Validate the D2D buffer and reorder premultiplied channels. Fully
/// transparent pixels canonicalize to 0,0,0,0; no alpha re-multiplication.
pub(crate) fn bgra_to_rgba(bytes:&[u8],width:usize,height:usize)->Result<Vec<u8>,String>{
    let expected=width.checked_mul(height).and_then(|n|n.checked_mul(4)).ok_or("pixel buffer overflow")?;
    if bytes.len()!=expected {return Err("invalid BGRA buffer dimensions".into())}
    let mut rgba=Vec::with_capacity(expected);
    for p in bytes.chunks_exact(4){
        if p[3]==0 {
            rgba.extend_from_slice(&[0,0,0,0]);
        } else {
            if p[0]>p[3]||p[1]>p[3]||p[2]>p[3]{return Err("D2D buffer not premultiplied".into())}
            rgba.extend_from_slice(&[p[2],p[1],p[0],p[3]]);
        }
    }
    Ok(rgba)
}

#[cfg(windows)]
pub fn render(pack:&Pack,request:&Value,evaluation:&Evaluation,capabilities:&[String])->Result<Vec<u8>,String>{
    #[link(name="ole32")]extern "system"{
        fn CoInitializeEx(p:*mut core::ffi::c_void, flags:u32)->i32;
        fn CoUninitialize();
    }
    struct Com(bool);
    impl Drop for Com {fn drop(&mut self){if self.0{unsafe{CoUninitialize();}}}}
    let hr=unsafe{CoInitializeEx(core::ptr::null_mut(),2)};
    if hr<0&&(hr as u32)!=0x80010106 {return Err(format!("COM initialization failed: {hr:x}"))}
    let _com=Com(hr>=0);
    let (w,h)=dimensions(request)?;
    let sink=command_sink(pack,request,evaluation,capabilities)?;
    let mut renderer=crate::d2d::D2dRenderer::new(w as i32,h as i32)?;
    renderer.render(&sink)?;
    bgra_to_rgba(renderer.pixels(),w,h)
}
#[cfg(not(windows))]
pub fn render(_: &Pack,_:&Value,_:&Evaluation,_:&[String])->Result<Vec<u8>,String>{
    Err("unsupported: Direct2D software render requires Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test] fn color_and_premul_contract(){
        assert_eq!(argb(&json!("#11223380")).unwrap(),0x80112233);
        assert!(argb(&json!("#0011")).is_err());
        assert_eq!(bgra_to_rgba(&[0x13,0x25,0x40,0x80,5,4,3,0],2,1).unwrap(),[0x40,0x25,0x13,0x80,0,0,0,0]);
        assert!(bgra_to_rgba(&[0,0,0,0],2,1).is_err());
        assert!(bgra_to_rgba(&[0x80,0,0,0x7f],1,1).is_err());
    }
    #[test] fn active_capabilities_are_intersection_of_trace_and_available(){
        let c=json!([{"op":"capability","capability":CAPS[0]},{"op":"capability","capability":CAPS[3]}]);
        assert_eq!(capability_mask(c.as_array().unwrap(),&[CAPS[3].into()]),LEGS);
    }
    #[test] fn canonical_primitive_stream(){
        let c=json!([
            {"op":"save"},{"op":"set_fill","color":"#12345680"},{"op":"set_alpha","alpha":0.75},
            {"op":"begin_path"},{"op":"move_to","x":1,"y":2},{"op":"quad_to","cx":3,"cy":4,"x":5,"y":6},
            {"op":"arc","x":5,"y":6,"radius":2,"startAngle":0,"endAngle":3,"counterclockwise":false},
            {"op":"close_path"},{"op":"fill","color":"#12345680","alpha":0.75},{"op":"restore"}
        ]);
        let mut sink=DrawSink::new();replay_ccir(c.as_array().unwrap(),&mut sink,[0.,0.,20.,20.]).unwrap();
        assert_eq!(sink.buf,[1.,7.,8.,1.,2.,10.,3.,4.,5.,6.,13.,5.,6.,2.,0.,3.,0.,12.,14.,0x80123456_u32 as f64,0.75,0.,2.]);
        assert_eq!(sink.st.alpha,1.);
        assert!(replay_ccir(&[json!({"op":"restore"})],&mut sink,[0.;4]).is_err());
        assert!(replay_ccir(&[json!({"op":"bogus"})],&mut sink,[0.;4]).is_err());
    }
    #[test] fn all_native_capability_filters_exist_and_preserve_baseline(){
        for skin in animals_gen::all_skins() {
            let base=hooks_for_skin(skin).unwrap();
            let all=filter_for_skin(skin,127).unwrap();
            let mut a=DrawSink::new();let mut b=DrawSink::new();
            let q=pose::make_frame_pose("idle",0,6,0.,Some(skin.coat));
            let mut ra=RigEngine::new();ra.setSpec(&skin.spec,Some(base));ra.draw(&mut a,q,2.);
            let mut rb=RigEngine::new();rb.setSpec(&skin.spec,Some(all));rb.draw(&mut b,q,2.);
            assert_eq!(a.buf,b.buf,"{}",skin.key);
            assert_eq!(a.images.len(),b.images.len(),"{}",skin.key);
            for (a,b) in a.images.iter().zip(b.images.iter()){assert_eq!((a.w,a.h,&a.pixels),(b.w,b.h,&b.pixels),"{}",skin.key)}
        }
    }
    #[test] fn whole_paint_and_selective_capability_change_native_draw(){
        for (skin_id,mask) in [(2,CALICO),(4,MASK),(5,MASK),(6,CANINE),(9,FUR),(12,LEGS),(12,TAIL),(13,EARS),(14,LEGS)] {
            let skin=animals_gen::skin_at(skin_id).unwrap();
            let mut a=DrawSink::new();let mut b=DrawSink::new();
            let q=pose::make_frame_pose("idle",0,6,0.,Some(skin.coat));
            let mut ra=RigEngine::new();ra.setSpec(&skin.spec,Some(filter_for_skin(skin,127).unwrap()));ra.draw(&mut a,q,2.);
            let mut rb=RigEngine::new();rb.setSpec(&skin.spec,Some(filter_for_skin(skin,127^mask).unwrap()));rb.draw(&mut b,q,2.);
            assert!(a.buf!=b.buf||a.images.len()!=b.images.len()||a.images.iter().zip(b.images.iter()).any(|(a,b)|a.pixels!=b.pixels),"{} mask {}",skin.key,mask);
        }
    }
    /// Explicit research fixture test; caller supplies upstream assets from
    /// the pinned checkout. No fixture/expected pixels enter the engine.
    #[test] #[ignore = "requires official M2_ASSET_PACK path"]
    fn official_pack_native_commands_are_data_driven() {
        let path=std::env::var("M2_ASSET_PACK").expect("M2_ASSET_PACK");
        let mut pack=Pack::parse(&std::fs::read(path).unwrap()).unwrap();
        let capabilities=supported_capabilities();
        let req=json!({"skinKey":"black","clipId":"clip.walk","direction":16,
            "yawIndex":0,"frame":3,"width":600,"height":600});
        let ev=eval::evaluate(&pack,&req,&capabilities).unwrap();
        let original=command_sink(&pack,&req,&ev,&capabilities).unwrap();
        assert!(!original.buf.is_empty());
        let frame=pack.clip(pack.skin("black").unwrap(),"clip.walk").unwrap().frame_start+3;
        pack.frames[frame].pose[1]+=4.;
        let ev=eval::evaluate(&pack,&req,&capabilities).unwrap();
        let modified=command_sink(&pack,&req,&ev,&capabilities).unwrap();
        assert_ne!(original.buf,modified.buf,"changing a packed channel must change native commands");
        let req=json!({"skinKey":"silver","clipId":"clip.idle","direction":16,
            "yawIndex":4,"frame":3,"width":600,"height":600});
        let ev=eval::evaluate(&pack,&req,&capabilities).unwrap();
        let full=command_sink(&pack,&req,&ev,&capabilities).unwrap();
        let filtered:Vec<_>=capabilities.into_iter().filter(|c|c!=CAPS[3]).collect();
        let ev=eval::evaluate(&pack,&req,&filtered).unwrap();
        assert!(ev.skipped_capabilities.contains(&CAPS[3].to_string()));
        let reduced=command_sink(&pack,&req,&ev,&filtered).unwrap();
        assert_ne!(full.buf,reduced.buf,"a disabled CCIR capability must change actual native command stream");
        assert!(!reduced.buf.is_empty());
    }
    #[cfg(windows)] #[test] fn d2d_exact_origin_and_premultiplication(){
        let mut sink=DrawSink::new();sink.reset(300.,300.,1.);
        sink.setFill(0x80402010);sink.fillRect(-1.,-2.,3.,5.);
        let mut rr=crate::d2d::D2dRenderer::new(600,600).unwrap();rr.render(&sink).unwrap();
        let rgba=bgra_to_rgba(rr.pixels(),600,600).unwrap();
        assert_eq!(&rgba[(298*600+299)*4..(298*600+299)*4+4],[0x20,0x10,0x08,0x80]);
        assert_eq!(&rgba[(297*600+299)*4..(297*600+299)*4+4],[0;4]);
        assert_eq!(rgba.len(),1_440_000);
    }
}
