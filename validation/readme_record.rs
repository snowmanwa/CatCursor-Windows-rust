@@PET
#[cfg(test)]
impl Pet {
    pub(crate) fn readme_layers(&self)->[Option<(i32,i32,u32,u32,u8,Vec<u8>)>;2]{
        fn capture(l:&Layer)->Option<(i32,i32,u32,u32,u8,Vec<u8>)>{
            if !l.shown{return None}
            assert!(host::is_visible(l.hwnd));
            let(x,y,a)=l.last.expect("presented layer must have destination");
            let mut r=Rect::default();
            assert_ne!(unsafe{GetWindowRect(l.hwnd,&mut r)},0);
            let(w,h)=((r.right-r.left)as u32,(r.bottom-r.top)as u32);
            assert!(w>0&&h>0&&w<=l.width&&h<=l.height&&!l.bits.is_null());
            assert_eq!((r.left,r.top),(x,y),"actual native window location");
            let mut pixels=vec![0u8;w as usize*h as usize*4];
            let pitch=l.width as usize*4;let row=w as usize*4;
            for j in 0..h as usize{unsafe{copy_nonoverlapping(l.bits.cast::<u8>().add(j*pitch),pixels.as_mut_ptr().add(j*row),row);}}
            assert!(pixels.chunks_exact(4).any(|p|p[3]>0));
            Some((x,y,w,h,a,pixels))
        }
        [capture(&self.yarn),capture(&self.cat)]
    }
}
@@CURSOR
#[cfg(test)]
impl Dot {
    pub(crate) fn readme_layer(&self)->Option<(i32,i32,u32,u32,u8,Vec<u8>)>{
        #[repr(C)]struct Object{kind:i32,w:i32,h:i32,pitch:i32,planes:u16,bpp:u16,bits:H}
        #[link(name="gdi32")]extern "system"{fn GetObjectW(bitmap:H,size:i32,out:H)->i32;}
        let (x,y)=self.last?;let mut obj:Object=unsafe{zeroed()};
        assert_eq!(unsafe{GetObjectW(self.bitmap,size_of::<Object>()as i32,(&mut obj as *mut Object).cast())},size_of::<Object>()as i32);
        assert_eq!(obj.bpp,32);assert_eq!(obj.w,self.n);assert_eq!(obj.h.abs(),self.n);assert!(!obj.bits.is_null()&&obj.pitch>=self.n*4);
        let mut p=vec![0;self.n as usize*self.n as usize*4];let row=self.n as usize*4;
        for j in 0..self.n as usize{unsafe{std::ptr::copy_nonoverlapping(obj.bits.cast::<u8>().add(j*obj.pitch as usize),p.as_mut_ptr().add(j*row),row);}}
        let mut exact=vec![0u32;(self.n*self.n)as usize];cursor_art::rasterize(cursor_art::DOT,self.n,&mut exact).unwrap();
        assert!(p.chunks_exact(4).zip(exact).all(|(a,b)|a==b.to_le_bytes()));
        Some((x-self.n/2,y-self.n/2,self.n as u32,self.n as u32,255,p))
    }
}
@@APP
#[cfg(test)]
mod readme_native_capture {
use super::*;
use crate::clip_index::Clip;
use std::{fs,fs::File,io::BufWriter,path::Path};
const W:usize=1440;const HGT:usize=1080;
const BG:[u8;3]=[237,240,242];
type NativeLayer=(i32,i32,u32,u32,u8,Vec<u8>);
struct SafeStage{hwnd:H,button:u32,held:bool,prev:Option<(i32,i32)>,moves:usize,pressed:bool,released:bool}
#[link(name="user32")]extern "system"{
    fn SetCursorPos(x:i32,y:i32)->i32;
    fn WindowFromPoint(p:host::Point)->H;
    fn mouse_event(flags:u32,dx:u32,dy:u32,data:u32,extra:usize);
    fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,params:H)->H;
    fn DestroyWindow(w:H)->i32;
}
impl SafeStage{
    fn new(app:&App,x:i32,y:i32)->Self{
        let prev=host::cursor_pos();
        let hwnd=if cursor::interactive_default_desktop(){unsafe{CreateWindowExW(0x8|0x80|0x08000000,host::wide("STATIC").as_ptr(),host::wide("ChasePaw native recording stage").as_ptr(),0x90000000,x,y,W as i32,HGT as i32,null_mut(),null_mut(),app.host.instance,null_mut())}}else{null_mut()};
        Self{hwnd,button:if primary_swap(){2}else{1},held:false,prev,moves:0,pressed:false,released:false}
    }
    fn move_to(&mut self,p:(i32,i32)){
        if self.hwnd.is_null(){return}
        if unsafe{SetCursorPos(p.0,p.1)}!=0&&host::cursor_pos()==Some(p){self.moves+=1;}
    }
    fn down(&mut self,p:(i32,i32)){
        if self.hwnd.is_null()||host::cursor_pos()!=Some(p)||unsafe{WindowFromPoint(host::Point{x:p.0,y:p.1})}!=self.hwnd{return;}
        let key=self.button as i32;if unsafe{host::GetAsyncKeyState(key)}<0{return}
        unsafe{mouse_event(if self.button==1{2}else{8},0,0,0,0);}
        self.held=true;self.pressed=unsafe{host::GetAsyncKeyState(key)}<0;
    }
    fn up(&mut self){if self.held{unsafe{mouse_event(if self.button==1{4}else{16},0,0,0,0);}self.held=false;self.released=unsafe{host::GetAsyncKeyState(self.button as i32)}>=0;}}
}
impl Drop for SafeStage{fn drop(&mut self){self.up();if !self.hwnd.is_null(){unsafe{DestroyWindow(self.hwnd);}if let Some((x,y))=self.prev{unsafe{SetCursorPos(x,y);}}}}}
fn composite(dst:&mut[u8],origin:(i32,i32),layer:NativeLayer){
    let(x,y,w,h,ga,p)=layer;
    let(off_x,off_y)=(x-origin.0,y-origin.1);
    for j in 0..h as usize{for i in 0..w as usize{
        let src=&p[(j*w as usize+i)*4..][..4];if src[3]==0{continue}
        let(px,py)=(off_x+i as i32,off_y+j as i32);
        assert!(px>=0&&py>=0&&(px as usize)<W&&(py as usize)<HGT,"native nontransparent pixels outside recording stage: {px},{py} (layer {x} {y} {w}x{h})");
        let d=&mut dst[(py as usize*W+px as usize)*3..][..3];
        let a=(src[3]as u32*ga as u32+127)/255;
        for k in 0..3{d[k]=(((src[2-k]as u32*ga as u32+127)/255)+(d[k]as u32*(255-a)+127)/255).min(255)as u8;}
    }}
}
fn frame(path:&Path,origin:(i32,i32),layers:[Option<NativeLayer>;2],laser:Option<NativeLayer>){
    let mut dst=BG.repeat(W*HGT);
    assert!(layers[1].is_some());for l in layers.into_iter().flatten(){composite(&mut dst,origin,l);}
    if let Some(l)=laser{composite(&mut dst,origin,l)}
    let f=File::create(path).unwrap();let mut png=png::Encoder::new(BufWriter::new(f),W as u32,HGT as u32);
    png.set_color(png::ColorType::Rgb);png.set_depth(png::BitDepth::Eight);png.write_header().unwrap().write_image_data(&dst).unwrap();
}
fn clip(app:&App)->Clip{
    let f=app.pet.fun_frame().expect("presented ID must be sampled");
    let(kind,coat,_,_)=crate::rig_render::LiveRig::draw_params(f.id,f.scale).unwrap();
    assert_eq!(coat,0);Clip::from_kind(kind as u32).unwrap()
}
fn make_app(enhanced:bool)->App{
    let mut app=App::new(Mode::Bench,StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:false,detail:None}).unwrap();
    app.settings.coat=0;app.settings.size=116;app.settings.opacity=100;app.settings.pointer=PointerMode::System;
    app.settings.enhanced_interaction=enhanced;app.settings.contextual_drag=false;app.settings.advanced_text_avoidance=false;
    app.settings.pawprints=true; // existing diagnostic ID sample; extras are never drawn in the capture harness
    app.settings.sounds=false;app.settings.updates=false;app.settings.baked=false;app.settings.cache_on_demand=false;app.settings.cursor_theme=false;
    app.input.set_enhanced(enhanced);app.pet.config(&app.settings).unwrap();app.pet.set_cap_hz(60);
    app
}
fn record(out:&Path,name:&str,is_ball:bool){
    let mut app=make_app(is_ball);let sc=crate::pet::screen(host::cursor_pos().unwrap_or((0,0)));
    assert!(sc.right-sc.left>=380&&sc.bottom-sc.top>=260);
    println!("RECORD {name} native monitor={:?}",(sc.left,sc.top,sc.right,sc.bottom,sc.dpi));
    let(cx,cy)=((sc.left+sc.right)/2,(sc.top+sc.bottom)/2);
    let origin=(cx-W as i32/2,cy-HGT as i32/2);
    let qp=|x:f64,y:f64|(cx+x.round()as i32,cy+y.round()as i32);
    let path=|t:f64|{
        if !is_ball {let theta=t*std::f64::consts::TAU/1.65;qp(122.*theta.cos(),70.*theta.sin())}
        else {
            let smooth=|u:f64|{let q=u.clamp(0.,1.);q*q*(3.-2.*q)};
            if t<0.45{qp(-112.,35.)}
            else if t<1.72{let u=smooth((t-0.45)/1.27);qp(-112.+232.*u,35.-65.*u)}
            else if t<2.75{let u=smooth((t-1.72)/1.03);qp(120.-172.*u,-30.+75.*u)}
            else {let u=smooth((t-3.25)/0.75);qp(-52.+175.*u,45.-100.*u)}
        }
    };
    let mut stage=SafeStage::new(&app,origin.0,origin.1);
    let mut events=String::from("frame,t,px,py,clip,held,dragging,yarn,laser\n");let mut runs=0;let mut grips=0;let mut push=0;let mut after=0;let mut native_yarn=0usize;
    let p0=path(0.);
    for i in 0..36 {let t=1.+i as f64/60.;let _=app.pet.render(p0,t,1./60.).unwrap();}
    let (down,up)=if primary_swap(){(InputEvent::RightDown,InputEvent::RightUp)}else{(InputEvent::LeftDown,InputEvent::LeftUp)};
    fs::create_dir_all(out.join(name)).unwrap();let mut held=false;
    for i in 0..240 {
        let ti=i as f64/60.;let t=1.6+ti;let p=path(ti);stage.move_to(p);
        if is_ball&&i==15{held=true;stage.down(p);app.raw_input(down,p,t);assert!(app.input.held);}
        if is_ball&&i==165{held=false;stage.up();app.raw_input(up,p,t);assert!(!app.input.held&&!app.input.dragging&&app.pet.state().drag==0);}
        app.raw_input(InputEvent::Move,p,t);
        let e=if is_ball{app.input.sample_with_context(p,t,sc.dpi,Some(held))}else{app.input.sample(p,None)};app.effects(e,t);
        app.pet.render(p,t,1./60.).unwrap();let c=clip(&app);
        if app.input.dragging{assert_eq!(app.pet.state().drag,1);grips+=1;}
        if !is_ball{app.dot.show(p).unwrap();}
        else {app.dot.hide();}
        if c==Clip::Run{runs+=1;}
        if matches!(c,Clip::NkPushRun|Clip::NkPushWalk|Clip::NkPushSlowWalk|Clip::NkPushLastStep|Clip::NkPushIdle){push+=1;}
        if i>165&&!app.input.dragging&&matches!(c,Clip::Run|Clip::Walk|Clip::NkIdle|Clip::NkSlowWalk|Clip::NkLastStep){after+=1;}
        if i%2==0{
            let layers=app.pet.readme_layers();let yarn=layers[0].is_some();if yarn{native_yarn+=1;}
            let laser=app.dot.readme_layer();let has_laser=laser.is_some();
            frame(&out.join(name).join(format!("{:04}.png",i/2)),origin,layers,laser);
            events.push_str(&format!("{},{:.4},{},{},{:?},{},{},{},{}\n",i/2,ti,p.0,p.1,c,app.input.held,app.input.dragging,yarn,has_laser));
        }
        let _=drain_messages(64,None);
    }
    if is_ball {assert!(grips>90&&push>90&&after>20&&native_yarn>45,"real push and drop/rejoin sequence not observed");assert!(!app.input.held&&!app.input.dragging&&app.pet.state().drag==0);}
    else {assert!(runs>8,"must render native Run, got {runs}");assert_eq!(native_yarn,0);}
    fs::write(out.join(format!("{name}.csv")),events).unwrap();
    fs::write(out.join(format!("{name}-trace.txt")),format!("recorded=120\ntick_hz=60\nframes_hz=30\nsource=ae0a2161200fd5a9d036104f3078f62764f7bbf2\nplatform={}\nmonitor={:?}\napp_raw_input=true\nproduction_pet_render=true\nproduction_native_DIB_and_window_position=true\nsoftware_driven_mouse_events=true\nwin32_cursor_position_matches={}\nwin32_button_press_observed={}\nwin32_button_release_observed={}\nrun_ticks={}\ngrip_ticks={}\npush_ticks={}\nafter_drop_follow_ticks={}\nnative_yarn_captures={}\n",std::env::consts::ARCH,(sc.left,sc.top,sc.right,sc.bottom,sc.dpi),stage.moves,stage.pressed,stage.released,runs,grips,push,after,native_yarn)).unwrap();
}
#[test]
fn readme_native_record(){
    let _com=Com::new().unwrap();crate::initialize_asset_runtime().unwrap();
    let out=std::path::PathBuf::from(std::env::var("CHASEPAW_README_OUT").unwrap());
    record(&out,"laser-chase",false);record(&out,"yarn-push",true);
}
}
