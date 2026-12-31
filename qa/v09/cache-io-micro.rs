use std::{fs::{self,File},io::{self,Read,Write,Seek,SeekFrom},time::Instant,hint::black_box,path::Path};
const COUNT:usize=5520;const LEN:usize=4912;const READS:usize=40_000;
fn bench(path:&Path, persistent:bool, ids:&[usize])->io::Result<(f64,u64)>{
 let start=Instant::now();let mut stable=if persistent{Some(File::open(path)?)}else{None};
 let mut sum=0u64;
 for &id in ids{
  let mut tmp;
  let f=match stable.as_mut(){Some(f)=>f,None=>{tmp=File::open(path)?;&mut tmp}};
  f.seek(SeekFrom::Start((id*LEN) as u64))?;
  let mut data=vec![0u8;LEN];f.read_exact(&mut data)?;
  black_box(data.as_slice());
  sum=sum.wrapping_add(data[0] as u64+data[LEN-1] as u64);
 }
 drop(stable);
 Ok((start.elapsed().as_secs_f64()*1000.,sum))
}
fn main()->io::Result<()> {
 let root=std::env::temp_dir().join(format!("ccr-micro-{}",std::process::id())).join("CatCursorPure").join("frame-cache-v9-ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f");
 fs::create_dir_all(&root)?;let p=root.join("cat-14-3fd199999999999a.ccrp");
 let mut f=File::create(&p)?;for id in 0..COUNT{let bytes=(0..LEN).map(|j|((id*31+j*13)%251)as u8).collect::<Vec<_>>();f.write_all(&bytes)?;}f.sync_all()?;drop(f);
 let mut warm=Vec::new();File::open(&p)?.read_to_end(&mut warm)?;drop(warm);
 let mut seed=278912u64;let ids=(0..READS).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32)as usize%COUNT}).collect::<Vec<_>>();
 println!("Linux filesystem hot raw read microbenchmark only; records={COUNT} bytes_per_record={LEN} reads_per_round={READS} file_bytes={} path_chars={}; no PNG decode, D2D, desktop, Win32, or process CPU claim",COUNT*LEN,p.to_string_lossy().len());
 let mut a=Vec::new();let mut b=Vec::new();for i in 0..7{
  let (old,new)=if i%2==0{(bench(&p,false,&ids)?,bench(&p,true,&ids)?)}else{let new=bench(&p,true,&ids)?;let old=bench(&p,false,&ids)?;(old,new)};
  assert_eq!(old.1,new.1);println!("pair={} order={} reopen_ms={:.3} retained_ms={:.3} checksum={}",i+1,if i%2==0{"AB"}else{"BA"},old.0,new.0,old.1);a.push(old.0);b.push(new.0);
 }
 a.sort_by(f64::total_cmp);b.sort_by(f64::total_cmp);println!("median reopen_ms={:.3} retained_ms={:.3} median_wall_reduction_pct={:.2} per_read_us={:.3}->{:.3}",a[3],b[3],100.0*(a[3]-b[3])/a[3],a[3]*1000./READS as f64,b[3]*1000./READS as f64);
 fs::remove_dir_all(root.parent().unwrap().parent().unwrap())?;Ok(())
}
