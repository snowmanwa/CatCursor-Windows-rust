//! Standalone input call-path microprobe; not whole-app or physical mouse QA.
#[allow(dead_code,unused_imports)] #[path="../qa/v11/input_baseline.rs"] mod old;
#[allow(dead_code,unused_imports)] #[path="../src/input.rs"] mod new;
use std::{alloc::{GlobalAlloc,Layout,System},hint::black_box,sync::atomic::{AtomicBool,AtomicU64,Ordering::Relaxed},time::Instant};
struct Counter;
static COUNT:AtomicBool=AtomicBool::new(false);
static ALLOC:AtomicU64=AtomicU64::new(0);
static REALLOC:AtomicU64=AtomicU64::new(0);
#[global_allocator] static A:Counter=Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self,l:Layout)->*mut u8 {if COUNT.load(Relaxed){ALLOC.fetch_add(1,Relaxed);}System.alloc(l)}
    unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 {if COUNT.load(Relaxed){ALLOC.fetch_add(1,Relaxed);}System.alloc_zeroed(l)}
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if COUNT.load(Relaxed){REALLOC.fetch_add(1,Relaxed);}System.realloc(p,l,n)}
}
#[cfg(windows)]#[link(name="kernel32")]
extern "system" {fn GetCurrentProcess()->*mut core::ffi::c_void;fn QueryProcessCycleTime(h:*mut core::ffi::c_void,out:*mut u64)->i32;}
#[cfg(windows)]fn cycles()->u64{let mut x=0;assert_ne!(unsafe{QueryProcessCycleTime(GetCurrentProcess(),&mut x)},0);x}
#[cfg(not(windows))]fn cycles()->u64{0}
#[derive(Copy,Clone)]enum Kind{Move,Down,Up,Right,Middle,Wheel}
const N:usize=250_000;
const RAW_PER_FRAME:usize=4;
fn trace(i:usize,k:usize,mixed:bool)->((i32,i32),Option<Kind>,bool){
    let phase=i%240;
    // Hold at the same location for two completed clicks and the first 18
    // frames of a separate hold. Then drag, release, resume ordinary travel.
    // Other frames vary with deterministic arithmetic, including direction.
    let p=if mixed&&phase<=68{(700+if phase>=50{2}else{0},400)}
        else if mixed&&(69..=82).contains(&phase){(702+(phase-68)as i32*6,400+((phase-68)as i32*3))}
        else{(-960+((i*17+k*3)%1910) as i32,100+(((i/12)*11+k)%700) as i32)};
    let button=if mixed&&k==0{match phase{0|7|50=>Some(Kind::Down),3|10|82=>Some(Kind::Up),85=>Some(Kind::Right),100=>Some(Kind::Middle),120=>Some(Kind::Wheel),_=>None}}else{None};
    let pressed=mixed&&(phase<3||(7..10).contains(&phase)||(50..82).contains(&phase));
    (p,button,pressed)
}
fn old_event(k:Kind)->old::InputEvent{match k{Kind::Move=>old::InputEvent::Move,Kind::Down=>old::InputEvent::LeftDown,Kind::Up=>old::InputEvent::LeftUp,Kind::Right=>old::InputEvent::RightDown,Kind::Middle=>old::InputEvent::MiddleDown,Kind::Wheel=>old::InputEvent::Wheel{delta:120,horizontal:false}}}
fn new_event(k:Kind)->new::InputEvent{match k{Kind::Move=>new::InputEvent::Move,Kind::Down=>new::InputEvent::LeftDown,Kind::Up=>new::InputEvent::LeftUp,Kind::Right=>new::InputEvent::RightDown,Kind::Middle=>new::InputEvent::MiddleDown,Kind::Wheel=>new::InputEvent::Wheel{delta:120,horizontal:false}}}
fn combine(d:u64,v:u64)->u64{d.wrapping_mul(0x100000001b3).wrapping_add(v)}
fn old_effect(d:&mut u64,e:old::InputEffects){*d=combine(*d,u64::from(e.dirty));for a in e.actions{*d=combine(*d,match a{old::InputAction::PawLeft=>1,old::InputAction::PawRight=>2,old::InputAction::PawBoth=>3,old::InputAction::Roll=>4,old::InputAction::DragStart=>5,old::InputAction::Drop=>6});}}
fn new_effect(d:&mut u64,e:new::InputEffects){*d=combine(*d,u64::from(e.dirty));for a in e.actions{*d=combine(*d,match a{new::InputAction::PawLeft=>1,new::InputAction::PawRight=>2,new::InputAction::PawBoth=>3,new::InputAction::Roll=>4,new::InputAction::DragStart=>5,new::InputAction::Drop=>6,new::InputAction::DoubleTap=>7});}}
#[derive(Debug)]struct ResultRow{ns:u128,cycles:u64,queries:u64,digest:u64,allocs:u64,reallocs:u64}
fn run_old(mixed:bool,count:bool)->ResultRow{
    let mut state=old::InputState::default();let(mut d,mut queries)=(0,0);
    ALLOC.store(0,Relaxed);REALLOC.store(0,Relaxed);COUNT.store(count,Relaxed);
    let c=cycles();let start=Instant::now();
    for i in 0..N{
        let mut last=(0,0);let mut held=false;let t=i as f64/60.;
        for k in 0..RAW_PER_FRAME{let(p,event,pressed)=black_box(trace(i,k,mixed));last=p;held=pressed;
            if let Some(e)=event{old_effect(&mut d,state.apply(old_event(e),t,p));}
            old_effect(&mut d,state.apply(old_event(Kind::Move),t,p));
        }
        old_effect(&mut d,state.sample_with_button_check(last,||{queries+=1;black_box(held)}));
        d=combine(d,u64::from(state.held)|(u64::from(state.dragging)<<1));
    }
    let ns=start.elapsed().as_nanos();let c=cycles()-c;COUNT.store(false,Relaxed);
    ResultRow{ns,cycles:c,queries,digest:black_box(d),allocs:ALLOC.load(Relaxed),reallocs:REALLOC.load(Relaxed)}
}
fn run_new(mixed:bool,enhanced:bool,count:bool)->ResultRow{
    let mut state=new::InputState::default();state.set_enhanced(enhanced);
    let(mut d,mut queries)=(0,0);
    ALLOC.store(0,Relaxed);REALLOC.store(0,Relaxed);COUNT.store(count,Relaxed);
    let c=cycles();let start=Instant::now();
    for i in 0..N{
        let mut last=(0,0);let mut held=false;let t=i as f64/60.;
        for k in 0..RAW_PER_FRAME{let(p,event,pressed)=black_box(trace(i,k,mixed));last=p;held=pressed;
            if let Some(e)=event{let e=new_event(e);let f=if enhanced{black_box(e.is_left_or_right_button());state.apply_with_context_buttons(e,t,p,1.,0.5,false)}else{state.apply(e,t,p)};new_effect(&mut d,f);}
            let e=new_event(Kind::Move);let f=if enhanced{state.apply_with_context_buttons(e,t,p,1.,0.5,false)}else{state.apply(e,t,p)};new_effect(&mut d,f);
        }
        // App has two deadline reads per loop even while off; no render at
        // the first read unless a held state's deadline requests a sample.
        if black_box(state.hold_deadline()).is_some_and(|due|t>=due){
            let f=state.sample_with_context_button_check(last,t,1.,||{queries+=1;black_box(held)});
            new_effect(&mut d,f);
        }
        let f=if enhanced{state.sample_with_context_button_check(last,t,1.,||{queries+=1;black_box(held)})}
            else{state.sample_with_button_check(last,||{queries+=1;black_box(held)})};
        new_effect(&mut d,f);black_box(state.hold_deadline());
        d=combine(d,u64::from(state.held)|(u64::from(state.dragging)<<1));
    }
    let ns=start.elapsed().as_nanos();let c=cycles()-c;COUNT.store(false,Relaxed);
    ResultRow{ns,cycles:c,queries,digest:black_box(d),allocs:ALLOC.load(Relaxed),reallocs:REALLOC.load(Relaxed)}
}
fn check(a:&ResultRow,b:&ResultRow){assert_eq!(a.digest,b.digest,"classic event trace");assert_eq!(a.queries,b.queries,"classic button checks");}
fn print_row(scope:&str,kind:&str,n:usize,x:&ResultRow){println!("scope={scope} order={n} mode={kind} frames={N} raw_moves_per_frame={RAW_PER_FRAME} ns_per_frame={:.4} cycles_per_frame={:.4} queries={} digest={:016x} allocs={} reallocs={}",x.ns as f64/N as f64,x.cycles as f64/N as f64,x.queries,x.digest,x.allocs,x.reallocs);}
fn main(){
    println!("probe v1.1 isolated actual InputState methods, deterministic synthetic event trace, no GUI/renderer/GetAsyncKeyState invocation");
    for mixed in [false,true]{
        let label=if mixed{"mixed"}else{"normal"};
        let a=run_old(mixed,true);let b=run_new(mixed,false,true);let e=run_new(mixed,true,true);
        check(&a,&b);if !mixed{check(&a,&e);}assert_eq!(a.allocs,b.allocs);assert_eq!(a.reallocs,b.reallocs);
        print_row(label,"baseline_alloc",0,&a);print_row(label,"classic_alloc",0,&b);print_row(label,"enhanced_alloc",0,&e);
        let mut base=Vec::new();let mut classic=Vec::new();let mut enhanced=Vec::new();
        // Alternate/reverse and rotate all orders to reduce thermal/order bias.
        let orders=[[0,1,2],[2,1,0],[1,0,2],[2,0,1],[0,2,1],[1,2,0],[0,1,2],[2,1,0]];
        for (n,order) in orders.iter().enumerate(){
            let(mut a,mut b,mut c)=(None,None,None);
            for &k in order{
                match k{0=>a=Some(run_old(mixed,false)),1=>b=Some(run_new(mixed,false,false)),_=>c=Some(run_new(mixed,true,false))}
            }
            let(a,b,c)=(a.unwrap(),b.unwrap(),c.unwrap());check(&a,&b);
            print_row(label,"baseline",n+1,&a);print_row(label,"classic",n+1,&b);print_row(label,"enhanced",n+1,&c);
            base.push(a.ns as f64/N as f64);classic.push(b.ns as f64/N as f64);enhanced.push(c.ns as f64/N as f64);
        }
        let median=|mut a:Vec<f64>|{a.sort_by(f64::total_cmp);(a[3]+a[4])/2.};
        let(a,b,c)=(median(base),median(classic),median(enhanced));
        println!("summary={label} ns/frame baseline={a:.4} classic={b:.4} enhanced={c:.4} classic_delta_ns={:.4} enhanced_delta_ns={:.4} classic_added_single_core_pp_at_60fps={:.8}",b-a,c-b,(b-a)*60./1e7);
    }
}
