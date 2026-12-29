
// QA-only test seam appended to exact copied candidate updates.rs. Production source remains untouched.
// All transport results are explicitly simulated fixtures. The actual worker, parser, persistence,
// generation/cancellation and notification mechanisms execute unchanged.
pub fn qa_v04_injected(root:&std::path::Path){
 use std::sync::{mpsc,atomic::{AtomicUsize,Ordering}};
 use std::time::Instant;
 fn expect_wait<F:FnMut()->bool>(mut f:F){
  let t=Instant::now();while !f(){assert!(t.elapsed()<Duration::from_secs(4),"worker/persist deadline");thread::sleep(Duration::from_millis(10));}
 }
 fn finish(c:&mut Checker){
  // Test production nonblocking shutdown, then wait on the captured test-only thread handle.
  let h=c.handle.take();c.shutdown();if let Some(h)=h{h.join().unwrap();}
 }
 assert_eq!(REPO,"snowmanwa/CatCursor-Windows-rust");
 assert_eq!(RELEASE_LATEST,"/snowmanwa/CatCursor-Windows-rust/releases/latest");
 assert_eq!(CHECK_SECS,86400);
 let installed=Version::parse(INSTALLED_VERSION).expect("candidate manifest version");
 assert!(installed>=Version::parse("0.4.0").unwrap(),"wrong production executable version");
 let valid="https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0";
 for status in [301,302,303,307,308]{let x=release_from_redirect(status,valid).unwrap();assert_eq!(x.url(),valid);assert_eq!(x.tag(),"v0.5.0");}
 for status in [0,200,304,400,403,404,429,500,503]{assert!(release_from_redirect(status,valid).is_none());}
 for bad in [
  "https://github.com@evil.example/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0",
  "https://evil.example/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0",
  "http://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0",
  "https://github.com/snowmanwa/Other/releases/tag/v1.0",
  "https://github.com/libook/CatCursor-Windows/releases/tag/v1.0",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0-rc1",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0%2fanything",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0?download=1",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0#abc",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0\r\nLocation: x",
  "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.0.0.0",
 ]{assert!(release_from_redirect(302,bad).is_none(),"{bad}");}
 assert!(!is_newer(INSTALLED_VERSION,INSTALLED_VERSION));
 assert!(!is_newer(INSTALLED_VERSION,"v0.0.1"));
 assert!(is_newer(INSTALLED_VERSION,"v99999.1.0"));
 assert!(release_from_redirect(302,&"x".repeat(1025)).is_none());
 assert!(Store::parse(&"x".repeat(4097)).is_none());

 let p=root.join("update-state-fixture.txt");
 let unrelated=root.join("preferences-sentinel.txt");
 fs::write(&unrelated,b"not updater data").unwrap();
 let calls=Arc::new(AtomicUsize::new(0));let c0=calls.clone();
 let f:Arc<Fetch>=Arc::new(move |active|{assert!(active());c0.fetch_add(1,Ordering::SeqCst);Release::from_tag("v99999.1.0")});
 let(n_tx,n_rx)=mpsc::channel::<()>();let notify:Arc<Notify>=Arc::new(move||{n_tx.send(()).unwrap();});
 let mut c=Checker::spawn(false,installed,Some(p.clone()),f.clone(),notify.clone());
 thread::sleep(Duration::from_millis(50));assert_eq!(calls.load(Ordering::SeqCst),0);assert!(c.take_notice().is_none());
 c.set_enabled(true);n_rx.recv_timeout(Duration::from_secs(4)).unwrap();assert_eq!(calls.load(Ordering::SeqCst),1);
 let pending=read_store(Some(&p));assert!(pending.last_ok&&pending.notified.is_none());
 // While quiet, UI doesn't pull pending notice. Nothing is acknowledged automatically.
 thread::sleep(Duration::from_millis(75));assert!(read_store(Some(&p)).notified.is_none());
 c.set_enabled(false);assert!(c.take_notice().is_none());
 c.set_enabled(true);n_rx.recv_timeout(Duration::from_secs(4)).unwrap();
 assert_eq!(calls.load(Ordering::SeqCst),1,"24h cache must suppress second transport");
 let notice=c.take_notice().expect("eligible validated update");assert_eq!(notice.tag(),"v99999.1.0");
 assert_eq!(notice.url(),"https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v99999.1.0");
 assert!(c.take_notice().is_none());
 assert_eq!(read_store(Some(&p)).notified.unwrap().tag(),"v99999.1.0");
 finish(&mut c);
 let mut restart=Checker::spawn(true,installed,Some(p.clone()),f,notify);
 thread::sleep(Duration::from_millis(100));
 assert_eq!(calls.load(Ordering::SeqCst),1);assert!(restart.take_notice().is_none());assert!(n_rx.try_recv().is_err());
 finish(&mut restart);

 // Age a verified earlier release to force exactly one failed transport, retaining metadata
 // while forbidding a stale or failed result from becoming a popup.
 let past=now_secs().saturating_sub(CHECK_SECS+5);
 let mut store=Store::default();store.begin(past);store.complete(past,Release::from_tag("v99999.2.0"));
 save_store(Some(&p),&store).unwrap();
 let fail_calls=Arc::new(AtomicUsize::new(0));let ff=fail_calls.clone();
 let wakes=Arc::new(AtomicUsize::new(0));let ww=wakes.clone();
 let mut failing=Checker::spawn(true,installed,Some(p.clone()),Arc::new(move|_|{ff.fetch_add(1,Ordering::SeqCst);None}),Arc::new(move||{ww.fetch_add(1,Ordering::SeqCst);}));
 expect_wait(||{let st=read_store(Some(&p));fail_calls.load(Ordering::SeqCst)==1&&st.attempted!=Some(past)&&!st.last_ok&&!lock(&failing.shared).in_flight});
 finish(&mut failing);let st=read_store(Some(&p));
 assert_eq!(st.latest.unwrap().tag(),"v99999.2.0");assert!(!st.last_ok);
 assert_eq!(wakes.load(Ordering::SeqCst),0);assert!(failing.take_notice().is_none());

 // Fresh verified current-version result is never a notification.
 let current=root.join("update-current.txt");let mut store=Store::default();let now=now_secs();
 store.begin(now);store.complete(now,Release::from_tag(INSTALLED_VERSION));save_store(Some(&current),&store).unwrap();
 let sc=Arc::new(AtomicUsize::new(0));let sf=sc.clone();
 let mut same=Checker::spawn(true,installed,Some(current),Arc::new(move |_|{sf.fetch_add(1,Ordering::SeqCst);None}),Arc::new(||panic!("same version should not notify")));
 thread::sleep(Duration::from_millis(75));assert!(same.take_notice().is_none());finish(&mut same);assert_eq!(sc.load(Ordering::SeqCst),0);

 // Cancellation race: simulate a slow transport that returns a response after disabling.
 let (start_tx,start_rx)=mpsc::channel();let (release_tx,release_rx)=mpsc::channel();let rr=Mutex::new(release_rx);
 let notified=Arc::new(AtomicUsize::new(0));let nn=notified.clone();
 let mut cancelled=Checker::spawn(true,installed,None,Arc::new(move|active|{
  start_tx.send(()).unwrap();rr.lock().unwrap().recv_timeout(Duration::from_secs(4)).unwrap();
  assert!(!active());Release::from_tag("v99999.3.0")
 }),Arc::new(move||{nn.fetch_add(1,Ordering::SeqCst);}));
 start_rx.recv_timeout(Duration::from_secs(4)).unwrap();cancelled.set_enabled(false);
 release_tx.send(()).unwrap();finish(&mut cancelled);
 assert_eq!(notified.load(Ordering::SeqCst),0);assert!(cancelled.take_notice().is_none());
 assert_eq!(fs::read(unrelated).unwrap(),b"not updater data");
 println!("PASS updater: actual worker with injected HTTP statuses; allowlist/version; 24h throttle; quiet defer; disable; restart; failure metadata; cancel race; unrelated preference bytes");
}
