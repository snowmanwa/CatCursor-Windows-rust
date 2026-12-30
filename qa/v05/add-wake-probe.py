import sys,pathlib
p=pathlib.Path(sys.argv[1]);s=p.read_text(encoding="utf-8")
patches=[
("bench_drag:bool,bench_rolled:bool,","bench_drag:bool,bench_rolled:bool,wake_request:Option<f64>,wake_submit_ms:Option<f64>,"),
("bench_drag:false,bench_rolled:false};","bench_drag:false,bench_rolled:false,wake_request:None,wake_submit_ms:None};"),
("if t-self.start>=18.{self.dirty=true}","if t-self.start>=18.{if self.wake_request.is_none(){self.wake_request=Some(host::now());}self.dirty=true}"),
("let period=self.pet.render(p,t,dt)?;self.refresh_rate(false);","let period=self.pet.render(p,t,dt)?;if self.mode==Mode::Idle&&self.wake_submit_ms.is_none(){if let Some(q)=self.wake_request{self.wake_submit_ms=Some((host::now()-q)*1000.);}}self.refresh_rate(false);"),
("if self.total==0||self.total as f64/(t-self.start)","if self.mode==Mode::Idle{writeln!(f,\"wake_submit_ms {:.5}\",self.wake_submit_ms.ok_or(\"idle wake submit not observed\")?).map_err(|e|e.to_string())?;}if self.total==0||self.total as f64/(t-self.start)")
]
for a,b in patches:
 if s.count(a)!=1: raise SystemExit("missing/ambiguous patch marker "+a)
 s=s.replace(a,b,1)
# Long sleep variant is QA only. The actual runtime state transition and
# native layered-window submit remain the same; only benchmark times differ.
more=[
("if u>=18.{760}","if u>=qa_wake_at(){760}"),
("if t-self.start>=18.{if self.wake_request","if t-self.start>=qa_wake_at(){if self.wake_request"),
("if self.mode==Mode::Idle{20.}else{10.}","if self.mode==Mode::Idle{qa_wake_at()+2.}else{10.}"),
("(9.0..18.0).contains","(9.0..qa_wake_at()).contains")
]
for a,b in more:
 if s.count(a)!=1: raise SystemExit("missing long wake marker "+a)
 s=s.replace(a,b,1)
s += '\nfn qa_wake_at()->f64{if std::env::var_os("CC_LONG_IDLE").is_some(){48.}else{18.}}\n'
p.write_text(s,encoding="utf-8")
