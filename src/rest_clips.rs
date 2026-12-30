//! Pinned upstream data from libook/CatCursor-Windows bd5ee05 (MIT).
//! Reproducible translation of tools/rig/export_rest_clips.cjs output. See
//! tools/port_rest_data.py. These are numeric rig pose channels and optional
//! local tail vertices, never rendered pixels. Store the exact source's
//! binary32 constants, widen only when consumed by the f64 vector rig.
//! Read on demand from embedded immutable PE sections; no heap table copy.

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RestClip { pub kind:u8, pub dirs:u32, pub count:u32, pub duration:f64, pub looping:bool, pub first:u32 }
pub const FRAME_COUNT:usize=6787;
pub const TAIL_COUNT:usize=3051;
const CHUNK_ROWS:usize=512;
const FRAME_STRIDE:usize=74*4;
const TAIL_STRIDE:usize=39*4;
const FRAMES: [&[u8]; 14] = [
    include_bytes!("rest_data/frames_00.bin"),
    include_bytes!("rest_data/frames_01.bin"),
    include_bytes!("rest_data/frames_02.bin"),
    include_bytes!("rest_data/frames_03.bin"),
    include_bytes!("rest_data/frames_04.bin"),
    include_bytes!("rest_data/frames_05.bin"),
    include_bytes!("rest_data/frames_06.bin"),
    include_bytes!("rest_data/frames_07.bin"),
    include_bytes!("rest_data/frames_08.bin"),
    include_bytes!("rest_data/frames_09.bin"),
    include_bytes!("rest_data/frames_10.bin"),
    include_bytes!("rest_data/frames_11.bin"),
    include_bytes!("rest_data/frames_12.bin"),
    include_bytes!("rest_data/frames_13.bin"),
];
const TAILS: [&[u8]; 6] = [
    include_bytes!("rest_data/tails_00.bin"),
    include_bytes!("rest_data/tails_01.bin"),
    include_bytes!("rest_data/tails_02.bin"),
    include_bytes!("rest_data/tails_03.bin"),
    include_bytes!("rest_data/tails_04.bin"),
    include_bytes!("rest_data/tails_05.bin"),
];

// BEGIN GENERATED CLIP TABLES
pub const SHARED: [RestClip; 10] = [
    RestClip { kind: 18, dirs: 16, count: 1, duration: 1.0_f32 as f64, looping: true, first: 0 },
    RestClip { kind: 39, dirs: 8, count: 26, duration: 0.64_f32 as f64, looping: true, first: 16 },
    RestClip { kind: 40, dirs: 8, count: 64, duration: 2.2_f32 as f64, looping: false, first: 224 },
    RestClip { kind: 19, dirs: 16, count: 37, duration: 1.0_f32 as f64, looping: true, first: 736 },
    RestClip { kind: 20, dirs: 16, count: 16, duration: 1.0_f32 as f64, looping: true, first: 1328 },
    RestClip { kind: 21, dirs: 16, count: 16, duration: 1.0_f32 as f64, looping: true, first: 1584 },
    RestClip { kind: 22, dirs: 16, count: 12, duration: 1.0_f32 as f64, looping: true, first: 1840 },
    RestClip { kind: 23, dirs: 16, count: 16, duration: 1.0_f32 as f64, looping: true, first: 2032 },
    RestClip { kind: 24, dirs: 16, count: 20, duration: 1.0_f32 as f64, looping: true, first: 2288 },
    RestClip { kind: 25, dirs: 16, count: 20, duration: 1.0_f32 as f64, looping: true, first: 2608 },
];
pub const BLACK: [RestClip; 13] = [
    RestClip { kind: 26, dirs: 1, count: 96, duration: 2.1_f32 as f64, looping: false, first: 2928 },
    RestClip { kind: 27, dirs: 1, count: 16, duration: 0.45_f32 as f64, looping: false, first: 3024 },
    RestClip { kind: 28, dirs: 1, count: 85, duration: 15.0_f32 as f64, looping: true, first: 3040 },
    RestClip { kind: 29, dirs: 1, count: 32, duration: 1.45_f32 as f64, looping: false, first: 3125 },
    RestClip { kind: 30, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 3157 },
    RestClip { kind: 31, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 3176 },
    RestClip { kind: 32, dirs: 1, count: 27, duration: 1.1_f32 as f64, looping: false, first: 3195 },
    RestClip { kind: 33, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 3222 },
    RestClip { kind: 34, dirs: 1, count: 52, duration: 2.1_f32 as f64, looping: false, first: 3232 },
    RestClip { kind: 35, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 3284 },
    RestClip { kind: 36, dirs: 1, count: 76, duration: 1.5_f32 as f64, looping: false, first: 3294 },
    RestClip { kind: 37, dirs: 1, count: 76, duration: 1.5_f32 as f64, looping: false, first: 3370 },
    RestClip { kind: 38, dirs: 1, count: 48, duration: 2.7_f32 as f64, looping: false, first: 3446 },
];
pub const ORANGE: [RestClip; 13] = [
    RestClip { kind: 26, dirs: 1, count: 96, duration: 2.1_f32 as f64, looping: false, first: 3494 },
    RestClip { kind: 27, dirs: 1, count: 16, duration: 0.45_f32 as f64, looping: false, first: 3590 },
    RestClip { kind: 28, dirs: 1, count: 85, duration: 15.0_f32 as f64, looping: true, first: 3606 },
    RestClip { kind: 29, dirs: 1, count: 32, duration: 1.45_f32 as f64, looping: false, first: 3691 },
    RestClip { kind: 30, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 3723 },
    RestClip { kind: 31, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 3742 },
    RestClip { kind: 32, dirs: 1, count: 27, duration: 1.1_f32 as f64, looping: false, first: 3761 },
    RestClip { kind: 33, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 3788 },
    RestClip { kind: 34, dirs: 1, count: 52, duration: 2.1_f32 as f64, looping: false, first: 3798 },
    RestClip { kind: 35, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 3850 },
    RestClip { kind: 36, dirs: 1, count: 76, duration: 1.5_f32 as f64, looping: false, first: 3860 },
    RestClip { kind: 37, dirs: 1, count: 76, duration: 1.5_f32 as f64, looping: false, first: 3936 },
    RestClip { kind: 38, dirs: 1, count: 48, duration: 2.7_f32 as f64, looping: false, first: 4012 },
];
pub const SILVER: [RestClip; 28] = [
    RestClip { kind: 28, dirs: 1, count: 85, duration: 15.0_f32 as f64, looping: true, first: 4060 },
    RestClip { kind: 27, dirs: 1, count: 15, duration: 0.45_f32 as f64, looping: false, first: 4145 },
    RestClip { kind: 29, dirs: 1, count: 66, duration: 2.15_f32 as f64, looping: false, first: 4160 },
    RestClip { kind: 41, dirs: 1, count: 1, duration: 0.0_f32 as f64, looping: false, first: 4226 },
    RestClip { kind: 44, dirs: 1, count: 42, duration: 1.35_f32 as f64, looping: false, first: 4227 },
    RestClip { kind: 45, dirs: 1, count: 1, duration: 0.0_f32 as f64, looping: false, first: 4269 },
    RestClip { kind: 32, dirs: 1, count: 34, duration: 1.1_f32 as f64, looping: false, first: 4270 },
    RestClip { kind: 50, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 4304 },
    RestClip { kind: 53, dirs: 1, count: 79, duration: 2.6_f32 as f64, looping: false, first: 4314 },
    RestClip { kind: 51, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 4393 },
    RestClip { kind: 54, dirs: 1, count: 96, duration: 3.15_f32 as f64, looping: false, first: 4403 },
    RestClip { kind: 52, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 4499 },
    RestClip { kind: 55, dirs: 1, count: 99, duration: 3.25_f32 as f64, looping: false, first: 4509 },
    RestClip { kind: 46, dirs: 1, count: 21, duration: 0.68_f32 as f64, looping: false, first: 4608 },
    RestClip { kind: 47, dirs: 1, count: 20, duration: 0.64_f32 as f64, looping: false, first: 4629 },
    RestClip { kind: 48, dirs: 1, count: 24, duration: 0.78_f32 as f64, looping: false, first: 4649 },
    RestClip { kind: 56, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 4673 },
    RestClip { kind: 59, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 4706 },
    RestClip { kind: 62, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 4718 },
    RestClip { kind: 65, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 4755 },
    RestClip { kind: 57, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 4778 },
    RestClip { kind: 60, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 4811 },
    RestClip { kind: 63, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 4823 },
    RestClip { kind: 66, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 4860 },
    RestClip { kind: 58, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 4883 },
    RestClip { kind: 61, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 4916 },
    RestClip { kind: 64, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 4928 },
    RestClip { kind: 67, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 4965 },
];
pub const DEVON: [RestClip; 22] = [
    RestClip { kind: 28, dirs: 1, count: 85, duration: 15.0_f32 as f64, looping: true, first: 4988 },
    RestClip { kind: 27, dirs: 1, count: 14, duration: 0.42_f32 as f64, looping: false, first: 5073 },
    RestClip { kind: 29, dirs: 1, count: 84, duration: 2.78_f32 as f64, looping: false, first: 5087 },
    RestClip { kind: 41, dirs: 1, count: 1, duration: 0.0_f32 as f64, looping: false, first: 5171 },
    RestClip { kind: 42, dirs: 1, count: 103, duration: 3.4_f32 as f64, looping: false, first: 5172 },
    RestClip { kind: 43, dirs: 1, count: 103, duration: 3.4_f32 as f64, looping: false, first: 5275 },
    RestClip { kind: 32, dirs: 1, count: 34, duration: 1.1_f32 as f64, looping: false, first: 5378 },
    RestClip { kind: 46, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 5412 },
    RestClip { kind: 47, dirs: 1, count: 26, duration: 0.83_f32 as f64, looping: false, first: 5431 },
    RestClip { kind: 49, dirs: 1, count: 24, duration: 0.76_f32 as f64, looping: false, first: 5457 },
    RestClip { kind: 50, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 5481 },
    RestClip { kind: 53, dirs: 1, count: 91, duration: 3.0_f32 as f64, looping: false, first: 5491 },
    RestClip { kind: 56, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 5582 },
    RestClip { kind: 59, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 5615 },
    RestClip { kind: 62, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 5627 },
    RestClip { kind: 65, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 5664 },
    RestClip { kind: 51, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 5687 },
    RestClip { kind: 54, dirs: 1, count: 91, duration: 3.0_f32 as f64, looping: false, first: 5697 },
    RestClip { kind: 57, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 5788 },
    RestClip { kind: 60, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 5821 },
    RestClip { kind: 63, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 5833 },
    RestClip { kind: 66, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 5870 },
];
pub const LONGHAIR: [RestClip; 27] = [
    RestClip { kind: 28, dirs: 1, count: 85, duration: 15.0_f32 as f64, looping: true, first: 5893 },
    RestClip { kind: 27, dirs: 1, count: 15, duration: 0.48_f32 as f64, looping: false, first: 5978 },
    RestClip { kind: 29, dirs: 1, count: 58, duration: 1.9_f32 as f64, looping: false, first: 5993 },
    RestClip { kind: 41, dirs: 1, count: 1, duration: 0.0_f32 as f64, looping: false, first: 6051 },
    RestClip { kind: 42, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 6052 },
    RestClip { kind: 43, dirs: 1, count: 19, duration: 0.6_f32 as f64, looping: false, first: 6071 },
    RestClip { kind: 32, dirs: 1, count: 34, duration: 1.1_f32 as f64, looping: false, first: 6090 },
    RestClip { kind: 46, dirs: 1, count: 21, duration: 0.65_f32 as f64, looping: false, first: 6124 },
    RestClip { kind: 47, dirs: 1, count: 24, duration: 0.78_f32 as f64, looping: false, first: 6145 },
    RestClip { kind: 50, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 6169 },
    RestClip { kind: 53, dirs: 1, count: 91, duration: 3.0_f32 as f64, looping: false, first: 6179 },
    RestClip { kind: 56, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 6270 },
    RestClip { kind: 59, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 6303 },
    RestClip { kind: 62, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 6315 },
    RestClip { kind: 65, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 6352 },
    RestClip { kind: 51, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 6375 },
    RestClip { kind: 54, dirs: 1, count: 91, duration: 3.0_f32 as f64, looping: false, first: 6385 },
    RestClip { kind: 57, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 6476 },
    RestClip { kind: 60, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 6509 },
    RestClip { kind: 63, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 6521 },
    RestClip { kind: 66, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 6558 },
    RestClip { kind: 52, dirs: 1, count: 10, duration: 1.0_f32 as f64, looping: true, first: 6581 },
    RestClip { kind: 55, dirs: 1, count: 91, duration: 3.0_f32 as f64, looping: false, first: 6591 },
    RestClip { kind: 58, dirs: 1, count: 33, duration: 1.08_f32 as f64, looping: false, first: 6682 },
    RestClip { kind: 61, dirs: 1, count: 12, duration: 0.375_f32 as f64, looping: false, first: 6715 },
    RestClip { kind: 64, dirs: 1, count: 37, duration: 1.215_f32 as f64, looping: false, first: 6727 },
    RestClip { kind: 67, dirs: 1, count: 23, duration: 0.72_f32 as f64, looping: false, first: 6764 },
];

// END GENERATED CLIP TABLES

pub const SILVER_SLOW_FRONT_SECONDS:f64=1.56;
pub const SILVER_HOLD_SECONDS:f64=0.6;
pub const DEVON_BOARD_EXIT_X:f64=10.6949;
pub const DEVON_BOARD_EXIT_Y:f64=18.47;
pub const DEVON_BOARD_APPROACH:f64=0.315222;
pub const SILVER_CYCLE_COUNT:usize=3;
pub const DEVON_CYCLE_COUNT:usize=2;
pub const LONGHAIR_CYCLE_COUNT:usize=3;

/// Matches upstream restClipsFor (per-breed clips in original array order).
pub fn own_clips(coat:u8)->&'static [RestClip] {
    match coat { 0=>&BLACK, 1=>&ORANGE, 12=>&SILVER, 13=>&DEVON, 14=>&LONGHAIR, _=>&[] }
}
pub fn find_rest_clip(coat:u8, kind:u8)->Option<&'static RestClip>{
    if !super::supports_rest_cycle(coat) {return None;}
    own_clips(coat).iter().find(|c|c.kind==kind)
        .or_else(||SHARED.iter().find(|c|c.kind==kind))
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RestFrame {pub pose:[f64;70], pub board:f64, pub height:f64, pub fold:f64, pub tail:i32}
fn float_at(b:&[u8],at:usize)->f64 {f32::from_le_bytes(b[at..at+4].try_into().unwrap()) as f64}
pub fn rest_frame(c:&RestClip, local:u32)->Option<RestFrame>{
    if local>=c.count*c.dirs{return None;}
    let i=(c.first.checked_add(local)?)as usize;
    if i>=FRAME_COUNT{return None;}
    let data=FRAMES[i/CHUNK_ROWS]; let base=(i%CHUNK_ROWS)*FRAME_STRIDE;
    let pose=std::array::from_fn(|j|float_at(data,base+j*4));
    Some(RestFrame{pose,board:float_at(data,base+280),height:float_at(data,base+284),fold:float_at(data,base+288),tail:i32::from_le_bytes(data[base+292..base+296].try_into().unwrap())})
}
pub fn rest_tail(index:i32)->Option<[[f64;3];13]>{
    let i=usize::try_from(index).ok()?;
    if i>=TAIL_COUNT{return None;}
    let data=TAILS[i/CHUNK_ROWS]; let base=(i%CHUNK_ROWS)*TAIL_STRIDE;
    Some(std::array::from_fn(|j|std::array::from_fn(|k|float_at(data,base+(j*3+k)*4))))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn source_table_sizes_and_offsets(){
        assert_eq!(FRAMES.iter().map(|s|s.len()).sum::<usize>(),FRAME_COUNT*FRAME_STRIDE);
        assert_eq!(TAILS.iter().map(|s|s.len()).sum::<usize>(),TAIL_COUNT*TAIL_STRIDE);
        let mut n=0u32;
        for list in [&SHARED[..],&BLACK[..],&ORANGE[..],&SILVER[..],&DEVON[..],&LONGHAIR[..]]{
            let mut kinds=std::collections::HashSet::new();
            for c in list{
                assert_eq!(c.first,n);
                assert!(kinds.insert(c.kind));
                for local in 0..c.dirs*c.count{
                    let f=rest_frame(c,local).unwrap();
                    assert!(f.pose.iter().all(|v|v.is_finite()));
                    assert!([f.board,f.height,f.fold].iter().all(|v|v.is_finite()));
                    assert!(f.tail==-1 || (f.tail>=0 && f.tail<TAIL_COUNT as i32));
                    if f.tail>=0 {assert!(rest_tail(f.tail).is_some());}
                }
                assert!(rest_frame(c,c.dirs*c.count).is_none());
                n+=c.dirs*c.count;
            }
        }
        assert_eq!(n as usize,FRAME_COUNT);
    }
    #[test] fn source_spot_checks(){
        let f=rest_frame(&SHARED[0],0).unwrap();
        assert_eq!(f.pose[9],30.5882_f32 as f64);
        assert_eq!(f.pose[42],1.29154_f32 as f64);
        assert_eq!(f.tail,-1);
        assert_eq!(rest_tail(0).unwrap()[0],[14.476_f32 as f64,5.05573_f32 as f64,-14.476_f32 as f64]);
        assert_eq!(rest_frame(LONGHAIR.last().unwrap(),22).unwrap().pose[17],53.0866_f32 as f64);
        assert!(find_rest_clip(2,18).is_none());
        assert!(find_rest_clip(13,52).is_none());
        assert!(find_rest_clip(12,52).is_some());
    }
}
