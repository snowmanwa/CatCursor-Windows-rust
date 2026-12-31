//! Independent CCIR v1 interpreter. Implements spec/HOOK_IR.md wire opcodes
//! and spec/fixtures/conformance/README.md's canonical L1 geometry bridges.
use crate::m2::pack::HookProgram;
use crate::rig_engine::{Vec3, v3, dot, cross};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const INPUT_COUNT: usize = 95;
pub const OUTPUT_NAMES: [&str; 28] = [
    "pose.root.x", "pose.root.y", "pose.root.z", "pose.root.yaw", "pose.root.pitch",
    "pose.root.roll", "pose.head.x", "pose.head.y", "pose.head.z", "pose.head.yaw",
    "pose.head.pitch", "pose.head.roll", "pose.chest.y", "pose.pelvis.y",
    "pose.earL.pitch", "pose.earL.splay", "pose.earR.pitch", "pose.earR.splay",
    "pose.tail.lift", "pose.tail.side", "pose.tail.curlUp", "pose.tail.curlSide",
    "pose.tail.wave", "pose.tail.phase", "pose.tail.ground", "pose.eyes.open",
    "pose.rab.tip", "pose.rab.nose",
];
const SE: f64 = 0.374606593415912;
const CE: f64 = 0.9271838545667874;
#[derive(Clone,Copy,Debug)]
pub enum Val { Num(f64), Vec(Vec3), Bool(bool), Color(u32), Grad(usize), Missing }
impl Val {
    fn num(self)->Result<f64,String>{if let Self::Num(n)=self{Ok(n)}else{Err("expected number".into())}}
    fn vec(self)->Result<Vec3,String>{if let Self::Vec(v)=self{Ok(v)}else{Err("expected vector".into())}}
    fn bool(self)->Result<bool,String>{if let Self::Bool(b)=self{Ok(b)}else{Err("expected boolean".into())}}
    fn color(self)->Result<u32,String>{if let Self::Color(c)=self{Ok(c)}else{Err("expected color".into())}}
    fn grad(self)->Result<usize,String>{if let Self::Grad(i)=self{Ok(i)}else{Err("expected gradient".into())}}
}
fn norm(v: Vec3)->Vec3{let l=v.x.hypot(v.y).hypot(v.z);if l>1e-12{v/l}else{v3(0.,0.,0.)}}
fn smooth(a:f64,b:f64,x:f64)->f64 {if a==b {if x<a {0.}else{1.}}else{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)}}
fn hex(c:u32)->String{format!("#{c:08X}")}
fn finite(v:f64)->Result<f64,String>{if v.is_finite(){Ok(v)}else{Err("non-finite draw/output argument".into())}}
/// In production gradient coordinates, radii, indices and offsets are still
/// checked, but no JSON draw output consumes their serialized values.
#[derive(Clone, Debug)]
enum Gradient{Captured(Value),ValidationOnly{stops:usize}}
#[derive(Clone, Debug)]
struct PaintState { fill:u32,stroke:u32,alpha:f64,line_width:f64,gradient:Option<Gradient> }
impl Default for PaintState { fn default()->Self {Self{fill:0x000000ff,stroke:0x000000ff,alpha:1.,line_width:1.,gradient:None}}}
pub struct VmContext<'a> {
    inputs: &'a [Val;INPUT_COUNT+1], caps: &'a [String], skin_caps: &'a [String],
    enabled:&'a [String], requested:Option<&'a [String]>,
    pub commands:Vec<Value>, pub skipped:Vec<String>,
    pub active_capabilities:Vec<String>, capture_commands:bool, bound_caps:Option<&'a [bool]>,
    state:PaintState, saves:Vec<PaintState>,
}
impl<'a> VmContext<'a> {
    pub fn new(inputs:&'a [Val;INPUT_COUNT+1],caps:&'a [String],skin_caps:&'a [String],enabled:&'a [String],requested:Option<&'a [String]>) -> Self {
        Self{inputs,caps,skin_caps,enabled,requested,commands:vec![],skipped:vec![],active_capabilities:vec![],capture_commands:true,bound_caps:None,state:PaintState::default(),saves:vec![]}
    }
    /// Production needs the active capability sequence, not adapter draw JSON.
    /// Still execute the same interpreter, all validations and draw state.
    pub fn capabilities_only(mut self)->Self{self.capture_commands=false;self}
    /// A mask built from this exact immutable asset, skin and enabled set.
    pub fn bound_capabilities(mut self,mask:&'a [bool])->Self{self.bound_caps=Some(mask);self}
    fn emit(&mut self, v:Value){if self.capture_commands{self.commands.push(v);}}
    fn skip(&mut self,id:String){if !self.skipped.iter().any(|s|s==&id){self.skipped.push(id)}}
    fn call_cap(&mut self, i:u32){
        let id=self.caps.get(i as usize).map(String::as_str);
        let id=match id{Some(s)=>std::borrow::Cow::Borrowed(s),None=>std::borrow::Cow::Owned(format!("unknown#{i}"))};
        let allowed=self.bound_caps.and_then(|b|b.get(i as usize)).copied().unwrap_or_else(||
            self.enabled.iter().any(|v|v==id.as_ref())&&self.skin_caps.iter().any(|v|v==id.as_ref())&&self.requested.map_or(true,|r|r.iter().any(|v|v==id.as_ref())));
        if allowed{
            if !self.active_capabilities.iter().any(|v|v==id.as_ref()){self.active_capabilities.push(id.to_string());}
            if self.capture_commands{self.emit(json!({"op":"capability","capability":id.as_ref()}));}
        }else if !self.skipped.iter().any(|v|v==id.as_ref()){self.skipped.push(id.into_owned());}
    }
    fn apply_fill(&self, mut cmd:Value)->Value{
        if !self.capture_commands{return Value::Null;}
        if let Some(Gradient::Captured(g))=&self.state.gradient {cmd["gradient"]=g.clone()}else{cmd["color"]=json!(hex(self.state.fill))}
        cmd["alpha"]=json!(self.state.alpha);cmd
    }
    fn draw(&mut self,sub:u32,st:&mut Stack,grads:&mut Vec<Gradient>)->Result<(),String>{
        // This macro omits only JSON serialization, never stack pops,
        // numeric checks, gradient creation/indexing, or paint-state changes.
        macro_rules! draw_json {($($t:tt)*)=>{if self.capture_commands{json!($($t)*)}else{Value::Null}};}
        let cmd=match sub {
            0=>{self.saves.push(self.state.clone());draw_json!({"op":"save"})},
            1=>{self.state=self.saves.pop().ok_or("restore underflow")?;draw_json!({"op":"restore"})},
            2=>draw_json!({"op":"begin_path"}),3=>draw_json!({"op":"close_path"}),
            4|5=>{let [x,y]=st.numbers()?;draw_json!({"op":if sub==4{"move_to"}else{"line_to"},"x":x,"y":y})},
            6=>{let[cx,cy,x,y]=st.numbers()?;draw_json!({"op":"quad_to","cx":cx,"cy":cy,"x":x,"y":y})},
            7=>{let [x,y,r,a,b]=st.numbers()?;if r<0. {return Err("negative arc radius".into())}draw_json!({"op":"arc","x":x,"y":y,"radius":r,"startAngle":a,"endAngle":b,"counterclockwise":false})},
            8=>self.apply_fill(draw_json!({"op":"fill"})),
            9=>draw_json!({"op":"stroke","alpha":self.state.alpha,"color":hex(self.state.stroke),"lineWidth":self.state.line_width}),
            10=>{let [x,y,w,h]=st.numbers()?;self.apply_fill(draw_json!({"op":"fill_rect","x":x,"y":y,"width":w,"height":h}))},
            11=>draw_json!({"op":"clip"}),
            12=>{self.state.fill=st.pop()?.color()?;self.state.gradient=None;draw_json!({"op":"set_fill","color":hex(self.state.fill)})},
            13=>{self.state.stroke=st.pop()?.color()?;draw_json!({"op":"set_stroke","color":hex(self.state.stroke)})},
            14=>{let [w]=st.numbers()?;self.state.line_width=w;draw_json!({"op":"set_line_width","width":w})},
            15=>{let [a]=st.numbers()?;self.state.alpha=a.clamp(0.,1.);draw_json!({"op":"set_alpha","alpha":self.state.alpha})},
            16=>{let[x0,y0,x1,y1]=st.numbers()?;st.push(Val::Grad(grads.len()));grads.push(if self.capture_commands{Gradient::Captured(json!({"type":"linear","x0":x0,"y0":y0,"x1":x1,"y1":y1,"stops":[]}))}else{Gradient::ValidationOnly{stops:0}});return Ok(())},
            17=>{let[x0,y0,r0,x1,y1,r1]=st.numbers()?;if r0<0.||r1<0. {return Err("negative gradient radius".into())} st.push(Val::Grad(grads.len()));grads.push(if self.capture_commands{Gradient::Captured(json!({"type":"radial","x0":x0,"y0":y0,"r0":r0,"x1":x1,"y1":y1,"r1":r1,"stops":[]}))}else{Gradient::ValidationOnly{stops:0}});return Ok(())},
            18=>{let c=st.pop()?.color()?;let[t]=st.numbers()?;let g=st.pop()?.grad()?;
                match grads.get_mut(g).ok_or("gradient index")?{
                    Gradient::Captured(v)=>v["stops"].as_array_mut().ok_or("gradient stops")?.push(json!({"offset":t.clamp(0.,1.),"color":hex(c)})),
                    Gradient::ValidationOnly{stops}=>*stops+=1,
                }return Ok(())},
            19=>{let g=st.pop()?.grad()?;self.state.gradient=Some(grads.get(g).ok_or("gradient index")?.clone());
                if let Some(Gradient::Captured(v))=&self.state.gradient{draw_json!({"op":"set_fill_gradient","gradient":v})}else{Value::Null}},
            _=>return Err(format!("unknown DRAW subop {sub}"))
        };
        self.emit(cmd);Ok(())
    }
    pub fn run(&mut self,program:&HookProgram)->Result<BTreeMap<&'static str,f64>,String>{
        self.run_with_scratch(program,&mut VmScratch::default())
    }
    pub fn run_with_scratch(&mut self,program:&HookProgram,scratch:&mut VmScratch)->Result<BTreeMap<&'static str,f64>,String>{
        // New invocation semantics, but reuse backing Vec allocations. Clear
        // all locals so no values can survive a failed or prior invocation.
        scratch.stack.0.clear();scratch.locals.fill(Val::Missing);scratch.gradients.clear();
        let VmScratch{stack:s,locals,gradients}=scratch;
        let mut outputs=BTreeMap::new();
        let mut pc=0usize;let mut steps=0u32;
        let original_saves=self.saves.len();
        while pc<program.instructions.len(){
            steps+=1;
            if steps>program.step_limit{return Err(format!("step limit in {}",program.name))}
            let ins=&program.instructions[pc];let mut next=pc+1;
            let r:Result<bool,String>=(||{
                match ins.opcode {
                    0x01=>s.push(Val::Num(ins.imm)),0x02=>s.push(Val::Color(ins.operand)),
                    0x03=>s.push(Val::Bool(ins.operand==1)),
                    0x04=>{let v=*self.inputs.get(ins.operand as usize).ok_or("input index")?;if matches!(v,Val::Missing){return Err("unavailable input".into())}s.push(v)},
                    0x05=>{let v=*locals.get(ins.operand as usize).ok_or("local index")?;if matches!(v,Val::Missing){return Err("uninitialized local".into())}s.push(v)},
                    0x06=>{let d=locals.get_mut(ins.operand as usize).ok_or("local index")?;let v=s.pop()?;if !matches!(d,Val::Missing)&&std::mem::discriminant(d)!=std::mem::discriminant(&v){return Err("local type changed".into())} *d=v},
                    0x07..=0x09=>{if ins.opcode==0x07{s.pop()?.num()?;}if ins.opcode==0x08{s.pop()?.vec()?;}s.empty()?;if self.saves.len()!=original_saves{return Err("unbalanced draw saves".into())}return Ok(true)},
                    0x0a=>{let i=ins.operand.checked_sub(1).ok_or("output index")? as usize;let name=*OUTPUT_NAMES.get(i).ok_or("output index")?;let v=finite(s.pop()?.num()?)?;if self.capture_commands{outputs.insert(name,v);}},
                    0x10..=0x14|0x1a|0x1d|0x1e=>{let b=s.pop()?.num()?;let a=s.pop()?.num()?;let n=match ins.opcode{0x10=>a+b,0x11=>a-b,0x12=>a*b,0x13=>a/b,0x14=>a%b,0x1a=>a.atan2(b),0x1d=>if b<a{b}else{a},_=>if a<b{b}else{a}};s.push(Val::Num(n))},
                    0x15..=0x19|0x1b|0x1c=>{let a=s.pop()?.num()?;let n=match ins.opcode{0x15=>-a,0x16=>a.abs(),0x17=>a.sqrt(),0x18=>a.sin(),0x19=>a.cos(),0x1b=>a.floor(),_=>(a+0.5).floor()};s.push(Val::Num(n))},
                    0x20..=0x25=>{let b=s.pop()?.num()?;let a=s.pop()?.num()?;s.push(Val::Bool(match ins.opcode{0x20=>a<b,0x21=>a<=b,0x22=>a>b,0x23=>a>=b,0x24=>a==b,_=>a!=b}))},
                    0x26|0x27=>{let b=s.pop()?.bool()?;let a=s.pop()?.bool()?;s.push(Val::Bool(if ins.opcode==0x26{a&&b}else{a||b}))},
                    0x28=>{let a=s.pop()?.bool()?;s.push(Val::Bool(!a))},
                    0x29..=0x2b=>{let branch=match ins.opcode{0x29=>true,0x2a=>!s.pop()?.bool()?,_=>s.pop()?.bool()?};s.empty()?;let to=ins.operand as usize;if to<=pc||to>=program.instructions.len(){return Err("invalid forward branch".into())} if branch{next=to}},
                    0x30=>{let z=s.pop()?.num()?;let y=s.pop()?.num()?;let x=s.pop()?.num()?;s.push(Val::Vec(v3(x,y,z)))},
                    0x31..=0x33=>{let v=s.pop()?.vec()?;s.push(Val::Num([v.x,v.y,v.z][(ins.opcode-0x31) as usize]))},
                    0x34|0x35|0x37|0x38=>{let b=s.pop()?.vec()?;let a=s.pop()?.vec()?;s.push(match ins.opcode{0x34=>Val::Vec(a+b),0x35=>Val::Vec(a-b),0x37=>Val::Num(dot(a,b)),_=>Val::Vec(cross(a,b))})},
                    0x36=>{let n=s.pop()?.num()?;let a=s.pop()?.vec()?;s.push(Val::Vec(a*n))},
                    0x39|0x3a=>{let a=s.pop()?.vec()?;s.push(if ins.opcode==0x39{Val::Num(a.x.hypot(a.y).hypot(a.z))}else{Val::Vec(norm(a))})},
                    0x3b=>{let t=s.pop()?.num()?;let b=s.pop()?.vec()?;let a=s.pop()?.vec()?;s.push(Val::Vec(a+(b-a)*t))},
                    0x40=>{let a=s.pop()?.vec()?;s.push(Val::Vec(v3(a.x,a.z*SE-a.y*CE,a.z*CE+a.y*SE)))},
                    0x41=>{let x=s.pop()?.num()?;let b=s.pop()?.num()?;let a=s.pop()?.num()?;s.push(Val::Num(smooth(a,b,x)))},
                    0x42=>{for _ in 0..3 {s.pop()?.num()?;}s.push(Val::Num(0.))},
                    0x43=>s.push(Val::Vec(norm(self.inputs[39].vec()?-self.inputs[18].vec()?))),
                    0x44=>{s.pop()?.num()?;s.push(self.inputs[19])},
                    0x45=>{let z=s.pop()?.num()?;let y=s.pop()?.num()?;let x=s.pop()?.num()?;s.push(Val::Vec(self.inputs[16].vec()?+v3(x,y,z)))},
                    0x50=>self.draw(ins.operand,s,gradients)?,
                    0x5f=>self.call_cap(ins.operand),
                    _=>return Err(format!("unsupported opcode {:02x}",ins.opcode))
                };Ok(false)
            })();
            if r.map_err(|e|format!("{} @ pc={pc}: {e}",program.name))? {return Ok(outputs)}
            pc=next;
        }
        Err(format!("{}: program fell off end",program.name))
    }
}
pub struct VmScratch{stack:Stack,locals:[Val;256],gradients:Vec<Gradient>}
impl Default for VmScratch{fn default()->Self{Self{stack:Stack(Vec::new()),locals:[Val::Missing;256],gradients:Vec::new()}}}
struct Stack(Vec<Val>);
impl Stack {
    fn pop(&mut self)->Result<Val,String>{self.0.pop().ok_or("stack underflow".into())}
    fn push(&mut self,v:Val){self.0.push(v)}
    fn empty(&self)->Result<(),String>{if self.0.is_empty(){Ok(())}else{Err("expected empty stack".into())}}
    fn numbers<const N:usize>(&mut self)->Result<[f64;N],String>{let mut a=[0.;N];for i in (0..N).rev(){a[i]=finite(self.pop()?.num()?)?}Ok(a)}
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::m2::pack::Instruction;
    fn instr(opcode:u16,operand:u32,imm:f64)->Instruction{Instruction{opcode,operand,imm}}
    fn prog(instructions:Vec<Instruction>)->HookProgram{HookProgram{name:"test".into(),kind:"paint".into(),step_limit:100,instructions}}
    #[test]fn rounding_and_signed_remainder(){
        let inputs=[Val::Missing;INPUT_COUNT+1];let mut vm=VmContext::new(&inputs,&[],&[],&[],None);
        let p=prog(vec![instr(1,0,-1.5),instr(0x1c,0,0.),instr(0xa,1,0.),instr(1,0,-4.),instr(1,0,3.),instr(0x14,0,0.),instr(0xa,2,0.),instr(9,0,0.)]);
        let o=vm.run(&p).unwrap();assert_eq!(o["pose.root.x"],-1.);assert_eq!(o["pose.root.y"],-1.);
    }
    #[test]fn disabled_cap_and_draw(){
        let inputs=[Val::Missing;INPUT_COUNT+1];let caps=["cc.test.effect.v1".to_string()];
        let mut vm=VmContext::new(&inputs,&caps,&caps,&[],None);
        let p=prog(vec![instr(0x50,0,0.),instr(2,0x12345678,0.),instr(0x50,12,0.),instr(0x50,8,0.),instr(0x5f,0,0.),instr(0x50,1,0.),instr(9,0,0.)]);vm.run(&p).unwrap();
        assert_eq!(vm.commands[2],json!({"op":"fill","color":"#12345678","alpha":1.0}));assert_eq!(vm.skipped,caps);
    }
    fn num(x:f64)->Instruction{instr(1,0,x)}
    fn op(code:u16)->Instruction{instr(code,0,0.)}
    fn out(id:u32)->Instruction{instr(0xa,id,0.)}
    #[test]fn collector_keeps_checks_and_caps(){
        let inputs=[Val::Missing;INPUT_COUNT+1];let caps=["enabled".to_owned(),"disabled".to_owned()];
        let cases=vec![
            prog(vec![instr(0x50,0,0.),instr(0x5f,0,0.),instr(0x5f,1,0.),instr(0x5f,0,0.),instr(0x50,1,0.),op(9)]),
            prog(vec![instr(0x50,1,0.),op(9)]),
            prog(vec![num(0.),num(0.),num(-1.),num(0.),num(6.),instr(0x50,7,0.),op(9)]),
            prog(vec![num(1.),num(0.),op(0x13),out(1),op(9)]),
            prog(vec![num(1.),num(0.),op(0x13),num(0.),instr(0x50,4,0.),op(9)]),
        ];
        for p in cases{let mut full=VmContext::new(&inputs,&caps,&caps,&caps[..1],None);
          let mut collect=VmContext::new(&inputs,&caps,&caps,&caps[..1],None).capabilities_only();
          assert_eq!(full.run(&p).err(),collect.run(&p).err());
          assert_eq!(full.active_capabilities,collect.active_capabilities);assert_eq!(full.skipped,collect.skipped);
          assert!(collect.commands.is_empty());}
    }
    #[test]fn numeric_and_vector_primitives(){
        let inputs=[Val::Missing;INPUT_COUNT+1];let mut vm=VmContext::new(&inputs,&[],&[],&[],None);
        let mut code=vec![];
        // Numeric scalar cases not necessarily present in the production pack.
        for (id,values,opcode) in [
            (1,vec![81.],0x17),(2,vec![2.7],0x1b),(3,vec![2.,3.],0x10),
            (4,vec![2.,3.],0x11),(5,vec![2.,3.],0x12),(6,vec![2.,4.],0x13),
        ]{code.extend(values.into_iter().map(num));code.push(op(opcode));code.push(out(id));}
        fn v(code:&mut Vec<Instruction>, x:f64,y:f64,z:f64){code.extend([num(x),num(y),num(z),op(0x30)]);}
        v(&mut code,1.,2.,3.);v(&mut code,2.,4.,6.);
        code.extend([op(0x34),op(0x31),out(7)]);
        v(&mut code,2.,3.,4.);code.extend([num(2.),op(0x36),op(0x32),out(8)]);
        v(&mut code,1.,2.,3.);v(&mut code,2.,4.,6.);code.extend([op(0x37),out(9)]);
        v(&mut code,1.,0.,0.);v(&mut code,0.,1.,0.);code.extend([op(0x38),op(0x33),out(10)]);
        v(&mut code,3.,0.,4.);code.extend([op(0x39),out(11)]);
        v(&mut code,0.,0.,0.);code.extend([op(0x3a),op(0x31),out(12)]);
        v(&mut code,2.,4.,6.);v(&mut code,4.,6.,8.);code.extend([num(0.25),op(0x3b),op(0x31),out(13)]);
        code.push(op(9));
        let mut program=prog(code);program.step_limit=200;
        let r=vm.run(&program).unwrap();
        for (i,expected) in [9.,2.,5.,-1.,6.,0.5,3.,6.,28.,1.,5.,0.,2.5].into_iter().enumerate(){
            assert_eq!(r[OUTPUT_NAMES[i]],expected, "output {}",i+1);
        }
    }
    #[test]fn branch_types_and_gradient_radial(){
        let inputs=[Val::Missing;INPUT_COUNT+1];let mut vm=VmContext::new(&inputs,&[],&[],&[],None);
        // Include LE/GE/NE, AND/OR/NOT and JNZ in a single branch with empty stack.
        let mut code=vec![
            num(1.),num(1.),op(0x21),num(2.),num(1.),op(0x23),op(0x26),
            num(2.),num(3.),op(0x25),op(0x27),op(0x28),op(0x28),
            instr(0x2b,17,0.),num(0.),out(1),instr(0x29,19,0.),
            num(1.),out(1),
        ];
        // Radial gradient with clipped stops, explicit fill gradient, canonical JSON.
        code.extend([num(0.),num(0.),num(0.),num(5.),num(6.),num(7.),instr(0x50,17,0.),instr(0x06,3,0.),
            instr(0x05,3,0.),num(-1.),instr(2,0x11223344,0.),instr(0x50,18,0.),
            instr(0x05,3,0.),num(2.),instr(2,0xaabbccdd,0.),instr(0x50,18,0.),
            instr(0x05,3,0.),instr(0x50,19,0.),num(0.),num(0.),num(4.),num(5.),instr(0x50,10,0.),op(9)]);
        let r=vm.run(&prog(code)).unwrap();assert_eq!(r["pose.root.x"],1.);
        let g=&vm.commands[0]["gradient"];
        assert_eq!(g["type"],"radial");assert_eq!(g["r1"],7.);assert_eq!(g["stops"][0]["offset"],0.);
        assert_eq!(g["stops"][1]["offset"],1.);assert_eq!(g["stops"][0]["color"],"#11223344");
        assert_eq!(vm.commands[1]["op"],"fill_rect");
        let p=prog(vec![num(1.),op(7)]);assert!(vm.run(&p).is_ok());
        let p=prog(vec![num(1.),num(2.),num(3.),op(0x30),op(8)]);assert!(vm.run(&p).is_ok());
        let p=prog(vec![num(1.),op(9)]);assert!(vm.run(&p).is_err());
    }

}
