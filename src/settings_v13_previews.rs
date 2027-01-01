//! Local native cursor-style previews for the v1.3 Win32 settings window.
//!
//! Artwork comes only from the immutable, approved cursor_theme_art module.
//! The window owns this object; neither opening nor selecting a preview touches
//! any system cursor, registry, CatPack, desktop renderer, or baked frame.
//! The existing settings pet thumbnail path remains the single pet renderer.
//!
//! Draw coordinates are physical pixels [left, top, right, bottom]. The caller
//! owns clipping, navigation, visibility, timers, and the Acrylic mask pass.

use crate::cursor_theme_art::{self, ANIMATION_FRAMES, ROLE_COUNT};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

const PREVIEW_DIP: u32 = 64;
const MIN_RASTER: usize = 16;
const MAX_RASTER: usize = 256;
const JIF_RATE: u128 = 8; // v1.2 shipped animation rate: 8/60 seconds/frame
const JIF_HZ: u128 = 60;
const NS_PER_SEC: u128 = 1_000_000_000;

/// Source raster is 64 physical pixels at 96 DPI, rendered directly for the
/// actual monitor. Extreme DPI is bounded by the art module's own size limit.
pub(crate) fn raster_size(dpi: u32) -> usize { raster_size_at(dpi, PREVIEW_DIP) }
fn raster_size_at(dpi: u32, dip: u32) -> usize {
    let dpi = if dpi == 0 { 96 } else { dpi };
    ((u64::from(dip) * u64::from(dpi) + 48) / 96)
        .clamp(MIN_RASTER as u64, MAX_RASTER as u64) as usize
}

fn is_animated(role: usize) -> bool { matches!(role, 2 | 3) }

/// Monotonic time, not accumulated timer ticks: a delayed UI message skips to
/// the correct frame instead of slowing down or restarting the animation.
fn animation_frame(elapsed: Duration) -> usize {
    ((elapsed.as_nanos() * JIF_HZ / (JIF_RATE * NS_PER_SEC))
        % ANIMATION_FRAMES as u128) as usize
}

/// Center the natural-size raster in the requested bounds, scaling only down
/// for a smaller cell. i64 arithmetic keeps malformed rectangles harmless.
fn fit_square(rect: [i32; 4], n: usize) -> Option<(i32, i32, i32)> {
    let [l, t, r, b] = rect.map(i64::from);
    let w = r.checked_sub(l)?;
    let h = b.checked_sub(t)?;
    if w <= 0 || h <= 0 { return None; }
    let side = w.min(h).min(i64::try_from(n).ok()?);
    if side <= 0 { return None; }
    Some((
        i32::try_from(l + (w - side) / 2).ok()?,
        i32::try_from(t + (h - side) / 2).ok()?,
        i32::try_from(side).ok()?,
    ))
}

/// The same alpha plane is used for the RGB/mask two-pass glass painter as
/// for the underlying artwork. White fur/highlights or white cursor ink
/// are not a color key. Every mask channel is the actual premultiplied alpha.
fn mask_pixel(pixel: u32) -> u32 { (pixel >> 24) * 0x01010101 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct View {
    grid: bool,
    dpi: u32,
    side: usize,
    role: usize,
}
impl View {
    fn animates(self) -> bool { self.grid && is_animated(self.role) }
}

struct Cache {
    view: Option<View>,
    epoch: Option<Instant>,
    frame: usize,
    // Window-local size option, never a persisted/system cursor size.
    // The original API's default 64-DIP source stays backwards compatible.
    preview_dip: u32,
    // Frame zero for each visible role; no unused images are pre-generated.
    static_images: [Option<Box<[u32]>>; ROLE_COUNT],
    // The selected role alone may have seven extra animated frames.
    animation: [Option<Box<[u32]>>; ANIMATION_FRAMES - 1],
    // At 32/48 DIPs the chosen role needs its own exact-size art, not a
    // downsampled 64-DIP bitmap. At equal raster size this array stays empty.
    selected_images: [Option<Box<[u32]>>; ANIMATION_FRAMES],
    #[cfg(windows)]
    dib: Option<native::Dib>,
    rasterizations: usize,
    #[cfg(windows)]
    dib_allocations: usize,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            view: None,
            epoch: None,
            frame: 0,
            preview_dip: PREVIEW_DIP,
            static_images: std::array::from_fn(|_| None),
            animation: std::array::from_fn(|_| None),
            selected_images: std::array::from_fn(|_| None),
            #[cfg(windows)]
            dib: None,
            rasterizations: 0,
            #[cfg(windows)]
            dib_allocations: 0,
        }
    }
}

impl Cache {
    fn drop_animation(&mut self) {
        for image in &mut self.animation { *image = None; }
        for image in &mut self.selected_images { *image = None; }
        self.epoch = None;
        self.frame = 0;
    }

    fn drop_images(&mut self) {
        for image in &mut self.static_images { *image = None; }
        self.drop_animation();
        #[cfg(windows)]
        { self.dib = None; }
    }

    fn clear(&mut self) {
        self.drop_images();
        self.view = None;
    }

    fn configure(&mut self, active: bool, grid: bool, dpi: u32, role: usize, now: Instant) -> bool {
        if !active {
            self.clear();
            return true;
        }
        if role >= ROLE_COUNT {
            self.clear();
            return false;
        }
        let dpi = if dpi==0 {96} else {dpi};
        let new = View { grid, dpi, side: raster_size(dpi), role };
        if self.view == Some(new) { return true; }
        // DPI change or either page visibility transition drops all pixel/GDI
        // storage. A selection on the same grid keeps its reusable static
        // images but releases all former selection's nonzero animation frames.
        match self.view {
            Some(old) if old.grid == new.grid && old.dpi == new.dpi && old.side == new.side && new.grid => {
                self.drop_animation();
            }
            _ => self.drop_images(),
        }
        self.view = Some(new);
        if new.animates() { self.epoch = Some(now); }
        true
    }

    fn set_preview_size(&mut self, dip: i32, now: Instant) -> bool {
        if !matches!(dip,32|48|64) { return false; }
        let dip=dip as u32;
        if dip==self.preview_dip { return true; }
        self.preview_dip=dip;
        // Retain only a visible fixed grid's reusable frame-zero rasters and
        // the one staging DIB. Discard every former selected-size frame.
        if self.view.is_some_and(|v|!v.grid) {
            for image in &mut self.static_images {*image=None;}
        }
        self.drop_animation();
        if self.view.is_some_and(View::animates) { self.epoch=Some(now); }
        true
    }

    fn selected_side(&self) -> Option<usize> {
        let view=self.view?;
        Some(raster_size_at(view.dpi,self.preview_dip))
    }

    fn tick_at(&mut self, now: Instant) -> bool {
        let Some(start) = self.epoch else { return false; };
        let next = animation_frame(now.saturating_duration_since(start));
        if next == self.frame { return false; }
        self.frame = next;
        true
    }

    fn frame_for(&self, role: usize, animated: bool) -> Option<(usize, usize)> {
        let view = self.view?;
        if role >= ROLE_COUNT || (!view.grid && (role != view.role || self.selected_side()!=Some(view.side))) {
            return None;
        }
        let step = if animated && view.animates() && role == view.role && self.selected_side()==Some(view.side) {
            self.frame
        } else { 0 };
        Some((view.side, step))
    }

    fn image_slot(&mut self, role: usize, frame: usize) -> &mut Option<Box<[u32]>> {
        if frame == 0 { &mut self.static_images[role] }
        else { &mut self.animation[frame - 1] }
    }

    fn prepare(&mut self, role: usize, animated: bool) -> Option<(usize, usize)> {
        let (side, frame) = self.frame_for(role, animated)?;
        let slot = self.image_slot(role, frame);
        if slot.is_none() {
            let count = side.checked_mul(side)?;
            let mut pixels = Vec::new();
            pixels.try_reserve_exact(count).ok()?;
            pixels.resize(count, 0);
            cursor_theme_art::rasterize(role, side as i32, frame, &mut pixels).ok()?;
            *slot = Some(pixels.into_boxed_slice());
            self.rasterizations = self.rasterizations.saturating_add(1);
        }
        Some((side, frame))
    }

    fn selected_frame_for(&self, animated: bool) -> Option<(usize, usize, usize)> {
        let view=self.view?;
        let side=self.selected_side()?;
        let frame=if animated && view.animates() {self.frame}else{0};
        Some((view.role,side,frame))
    }

    fn prepare_selected(&mut self, animated: bool) -> Option<(usize, usize, usize)> {
        let (role,side,frame)=self.selected_frame_for(animated)?;
        if self.view?.side==side {
            // The requested exact size matches the grid raster; reuse it,
            // including the optional seven nonzero animation frames.
            self.prepare(role,animated)?;
        } else if self.selected_images[frame].is_none() {
            let count=side.checked_mul(side)?;
            let mut pixels=Vec::new();
            pixels.try_reserve_exact(count).ok()?;
            pixels.resize(count,0);
            cursor_theme_art::rasterize(role,side as i32,frame,&mut pixels).ok()?;
            self.selected_images[frame]=Some(pixels.into_boxed_slice());
            self.rasterizations=self.rasterizations.saturating_add(1);
        }
        Some((role,side,frame))
    }

    fn stats(&self) -> PreviewStats {
        let images = self.static_images.iter().chain(self.animation.iter()).chain(self.selected_images.iter())
            .filter_map(Option::as_ref);
        let (image_count, pixel_bytes) = images.fold((0, 0), |(count, bytes), image| {
            (count + 1, bytes + image.len() * std::mem::size_of::<u32>())
        });
        PreviewStats {
            image_count,
            pixel_bytes,
            #[cfg(windows)]
            dib_bytes: self.dib.as_ref().map_or(0, |dib| dib.bytes()),
            #[cfg(not(windows))]
            dib_bytes: 0,
            rasterizations: self.rasterizations,
            #[cfg(windows)]
            dib_allocations: self.dib_allocations,
            #[cfg(not(windows))]
            dib_allocations: 0,
            animated: self.epoch.is_some(),
            frame: self.frame,
        }
    }

    #[cfg(windows)]
    unsafe fn paint(&mut self, dc: *mut std::ffi::c_void, role: usize,
                    animated: bool, mask: bool, rect: [i32; 4]) -> bool {
        if dc.is_null() { return false; }
        let Some((side, _)) = self.frame_for(role, animated) else { return false; };
        let Some((x, y, draw_side)) = fit_square(rect, side) else { return false; };
        let Some((side, frame)) = self.prepare(role, animated) else { return false; };
        if self.dib.is_none() {
            self.dib = native::Dib::new(side);
            if self.dib.is_some() {
                self.dib_allocations = self.dib_allocations.saturating_add(1);
            }
        }
        let Cache { static_images, animation, dib, .. } = self;
        let image = if frame == 0 { &static_images[role] } else { &animation[frame - 1] };
        let (Some(image), Some(dib)) = (image.as_deref(), dib.as_mut()) else { return false; };
        dib.blit(dc, x, y, draw_side, image, (role, frame, mask, side))
    }

    #[cfg(windows)]
    unsafe fn paint_selected(&mut self, dc:*mut std::ffi::c_void,
                             animated:bool,mask:bool,rect:[i32;4])->bool {
        if dc.is_null(){return false;}
        let Some((_,side,_))=self.selected_frame_for(animated) else {return false;};
        let Some((x,y,draw_side))=fit_square(rect,side) else {return false;};
        let Some((role,side,frame))=self.prepare_selected(animated) else {return false;};
        let Some(view)=self.view else {return false;};
        if self.dib.is_none() {
            // The source DIB stays grid-sized; a smaller selected raster
            // occupies its top-left subrectangle with the actual DIB stride.
            self.dib=native::Dib::new(view.side);
            if self.dib.is_some(){self.dib_allocations=self.dib_allocations.saturating_add(1);}
        }
        let Cache{static_images,animation,selected_images,dib,..}=self;
        let image=if side!=view.side {&selected_images[frame]}
            else if frame==0 {&static_images[role]}else{&animation[frame-1]};
        let (Some(image),Some(dib))=(image.as_deref(),dib.as_mut()) else {return false;};
        dib.blit(dc,x,y,draw_side,image,(role,frame,mask,side))
    }
}

/// Window-owned diagnostics. Byte counts include only retained preview raster
/// bodies and the single source DIB, rather than claiming process-wide memory.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PreviewStats {
    pub image_count: usize,
    pub pixel_bytes: usize,
    pub dib_bytes: usize,
    pub rasterizations: usize,
    pub dib_allocations: usize,
    pub animated: bool,
    pub frame: usize,
}

/// No window, cursor, or GDI resources exist at construction. The same object
/// can remain in a settings window state during its entire lifetime. Its
/// interior cache supports the existing owner-draw `&self` paint handlers.
/// Reentrant paints fail harmlessly instead of panicking on a RefCell borrow.
#[derive(Default)]
pub(crate) struct CursorPreviews {
    cache: RefCell<Cache>,
}
impl CursorPreviews {
    /// Configure current visibility and selection. A non-grid page may draw
    /// only the chosen static role in the sidebar; all grid/animation cache
    /// storage is released when leaving the grid. No raster is made here.
    /// Call active=false on hide/minimize/destroy, and on page transitions
    /// where the sidebar is not drawn.
    pub fn set_view(&self, active: bool, grid: bool, dpi: u32, selected_role: usize) -> bool {
        let Ok(mut cache) = self.cache.try_borrow_mut() else { return false; };
        cache.configure(active, grid, dpi, selected_role, Instant::now())
    }

    /// Change only the selected style-preview source raster DIP size; grid
    /// cards continue using their independent fixed 64-DIP real rasters.
    /// Invalid options do not alter selection or allocate resources.
    pub fn set_preview_size(&self, dip:i32)->bool {
        let Ok(mut cache)=self.cache.try_borrow_mut() else {return false;};
        cache.set_preview_size(dip,Instant::now())
    }

    /// True only when an animated role is selected on a visible cursor page.
    /// The UI owns its one local timer and must stop it whenever this is false.
    pub fn needs_animation(&self) -> bool {
        self.cache.try_borrow().is_ok_and(|cache| cache.epoch.is_some())
    }

    /// Call from the visible cursor page's local timer (about 134ms). It
    /// requests repaint only on a changed frame and does not allocate.
    pub fn tick(&self) -> bool {
        let Ok(mut cache) = self.cache.try_borrow_mut() else { return false; };
        cache.tick_at(Instant::now())
    }

    /// Release preview storage immediately. The destructor also releases
    /// any remaining GDI handles and pixel buffers.
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.try_borrow_mut() { cache.clear(); }
    }

    /// For isolated QA and window diagnostics, not a background sampler.
    pub fn stats(&self) -> PreviewStats {
        self.cache.try_borrow().map_or_else(|_| PreviewStats::default(), |cache| cache.stats())
    }

    /// Draw the approved theme artwork into a real native HDC. Returns false
    /// for invalid input, allocation/GDI failure, or hidden/not-allowed role.
    /// The caller may leave the icon region blank and keep accessible text.
    /// This is a style preview, NOT a claim that the system theme is enabled.
    ///
    /// Safety: dc must be a live HDC valid on this UI thread for the whole call.
    /// The owner must supply the appropriate paint clip and physical rectangle;
    /// mask must be true only during the existing opacity pass.
    #[cfg(windows)]
    pub unsafe fn paint(&self, dc: *mut std::ffi::c_void, role: usize,
                        animated: bool, mask: bool, rect: [i32; 4]) -> bool {
        let Ok(mut cache) = self.cache.try_borrow_mut() else { return false; };
        cache.paint(dc, role, animated, mask, rect)
    }

    /// Real selected 32/48/64-DIP style preview, sharing one exact-size frame
    /// cache between the sidebar and the detail panel. The artwork is generated
    /// at selected DIP x monitor DPI, so intentional <=32px art remains intact.
    /// Same HDC/physical-rectangle/mask safety contract as paint().
    #[cfg(windows)]
    pub unsafe fn paint_selected(&self, dc:*mut std::ffi::c_void,animated:bool,
                                 mask:bool,rect:[i32;4])->bool {
        let Ok(mut cache)=self.cache.try_borrow_mut() else {return false;};
        cache.paint_selected(dc,animated,mask,rect)
    }
}

#[cfg(windows)]
mod native {
    use super::{mask_pixel, MAX_RASTER, MIN_RASTER};
    use std::{ffi::c_void, ptr::null_mut};

    type H = *mut c_void;
    #[repr(C)]
    struct BitmapHeader {
        size: u32, width: i32, height: i32, planes: u16, bpp: u16,
        compression: u32, image_size: u32, xppm: i32, yppm: i32, used: u32, important: u32,
    }
    #[repr(C)]
    struct BitmapInfo { header: BitmapHeader, color: u32 }
    #[repr(C)]
    struct Blend { op: u8, flags: u8, alpha: u8, format: u8 }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(dc: H) -> H;
        fn DeleteDC(dc: H) -> i32;
        fn SelectObject(dc: H, object: H) -> H;
        fn DeleteObject(object: H) -> i32;
        fn CreateDIBSection(dc: H, info: *const BitmapInfo, usage: u32,
                            bits: *mut H, section: H, offset: u32) -> H;
        fn GdiFlush() -> i32;
    }
    #[link(name = "msimg32")]
    extern "system" {
        fn AlphaBlend(dst: H, x: i32, y: i32, w: i32, h: i32, src: H,
                      sx: i32, sy: i32, sw: i32, sh: i32, blend: Blend) -> i32;
    }

    /// One reusable top-down, 32bpp source DIB (not seventeen HBITMAPs).
    /// It is allocated on first paint and only recreated for a changed view.
    /// Pixels are explicitly flushed before CPU writes and after each blend.
    pub(super) struct Dib {
        dc: H,
        bitmap: H,
        previous: H,
        bits: *mut u32,
        side: usize,
        last: Option<(usize, usize, bool, usize)>,
    }

    impl Dib {
        pub(super) unsafe fn new(side: usize) -> Option<Self> {
            if !(MIN_RASTER..=MAX_RASTER).contains(&side) { return None; }
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() { return None; }
            let info = BitmapInfo { header: BitmapHeader {
                size: std::mem::size_of::<BitmapHeader>() as u32,
                width: side as i32, height: -(side as i32), planes: 1, bpp: 32,
                compression: 0, image_size: 0, xppm: 0, yppm: 0, used: 0, important: 0,
            }, color: 0 };
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                if !bitmap.is_null() { DeleteObject(bitmap); }
                DeleteDC(dc);
                return None;
            }
            let previous = SelectObject(dc, bitmap);
            if previous.is_null() || previous as isize == -1 {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return None;
            }
            Some(Self { dc, bitmap, previous, bits: bits.cast(), side, last: None })
        }
        pub(super) fn bytes(&self) -> usize { self.side * self.side * 4 }

        pub(super) unsafe fn blit(&mut self, dst: H, x: i32, y: i32, n: i32,
                                  image: &[u32], stamp: (usize, usize, bool, usize)) -> bool {
            let source_side=stamp.3;
            if dst.is_null() || n<=0 || !(MIN_RASTER..=self.side).contains(&source_side)
                || image.len()!=source_side*source_side {return false;}
            if self.last != Some(stamp) {
                self.last = None;
                if GdiFlush() == 0 { return false; }
                let pixels = std::slice::from_raw_parts_mut(self.bits, self.side*self.side);
                if source_side==self.side && !stamp.2 {
                    pixels.copy_from_slice(image);
                } else {
                    // A smaller source occupies only the top-left region.
                    // Copy rows using the actual DIB stride, not source stride.
                    for (row,src) in image.chunks_exact(source_side).enumerate() {
                        let start=row*self.side;
                        let dst=&mut pixels[start..start+source_side];
                        if stamp.2 {
                            for (p,source) in dst.iter_mut().zip(src) {*p=mask_pixel(*source);}
                        }else{dst.copy_from_slice(src);}
                    }
                }
                self.last = Some(stamp);
            }
            let ok = AlphaBlend(dst, x, y, n, n, self.dc, 0, 0,
                                source_side as i32, source_side as i32,
                                Blend { op: 0, flags: 0, alpha: 255, format: 1 }) != 0;
            let flushed = GdiFlush() != 0;
            if !ok || !flushed { self.last = None; }
            ok && flushed
        }

        // Same kind of real DIB is used as an isolated native test destination.
        #[cfg(test)]
        pub(super) fn dc(&self) -> H { self.dc }
        #[cfg(test)]
        pub(super) unsafe fn fill_for_test(&mut self, value: u32) {
            assert_ne!(GdiFlush(), 0);
            std::slice::from_raw_parts_mut(self.bits, self.side*self.side).fill(value);
            self.last = None;
        }
        #[cfg(test)]
        pub(super) unsafe fn bytes_for_test(&self) -> Vec<u32> {
            assert_ne!(GdiFlush(), 0);
            std::slice::from_raw_parts(self.bits, self.side*self.side).to_vec()
        }
    }
    impl Drop for Dib {
        fn drop(&mut self) { unsafe {
            GdiFlush();
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }}
    }

    #[cfg(test)]
    pub(super) fn process_gdi_count_for_test() -> u32 {
        #[link(name="kernel32")]
        extern "system" { fn GetCurrentProcess() -> H; }
        #[link(name="user32")]
        extern "system" { fn GetGuiResources(process:H, flags:u32) -> u32; }
        unsafe { GetGuiResources(GetCurrentProcess(), 0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DPIS: [u32; 5] = [96,120,144,168,192];
    fn reference(role: usize, side: usize, frame: usize) -> Vec<u32> {
        let mut out = vec![0; side*side];
        cursor_theme_art::rasterize(role, side as i32, frame, &mut out).unwrap();
        out
    }

    #[test]
    fn exact_jiffy_clock_skips_delays_and_wraps() {
        for i in 0..24u64 {
            let start = (i*8*1_000_000_000 + 59)/60;
            assert_eq!(animation_frame(Duration::from_nanos(start)), i as usize % 8);
            if i > 0 {
                assert_eq!(animation_frame(Duration::from_nanos(start-1)), (i as usize-1)%8);
            }
        }
        assert_eq!(animation_frame(Duration::from_secs(8)),4);
    }

    #[test]
    fn dpi_and_physical_rects_are_bounded() {
        assert_eq!(DPIS.map(raster_size),[64,80,96,112,128]);
        assert_eq!(raster_size(0),64);
        assert_eq!(raster_size(1),16);
        assert_eq!(raster_size(u32::MAX),256);
        assert_eq!(fit_square([5,10,105,90],64),Some((23,18,64)));
        assert_eq!(fit_square([5,10,45,34],64),Some((13,10,24)));
        assert_eq!(fit_square([4,0,4,16],64),None);
        assert_eq!(fit_square([10,10,0,0],64),None);
        assert_eq!(fit_square([i32::MIN,i32::MIN,i32::MAX,i32::MAX],256),Some((-129,-129,256)));
        for a in [0,1,17,127,254,255] {
            assert_eq!(mask_pixel((a<<24)|0x00010203),a*0x01010101);
        }
    }

    #[test]
    fn lazy_visibility_and_selection_release_all_unused_images() {
        let now=Instant::now();
        let previews=CursorPreviews::default();
        assert_eq!(previews.stats(),PreviewStats::default());
        assert!(previews.set_view(true,false,96,0));
        assert_eq!(previews.stats().image_count,0);
        assert!(!previews.needs_animation());
        let mut c=previews.cache.borrow_mut();
        assert_eq!(c.prepare(1,false),None);
        assert_eq!(c.prepare(0,false),Some((64,0)));
        assert_eq!(c.prepare(0,false),Some((64,0)));
        assert_eq!(c.stats().rasterizations,1);
        assert_eq!(c.stats().pixel_bytes,64*64*4);
        assert!(c.configure(true,true,192,2,now));
        assert_eq!(c.stats().image_count,0);
        for role in 0..ROLE_COUNT { assert_eq!(c.prepare(role,false),Some((128,0))); }
        assert_eq!(c.stats().image_count,17);
        for frame in 1..ANIMATION_FRAMES {
            let ns=((frame as u64)*8*1_000_000_000+59)/60;
            assert!(c.tick_at(now+Duration::from_nanos(ns)));
            assert_eq!(c.prepare(2,true),Some((128,frame)));
            assert_eq!(c.prepare(3,true),Some((128,0)), "unselected card must stay static");
        }
        assert_eq!(c.stats().image_count,24);
        assert_eq!(c.stats().pixel_bytes,24*128*128*4);
        assert!(!c.tick_at(now+Duration::from_nanos((7*8*1_000_000_000+59)/60)));
        assert!(c.configure(true,true,192,3,now));
        assert_eq!(c.stats().image_count,17);
        assert_eq!(c.stats().frame,0);
        assert!(c.configure(true,false,192,3,now));
        assert_eq!(c.stats().image_count,0);
        assert_eq!(c.prepare(3,true),Some((128,0)));
        assert_eq!(c.stats().image_count,1);
        assert!(!c.stats().animated);
        assert!(!c.tick_at(now+Duration::from_secs(1)));
        assert_eq!(c.prepare(2,true),None);
        drop(c);
        previews.clear();
        assert_eq!(previews.stats().pixel_bytes,0);
        assert_eq!(previews.stats().dib_bytes,0);
        assert!(!previews.needs_animation());
        assert!(!previews.tick());
        assert!(!previews.set_view(true,true,96,ROLE_COUNT));
        assert_eq!(previews.stats().image_count,0);
    }

    #[test]
    fn cached_frames_are_the_approved_pixels() {
        let mut c=Cache::default();
        let now=Instant::now();
        for dpi in DPIS {
            let side=raster_size(dpi);
            assert!(c.configure(true,true,dpi,0,now));
            for role in 0..ROLE_COUNT {
                assert_eq!(c.prepare(role,false),Some((side,0)));
                assert_eq!(c.static_images[role].as_deref().unwrap(),reference(role,side,0));
            }
            for role in [2,3] {
                assert!(c.configure(true,true,dpi,role,now));
                for frame in 1..ANIMATION_FRAMES {
                    let ns=((frame as u64)*8*1_000_000_000+59)/60;
                    c.tick_at(now+Duration::from_nanos(ns));
                    assert_eq!(c.prepare(role,true),Some((side,frame)));
                    assert_eq!(c.animation[frame-1].as_deref().unwrap(),reference(role,side,frame));
                }
            }
            c.clear();
        }
    }

    #[test]
    fn selected_size_is_a_real_art_raster_and_caches_only_current_selection() {
        let mut c=Cache::default();
        let now=Instant::now();
        let mut samples=0;
        for dpi in DPIS {
            assert!(c.configure(true,true,dpi,0,now));
            let grid_side=raster_size(dpi);
            assert_eq!(c.prepare(0,false),Some((grid_side,0)));
            for dip in [32,48,64] {
                assert!(c.set_preview_size(dip,now));
                assert_eq!(c.selected_images.iter().filter(|p|p.is_some()).count(),0);
                for role in 0..ROLE_COUNT {
                    assert!(c.configure(true,true,dpi,role,now));
                    let side=raster_size_at(dpi,dip as u32);
                    assert_eq!(c.prepare_selected(false),Some((role,side,0)));
                    let actual=if side==grid_side{c.static_images[role].as_deref()}else{c.selected_images[0].as_deref()};
                    assert_eq!(actual.unwrap(),reference(role,side,0),"role {role} DPI {dpi} choice {dip}");
                    samples+=1;
                }
            }
            assert!(!c.set_preview_size(17,now));
            assert_eq!(c.preview_dip,64);
            assert!(c.set_preview_size(32,now));
            assert!(c.configure(true,true,dpi,2,now));
            let side=raster_size_at(dpi,32);
            for frame in 0..ANIMATION_FRAMES {
                let ns=((frame as u64)*8*1_000_000_000+59)/60;
                c.tick_at(now+Duration::from_nanos(ns));
                assert_eq!(c.prepare_selected(true),Some((2,side,frame)));
                assert_eq!(c.selected_images[frame].as_deref().unwrap(),reference(2,side,frame));
            }
            assert_eq!(c.selected_images.iter().filter(|p|p.is_some()).count(),8);
            assert!(c.animation.iter().all(Option::is_none),"only selected-size animated storage");
            assert!(c.set_preview_size(48,now));
            assert!(c.selected_images.iter().all(Option::is_none));
            assert_eq!(c.prepare_selected(true),Some((2,raster_size_at(dpi,48),0)));
            assert!(c.configure(true,false,dpi,2,now));
            assert_eq!(c.stats().image_count,0);
            assert_eq!(c.prepare_selected(true),Some((2,raster_size_at(dpi,48),0)));
            assert_eq!(c.stats().image_count,1);
            assert!(!c.stats().animated);
            assert!(c.prepare(2,false).is_none(),"no second sidebar cache");
            c.clear();
            assert_eq!(c.stats().pixel_bytes,0);
        }
        assert_eq!(samples,255);
    }

    #[cfg(windows)]
    #[test]
    fn native_selected_sizes_use_exact_art_and_one_shared_staging_dib() {
        let p=CursorPreviews::default();
        let mut samples=0;
        for dpi in DPIS {
            let grid_side=raster_size(dpi);
            assert!(p.set_view(true,true,dpi,0));
            let before=p.stats().dib_allocations;
            let grid_dst=unsafe{native::Dib::new(grid_side).unwrap()};
            unsafe{
                assert!(p.paint(grid_dst.dc(),0,false,false,[0,0,grid_side as i32,grid_side as i32]));
            }
            assert_eq!(p.stats().dib_allocations,before+1);
            for dip in [32,48,64] {
                assert!(p.set_preview_size(dip));
                let side=raster_size_at(dpi,dip as u32);
                let rect=[0,0,side as i32,side as i32];
                let mut dest=unsafe{native::Dib::new(side).unwrap()};
                for role in [0,8,9,10,14,2,3] {
                    assert!(p.set_view(true,true,dpi,role));
                    let start=p.cache.borrow().epoch.unwrap_or_else(Instant::now);
                    let count=if is_animated(role){ANIMATION_FRAMES}else{1};
                    for frame in 0..count {
                        if is_animated(role) {
                            let ns=((frame as u64)*8*1_000_000_000+59)/60;
                            p.cache.borrow_mut().tick_at(start+Duration::from_nanos(ns));
                        }
                        let approved=reference(role,side,frame);
                        unsafe {
                            dest.fill_for_test(0);
                            assert!(p.paint_selected(dest.dc(),true,false,rect));
                            assert_eq!(dest.bytes_for_test(),approved,"selected {role} {dip} DIP @ {dpi} frame {frame}");
                            dest.fill_for_test(0);
                            assert!(p.paint_selected(dest.dc(),true,true,rect));
                            assert_eq!(dest.bytes_for_test(),approved.iter().copied().map(mask_pixel).collect::<Vec<_>>());
                        }
                        assert_eq!(p.stats().dib_allocations,before+1,"no second staging DIB");
                        assert_eq!(p.stats().dib_bytes,grid_side*grid_side*4);
                        samples+=1;
                    }
                }
            }
            p.clear();
            assert_eq!(p.stats().pixel_bytes,0);
            assert_eq!(p.stats().dib_bytes,0);
        }
        assert_eq!(samples,315);
        println!("v1.3 preview: {samples} selected exact-size GDI BGRA and {samples} alpha masks; 32/48/64 DIP at all five DPI, single source DIB");
    }

    #[cfg(windows)]
    #[test]
    fn native_gdi_draws_exact_approved_frames_and_true_alpha_masks() {
        let p=CursorPreviews::default();
        let mut samples=0;
        for dpi in DPIS {
            let side=raster_size(dpi);
            let rect=[0,0,side as i32,side as i32];
            let mut dst=unsafe { native::Dib::new(side).expect("native test DIB") };
            let now=Instant::now();
            assert!(p.set_view(true,true,dpi,0));
            let mut check=|role:usize, frame:usize, animated:bool| {
                let approved=reference(role,side,frame);
                unsafe {
                    dst.fill_for_test(0);
                    assert!(p.paint(dst.dc(),role,animated,false,rect));
                    assert_eq!(dst.bytes_for_test(),approved,"RGB role {role} dpi {dpi} frame {frame}");
                    dst.fill_for_test(0);
                    assert!(p.paint(dst.dc(),role,animated,true,rect));
                    assert_eq!(dst.bytes_for_test(),approved.iter().copied().map(mask_pixel).collect::<Vec<_>>(),
                        "mask role {role} dpi {dpi} frame {frame}");
                }
                samples+=1;
            };
            for role in 0..ROLE_COUNT { check(role,0,false); }
            for role in [2,3] {
                assert!(p.cache.borrow_mut().configure(true,true,dpi,role,now));
                for frame in 1..ANIMATION_FRAMES {
                    let ns=((frame as u64)*8*1_000_000_000+59)/60;
                    p.cache.borrow_mut().tick_at(now+Duration::from_nanos(ns));
                    check(role,frame,true);
                }
            }
            assert_eq!(p.stats().dib_bytes,side*side*4);
            assert_eq!(p.stats().image_count,24);
            assert_eq!(p.stats().pixel_bytes,24*side*side*4);
            p.clear();
            assert_eq!(p.stats().dib_bytes,0);
            assert_eq!(p.stats().pixel_bytes,0);
        }
        assert_eq!(samples,155);
        println!("v1.3 preview: {samples} native GDI BGRA images and {samples} true-alpha masks exact, 100/125/150/175/200% DPI");
    }

    #[cfg(windows)]
    #[test]
    fn native_preview_composites_on_light_dark_and_high_contrast() {
        let p=CursorPreviews::default();assert!(p.set_view(true,true,96,0));
        let mut dst=unsafe { native::Dib::new(64).unwrap() };
        for role in [0,1,2,3,4,5,6,8,14,15,16] {
            let source=reference(role,64,0);
            for bg in [0xfff7f8fa,0xff1c1f26,0xff000000,0xffffffff] {
                unsafe {
                    dst.fill_for_test(bg);
                    assert!(p.paint(dst.dc(),role,false,false,[0,0,64,64]));
                    let actual=dst.bytes_for_test();
                    for (&s,&v) in source.iter().zip(&actual) {
                        let a=s>>24;
                        if a==0 { assert_eq!(v,bg); }
                        else if a==255 { assert_eq!(v,s); }
                        else {
                            // This tolerance applies to Windows opaque compositing
                            // arithmetic only; raw artwork and masks are exact above.
                            for k in [0,8,16] {
                                let expected=((s>>k)&255)+(((bg>>k)&255)*(255-a)+127)/255;
                                let got=(v>>k)&255;
                                assert!((got as i32-expected.min(255) as i32).abs()<=1);
                            }
                            assert_eq!(v>>24,255);
                        }
                    }
                }
            }
        }
        p.clear();
        println!("v1.3 preview: original artwork composed on light, dark, black and white native DIBs");
    }

    #[cfg(windows)]
    #[test]
    fn native_one_staging_dib_is_reused_and_released() {
        let p=CursorPreviews::default();
        let dst=unsafe { native::Dib::new(64).unwrap() };
        let before=native::process_gdi_count_for_test();
        for _ in 0..12 {
            assert!(p.set_view(true,true,96,0));
            for r in 0..ROLE_COUNT {
                unsafe { assert!(p.paint(dst.dc(),r,false,false,[0,0,64,64])); }
            }
            assert_eq!(p.stats().dib_bytes,64*64*4);
            p.clear();
            assert_eq!(p.stats().dib_bytes,0);
            assert_eq!(p.stats().pixel_bytes,0);
        }
        assert_eq!(p.stats().dib_allocations,12,"one DIB per visible lifecycle");
        let after=native::process_gdi_count_for_test();
        // This diagnostic is printed rather than asserted for arbitrary
        // parallel cargo tests. Isolated native proof runs are single-threaded.
        println!("v1.3 preview: 12 lifecycles, 12 source DIB allocations, GetGuiResources GDI before={before} after={after}");
    }
}
