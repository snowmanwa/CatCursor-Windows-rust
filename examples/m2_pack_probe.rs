//! Read-only cross-check probe for the independently implemented CCPACK reader.
#![allow(dead_code)]
#[path = "../src/m2/pack.rs"]
mod pack;
use pack::Pack;
use serde_json::json;
use sha2::{Digest, Sha256};

fn main() {
    let mut results=Vec::new();
    for path in std::env::args().skip(1) {
        let result = std::fs::read(&path)
            .map_err(|e|e.to_string())
            .and_then(|bytes|Pack::parse(&bytes));
        let row=match result {
            Err(error)=>json!({"path":path,"ok":false,"error":error}),
            Ok(p)=>{
                let mut frame_hash=Sha256::new();
                for f in &p.frames {
                    for v in f.pose.into_iter().chain([f.board,f.height,f.fold]) {
                        frame_hash.update((v as f32).to_le_bytes());
                    }
                    frame_hash.update(f.tail_index.to_le_bytes());
                }
                let mut tail_hash=Sha256::new();
                for tail in &p.tails {
                    for &v in tail {tail_hash.update((v as f32).to_le_bytes());}
                }
                json!({"path":path,"ok":true,"bytes":p.byte_size,"sha256":p.sha256,
                    "minor":p.minor,
                    "skins":p.skins.len(),"clips":p.clips.len(),"contracts":p.contracts.len(),
                    "frames":p.frames.len(),"tails":p.tails.len(),
                    "hooks":p.hooks.len(),"capabilities":p.capabilities.len(),
                    "eventSlots":p.event_slots.len(),"eventCandidates":p.event_candidates.len(),
                    "frameSha256":format!("{:x}",frame_hash.finalize()),
                    "tailSha256":format!("{:x}",tail_hash.finalize()),
                    "warnings":p.warnings})
            }
        };
        results.push(row);
    }
    println!("{}",serde_json::to_string_pretty(&results).expect("probe report"));
}
