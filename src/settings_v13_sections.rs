//! ChasePaw v1.3: pure DIP geometry for the Interaction and Performance tabs.
//! Existing settings controls retain their original IDs and Apply protocol.
//! This module neither changes settings nor samples the renderer/OS. Runtime
//! values are supplied by the window's existing status-update cadence.
use crate::settings_v13_layout::{DipRect, DynamicField, PageLayout, TextItem, TextKind};

// These IDs are the stable native controls already used by modern_settings.
// No separate hidden duplicate of a control is created by these layouts.
const RATE_FIRST: i32 = 2140;
const BAKED_ID: i32 = 2162;
const STARTUP_ID: i32 = 2164;
const UPDATES_ID: i32 = 2165;
const TIGHT_FIRST: i32 = 2180;

// ENHANCED (2166), SOUNDS (2161), and QUIET (2163) live in the common
// footer, which is always reachable. Their pages have read-only explanations.
const ROLES_NOTE_ZH: &str = "支持黑猫、橘猫、银渐层、三花德文、蓝灰英长；其他宠物仍使用原跟随流程。";
const ROLES_NOTE_EN: &str = "Available for black, orange, silver shaded, calico Devon Rex and blue-gray cats. Other pets keep their original follow behavior.";

type Copy = (&'static str, &'static str);

struct Builder {
    out: PageLayout,
    width: i32,
    x: i32,
    cw: i32,
    y: i32,
    card_y: i32,
}

impl Builder {
    fn new(panel_w: i32) -> Option<Self> {
        // Real compact clients remain above this width. A temporarily empty
        // client during minimize/resize gets no invalid negative rectangles.
        if panel_w < 160 {
            return None;
        }
        let width = panel_w.min(32767);
        let margin = if width >= 480 { 12 } else { 8 };
        Some(Self {
            out: PageLayout::default(),
            width,
            x: margin,
            cw: width - margin * 2 - 2,
            y: 8,
            card_y: 8,
        })
    }

    // Conservative wrapped text reservation for *both* languages. Approximate
    // glyph widths are deliberately larger than the small 12–14 DIP label
    // font. Additional line avoids losing a word to word-boundary wrapping.
    fn note_height(width: i32, zh: &str, en: &str) -> i32 {
        let w = width.max(1);
        let zh_px = (zh.chars().count() as i32) * 15;
        let en_px = (en.chars().count() as i32) * 8;
        let n = ((zh_px.max(en_px) + w - 1) / w).max(1) + 1;
        n * 19 + 2
    }

    fn text_at(&mut self, rect: DipRect, copy: Copy, kind: TextKind) {
        self.out.texts.push(TextItem {
            rect,
            zh: copy.0,
            en: copy.1,
            kind,
        });
    }

    fn begin_card(&mut self, title: Copy) {
        self.card_y = self.y;
        self.y += 10;
        // The shell paints the common rounded-card material and typography.
        let heading_h = if self.cw < 240 { 44 } else { 32 };
        self.text_at(DipRect::new(self.x, self.y, self.cw, heading_h), title, TextKind::Heading);
        self.y += heading_h + 4;
    }

    fn end_card(&mut self) {
        self.y += 10;
        self.out.panels.push(DipRect::new(0, self.card_y, self.width - 2, self.y - self.card_y));
        self.y += 12;
    }

    fn note(&mut self, copy: Copy) {
        let h = Self::note_height(self.cw, copy.0, copy.1);
        self.text_at(DipRect::new(self.x, self.y, self.cw, h), copy, TextKind::Note);
        self.y += h + 5;
    }

    fn label(&mut self, copy: Copy) {
        let h = if self.cw < 250 { 40 } else { 26 };
        self.text_at(DipRect::new(self.x, self.y, self.cw, h), copy, TextKind::Label);
        self.y += h + 3;
    }

    fn description_row(&mut self, title: Copy, description: Copy) {
        // A descriptive label is not a clickable option, switch or slider.
        if self.cw >= 540 {
            let left = 162;
            let right_x = self.x + left + 12;
            let right_w = self.cw - left - 12;
            let h = Self::note_height(right_w, description.0, description.1).max(40);
            self.text_at(DipRect::new(self.x, self.y, left, h), title, TextKind::Label);
            self.text_at(DipRect::new(right_x, self.y, right_w, h), description, TextKind::Note);
            self.y += h + 6;
        } else {
            self.label(title);
            self.note(description);
        }
    }

    fn toggle(&mut self, id: i32, indent: bool) {
        let inset = if indent { if self.cw >= 300 { 12 } else { 4 } } else { 0 };
        let w = self.cw - inset;
        // Owner-drawn switches can wrap long English names without squeezing
        // their switch hit target. They keep normal full HWND keyboard focus.
        let h = if w < 240 { 72 } else if w < 390 { 56 } else { 40 };
        self.out.controls.push((id, DipRect::new(self.x + inset, self.y, w, h)));
        self.y += h + 4;
    }

    fn metric(&mut self, x: i32, y: i32, w: i32, title: Copy, field: DynamicField, value_h: i32) {
        let label_h = if w < 170 { 44 } else { 26 };
        self.text_at(DipRect::new(x, y, w, label_h), title, TextKind::Label);
        self.out.dynamic.push((field, DipRect::new(x, y + label_h + 2, w, value_h)));
    }

    fn finish(mut self) -> PageLayout {
        self.out.total = self.y;
        self.out
    }
}

pub fn interaction_layout(panel_w: i32) -> PageLayout {
    let Some(mut b) = Builder::new(panel_w) else { return PageLayout::default() };

    b.begin_card(("互动增强 · 实验", "Enhanced interactions"));
    b.note((
        "在底栏打开「互动增强」，点击应用后生效。以下是当前已实现的动作说明，并非独立开关。",
        "Enable Enhanced interactions in the footer and select Apply. The behaviors below already exist; they are not separate settings.",
    ));
    b.description_row(
        ("短按 · 单爪", "Short press"),
        ("主键短按松开，触发单爪动作。", "A short primary-button release triggers a single paw."),
    );
    b.description_row(
        ("双击 · 双爪", "Double-click"),
        ("按系统双击节奏触发双爪。", "Triggers both paws using the system double-click timing."),
    );
    b.description_row(
        ("长按 · 握球 / 推球", "Hold / drag"),
        (
            "长按或拖动主键进入握球状态，松开结束；具体动作随宠物而异。",
            "Holding or dragging the primary button starts the ball interaction. Release ends it; the animation depends on the pet.",
        ),
    );
    b.description_row(
        ("绕圈 · 眩晕倒地", "Circle gesture"),
        (
            "连续画圈满足识别条件后触发眩晕倒地，然后逐渐恢复跟随。",
            "A recognized continuous circle gesture triggers a dizzy fall, then gradual return to following.",
        ),
    );
    b.description_row(
        ("文字区域 · 淡化", "Text-area fade"),
        (
            "识别系统文字指针（I 形）后，宠物显示透明度降至原设置约 32%；离开后恢复，不读取文字内容。",
            "When the system I-beam is recognized, the pet fades to about 32% of the selected opacity, then restores it. No text content is read.",
        ),
    );
    b.note((
        "逐动作独立开关与淡化比例调节暂未提供。",
        "Per-action switches and a custom fade percentage are not available yet.",
    ));
    b.end_card();

    b.begin_card(("紧密跟随", "Tight follow"));
    b.note((ROLES_NOTE_ZH, ROLES_NOTE_EN));
    b.toggle(TIGHT_FIRST, false);
    // Keep all six original children and the existing master/coat enable rules.
    // Names/on/disabled state are still supplied by the original native window.
    for id in TIGHT_FIRST + 1..=TIGHT_FIRST + 6 {
        b.toggle(id, true);
    }
    b.note((
        "坐姿、趴姿、醒来、休息、眩晕与木板保留原选项。更改后点击应用。",
        "The sitting, lying, wake, rest, dizzy and board options are preserved. Select Apply to save changes.",
    ));
    b.end_card();
    b.finish()
}

pub fn performance_layout(panel_w: i32) -> PageLayout {
    let Some(mut b) = Builder::new(panel_w) else { return PageLayout::default() };

    b.begin_card(("实时状态", "Current status"));
    // Three short metrics in a row on full-size panels; a vertical layout
    // in narrow clients keeps both label and numeric value readable.
    let metrics = [
        (("当前帧率", "Current FPS"), DynamicField::Fps),
        (("私有内存", "Private memory"), DynamicField::PrivateMemory),
        (("工作集", "Working set"), DynamicField::WorkingSet),
    ];
    if b.cw >= 570 {
        let gap = 12;
        let w = (b.cw - 2 * gap) / 3;
        let y = b.y;
        for (i, (title, field)) in metrics.into_iter().enumerate() {
            b.metric(b.x + (i as i32) * (w + gap), y, w, title, field, 36);
        }
        b.y += 72;
    } else {
        for (title, field) in metrics {
            let y = b.y;
            b.metric(b.x, y, b.cw, title, field, 32);
            b.y += if b.cw < 170 { 84 } else { 66 };
        }
    }
    let value_h = if b.cw < 290 { 72 } else { 52 };
    for (title, field) in [
        (("渲染模式 · 已应用", "Applied render mode"), DynamicField::RenderMode),
        (("当前运行 / 缓存状态", "Runtime / cache status"), DynamicField::CacheStatus),
    ] {
        let y = b.y;
        b.metric(b.x, y, b.cw, title, field, value_h);
        b.y += (if b.cw < 170 { 44 } else { 26 }) + 2 + value_h + 8;
    }
    b.note((
        "数值仅在设置窗口打开时更新；缺少实际测量时显示 —。私有内存与工作集是当前进程数据，不等于机器总内存。",
        "Values refresh while Settings is open. A dash means unavailable. Private memory and working set describe this process, not total system memory.",
    ));
    b.end_card();

    b.begin_card(("帧率与渲染", "Frame rate and rendering"));
    b.label(("帧率上限", "Frame rate cap"));
    if b.cw >= 340 {
        let gap = 6;
        let w = (b.cw - 2 * gap) / 3;
        for i in 0..3 {
            b.out.controls.push((RATE_FIRST + i, DipRect::new(b.x + i * (w + gap), b.y, w, 36)));
        }
        b.y += 44;
    } else {
        for i in 0..3 {
            b.out.controls.push((RATE_FIRST + i, DipRect::new(b.x, b.y, b.cw, 40)));
            b.y += 44;
        }
    }
    b.toggle(BAKED_ID, false);
    b.note((
        "关闭缓存使用实时渲染；开启后优先使用本地烘焙帧。帧烘焙缓存的 16 MiB 是内存预算，不是程序实际内存占用上限。",
        "Off uses live rendering; On uses local baked frames when available. The baked-frame memory budget is 16 MiB, not the application's total memory limit.",
    ));
    b.note((
        "此页不提供缓存清理或线程数调节。",
        "Cache clearing and thread-count controls are not provided here.",
    ));
    b.end_card();

    b.begin_card(("运行偏好", "Runtime preferences"));
    b.toggle(STARTUP_ID, false);
    b.toggle(UPDATES_ID, false);
    b.note((
        "全屏 / 游戏自动静默与宠物音效在底栏调整。运行偏好、帧率和缓存更改均在点击应用后生效。",
        "Adjust fullscreen auto-quiet and animal sounds in the footer. Select Apply to commit runtime preferences, frame rate and cache changes.",
    ));
    b.end_card();
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains(a: &DipRect, b: &DipRect) -> bool {
        a.x <= b.x && a.y <= b.y && a.x + a.w >= b.x + b.w && a.y + a.h >= b.y + b.h
    }

    fn overlap(a: &DipRect, b: &DipRect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    fn all_rects(p: &PageLayout) -> Vec<&DipRect> {
        p.controls.iter().map(|(_, r)| r)
            .chain(p.texts.iter().map(|t| &t.rect))
            .chain(p.dynamic.iter().map(|(_, r)| r))
            .collect()
    }

    fn verify_geometry(p: &PageLayout, width: i32) {
        let full = DipRect::new(0, 0, width, p.total);
        for (i, a) in p.panels.iter().enumerate() {
            assert!(a.w > 0 && a.h > 0 && contains(&full, a), "panel at {width}");
            for other in p.panels.iter().skip(i + 1) {
                assert!(!overlap(a, other), "panels overlap at {width}");
            }
        }
        let rects = all_rects(p);
        for (i, a) in rects.iter().enumerate() {
            assert!(a.w > 0 && a.h > 0 && contains(&full, a), "item at {width}");
            assert_eq!(p.panels.iter().filter(|card| contains(card, a)).count(), 1, "parent card at {width}");
            for other in rects.iter().skip(i + 1) {
                assert!(!overlap(a, other), "items overlap at {width}");
            }
        }
        for t in &p.texts {
            assert!(!t.zh.is_empty() && !t.en.is_empty());
        }
    }

    #[test]
    fn all_native_controls_are_preserved_once_without_footer_duplicates() {
        for w in [160, 200, 280, 339, 340, 379, 400, 479, 480, 564, 600, 640, 772, 1200] {
            let a = interaction_layout(w);
            let b = performance_layout(w);
            assert_eq!(a.controls.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                (2180..=2186).collect::<Vec<_>>());
            assert_eq!(b.controls.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                vec![2140, 2141, 2142, 2162, 2164, 2165]);
            for p in [&a, &b] {
                assert!(!p.controls.iter().any(|(id, _)| [2161, 2163, 2166].contains(id)));
            }
            assert_eq!(a.dynamic.len(), 0);
            assert_eq!(b.dynamic.len(), 5);
            let mut fields = [false; 5];
            for (f, _) in b.dynamic {
                let i = match f {
                    DynamicField::Fps => 0,
                    DynamicField::PrivateMemory => 1,
                    DynamicField::WorkingSet => 2,
                    DynamicField::RenderMode => 3,
                    DynamicField::CacheStatus => 4,
                    _ => panic!("unexpected field"),
                };
                assert!(!fields[i]);
                fields[i] = true;
            }
            assert!(fields.into_iter().all(|x| x));
        }
    }

    #[test]
    fn page_items_are_contained_and_nonoverlapping_at_100_to_200_percent_dpi() {
        fn pixels(r: &DipRect, dpi: i32) -> DipRect {
            let scale = |n: i32| ((i64::from(n) * i64::from(dpi) + 48) / 96) as i32;
            DipRect::new(scale(r.x), scale(r.y), scale(r.x+r.w)-scale(r.x), scale(r.y+r.h)-scale(r.y))
        }
        // All widths around the layout breakpoints, plus actual phone-sized
        // compact and regular desktop windows. Pure geometry, not a native
        // compositor/keyboard test; real HWND QA remains an integration gate.
        for w in 160..=1000 {
            for p in [interaction_layout(w), performance_layout(w)] {
                verify_geometry(&p, w);
                for dpi in [96, 120, 144, 168, 192] {
                    let full = pixels(&DipRect::new(0, 0, w, p.total), dpi);
                    let panels: Vec<_> = p.panels.iter().map(|r| pixels(r, dpi)).collect();
                    let rects: Vec<_> = all_rects(&p).into_iter().map(|r| pixels(r, dpi)).collect();
                    for (i, a) in rects.iter().enumerate() {
                        assert!(contains(&full, a));
                        assert_eq!(panels.iter().filter(|card| contains(card, a)).count(), 1);
                        for other in rects.iter().skip(i+1) {
                            assert!(!overlap(a, other), "rounded collision w={w} dpi={dpi}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn transient_tiny_or_negative_client_uses_empty_layout() {
        for w in [i32::MIN, -1, 0, 80, 159] {
            for p in [interaction_layout(w), performance_layout(w)] {
                assert_eq!(p.total, 0);
                assert!(p.panels.is_empty() && p.controls.is_empty() && p.texts.is_empty() && p.dynamic.is_empty());
            }
        }
    }
}
