# Run only in a fresh temporary checkout. Fail closed if product source anchors changed.
$ErrorActionPreference='Stop'
function Replace-Once([string]$s,[string]$old,[string]$new){
 # Git for Windows may checkout this script with CRLF inside literal multiline strings.
 # The source already uses LF; normalize each anchor and replacement, then require exactly one literal match.
 $old=$old.Replace("`r`n","`n")
 $new=$new.Replace("`r`n","`n")
 if(([regex]::Matches($s,[regex]::Escape($old))).Count -ne 1){throw "QA instrumentation anchor mismatch: $old"}
 return $s.Replace($old,$new)
}
$sources=@{}
foreach($file in 'app','cache','pet'){$sources[$file]=[IO.File]::ReadAllText((Resolve-Path "src/$file.rs")).Replace("`r`n","`n")}
$sources['cache']=Replace-Once $sources['cache'] 's.chosen.store(n,Ordering::Release);}' 's.chosen.store(n,Ordering::Release);QA_COAT_COLD.fetch_add(1,Ordering::Relaxed);}'
$sources['cache']=Replace-Once $sources['cache'] 'self.disk=Some(d);self.drop_session();warm=true;' 'QA_COAT_INDEX.fetch_add(1,Ordering::Relaxed);self.disk=Some(d);self.drop_session();warm=true;'
$sources['cache']=Replace-Once $sources['cache'] 'let start=Instant::now();
  let d=std::panic::catch_unwind' 'QA_COAT_COORD.fetch_add(1,Ordering::Relaxed);let start=Instant::now();
  let d=std::panic::catch_unwind'
$sources['cache']=Replace-Once $sources['cache'] 'decode(&data[24..],r).map(Some)' 'decode(&data[24..],r).map(|f|{QA_COAT_DECODE.fetch_add(1,Ordering::Relaxed);Some(f)})'
$sources['cache']=Replace-Once $sources['cache'] 'if let Some(f)=self.mem.get(key){if self.on_demand' 'if let Some(f)=self.mem.get(key){QA_COAT_LRU.fetch_add(1,Ordering::Relaxed);if self.on_demand'
$sources['cache']=Replace-Once $sources['cache'] 'let f=if let Some(s)=self.transient_session.as_mut(){Rc::new(s.render(id,t.value())?)}else{' 'QA_COAT_RASTER.fetch_add(1,Ordering::Relaxed);let f=if let Some(s)=self.transient_session.as_mut(){Rc::new(s.render(id,t.value())?)}else{'
$sources['pet']=Replace-Once $sources['pet'] 'pub fn diagnostic_cache(&self)->(usize,usize){self.cache.diagnostic_cache()}' 'pub fn diagnostic_cache(&self)->(usize,usize){self.cache.diagnostic_cache()}
 pub fn qa_coat_pool(&self)->(usize,usize,u64){self.cache.diagnostic_bake_pool()}
 pub fn qa_coat_resources(&self)->(bool,bool,bool){self.cache.diagnostic_resources()}'
$sources['app']=Replace-Once $sources['app'] 'fn run(&mut self,mut update_health:Option<&str>)->Result<(),String>{
  loop{' 'fn run(&mut self,mut update_health:Option<&str>)->Result<(),String>{
  let mut qa=coat_bake_lifecycle_probe::Probe::new()?;
  loop{
   if let Err(e)=qa.tick(self){let _=std::env::var_os("CHASEPAW_MICA_QA_CSV").map(|p|std::fs::write(std::path::PathBuf::from(p).with_file_name("failure.txt"),&e));return Err(e)}if self.quit{break}'
$sources['cache'] += '
#[allow(dead_code)] static QA_COAT_COLD:AtomicU64=AtomicU64::new(0);
#[allow(dead_code)] static QA_COAT_INDEX:AtomicU64=AtomicU64::new(0);
#[allow(dead_code)] static QA_COAT_COORD:AtomicU64=AtomicU64::new(0);
#[allow(dead_code)] static QA_COAT_DECODE:AtomicU64=AtomicU64::new(0);
#[allow(dead_code)] static QA_COAT_LRU:AtomicU64=AtomicU64::new(0);
#[allow(dead_code)] static QA_COAT_RASTER:AtomicU64=AtomicU64::new(0);
pub(crate) fn qa_coat_counts()->[u64;6]{[
QA_COAT_COLD.load(Ordering::Relaxed),QA_COAT_INDEX.load(Ordering::Relaxed),QA_COAT_COORD.load(Ordering::Relaxed),QA_COAT_DECODE.load(Ordering::Relaxed),QA_COAT_LRU.load(Ordering::Relaxed),QA_COAT_RASTER.load(Ordering::Relaxed)
]}
'
$sources['app'] += "`n"+[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'coat-bake-lifecycle.rs.inc'))
foreach($file in 'app','cache','pet'){[IO.File]::WriteAllText((Resolve-Path "src/$file.rs"),$sources[$file])}

