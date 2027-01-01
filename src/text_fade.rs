//! Optional presentation-only text-area dimming.
//!
//! No text, titles, window contents, keyboard state, accessibility trees,
//! pixel screenshots or cursor writes are accessed. The Win32 adapter only
//! compares the current visible cursor's handle with the public I-beam role.
//! Unknown/custom cursors are deliberately not guessed to be text.
//!
//! The factor is separate from persisted user opacity and all render/cache
//! identities. The owner samples again at requested deadlines; this module
//! creates no timer, thread, window, or animation command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CursorTextRole {
    Text,
    // Opt-in local IME candidate geometry overlaps the displayed pet.
    CandidateOverlap,
    Other,
    Unavailable,
}

const FULL: u8 = 255;
const DIM: u8 = 82; // approximately 32% of the user's chosen presentation alpha.
const CANDIDATE_DIM: u8 = 30; // approximately 12%, without changing configured opacity.
impl CursorTextRole {
    fn target(self)->u8 { match self {Self::Text=>DIM,Self::CandidateOverlap=>CANDIDATE_DIM,_=>FULL} }
}
const ENTER_DWELL: f64 = 0.075;
const LEAVE_DWELL: f64 = 0.170;
const DIM_TIME: f64 = 0.200;
const RESTORE_TIME: f64 = 0.240;
const MAX_CONFIRM_GAP: f64 = 0.220;
const TRANSITION_INTERVAL: f64 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug)]
struct Ramp {
    start: f64,
    duration: f64,
    from: f64,
    to: f64,
}
impl Ramp {
    fn until(self) -> f64 {
        self.start + self.duration
    }

    fn at(self, now: f64) -> f64 {
        let u = ((now - self.start) / self.duration).clamp(0.0, 1.0);
        // Finite, time-based smoothstep; the endpoints remain exact even if
        // a maintenance wake misses several nominal interpolation samples.
        self.from + (self.to - self.from) * (u * u * (3.0 - 2.0 * u))
    }
}

#[derive(Debug)]
pub(crate) struct TextFade {
    candidate: Option<CursorTextRole>,
    candidate_since: f64,
    last_sample: Option<f64>,
    target: u8,
    value: f64,
    quantized: u8,
    ramp: Option<Ramp>,
}
impl Default for TextFade {
    fn default() -> Self {
        Self {
            candidate: None,
            candidate_since: 0.0,
            last_sample: None,
            target: FULL,
            value: f64::from(FULL),
            quantized: FULL,
            ramp: None,
        }
    }
}
impl TextFade {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn factor_byte(&self) -> u8 {
        self.quantized
    }

    /// Apply to the ORIGINAL alpha, including alpha below the settings range.
    /// Never modify persisted opacity or multiply an already-dimmed alpha.
    pub(crate) fn alpha(&self, base: u8) -> u8 {
        ((u16::from(base) * u16::from(self.quantized) + 127) / 255) as u8
    }

    fn advance(&mut self, now: f64) {
        if let Some(ramp) = self.ramp {
            self.value = ramp.at(now);
            if now >= ramp.until() {
                self.value = ramp.to;
                self.ramp = None;
            }
        }
        self.quantized = self.value.round().clamp(0.0, 255.0) as u8;
    }

    fn dwell(dim: bool) -> f64 {
        if dim { ENTER_DWELL } else { LEAVE_DWELL }
    }

    /// Consume a FRESH observed role, at monotonic seconds. Return true only
    /// when the quantized factor changes, so the host can reuse its DIB.
    ///
    /// Unavailable (including inaccessible/hidden/suppressed input cursors)
    /// and disabled settings immediately clear stale state. A first text
    /// observation does not start a transition; a second same-role sample must
    /// confirm the dwell. A long observation gap cannot establish continuity.
    pub(crate) fn update(&mut self, enabled: bool, role: CursorTextRole, now: f64) -> bool {
        let before = self.quantized;
        if !enabled
            || role == CursorTextRole::Unavailable
            || !now.is_finite()
            || self.last_sample.is_some_and(|last| now < last)
        {
            self.reset();
            return before != FULL;
        }

        let wanted = role.target();
        let wants_dim = wanted < self.target;
        let missing_confirmation = wanted != self.target
            && self.last_sample.is_some_and(|last| now - last > MAX_CONFIRM_GAP);
        if self.candidate != Some(role) || self.last_sample.is_none() || missing_confirmation {
            self.candidate = Some(role);
            self.candidate_since = now;
        }

        if wanted != self.target {
            let confirm = self.candidate_since + Self::dwell(wants_dim);
            if now >= confirm {
                // Anchor the transition at the confirmed deadline rather than
                // the frame cadence. Reversals start at the previous ramp's
                // actual value, not at a canned endpoint.
                let start = confirm.max(self.last_sample.unwrap_or(now)).min(now);
                self.advance(start);
                let target = f64::from(wanted);
                self.target = wanted;
                self.ramp = if (self.value - target).abs() <= f64::EPSILON {
                    None
                } else {
                    Some(Ramp {
                        start,
                        duration: if wants_dim { DIM_TIME } else { RESTORE_TIME },
                        from: self.value,
                        to: target,
                    })
                };
                if self.ramp.is_none() {
                    self.value = target;
                }
            }
        }
        self.advance(now);
        self.last_sample = Some(now);
        before != self.quantized
    }

    /// Absolute monotonic deadline for a fresh role observation during an
    /// unfinished confirmation or a presentation ramp. No stable-state
    /// polling is requested. The owner can fold this into its existing
    /// scheduler and ordinary maintenance; no new high-resolution wait is
    /// needed for a motionless pet.
    pub(crate) fn next_deadline(&self, now: f64) -> Option<f64> {
        if !now.is_finite() || self.last_sample.is_none() {
            return None;
        }
        let confirm = self.candidate.and_then(|role| {
            let wanted = role.target();
            (wanted != self.target).then_some(self.candidate_since + Self::dwell(wanted < self.target))
        });
        let ramp = self.ramp.map(|ramp| (now + TRANSITION_INTERVAL).min(ramp.until()));
        match (confirm, ramp) {
            (Some(a), Some(b)) => Some(a.min(b).max(now)),
            (Some(a), None) | (None, Some(a)) => Some(a.max(now)),
            (None, None) => None,
        }
    }
}

// Separately test the Win32 visibility policy with fixtures. Unknown or
// unavailable roles must never be classified as a standard text caret.
#[cfg(any(windows, test))]
fn classify_cursor(read_ok: bool, flags: u32, non_null: bool, matches_ibeam: bool) -> CursorTextRole {
    const SHOWING: u32 = 1;
    const SUPPRESSED: u32 = 2;
    if !read_ok || !non_null || flags & SHOWING == 0 || flags & SUPPRESSED != 0 {
        CursorTextRole::Unavailable
    } else if matches_ibeam {
        CursorTextRole::Text
    } else {
        CursorTextRole::Other
    }
}

#[cfg(windows)]
pub(crate) fn sample_cursor_role() -> CursorTextRole {
    use std::{ffi::c_void, mem::size_of, ptr::null_mut};
    type Handle = *mut c_void;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct CursorInfo {
        size: u32,
        flags: u32,
        handle: Handle,
        position: Point,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetCursorInfo(info: *mut CursorInfo) -> i32;
        fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    }

    // The public system role may be reloaded by Windows or by an explicitly
    // enabled adaptive pointer. Do not cache its handle indefinitely, inspect
    // its pixels, or infer a role from window names. An application-specific
    // caret, custom pointer, or inaccessible desktop remains unclassified.
    let mut info = CursorInfo {
        size: size_of::<CursorInfo>() as u32,
        flags: 0,
        handle: null_mut(),
        position: Point { x: 0, y: 0 },
    };
    let ok = unsafe { GetCursorInfo(&mut info) != 0 };
    if classify_cursor(ok, info.flags, !info.handle.is_null(), false)
        == CursorTextRole::Unavailable
    {
        return CursorTextRole::Unavailable;
    }
    let beam = unsafe { LoadCursorW(null_mut(), 32513usize as *const u16) };
    classify_cursor(ok, info.flags, true, !beam.is_null() && beam == info.handle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use CursorTextRole::*;

    fn drive(f: &mut TextFade, role: CursorTextRole, from: f64, to: f64, hz: u32) {
        let steps = ((to - from) * f64::from(hz)).round() as usize;
        for i in 0..=steps {
            let t = from + (to - from) * i as f64 / steps.max(1) as f64;
            f.update(true, role, t);
        }
    }

    #[test]
    fn off_is_exact_identity_and_no_deadlines() {
        let mut f = TextFade::default();
        for role in [Text, Other, Unavailable] {
            assert!(!f.update(false, role, 10.0));
            assert_eq!(f.factor_byte(), 255);
            for base in 0..=255 {
                assert_eq!(f.alpha(base), base);
            }
            assert_eq!(f.next_deadline(10.0), None);
        }
    }

    #[test]
    fn candidate_overlap_ramps_to_twelve_percent_and_restores_standard_text() {
        let mut f=TextFade::default();
        drive(&mut f,Text,0.,0.5,120);
        assert_eq!(f.factor_byte(),DIM);
        drive(&mut f,CandidateOverlap,0.5,1.,120);
        assert_eq!(f.factor_byte(),CANDIDATE_DIM);
        assert_eq!(f.alpha(255),30);
        drive(&mut f,Text,1.,1.6,120);
        assert_eq!(f.factor_byte(),DIM);
        drive(&mut f,Other,1.6,2.2,120);
        assert_eq!(f.factor_byte(),FULL);
        assert_eq!(f.next_deadline(2.2),None);
    }

    #[test]
    fn single_sample_or_quick_pass_does_not_dim() {
        let mut f = TextFade::default();
        assert!(!f.update(true, Text, 0.0));
        assert_eq!(f.next_deadline(0.0), Some(ENTER_DWELL));
        assert!(!f.update(true, Other, 0.050));
        assert_eq!(f.next_deadline(0.050), None);
        assert_eq!(f.factor_byte(), FULL);
        // Two samples separated by a stalled/non-observed interval do not
        // establish an uninterrupted text role.
        f.update(true, Text, 1.0);
        f.update(true, Text, 2.0);
        assert_eq!(f.factor_byte(), FULL);
        assert!((f.next_deadline(2.0).unwrap() - (2.0 + ENTER_DWELL)).abs() < 1e-10);
    }

    #[test]
    fn sustained_text_is_monotone_and_restores_exactly() {
        let mut f = TextFade::default();
        let mut last = FULL;
        for i in 0..=60 {
            let t = f64::from(i) / 120.0;
            f.update(true, Text, t);
            assert!(f.factor_byte() <= last);
            last = f.factor_byte();
        }
        assert_eq!(last, DIM);
        assert_eq!(f.next_deadline(0.5), None);
        assert_eq!(f.alpha(255), DIM);
        assert_eq!(f.alpha(26), 8); // user 10% opacity * automatic 32%.
        f.update(true, Other, 0.5);
        let mut last = DIM;
        for i in 0..=60 {
            let t = 0.5 + f64::from(i) / 120.0;
            f.update(true, Other, t);
            assert!(f.factor_byte() >= last);
            last = f.factor_byte();
        }
        assert_eq!(last, FULL);
        assert_eq!(f.next_deadline(1.0), None);
    }

    #[test]
    fn brief_inline_non_text_role_does_not_flash() {
        let mut f = TextFade::default();
        drive(&mut f, Text, 0.0, 0.5, 60);
        assert_eq!(f.factor_byte(), DIM);
        drive(&mut f, Other, 0.5, 0.6, 60);
        assert_eq!(f.factor_byte(), DIM);
        drive(&mut f, Text, 0.6, 0.8, 60);
        assert_eq!(f.factor_byte(), DIM);
        assert_eq!(f.next_deadline(0.8), None);
    }

    #[test]
    fn reversal_retargets_current_level_without_jumping() {
        let mut f = TextFade::default();
        drive(&mut f, Text, 0.0, 0.6, 120);
        drive(&mut f, Other, 0.6, 0.85, 120);
        let mid = f.factor_byte();
        assert!(DIM < mid && mid < FULL);
        f.update(true, Text, 0.85);
        assert_eq!(f.factor_byte(), mid);
        drive(&mut f, Text, 0.85, 1.2, 120);
        assert_eq!(f.factor_byte(), DIM);
    }

    #[test]
    fn animation_clock_has_exact_shared_endpoints_at_all_rates() {
        for hz in [30, 60, 90, 120, 144, 165, 240] {
            let mut f = TextFade::default();
            drive(&mut f, Text, 0.0, 0.5, hz);
            assert_eq!(f.factor_byte(), DIM, "{hz} Hz");
            drive(&mut f, Other, 0.5, 1.0, hz);
            assert_eq!(f.factor_byte(), FULL, "{hz} Hz");
            assert_eq!(f.next_deadline(1.0), None, "{hz} Hz");
        }
        // At identical elapsed time, a 30Hz and 240Hz sampler integrate the
        // same confirmed deadline rather than counting frames.
        let mut slow = TextFade::default();
        let mut fast = TextFade::default();
        drive(&mut slow, Text, 0.0, 0.2, 30);
        drive(&mut fast, Text, 0.0, 0.2, 240);
        assert_eq!(slow.factor_byte(), fast.factor_byte());
    }

    #[test]
    fn quantum_noop_does_not_request_a_second_present() {
        let mut f = TextFade::default();
        f.update(true, Text, 1.0);
        f.update(true, Text, 1.08);
        let a = f.factor_byte();
        assert!(!f.update(true, Text, 1.080000001));
        assert_eq!(f.factor_byte(), a);
        assert!(f.next_deadline(1.08).is_some());
    }

    #[test]
    fn unavailable_disabled_and_invalid_clocks_clear_state() {
        for (enabled, role, time) in [
            (true, Unavailable, 0.5),
            (false, Text, 0.5),
            (true, Text, f64::NAN),
            (true, Text, f64::INFINITY),
            (true, Text, 0.1),
        ] {
            let mut f = TextFade::default();
            drive(&mut f, Text, 0.0, 0.5, 60);
            assert!(f.update(enabled, role, time));
            assert_eq!(f.factor_byte(), FULL);
            assert_eq!(f.next_deadline(0.5), None);
            assert!(!f.update(enabled, role, time));
        }
    }

    #[cfg(windows)]
    #[test]
    fn native_probe_smoke_without_cursor_writes() {
        // The runner may have no interactive desktop. Exercise the actual
        // public Win32 read entry point and report, rather than claiming that
        // a fabricated text cursor is visible. No cursor is installed.
        println!("native cursor observation: {:?}", sample_cursor_role());
    }

    #[test]
    fn visible_standard_only_and_non_text_or_inaccessible_never_guessed() {
        assert_eq!(classify_cursor(true, 1, true, true), Text);
        assert_eq!(classify_cursor(true, 1, true, false), Other);
        for (ok, flags, nonnull) in [(false, 1, true), (true, 0, true), (true, 2, true), (true, 3, true), (true, 1, false)] {
            assert_eq!(classify_cursor(ok, flags, nonnull, true), Unavailable);
        }
    }
}
