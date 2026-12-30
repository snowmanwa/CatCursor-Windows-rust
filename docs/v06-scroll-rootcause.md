# v0.6 UI-only scroll diagnosis and candidate

Baseline `01804df39da4f9b0a1ae407b4edb526f7d86fc92` (v0.5.0, released). Main is not modified or released by this QA branch.

## Root cause investigation

User screenshot (2026-12-30, actual Windows, light theme, DPI unknown) showed old animal-card caption bands, repeated pointer buttons in the opacity row and partial previous row pixels in preferences; top viewport clipping alone is normal. No duplicate HWNDs: `src/modern_settings.rs` creates 12+ native cards and controls once in init, then moves existing handles on scroll.

- Baseline L254–255: WM_VSCROLL / WM_MOUSEWHEEL enter a RefCell mutable borrow, then scroll_to → layout_panel → L152 MoveWindow(child, …, TRUE). Microsoft [MoveWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-movewindow) specifies synchronous UpdateWindow when repaint is true.
- L247: owner-draw callback tries the same RefCell immutably; if borrow fails, returns handled without drawing. L238 similarly begins/ends WM_PAINT even if state acquisition fails. That consumes update region without rendering. L169 invalidates only panel; L114 WS_CLIPCHILDREN means this cannot reliably refresh child controls. Copied old client bits may become visible as bands.
- Clip coordinates: panel and children share panel_rect(r) and scroll offset in logical units. No separate client clip region to maintain; Windows clips native child HWND to parent viewport.
- Double buffering: no full-client offscreen bitmap or scaled paint buffer in production settings; only fixed 160×160 animal DIBs. The main/panel use actual BeginPaint HDC. Not a double-buffer size bug.
- Partial WM_PAINT: relevant because skipped callbacks are marked handled and EndPaint validates; restoration after full repaint supports this mechanism.
- DPI: input WM_DPICHANGED updates logical state and fonts/layout; code analysis does not establish stale coordinate cache as primary. At constrained synthetic high-DPI window sizes, ordinary pre-existing layout limitations may still exist; not a reason to redesign layout in this scoped patch.

### Observed evidence and limits

Original normal scroll CI on actual monitor 96 DPI: [52673082757](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52673082757): 8 cases did not naturally reproduce the user's real-device error; all captured pairs unchanged. Extended baseline [52673362029](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52673362029): 60 cases of actual window paint with synthetic 96/120/144/168/192 WM_DPICHANGED, light and dark: 54 captured pairs showed zero differences; 6 captures unavailable at 192 DPI; no skipped draw in those operations. Do not claim a natural reproduction in Windows Server.

Independent forced diagnostic [52673660581](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52673660581) adds QA-only synchronous InvalidateRect+UpdateWindow after each existing child movement, while layout holds the borrowed state. In simulated 96 light on actual 96 DPI monitor, a scroll/reverse scenario loses 82 owner-draw callbacks and differences between actual composited client vs subsequent full repaint are 139,617 pixels, visible as large clipped/blank strips. Real native direct drawing used, not a generated mockup. This demonstrates the concrete mechanism; forced diagnostic is not the original user's uninstrumented natural reproduction.

## Scope of fix

Only production `src/modern_settings.rs`: move window children without synchronous paint/copybits, defer full subtree/frame invalidation after position updates; defer redraw during WM_DPICHANGED and font assignments; requeue invalidation on failed RefCell borrow rather than losing the draw. Existing control IDs, dimensions, strings, hit targets, settings data and all non-UI source/asset bytes remain unchanged. No full-surface double buffer. No version bump, main merge or release pending user confirmation.

## Required evidence

Native CI exact 1516 original cases, 1698 actual cache, existing UI behaviors, independent natural capture matrices, forced-reentry recovery and actual application performance plus actual settings memory. Actual Windows Server ≠ physical Windows 11. Synthetic WM_DPICHANGED ≠ physical monitor DPI. Real DPI 100/125/150/175/200, raw wheel/true scroll thumb drag, resize, both themes, active and UI memory remain physical-device check; if incomplete report not passed.
