//! Pure DIP layout and ephemeral preview selection for the ChasePaw v1.3 pointer tab.
//!
//! This module deliberately does not know about Settings, persistence, App messages,
//! system cursor ownership, DPI discovery, confirmation or ACKs. Previewing one
//! card or 32/48/64 px affects only the settings window. Existing native controls
//! retain their IDs so modern_settings can route mode and theme changes through
//! the original bounded live/confirmed requests and recovery acknowledgement.

use crate::settings_v13_layout::{DipRect, DynamicField, PageLayout, TextItem, TextKind};

pub const ROLE_COUNT: usize = 17;
pub const ROLE_FIRST: i32 = 2200;
pub const ROLE_LAST: i32 = ROLE_FIRST + ROLE_COUNT as i32 - 1;
pub const SIZE_FIRST: i32 = 2220;
pub const SIZE_LAST: i32 = SIZE_FIRST + 2;
pub const PREVIEW_SIZES: [i32; 3] = [32, 48, 64];

// Original modern_settings IDs, not new settings or protocol keys.
const POINTER_FIRST: i32 = 2120;
const SHAPES_ID: i32 = 2160;
const THEME_ID: i32 = 2167;
const RESTORE_CURSOR_ID: i32 = 2168;
const THEME_STATUS_ID: i32 = 2169;

const ROLE_ZH: [&str; ROLE_COUNT] = [
    "普通选择", "链接选择", "忙碌", "后台运行", "不可用", "精确选择",
    "文本选择", "帮助选择", "手写", "备用选择", "垂直调整", "水平调整",
    "斜向调整 ↖↘", "斜向调整 ↗↙", "移动", "位置选择", "人员选择",
];
const ROLE_EN: [&str; ROLE_COUNT] = [
    "Normal", "Link", "Busy", "Background", "Unavailable", "Precision",
    "Text", "Help", "Handwriting", "Alternate", "Vertical", "Horizontal",
    "Diagonal NW-SE", "Diagonal NE-SW", "Move", "Pin", "Person",
];

pub fn role_label(role: usize, english: bool) -> &'static str {
    let labels = if english { &ROLE_EN } else { &ROLE_ZH };
    labels
        .get(role)
        .copied()
        .unwrap_or(if english { "Unknown cursor" } else { "未知指针" })
}

pub const fn role_from_id(id: i32) -> Option<usize> {
    if id >= ROLE_FIRST && id <= ROLE_LAST {
        Some((id - ROLE_FIRST) as usize)
    } else {
        None
    }
}

pub const fn preview_size_from_id(id: i32) -> Option<i32> {
    if id >= SIZE_FIRST && id <= SIZE_LAST {
        Some(PREVIEW_SIZES[(id - SIZE_FIRST) as usize])
    } else {
        None
    }
}

/// Window-local state. Do not copy into Settings or use it to install a cursor.
/// A single preview role never represents an enabled/disabled system role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerPreview {
    pub role: usize,
    pub size: i32,
}

impl Default for PointerPreview {
    fn default() -> Self {
        Self { role: 0, size: 32 }
    }
}

impl PointerPreview {
    /// True means this is one of our UI-only controls and was consumed, even
    /// when the selected value is unchanged. A false result leaves state intact;
    /// callers must route real mode/theme/recovery controls using existing code.
    pub fn select(&mut self, id: i32) -> bool {
        if let Some(role) = role_from_id(id) {
            self.role = role;
            true
        } else if let Some(size) = preview_size_from_id(id) {
            self.size = size;
            true
        } else {
            false
        }
    }

    pub fn is_selected(&self, id: i32) -> bool {
        role_from_id(id).is_some_and(|r| r == self.role)
            || preview_size_from_id(id).is_some_and(|n| n == self.size)
    }

    pub fn label(&self, english: bool) -> &'static str {
        role_label(self.role, english)
    }
}

const GAP: i32 = 8;
const CARD_H: i32 = 80;

fn push_text(
    layout: &mut PageLayout,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    zh: &'static str,
    en: &'static str,
    kind: TextKind,
) {
    layout.texts.push(TextItem {
        rect: DipRect::new(x, y, w, h), zh, en, kind,
    });
}

fn control(layout: &mut PageLayout, id: i32, x: i32, y: i32, w: i32, h: i32) {
    layout.controls.push((id, DipRect::new(x, y, w, h)));
}

/// Endpoint-based division distributes remainder pixels, doesn't overshoot
/// the available content width, and preserves gaps after DPI rounding.
fn column(x: i32, w: i32, cols: i32, index: i32, gap: i32) -> (i32, i32) {
    debug_assert!(cols > 0 && index >= 0 && index < cols);
    let body = w - gap * (cols - 1);
    let left = ((i64::from(body) * i64::from(index)) / i64::from(cols)) as i32;
    let right = ((i64::from(body) * i64::from(index + 1)) / i64::from(cols)) as i32;
    (x + left + index * gap, right - left)
}

fn card_columns(inner_w: i32) -> i32 {
    // Visual reference uses 6x3 at ordinary desktop sizes. At narrower
    // client widths preserve legible cards rather than six squeezed columns.
    if inner_w >= 600 { 6 }
    else if inner_w >= 380 { 4 }
    else if inner_w >= 228 { 3 }
    else if inner_w >= 142 { 2 }
    else { 1 }
}

/// A horizontal 3-choice group when space permits, vertical fallback only at
/// unrealistically small client widths. All options remain genuine controls.
fn choice_group(layout: &mut PageLayout, id: i32, x: i32, y: i32, w: i32) -> i32 {
    if w >= 174 {
        for index in 0..3 {
            let (cx, cw) = column(x, w, 3, index, 5);
            control(layout, id + index, cx, y, cw, 34);
        }
        34
    } else {
        for index in 0..3 {
            control(layout, id + index, x, y + 40 * index, w, 34);
        }
        114
    }
}

/// Actual client width of the scrollable content panel in DIPs, *after* the
/// scrollbar. No physical DPI scaling here. The containing native window uses
/// its existing endpoint conversion and delayed subtree repaint for all moves.
/// For transient zero/tiny (minimized) sizes, return an empty page so the caller
/// can hide the corresponding controls; actual compact minimum is ~280 DIP.
pub fn pointer_layout(panel_w: i32) -> PageLayout {
    let mut layout = PageLayout::default();
    if panel_w < 64 {
        return layout;
    }
    // Bound coordinate arithmetic without inventing a minimum wider than the
    // viewport. Desktop work areas are vastly narrower than this upper guard.
    let w = panel_w.min(32768);
    let panel_w = w - 2;
    let pad = 10.min(panel_w / 8);
    let inner = panel_w - 2 * pad;
    let x = pad;
    let theme_top = 8;
    let mut y = theme_top + 12;

    // Theme switch and independent recovery action stay separate from the
    // original mode controls. At desktop widths align them in the title row.
    if inner >= 600 {
        let restore_w = 174;
        let toggle_w = 208;
        let title_w = inner - restore_w - toggle_w - GAP * 2;
        push_text(&mut layout, x, y, title_w, 25, "主题指针套装", "Pointer theme", TextKind::Heading);
        push_text(&mut layout, x, y + 26, title_w, 27, "17 款情境指针", "17 cursor roles", TextKind::Note);
        control(&mut layout, RESTORE_CURSOR_ID, x + title_w + GAP, y + 4, restore_w, 44);
        control(&mut layout, THEME_ID, x + title_w + GAP * 2 + restore_w, y + 4, toggle_w, 44);
        y += 58;
    } else {
        push_text(&mut layout, x, y, inner, 26, "主题指针套装", "Pointer theme", TextKind::Heading);
        y += 27;
        push_text(&mut layout, x, y, inner, 26, "17 款情境指针", "17 cursor roles", TextKind::Note);
        y += 32;
        if inner >= 340 {
            let restore_w = (inner - GAP) * 44 / 100;
            control(&mut layout, RESTORE_CURSOR_ID, x, y, restore_w, 46);
            control(&mut layout, THEME_ID, x + restore_w + GAP, y, inner - restore_w - GAP, 46);
            y += 53;
        } else {
            control(&mut layout, RESTORE_CURSOR_ID, x, y, inner, 44);
            y += 50;
            control(&mut layout, THEME_ID, x, y, inner, 48);
            y += 55;
        }
    }
    // Native owner-drawn status consumes actual ACK state (Off, Active,
    // Suspended, Conflict, RecoveryFailed, etc.), never our preview selection.
    let status_h = if inner >= 420 { 58 } else if inner >= 228 { 72 } else { 96 };
    control(&mut layout, THEME_STATUS_ID, x, y, inner, status_h);
    y += status_h + 8;

    let chosen_hint_h = if inner >= 380 { 25 } else if inner >= 228 { 36 } else { 62 };
    push_text(&mut layout, x, y, inner, chosen_hint_h,
        "点击任意卡片仅预览此指针；主题启用后应用整套。",
        "Select a card to preview only. Enabling the theme applies the whole set.",
        TextKind::Note);
    y += chosen_hint_h + 5;

    let cols = card_columns(inner);
    let rows = (ROLE_COUNT as i32 + cols - 1) / cols;
    for role in 0..ROLE_COUNT as i32 {
        let col = role % cols;
        let row = role / cols;
        let (cx, cw) = column(x, inner, cols, col, GAP);
        control(&mut layout, ROLE_FIRST + role, cx, y + row * (CARD_H + GAP), cw, CARD_H);
    }
    // A noninteractive hint in the eighteenth slot for a six-column grid.
    // (Other responsive grids may have additional blank slots.) No fake
    // selection role, hidden focusable item or unsupported feature.
    if ROLE_COUNT as i32 % cols != 0 {
        let role = ROLE_COUNT as i32;
        let (cx, cw) = column(x, inner, cols, role % cols, GAP);
        push_text(&mut layout, cx, y + role / cols * (CARD_H + GAP), cw, CARD_H,
            "整套 17 款", "17 roles", TextKind::Note);
    }
    y += rows * (CARD_H + GAP) - GAP + 12;

    // A local preview control belongs beside the image it affects, not below
    // the real pointer mode preferences. Keep the three real preview buttons
    // in the theme card, directly below the grid. The Text role remains one
    // of the 17 art cards; this space is not a second unsupported setting.
    // The renderer bounds the image to its own available rectangle. These
    // sizes are preview DIPs, never an OS cursor-size or DPI setting.
    if inner >= 420 {
        let left = (inner - GAP) * 52 / 100;
        let tx = x + left + GAP;
        let tw = inner - left - GAP;
        layout.dynamic.push((DynamicField::PointerPreview, DipRect::new(x, y, left, 98)));
        push_text(&mut layout, tx, y, tw, 24, "预览尺寸（DIP）", "Preview size (DIP)", TextKind::Label);
        push_text(&mut layout, tx, y + 25, tw, 32, "仅预览，不修改 Windows 实际指针尺寸。",
            "Preview only; Windows cursor size is unchanged.", TextKind::Note);
        let group_h = choice_group(&mut layout, SIZE_FIRST, tx, y + 61, tw);
        y += (61 + group_h).max(98) + GAP;
    } else {
        layout.dynamic.push((DynamicField::PointerPreview, DipRect::new(x, y, inner, 94)));
        y += 100;
        let h = if inner >= 228 { 38 } else { 70 };
        push_text(&mut layout, x, y, inner, 24, "预览尺寸（DIP）", "Preview size (DIP)", TextKind::Label);
        y += 25;
        push_text(&mut layout, x, y, inner, h, "仅预览，不修改 Windows 实际指针尺寸。",
            "Preview only; Windows cursor size is unchanged.", TextKind::Note);
        y += h + 5;
        y += choice_group(&mut layout, SIZE_FIRST, x, y, inner) + 8;
    }
    let theme_bottom = y + 5;
    layout.panels.push(DipRect::new(0, theme_top, panel_w, theme_bottom - theme_top));

    let display_top = theme_bottom + 12;
    y = display_top + 12;
    push_text(&mut layout, x, y, inner, 26, "指针与显示", "Pointer and display", TextKind::Heading);
    y += 32;

    // These three original modes remain live settings. They are NOT a fourth
    // 'theme' mode. Small clients stack the label, then the real mode buttons.
    if inner >= 484 {
        let label_w = (inner * 31 / 100).min(176);
        push_text(&mut layout, x, y, label_w, 34, "指针模式", "Pointer mode", TextKind::Label);
        let group_h = choice_group(&mut layout, POINTER_FIRST, x + label_w + GAP, y, inner - label_w - GAP);
        y += group_h + 9;
    } else {
        push_text(&mut layout, x, y, inner, 24, "指针模式", "Pointer mode", TextKind::Label);
        y += 28;
        y += choice_group(&mut layout, POINTER_FIRST, x, y, inner) + 9;
    }

    // This is the existing Laser-only adaptive-shape setting, whose native
    // enable/disable/Apply semantics remain enforced by modern_settings.
    control(&mut layout, SHAPES_ID, x, y, inner, 38);
    y += 46;

    layout.panels.push(DipRect::new(0, display_top, panel_w, y - display_top));
    layout.total = y + 12;
    layout
}

#[cfg(test)]
mod tests {
    use super::*;

    fn right(r: DipRect) -> i32 { r.x + r.w }
    fn bottom(r: DipRect) -> i32 { r.y + r.h }
    fn inside(a: DipRect, b: DipRect) -> bool {
        a.w > 0 && a.h > 0 && b.x <= a.x && b.y <= a.y && right(a) <= right(b) && bottom(a) <= bottom(b)
    }
    fn overlaps(a: DipRect, b: DipRect) -> bool {
        a.x < right(b) && right(a) > b.x && a.y < bottom(b) && bottom(a) > b.y
    }
    fn px(v: i32, dpi: i32) -> i32 { ((i64::from(v) * i64::from(dpi) + 48) / 96) as i32 }
    fn scaled(r: DipRect, dpi: i32) -> DipRect {
        let x = px(r.x, dpi);
        let y = px(r.y, dpi);
        DipRect::new(x, y, px(right(r), dpi) - x, px(bottom(r), dpi) - y)
    }
    fn expected_ids() -> Vec<i32> {
        let mut ids: Vec<_> = (ROLE_FIRST..=ROLE_LAST)
            .chain(SIZE_FIRST..=SIZE_LAST)
            .chain(POINTER_FIRST..=POINTER_FIRST+2)
            .chain([SHAPES_ID, THEME_ID, RESTORE_CURSOR_ID, THEME_STATUS_ID])
            .collect();
        ids.sort_unstable();
        ids
    }

    #[test]
    fn preview_selection_is_local_bounded_and_does_not_consume_real_commands() {
        let mut p = PointerPreview::default();
        assert_eq!((p.role, p.size), (0, 32));
        for role in 0..ROLE_COUNT {
            assert!(p.select(ROLE_FIRST + role as i32));
            assert_eq!(p.role, role);
            assert_eq!(p.size, 32);
            assert!(p.is_selected(ROLE_FIRST + role as i32));
            assert_ne!(role_label(role, true), "");
            assert_ne!(role_label(role, false), "");
        }
        for (i, n) in PREVIEW_SIZES.into_iter().enumerate(){
            assert!(p.select(SIZE_FIRST + i as i32));
            assert!(p.is_selected(SIZE_FIRST + i as i32));
            assert_eq!((p.role, p.size), (16, n));
        }
        assert!(p.select(SIZE_LAST)); // repeated choice consumed, without change
        let last = p;
        for id in [i32::MIN, i32::MAX, ROLE_FIRST-1, ROLE_LAST+1, SIZE_FIRST-1,
            SIZE_LAST+1, 2120, 2121, 2122, SHAPES_ID, THEME_ID, RESTORE_CURSOR_ID,
            THEME_STATUS_ID, 2171, 2172] {
            assert!(!p.select(id), "unexpectedly consumed real/foreign id {id}");
            assert!(!p.is_selected(id));
            assert_eq!(p, last);
        }
        assert_eq!(role_label(usize::MAX,true), "Unknown cursor");
        assert_eq!(PointerPreview::default(), PointerPreview {role:0, size:32});
    }

    #[test]
    fn real_controls_once_and_nonoverlapping_dip_and_scaled_bounds() {
        for w in [64,65,80,96,120,142,160,220,248,260,279,296,320,399,400,420,439,440,
                  480,512,600,620,638,700,800,1010,1440,1920,8192,32768] {
            let p = pointer_layout(w);
            let mut ids: Vec<_> = p.controls.iter().map(|c|c.0).collect();
            ids.sort_unstable();
            assert_eq!(ids, expected_ids(), "inventory w={w}");
            assert_eq!(p.panels.len(), 2);
            assert_eq!(p.dynamic.len(), 1);
            let view = DipRect::new(0, 0, w, p.total);
            let things: Vec<DipRect> = p.controls.iter().map(|a|a.1)
                .chain(p.texts.iter().map(|a|a.rect))
                .chain(p.dynamic.iter().map(|a|a.1)).collect();
            for dpi in [96, 120, 144, 168, 192] {
                let view = scaled(view, dpi);
                let panels: Vec<_> = p.panels.iter().copied().map(|r|scaled(r, dpi)).collect();
                assert!(!overlaps(panels[0],panels[1]));
                assert!(panels.iter().all(|r|inside(*r,view)), "panels w={w},dpi={dpi}");
                let placed: Vec<_> = things.iter().copied().map(|r|scaled(r,dpi)).collect();
                for (i,r) in placed.iter().enumerate() {
                    assert!(inside(*r, view), "outside w={w}, dpi={dpi}, index={i}");
                    assert!(panels.iter().any(|b|inside(*r,*b)), "outside panel w={w},dpi={dpi},index={i}");
                    for (j,q) in placed.iter().enumerate().skip(i+1) {
                        assert!(!overlaps(*r,*q), "overlap w={w},dpi={dpi},i={i},j={j}");
                    }
                }
            }
        }
        for w in [i32::MIN,-1,0,1,32,63] {
            let p = pointer_layout(w);
            assert!(p.controls.is_empty());
            assert!(p.panels.is_empty());
            assert_eq!(p.total,0);
        }
    }

    #[test]
    fn preview_sizes_next_to_theme_preview_instead_of_below_real_modes() {
        for w in [296,320,440,520,620,680,800,1010,1440] {
            let page = pointer_layout(w);
            let preview = page.dynamic.iter().find_map(|(field,r)|
                (*field == DynamicField::PointerPreview).then_some(*r)).unwrap();
            let sizes: Vec<_> = page.controls.iter()
                .filter(|(id,_)| preview_size_from_id(*id).is_some())
                .map(|(_,rect)|*rect).collect();
            assert_eq!(sizes.len(),3);
            let mode = page.controls.iter().find(|c|c.0==POINTER_FIRST).unwrap().1;
            for r in sizes {
                assert!(inside(r,page.panels[0]));
                assert!(r.y >= preview.y && bottom(r) < mode.y);
                if w == 680 { assert!(bottom(r) <= 560, "desktop first-screen size visibility"); }
            }
        }
    }

    #[test]
    fn six_four_three_columns_and_grid_order_match_reference() {
        for (w, cols) in [(800,6),(620,4),(500,4),(320,3),(296,3),(200,2),(80,1)] {
            let p = pointer_layout(w);
            let cards: Vec<_> = p.controls.iter().filter(|a|role_from_id(a.0).is_some()).collect();
            assert_eq!(cards.len(),17);
            let first_y = cards[0].1.y;
            assert_eq!(cards.iter().filter(|a|a.1.y==first_y).count(),cols, "width {w}");
            for (i,(id,_)) in cards.into_iter().enumerate() {
                assert_eq!(*id, ROLE_FIRST+i as i32);
            }
        }
    }
}
