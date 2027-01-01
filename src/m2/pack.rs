//! CatCursor spec-v1.0 CCPACK reader and static CCIR validator.
//! Normative layout: upstream 583fa37 spec/SPEC.md, schemas/pack.schema.json, HOOK_IR.md.
//! The independently implemented decoder preserves original f32 payload bits, widening selected values exactly to f64 before computation.
use std::collections::{BTreeMap, HashSet};
use flate2::{Decompress, FlushDecompress, Status};
use serde_json::Value;
use sha2::{Digest, Sha256};

const MAX_POOL: usize = 64 * 1024 * 1024;
const KNOWN: &[(u32, usize)] = &[(1,0),(0x10,296),(0x11,156),(0x20,64),(0x21,32),(0x22,32),(0x23,4),(0x24,16),(0x30,24),(0x31,0),(0x40,0),(0x50,24),(0x51,16)];
pub const KNOWN_CAPABILITIES: &[&str] = &["cc.raster.coat-calico.v1","cc.raster.coat-mask.v1","cc.raster.fur-shade.v1","cc.raster.leg-shade.v1","cc.raster.ear-lining.v1","cc.raster.tail-material.v1","cc.vector.canine-paint.v1"];
const ROLES: &[&str] = &["idle","locomotion","push","rest","sleep","wake","recovery","gesture","action","prop"];

#[derive(Clone,Debug)]
pub struct Pack {
    pub minor: u16, pub skins: Vec<Skin>, pub clips: Vec<Clip>, pub frames: Vec<PackedFrame>,
    pub tails: Vec<[f32;39]>, pub contracts: Vec<Contract>,
    pub capability_refs: Vec<String>, pub capabilities: Vec<Capability>,
    pub hooks: Vec<HookProgram>, pub specs: Option<Value>,
    pub event_slots: Vec<EventSlot>, pub event_candidates: Vec<EventCandidate>,
    pub warnings: Vec<String>, pub sha256: String, pub byte_size: usize,
}
#[derive(Clone,Debug)]
pub struct Skin {
    pub key: String, pub title: String, pub rig: String, pub animal: String, pub coat: String,
    pub owner: String, pub family: String, pub hook_family: String, pub animal_scale:f64,
    pub clip_start:usize,pub clip_count:usize,pub capability_start:usize,pub capability_count:usize,
}
#[derive(Clone,Debug)]
pub struct Clip { pub id:String,pub contract_index:usize,pub frame_start:usize,pub frame_count:usize,pub duration:f64,pub looped:bool }
/// Stored wire values; no f32 arithmetic is performed on these fields.
#[derive(Clone,Debug)]
pub struct PackedFrame { pub pose:[f32;70],pub board:f32,pub height:f32,pub fold:f32,pub tail_index:i32 }
impl PackedFrame {
    pub fn widen(&self)->Frame { Frame {pose:self.pose.map(f64::from),board:f64::from(self.board),height:f64::from(self.height),fold:f64::from(self.fold),tail_index:self.tail_index} }
}
#[derive(Clone,Copy,Debug)]
pub struct Frame { pub pose:[f64;70],pub board:f64,pub height:f64,pub fold:f64,pub tail_index:i32 }
#[derive(Clone,Debug)]
pub struct Contract { pub id:String,pub role:String,pub placement:String,pub gait_family:String,pub transition:String,pub version:u16 }
#[derive(Clone,Debug)]
pub struct Capability { pub id:String,pub version:u16 }
#[derive(Clone,Debug)]
pub struct HookProgram { pub name:String,pub kind:String,pub step_limit:u32,pub instructions:Vec<Instruction> }
#[derive(Clone,Copy,Debug)]
pub struct Instruction { pub opcode:u16,pub operand:u32,pub imm:f64 }
#[derive(Clone,Debug)]
pub struct EventSlot { pub slot:String,pub role:String,pub candidate_start:usize,pub candidate_count:usize }
#[derive(Clone,Debug)]
pub struct EventCandidate { pub clip_id:String,pub role:String,pub priority:u32 }
struct Section<'a> { count:usize, stride:usize, flags:u16, data:&'a [u8] }
type Result<T> = std::result::Result<T,String>;

fn u16_at(b:&[u8],p:usize)->u16 { u16::from_le_bytes(b[p..p+2].try_into().unwrap()) }
fn u32_at(b:&[u8],p:usize)->u32 { u32::from_le_bytes(b[p..p+4].try_into().unwrap()) }
fn usize_at(b:&[u8],p:usize)->usize { u32_at(b,p) as usize }
fn u64_at(b:&[u8],p:usize)->u64 { u64::from_le_bytes(b[p..p+8].try_into().unwrap()) }
fn f64_at(b:&[u8],p:usize)->f64 { f64::from_bits(u64_at(b,p)) }
#[cfg(test)] fn f32_at(b:&[u8],p:usize)->f32 { f32::from_bits(u32_at(b,p)) }
fn check(ok:bool,code:&str)->Result<()> { if ok { Ok(()) } else { Err(code.into()) } }
fn bounded(start:usize,count:usize,max:usize)->bool { start<=max && count<=max-start }
fn zeros(b:&[u8])->bool { b.iter().all(|&x|x==0) }
fn allowed(v:&str,choices:&[&str])->bool { choices.contains(&v) }
fn sha_hex(bytes:&[u8])->String { format!("{:x}",Sha256::digest(bytes)) }
fn capability_valid(id:&str,version:u16)->bool {
    let mut segs=id.split('.').collect::<Vec<_>>();
    let Some(v)=segs.pop() else {return false};
    let Some(num)=v.strip_prefix('v') else {return false};
    if version==0 || num.is_empty() || !num.bytes().all(|x|x.is_ascii_digit()) || num.parse::<u64>().ok()!=Some(version as u64) || segs.len()<2 {return false;}
    let mut first=segs[0].bytes();
    matches!(first.next(),Some(b'a'..=b'z')) && first.all(|x|x.is_ascii_lowercase()||x.is_ascii_digit())
        && segs[1..].iter().all(|s|!s.is_empty()&&s.bytes().all(|x|x.is_ascii_lowercase()||x.is_ascii_digit()||x==b'-'))
}

// Frozen eager decoder retained only as a bitwise regression oracle.
#[cfg(test)]
fn decode_pool(stored:&[u8], count:usize, stride:usize, flags:u16)->Result<Vec<u8>> {
    let n=count.checked_mul(stride).ok_or("section_size_mismatch")?;
    check(n<=MAX_POOL,"section_size_mismatch: uncompressed size exceeds 64 MiB")?;
    // One spare byte allows validation of the stream terminator and overrun.
    let mut raw=vec![0u8;n+1];
    let mut d=Decompress::new(false);
    let status=d.decompress(stored,&mut raw,FlushDecompress::Finish).map_err(|e|format!("section_decompress_error: {e}"))?;
    check(status==Status::StreamEnd && d.total_out()==n as u64 && d.total_in()==stored.len() as u64,"section_decompress_error: wrong compressed or decompressed length")?;
    raw.truncate(n);
    if flags==1 {return Ok(raw);}
    let mut decoded=vec![0;n];
    for field in 0..stride/4 {
        let mut prev=0u32;
        let start=field*4*count;
        for row in 0..count {
            let delta=u32::from_le_bytes([raw[start+row],raw[start+count+row],raw[start+2*count+row],raw[start+3*count+row]]);
            prev=prev.wrapping_add(delta);
            let pos=row*stride+field*4;
            decoded[pos..pos+4].copy_from_slice(&prev.to_le_bytes());
        }
    }
    Ok(decoded)
}

const BAD_POOL_LENGTH: &str = "section_decompress_error: wrong compressed or decompressed length";
/// Incremental raw-DEFLATE reader over the already CRC-checked section.
/// Unlike BufRead::read_exact on a compressed wrapper, this checks the decoder's
/// exact compressed-byte consumption, output count, terminator and trailing bytes.
struct PoolInflater<'a> {
    stored: &'a [u8],
    decoder: Decompress,
    ended: bool,
}
impl<'a> PoolInflater<'a> {
    fn new(stored: &'a [u8]) -> Self {
        Self { stored, decoder: Decompress::new(false), ended: false }
    }
    /// Produce exactly this bounded destination chunk without retaining output.
    fn fill(&mut self, mut out: &mut [u8]) -> Result<()> {
        while !out.is_empty() {
            check(!self.ended, BAD_POOL_LENGTH)?;
            let before_in = self.decoder.total_in();
            let before_out = self.decoder.total_out();
            let input = self.stored.get(before_in as usize..).ok_or(BAD_POOL_LENGTH)?;
            let status = self.decoder.decompress(input, out, FlushDecompress::None)
                .map_err(|e| format!("section_decompress_error: {e}"))?;
            self.ended = status == Status::StreamEnd;
            let produced = (self.decoder.total_out() - before_out) as usize;
            check(produced <= out.len(), BAD_POOL_LENGTH)?;
            check(produced != 0 || self.decoder.total_in() > before_in || self.ended, BAD_POOL_LENGTH)?;
            out = &mut out[produced..];
        }
        Ok(())
    }
    /// Supply one spare byte to distinguish exactly-full output from overrun,
    /// matching the old eager n+1 allocation. Never accept trailing input.
    fn finish(mut self, expected: usize) -> Result<()> {
        let mut spare = [0u8; 1];
        while !self.ended {
            let before_in = self.decoder.total_in();
            let before_out = self.decoder.total_out();
            let input = self.stored.get(before_in as usize..).ok_or(BAD_POOL_LENGTH)?;
            let status = self.decoder.decompress(input, &mut spare, FlushDecompress::Finish)
                .map_err(|e| format!("section_decompress_error: {e}"))?;
            self.ended = status == Status::StreamEnd;
            check(self.decoder.total_out() == before_out, BAD_POOL_LENGTH)?;
            check(self.ended || self.decoder.total_in() > before_in, BAD_POOL_LENGTH)?;
        }
        check(self.decoder.total_out() == expected as u64 &&
            self.decoder.total_in() == self.stored.len() as u64, BAD_POOL_LENGTH)
    }
}

/// Materialize exactly the canonical typed rows, never a second full decoded
/// byte table. Flag 1 is ordinary row-major DEFLATE. Flag 15 is four
/// byte planes per delta-u32 field: a single field scratch buffer is sufficient
/// because delta state restarts at every field. No f32 arithmetic, transmute,
/// architecture-dependent byte order or modification to the official pack.
fn typed_pool<T: Clone>(
    sec: &Section<'_>, empty: T, mut set: impl FnMut(&mut T, usize, u32),
) -> Result<Vec<T>> {
    let stride = sec.stride;
    check(stride != 0 && stride % 4 == 0, "invalid_section_stride")?;
    let n = sec.count.checked_mul(stride).ok_or("section_size_mismatch")?;
    if sec.flags != 0 {
        check(n <= MAX_POOL, "section_size_mismatch: uncompressed size exceeds 64 MiB")?;
    }
    check(matches!(sec.flags, 0 | 1 | 15), "unsupported_section_flags")?;
    if sec.flags == 0 { check(sec.data.len() == n, "section_size_mismatch")?; }
    let mut rows = Vec::new();
    rows.try_reserve_exact(sec.count).map_err(|_| "section_size_mismatch: pool allocation failed")?;
    rows.resize(sec.count, empty);
    fn read_dense<T>(dst: &mut [T], raw: &[u8], stride: usize,
        set: &mut impl FnMut(&mut T, usize, u32)) {
        for (row, data) in dst.iter_mut().zip(raw.chunks_exact(stride)) {
            for (field, word) in data.chunks_exact(4).enumerate() {
                set(row, field, u32::from_le_bytes(word.try_into().unwrap()));
            }
        }
    }
    match sec.flags {
        0 => read_dense(&mut rows, sec.data, stride, &mut set),
        1 => {
            // Whole records only, up to 32 KiB instead of one inflate per row.
            let chunk_rows = (32 * 1024 / stride).max(1).min(sec.count.max(1));
            let mut scratch = vec![0u8; chunk_rows * stride];
            let mut reader = PoolInflater::new(sec.data);
            for dst in rows.chunks_mut(chunk_rows) {
                let raw = &mut scratch[..dst.len() * stride];
                reader.fill(raw)?;
                read_dense(dst, raw, stride, &mut set);
            }
            reader.finish(n)?;
        }
        15 => {
            let count = sec.count;
            let mut scratch = vec![0u8; count * 4];
            let mut reader = PoolInflater::new(sec.data);
            for field in 0..stride / 4 {
                reader.fill(&mut scratch)?;
                let mut prev = 0u32;
                for (i, row) in rows.iter_mut().enumerate() {
                    let delta = u32::from_le_bytes([
                        scratch[i], scratch[count + i],
                        scratch[2 * count + i], scratch[3 * count + i],
                    ]);
                    prev = prev.wrapping_add(delta);
                    set(row, field, prev);
                }
            }
            reader.finish(n)?;
        }
        _ => return Err("unsupported_section_flags".into()),
    }
    Ok(rows)
}

fn decode_tails(sec: &Section<'_>) -> Result<Vec<[f32;39]>> {
    let rows = typed_pool(sec, [0.;39], |row, field, bits| {
        row[field] = f32::from_bits(bits);
    })?;
    for row in &rows {
        check(row.iter().all(|v| v.is_finite()), "non_finite_number: TAILS")?;
    }
    Ok(rows)
}

fn decode_frames(sec: &Section<'_>, tail_count: usize) -> Result<Vec<PackedFrame>> {
    let empty = PackedFrame { pose:[0.;70], board:0., height:0., fold:0., tail_index:-1 };
    let rows = typed_pool(sec, empty, |row, field, bits| {
        match field {
            0..=69 => row.pose[field] = f32::from_bits(bits),
            70 => row.board = f32::from_bits(bits),
            71 => row.height = f32::from_bits(bits),
            72 => row.fold = f32::from_bits(bits),
            73 => row.tail_index = bits as i32,
            _ => unreachable!("validated FRAMES stride"),
        }
    })?;
    for row in &rows {
        check(row.pose.iter().chain([&row.board,&row.height,&row.fold]).all(|x|x.is_finite()),
            "non_finite_number: FRAMES")?;
        check(row.tail_index == -1 ||
            (row.tail_index >= 0 && (row.tail_index as usize) < tail_count),
            "bad_reference: frame tail index")?;
    }
    Ok(rows)
}

impl Pack {
    pub fn parse(b:&[u8])->Result<Self> {
        check(b.len()>=64,"truncated_header")?;
        check(&b[..8]==b"CCPACK\0\0","bad_magic")?;
        check(u16_at(b,8)==1,"unsupported_major")?;
        let minor=u16_at(b,10);
        check(u32_at(b,12)==0,"unsupported_flags")?;
        check(u64_at(b,24)==b.len() as u64,"file_size_mismatch")?;
        let mut h=Sha256::new();
        h.update(&b[..32]); h.update(&b[64..]); check(h.finalize()[..]==b[32..64],"hash_mismatch")?;
        let count=usize_at(b,16); let toc=usize_at(b,20);
        check(count<=4096,"invalid_section_count")?;
        check(toc>=64&&toc%8==0&&bounded(toc,32*count,b.len()),"toc_out_of_bounds/misaligned_toc")?;
        let end=toc+32*count;
        let mut sections=BTreeMap::new();
        let mut intervals=BTreeMap::<usize,usize>::new();
        let mut prev=None;
        let mut warnings=Vec::new();
        for e in b[toc..end].chunks_exact(32) {
            let kind=u32_at(e,0); let version=u16_at(e,4); let flags=u16_at(e,6);
            let offset=usize_at(e,8); let length=usize_at(e,12); let count=usize_at(e,16); let stride=usize_at(e,20);
            check(prev.map_or(true,|p|p<kind),"duplicate_section/unsorted_toc")?;
            prev=Some(kind);
            check(u32_at(e,28)==0,"invalid_toc_reserved")?;
            check(offset>=end && offset%8==0 && bounded(offset,length,b.len()),"section_out_of_bounds/misaligned_section")?;
            if length>0 {
                let tail=offset+length;
                check(intervals.range(..=offset).next_back().is_none_or(|(_, &end)|end<=offset)
                    && intervals.range(offset..).next().is_none_or(|(&start,_)|start>=tail),"section_overlap")?;
                intervals.insert(offset,tail);
            }
            let stored=&b[offset..offset+length];
            let Some(&(_,want))=KNOWN.iter().find(|x|x.0==kind) else {
                warnings.push(format!("unknown_section: type 0x{kind:08x} version {version} ({length} bytes)"));
                continue;
            };
            check(version==1,"unsupported_section_version")?;
            check(flags==0 || ((kind==0x10||kind==0x11)&&(flags==1||flags==15)),"unsupported_section_flags")?;
            check(stride==want,"invalid_section_stride")?;
            check(crc32fast::hash(stored)==u32_at(e,24),"section_crc_mismatch")?;
            let raw_len=count.checked_mul(stride).ok_or("section_size_mismatch")?;
            if stride!=0&&flags==0 {check(raw_len==length,"section_size_mismatch")?;}
            if kind==0x31||kind==0x40 {check(count==length,"section_size_mismatch: raw byte section")?;}
            // Borrow immutable known-section bytes for the duration of parse.
            // Numerical pools are materialized once directly as typed records below.
            sections.insert(kind,Section{count,stride,flags,data:stored});
        }
        for &(id,_) in KNOWN {if id!=0x40 && !sections.contains_key(&id) {return Err(format!("missing_section 0x{id:04x}"));}}
        let sec=|id:u32| -> &Section<'_> {&sections[&id]};
        let strings_sec=sec(1);
        let strings_buf=&strings_sec.data;
        let mut strings=BTreeMap::new();
        let mut pos=0usize;
        while pos<strings_buf.len() {
            check(bounded(pos,2,strings_buf.len()),"invalid_string_table")?;
            let len=u16_at(strings_buf,pos) as usize;
            check(bounded(pos+2,len,strings_buf.len()),"invalid_string_table")?;
            let s=std::str::from_utf8(&strings_buf[pos+2..pos+2+len]).map_err(|_|"invalid_string_table utf8")?;
            strings.insert(pos,s.to_owned()); pos+=2+len;
        }
        check(strings.get(&0).map_or(false,|s|s.is_empty())&&strings.len()==strings_sec.count,"invalid_string_table: first entry/count")?;
        let get=|r:&[u8],p:usize,nonempty:bool| -> Result<String> {
            let s=strings.get(&usize_at(r,p)).ok_or("bad_string_ref")?;
            check(!nonempty||!s.is_empty(),"empty_string")?;
            Ok(s.clone())
        };
        let tails=decode_tails(sec(0x11))?;
        let frames=decode_frames(sec(0x10),tails.len())?;
        let mut contracts=Vec::new();let mut ids=HashSet::new();
        for r in sec(0x22).data.chunks_exact(32) {
            let c=Contract{id:get(r,0,true)?,role:get(r,4,true)?,placement:get(r,8,true)?,gait_family:get(r,12,true)?,transition:get(r,16,true)?,version:u16_at(r,20)};
            check(c.version>=1&&zeros(&r[22..])&&allowed(&c.role,ROLES)&&allowed(&c.placement,&["stable_envelope","exact_silhouette","interactive","ground","board","anchor","screen"])&&allowed(&c.gait_family,&["none","follow_gait","walk","run","push","rest"])&&allowed(&c.transition,&["cut","blend","hold","return"]),"invalid_contract")?;
            check(ids.insert(c.id.clone()),"duplicate_contract")?; contracts.push(c);
        }
        let mut capabilities=Vec::new();let mut caps=HashSet::new();
        for r in sec(0x24).data.chunks_exact(16) {
            let id=get(r,0,true)?;let version=u16_at(r,4);
            check(capability_valid(&id,version)&&zeros(&r[6..]),"invalid_capability")?;
            check(caps.insert(id.clone()),"duplicate_capability")?;
            if !KNOWN_CAPABILITIES.contains(&id.as_str()) {warnings.push(format!("unknown_capability: {id}"));}
            capabilities.push(Capability{id,version});
        }
        let mut capability_refs=Vec::new();
        for r in sec(0x23).data.chunks_exact(4) {
            let id=get(r,0,true)?; check(caps.contains(&id),"bad_capability_ref")?;
            capability_refs.push(id);
        }
        let mut clips=Vec::new();let mut clipids=HashSet::new();
        for r in sec(0x21).data.chunks_exact(32) {
            let id=get(r,0,true)?;let contract_index=usize_at(r,4);let frame_start=usize_at(r,8);let frame_count=usize_at(r,12);let duration=f64_at(r,16);let looped=r[24]==1;
            check(contract_index<contracts.len()&&bounded(frame_start,frame_count,frames.len()),"bad_reference: CLIPS")?;
            check(frame_count>0&&duration.is_finite()&&duration>=0.&&r[24]<=1&&zeros(&r[25..]),"invalid_clip")?;
            check(clipids.insert(id.clone()),"duplicate_clip")?;
            clips.push(Clip{id,contract_index,frame_start,frame_count,duration,looped});
        }
        let mut skins=Vec::new();let mut skkeys=HashSet::new();
        for r in sec(0x20).data.chunks_exact(64) {
            let s=Skin{key:get(r,0,true)?,title:get(r,4,true)?,rig:get(r,8,true)?,animal:get(r,12,true)?,coat:get(r,16,true)?,owner:get(r,20,true)?,family:get(r,24,true)?,hook_family:get(r,28,true)?,animal_scale:f64_at(r,32),clip_start:usize_at(r,40),clip_count:usize_at(r,44),capability_start:usize_at(r,48),capability_count:usize_at(r,52)};
            check(s.animal_scale.is_finite()&&s.animal_scale>0.&&s.clip_count>0&&zeros(&r[56..]),"invalid_skin")?;
            check(bounded(s.clip_start,s.clip_count,clips.len())&&bounded(s.capability_start,s.capability_count,capability_refs.len()),"bad_reference: SKINS")?;
            check(skkeys.insert(s.key.clone()),"duplicate_skin")?;
            skins.push(s);
        }
        let code=&sec(0x31).data;
        let mut hooks=Vec::new();let mut hook_ids=HashSet::new();
        for r in sec(0x30).data.chunks_exact(24) {
            let name=get(r,0,true)?;let kind=get(r,4,true)?;let start=usize_at(r,8);let len=usize_at(r,12);let step_limit=u32_at(r,16);
            check(hook_ids.insert(name.clone()),"duplicate_hook")?;
            check(allowed(&kind,&["pose","ears","skull","lumps","tailShape","tailRadius","paint","tailPaint","face","faceUnder"]),"invalid_hook: kind")?;
            check(bounded(start,len,code.len()),"bad_reference: hook code")?;
            check((1..=100000).contains(&step_limit)&&u32_at(r,20)==0,"invalid_hook stepLimit/reserved")?;
            let instructions=decode_program(&code[start..start+len],step_limit,capabilities.len()).map_err(|e|format!("invalid_hook {name}: {e}"))?;
            hooks.push(HookProgram{name,kind,step_limit,instructions});
        }
        let mut event_candidates=Vec::new();
        for r in sec(0x51).data.chunks_exact(16) {
            let c=EventCandidate{clip_id:get(r,0,true)?,role:get(r,4,true)?,priority:u32_at(r,8)};
            check(clipids.contains(&c.clip_id),"bad_reference: EVENT_CANDIDATES")?;
            check(zeros(&r[12..]),"invalid_event")?;
            if !allowed(&c.role,ROLES) {warnings.push(format!("unknown_event_role: {}",c.role));}
            event_candidates.push(c);
        }
        let mut event_slots=Vec::new();let mut slots=HashSet::new();
        for r in sec(0x50).data.chunks_exact(24) {
            let s=EventSlot{slot:get(r,0,true)?,role:get(r,4,true)?,candidate_start:usize_at(r,8),candidate_count:usize_at(r,12)};
            check(slots.insert(s.slot.clone()),"duplicate_event_slot")?;
            check(zeros(&r[16..])&&bounded(s.candidate_start,s.candidate_count,event_candidates.len()),"invalid_event/bad_reference: EVENT_SLOTS")?;
            if !allowed(&s.role,ROLES) {warnings.push(format!("unknown_event_role: {}",s.role));}
            event_slots.push(s);
        }
        let specs=sections.get(&0x40).map(|sec| {
            let v:Value=serde_json::from_slice(sec.data).map_err(|e|format!("invalid_specs: {e}"))?;
            check(v.is_object(),"invalid_specs: root must be object")?;
            if let Some(ss)=v.get("skinSpecs") {
                let ss=ss.as_object().ok_or("invalid_specs skinSpecs is not an object")?;
                for record in ss.values() {
                    check(record.is_object()&&record.get("animalName").is_some_and(Value::is_string)&&record.get("coatName").is_some_and(Value::is_string)&&record.get("animal").is_some_and(Value::is_object)&&record.get("coat").is_some_and(Value::is_object),"invalid_specs skinSpecs record")?;
                }
            }
            Ok::<Value,String>(v)
        }).transpose()?;
        Ok(Self{minor,skins,clips,frames,tails,contracts,capability_refs,capabilities,hooks,specs,event_slots,event_candidates,warnings,sha256:sha_hex(b),byte_size:b.len()})
    }
    pub fn skin(&self,key:&str)->Option<&Skin>{self.skins.iter().find(|s|s.key==key)}
    pub fn clip(&self,s:&Skin,key:&str)->Option<&Clip>{
        // Exact original matching order, without allocating a skin-name prefix.
        self.clips[s.clip_start..s.clip_start+s.clip_count].iter().find(|c|c.id==key || c.id.strip_prefix(s.key.as_str()).and_then(|short|short.strip_prefix('.')).is_some_and(|short|short==key))
    }
    pub fn capabilities_for(&self,s:&Skin)->&[String]{&self.capability_refs[s.capability_start..s.capability_start+s.capability_count]}
    pub fn animal_spec(&self,s:&Skin)->Option<&Value>{
        let v=self.specs.as_ref()?;
        v.get("skinSpecs").and_then(|x|x.get(&s.key)).and_then(|x|x.get("animal")).or_else(||v.get("animals")?.get(&s.animal))
    }
    pub fn coat_spec(&self,s:&Skin)->Option<&Value>{
        let v=self.specs.as_ref()?;
        v.get("skinSpecs").and_then(|x|x.get(&s.key)).and_then(|x|x.get("coat")).or_else(||v.get("coats")?.get(&s.coat))
    }
    pub fn hook(&self,name:&str)->Option<&HookProgram>{self.hooks.iter().find(|h|h.name==name)}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Ty { Number, Vector, Boolean, Color, Gradient }
use Ty::{Number as N,Vector as V,Boolean as B,Color as C,Gradient as G};

/// Decode a complete CCIR v1 program, proving operand encodings and static safety.
pub fn decode_program(bytes:&[u8],step_limit:u32,cap_count:usize)->Result<Vec<Instruction>> {
    check(bytes.len()>=24&&(bytes.len()-8)%16==0&&&bytes[..4]==b"CCIR"&&u16_at(bytes,4)==1&&u16_at(bytes,6)==0,"invalid CCIR header")?;
    let count=(bytes.len()-8)/16;
    check(count<=100000&&step_limit>0&&step_limit<=100000,"CCIR instruction/step limit")?;
    let mut instructions=Vec::with_capacity(count);
    for (pc,r) in bytes[8..].chunks_exact(16).enumerate() {
        let opcode=u16_at(r,0);let flags=u16_at(r,2);let operand=u32_at(r,4);let imm=f64_at(r,8);
        check(flags==0,"CCIR flags must be zero")?;
        let ins=Instruction{opcode,operand,imm};
        let valid=match opcode {
            0x01=>operand==0&&imm.is_finite(),
            0x02=>imm==0.,
            0x03=>operand<=1&&imm==0.,
            0x04=>(1..=95).contains(&operand)&&imm==0.,
            0x05|0x06=>operand<=255&&imm==0.,
            0x0a=>(1..=28).contains(&operand)&&imm==0.,
            0x29..=0x2b=>(operand as usize)>pc&&(operand as usize)<count&&imm==0.,
            0x50=>operand<=19&&imm==0.,
            0x5f=>operand<65535&&(operand as usize)<cap_count&&imm==0.,
            0x07..=0x09|0x10..=0x1e|0x20..=0x28|0x30..=0x3b|0x40..=0x45=>operand==0&&imm==0.,
            _=>false
        };
        if !valid {return Err(format!("CCIR invalid opcode or operand at pc {pc}: {opcode:#06x}, {operand}, {imm}"));}
        instructions.push(ins);
    }
    check(matches!(instructions[count-1].opcode,0x07..=0x09|0x29),"CCIR nonterminating last op")?;
    // Worst dynamic steps over the forward DAG, including both conditional successors.
    let mut steps=vec![0usize;count+1];
    for pc in (0..count).rev() {
        let ins=instructions[pc];
        steps[pc]=1+match ins.opcode {
            0x07..=0x09=>0,
            0x29=>steps[ins.operand as usize],
            0x2a|0x2b=>steps[pc+1].max(steps[ins.operand as usize]),
            _=>steps[pc+1],
        };
    }
    check(steps[0]==step_limit as usize,"CCIR declared step limit differs from worst path")?;
    // Verify all reachable paths. Jumps and returns must leave an empty value stack.
    // At joins locals are definitely initialized only if written on every incoming path.
    // Also enforce a single immutable type per slot globally.
    #[derive(Clone)]
    struct State {stack:Vec<Ty>,locals:[bool;256],save_depth:usize}
    let mut states:Vec<Option<State>>=vec![None;count];
    states[0]=Some(State{stack:vec![],locals:[false;256],save_depth:0});
    let mut local_types=[None;256];
    fn propagate(states:&mut[Option<State>],to:usize,from:&State)->Result<()> {
        let state=states.get_mut(to).ok_or("CCIR falls through end")?;
        if let Some(s)=state {
            check(s.stack==from.stack&&s.save_depth==from.save_depth,"CCIR incompatible control-flow join")?;
            for (cur,new) in s.locals.iter_mut().zip(from.locals) {*cur &=new;}
        } else {*state=Some(from.clone());}
        Ok(())
    }
    for (pc,ins) in instructions.iter().enumerate() {
        let Some(mut st)=states[pc].take() else{continue;};
        let op=ins.opcode;let operand=ins.operand as usize;
        let result=(||->Result<()>{
            let sig:(&[Ty],&[Ty])=match op {
                0x01=>(&[],&[N]),0x02=>(&[],&[C]),0x03=>(&[],&[B]),
                0x04=>(&[],match operand {1|43..=95=>&[N],2..=15=>&[C],16..=42=>&[V],_=>unreachable!()}),
                0x05|0x06=>(&[],&[]),
                0x07=>(&[N],&[]),0x08=>(&[V],&[]),0x09=>(&[],&[]),0x0a=>(&[N],&[]),
                0x10..=0x14|0x1a|0x1d|0x1e=>(&[N,N],&[N]),0x15..=0x19|0x1b|0x1c=>(&[N],&[N]),
                0x20..=0x25=>(&[N,N],&[B]),0x26|0x27=>(&[B,B],&[B]),0x28=>(&[B],&[B]),
                0x29=>(&[],&[]),0x2a|0x2b=>(&[B],&[]),
                0x30=>(&[N,N,N],&[V]),0x31..=0x33|0x39=>(&[V],&[N]),0x34|0x35|0x38=>(&[V,V],&[V]),0x36=>(&[V,N],&[V]),0x37=>(&[V,V],&[N]),0x3a=>(&[V],&[V]),0x3b=>(&[V,V,N],&[V]),
                0x40=>(&[V],&[V]),0x41|0x42=>(&[N,N,N],&[N]),0x43=>(&[],&[V]),0x44=>(&[N],&[V]),0x45=>(&[N,N,N],&[V]),
                0x50=>match operand {
                    0..=3|8|9|11=>(&[],&[]),4|5=>(&[N,N],&[]),6|10=>(&[N,N,N,N],&[]),7=>(&[N,N,N,N,N],&[]),
                    12|13=>(&[C],&[]),14|15=>(&[N],&[]),16=>(&[N,N,N,N],&[G]),17=>(&[N,N,N,N,N,N],&[G]),
                    18=>(&[G,N,C],&[]),19=>(&[G],&[]),_=>unreachable!(),
                },
                0x5f=>(&[],&[]), _=>unreachable!(),
            };
            if op==0x05 {
                check(st.locals[operand],"CCIR LOAD_LOCAL before definite store")?;
                let t=local_types[operand].ok_or("CCIR unknown local type")?;
                st.stack.push(t);
            } else if op==0x06 {
                let t=st.stack.pop().ok_or("CCIR STORE_LOCAL stack underflow")?;
                check(local_types[operand].is_none_or(|old|old==t),"CCIR local type changed")?;
                local_types[operand]=Some(t);
                st.locals[operand]=true;
            } else {
                for &t in sig.0.iter().rev() {
                    check(st.stack.pop()==Some(t),"CCIR stack underflow/type mismatch")?;
                }
                st.stack.extend_from_slice(sig.1);
            }
            if op==0x50 {
                match operand {
                    0=>st.save_depth+=1,
                    1=>{check(st.save_depth>0,"CCIR drawing SAVE/RESTORE underflow")?;st.save_depth-=1;}
                    _=>{}
                };
            }
            match op {
                0x07..=0x09=>check(st.stack.is_empty()&&st.save_depth==0,"CCIR unbalanced return")?,
                0x29..=0x2b=>{
                    check(st.stack.is_empty(),"CCIR jump value stack not empty")?;
                    propagate(&mut states,operand,&st)?;
                    if op!=0x29 {propagate(&mut states,pc+1,&st)?;}
                }
                _=>propagate(&mut states,pc+1,&st)?,
            }
            Ok(())
        })();
        result.map_err(|e|format!("{e} at pc {pc}"))?;
    }
    Ok(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn encode(ops:&[(u16,u32,f64)]) -> Vec<u8> {
        let mut b=b"CCIR\x01\x00\x00\x00".to_vec();
        for (op,arg,imm) in ops {b.extend_from_slice(&op.to_le_bytes());b.extend_from_slice(&0u16.to_le_bytes());b.extend_from_slice(&arg.to_le_bytes());b.extend_from_slice(&imm.to_le_bytes());}
        b
    }
    #[test]
    fn ccir_rejects_bad_type_jump_branch_and_step_count() {
        assert!(decode_program(&encode(&[(1,0,1.0),(7,0,0.)]),2,0).is_ok());
        assert!(decode_program(&encode(&[(2,0xff0000ff,0.),(7,0,0.)]),2,0).is_err());
        assert!(decode_program(&encode(&[(0x29,0,0.),(9,0,0.)]),2,0).is_err());
        assert!(decode_program(&encode(&[(0x5f,0,0.),(9,0,0.)]),2,0).is_err());
        assert!(decode_program(&encode(&[(0x09,0,0.)]),2,0).is_err());
        let ops=[(3,1,0.),(0x2a,4,0.),(1,0,1.),(6,0,0.),(5,0,0.),(7,0,0.)];
        assert!(decode_program(&encode(&ops),6,0).is_err());
    }
    #[test]
    fn inverse_lossless_pool_roundtrip_bits() {
        use flate2::{Compression,write::DeflateEncoder};
        use std::io::Write;
        let records=[[0u32,0xffffffff],[0xffffffff,1],[0x80000000,0x80000001]];
        let mut transformed=vec![0u8;24]; let mut dense=Vec::new();
        for row in records {for v in row{dense.extend_from_slice(&v.to_le_bytes())}}
        for c in 0..2 {let mut prev=0u32; for i in 0..3 {
            let d=records[i][c].wrapping_sub(prev).to_le_bytes(); prev=records[i][c];
            for plane in 0..4 {transformed[c*12+plane*3+i]=d[plane];}
        }}
        let compress=|raw:&[u8]|{let mut enc=DeflateEncoder::new(Vec::new(),Compression::best());enc.write_all(raw).unwrap();enc.finish().unwrap()};
        assert_eq!(decode_pool(&compress(&transformed),3,8,15).unwrap(),dense);
        assert_eq!(decode_pool(&compress(&dense),3,8,1).unwrap(),dense);
        assert!(decode_pool(&compress(&dense),1,8,1).is_err());
    }
    fn compress(raw: &[u8]) -> Vec<u8> {
        use flate2::{Compression,write::DeflateEncoder};
        use std::io::Write;
        let mut out = DeflateEncoder::new(Vec::new(), Compression::best());
        out.write_all(raw).unwrap(); out.finish().unwrap()
    }
    fn raw_pack() -> Vec<u8> {
        use std::io::Read;
        let bytes = include_bytes!("../../assets/animal-pack/animals.ccpack.deflate");
        let n = u32_at(bytes,0) as usize;
        let mut raw = Vec::new();
        flate2::read::DeflateDecoder::new(&bytes[4..]).read_to_end(&mut raw).unwrap();
        assert_eq!(raw.len(),n);
        assert_eq!(sha_hex(&raw),"ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f");
        raw
    }
    fn wire_section(bytes:&[u8], kind:u32) -> Section<'_> {
        let start=usize_at(bytes,20);
        let e=bytes[start..start+32*usize_at(bytes,16)].chunks_exact(32)
            .find(|e|u32_at(e,0)==kind).unwrap();
        let offset=usize_at(e,8); let length=usize_at(e,12);
        Section{count:usize_at(e,16),stride:usize_at(e,20),flags:u16_at(e,6),data:&bytes[offset..offset+length]}
    }
    fn eager_bytes(sec:&Section<'_>) -> Vec<u8> {
        if sec.flags==0 {sec.data.to_vec()}
        else {decode_pool(sec.data,sec.count,sec.stride,sec.flags).unwrap()}
    }

    #[test]
    fn v14_stream_official_all_pose_and_tail_bits_match_eager() {
        let raw=raw_pack();
        let new=Pack::parse(&raw).unwrap();
        let frames_sec=wire_section(&raw,0x10);
        let tails_sec=wire_section(&raw,0x11);
        let frames=eager_bytes(&frames_sec); let tails=eager_bytes(&tails_sec);
        assert_eq!((new.skins.len(),new.frames.len(),new.tails.len()),(15,18258,1685));
        let mut out_f=Sha256::new(); let mut out_t=Sha256::new();
        for (i,(new,old)) in new.frames.iter().zip(frames.chunks_exact(296)).enumerate() {
            let mut bits=[0u32;74];
            for (j,v) in new.pose.iter().chain([&new.board,&new.height,&new.fold]).enumerate() {
                bits[j]=v.to_bits();
                assert_eq!(bits[j],f32_at(old,j*4).to_bits(),"frame {i}, field {j}");
            }
            bits[73]=new.tail_index as u32;
            assert_eq!(bits[73],u32_at(old,292),"frame {i}, tail index");
            for v in bits {out_f.update(v.to_le_bytes());}
        }
        for (i,(new,old)) in new.tails.iter().zip(tails.chunks_exact(156)).enumerate() {
            for (j,v) in new.iter().enumerate() {
                assert_eq!(v.to_bits(),f32_at(old,j*4).to_bits(),"tail {i}, field {j}");
                out_t.update(v.to_bits().to_le_bytes());
            }
        }
        assert_eq!(out_f.finalize()[..],Sha256::digest(&frames)[..]);
        assert_eq!(out_t.finalize()[..],Sha256::digest(&tails)[..]);
        let frame_hash=sha_hex(&frames);let tail_hash=sha_hex(&tails);
        println!("STREAM_POOL_EXACT frames={} tails={} skins={} fields={} frame_flags={} tail_flags={} frame_raw_bytes={} tail_raw_bytes={} frame_sha256={} tail_sha256={} pack_sha256={}",
            new.frames.len(),new.tails.len(),new.skins.len(),new.frames.len()*74+new.tails.len()*39,
            frames_sec.flags,tails_sec.flags,frames.len(),tails.len(),frame_hash,tail_hash,new.sha256);
    }

    #[test]
    fn v14_stream_all_encodings_record_boundaries_and_wrapping() {
        for count in [0usize,1,3,341,8193] {
            let vals=(0..count).map(|i| [
                (i as u32).wrapping_mul(0x9e3779b9),
                if i%2==0 {0xffffffff} else {0},
                if i%3==0 {0x80000000} else {(i as u32).wrapping_mul(0x01010101)},
            ]).collect::<Vec<_>>();
            let dense=vals.iter().flat_map(|row|row.iter().flat_map(|v|v.to_le_bytes())).collect::<Vec<_>>();
            let mut planar=vec![0u8;dense.len()];
            for field in 0..3 {let mut prev=0u32;for (i,row) in vals.iter().enumerate() {
                let d=row[field].wrapping_sub(prev).to_le_bytes();prev=row[field];
                for k in 0..4 {planar[field*4*count+k*count+i]=d[k];}
            }}
            for (flag,stored) in [(0,dense.clone()),(1,compress(&dense)),(15,compress(&planar))] {
                let sec=Section{count,stride:12,flags:flag,data:&stored};
                let actual=typed_pool(&sec,[0u32;3],|r,j,bits|r[j]=bits).unwrap();
                assert_eq!(actual,vals,"flag {flag}, count {count}");
                assert_eq!(eager_bytes(&sec),dense);
            }
        }
    }

    #[test]
    fn v14_stream_rejects_truncated_excess_trailing_and_unbounded_pools() {
        let dense=vec![0x57u8;12*17];
        // For the malformed transport cases the planar/raw layout length is the same.
        let comp=compress(&dense);
        let mut trailing=comp.clone();trailing.push(0);
        let mut second=comp.clone();second.extend_from_slice(&compress(&[]));
        let mut bad_heads=comp.clone();bad_heads[0]=0xff;
        for flag in [1u16,15] {
            for (bytes,count) in [
                (&comp[..comp.len()-1],17usize),
                (&comp[..comp.len()/2],17),
                (&trailing[..],17),(&second[..],17),(&bad_heads[..],17),
                (&comp[..],16),(&comp[..],18),(&comp[..],0),(&[][..],17),
            ] {
                let sec=Section{count,stride:12,flags:flag,data:bytes};
                let new=typed_pool(&sec,[0u32;3],|r,j,bits|r[j]=bits);
                let old=decode_pool(bytes,count,12,flag);
                assert!(old.is_err(),"legacy accepted flag {flag}, length {}, count {count}",bytes.len());
                assert!(new.is_err(),"stream accepted flag {flag}, length {}, count {count}",bytes.len());
            }
            let sec=Section{count:MAX_POOL/12+1,stride:12,flags:flag,data:&comp};
            assert!(typed_pool(&sec,[0u32;3],|r,j,bits|r[j]=bits).is_err());
        }
    }

    #[test]
    fn v14_stream_pool_semantics_and_container_integrity_reject_corruption() {
        let mut frame=[0u8;296];
        frame[292..].copy_from_slice(&u32::MAX.to_le_bytes());
        let rows=|raw:&[u8]| -> Result<Vec<PackedFrame>> {
            decode_frames(&Section{count:1,stride:296,flags:0,data:raw},0)
        };
        assert!(rows(&frame).is_ok());
        frame[292..].copy_from_slice(&0u32.to_le_bytes());
        assert!(rows(&frame).unwrap_err().contains("bad_reference"));
        frame[292..].copy_from_slice(&u32::MAX.to_le_bytes());
        frame[..4].copy_from_slice(&f32::NAN.to_bits().to_le_bytes());
        assert!(rows(&frame).unwrap_err().contains("non_finite_number"));
        let mut tail=[0u8;156];tail[4..8].copy_from_slice(&f32::INFINITY.to_bits().to_le_bytes());
        assert!(decode_tails(&Section{count:1,stride:156,flags:0,data:&tail}).unwrap_err().contains("non_finite_number"));
        let raw=raw_pack();
        let toc=usize_at(&raw,20);
        let offset=toc..toc+32*usize_at(&raw,16);
        let pos=offset.clone().step_by(32).find(|&i|u32_at(&raw,i)==0x10).unwrap();
        let rehash=|b:&mut [u8]|{
            let mut h=Sha256::new();h.update(&b[..32]);h.update(&b[64..]);
            b[32..64].copy_from_slice(&h.finalize());
        };
        let mut changed=raw.clone();changed[usize_at(&raw,pos+8)]^=1;
        assert!(Pack::parse(&changed).unwrap_err().contains("hash_mismatch"));
        rehash(&mut changed);
        assert!(Pack::parse(&changed).unwrap_err().contains("section_crc_mismatch"));
        changed=raw.clone();changed[pos+6..pos+8].copy_from_slice(&7u16.to_le_bytes());
        rehash(&mut changed);
        assert!(Pack::parse(&changed).unwrap_err().contains("unsupported_section_flags"));
        changed=raw.clone();changed[pos+20..pos+24].copy_from_slice(&292u32.to_le_bytes());
        rehash(&mut changed);
        assert!(Pack::parse(&changed).unwrap_err().contains("invalid_section_stride"));
        changed=raw.clone();changed[pos+16..pos+20].copy_from_slice(&u32::MAX.to_le_bytes());
        rehash(&mut changed);
        assert!(Pack::parse(&changed).is_err());
    }

}
