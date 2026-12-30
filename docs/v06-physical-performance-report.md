# v0.6 physical performance evidence — partial acceptance
2026-12-30. Based on the owner-supplied physical QA summary, not a second independent execution by the maintainer. Raw CSVs and recordings have not been received for independent verification. See [cloud QA](v06-scroll-qa-report.md).

Candidate commit: `5c6152a6aa626e04a0de33dff98c4140e3594026`, branch `qa/v0.6-scroll-repaint`. Report confirms both supplied EXEs match the SHA-256 manifest: baseline `52c5a356bc5624cbc8172a3225c5e12f8ce7747702667096b5cfe4df6f9789dc`, candidate `2161c31f981f35647a1ac4b4487f2f61b1ec892af6b9174493b663bab031d574`.
Windows 11 22631, i3-12100, Intel UHD 730, 1920×1080. Physical display script reported 60 Hz while benchmark reported 75 Hz; discrepancy unresolved. DPI 96 for the settings-memory test. The user requested early wrap-up; 4 alternating A/B runs, not 5.

## Physical A/B (4 groups)
| Scenario | Baseline private mean MiB | Candidate private mean MiB | Baseline CPU % of one core | Candidate CPU % of one core |
|---|---:|---:|---:|---:|
| active60 | 44.04 | 44.10 | 6.52 | 6.56 |
| idle | 39.57 | 39.53 | 1.90 | 2.09 |
| baked-cold | 65.48 | 65.68 | 19.22 | 23.59 |
| normal (uncontrolled) | 37.14 | 34.58 | 1.50 | 1.76 |
| baked-warm | 8.15 | 8.19 | 0.79 | 0.84 |

Controlled private memory differences <=0.6%. Normal scenario contained an outlier; don't infer savings from it. Cold-bake CPU is +4.37 percentage points / +22.7% relative, candidate higher in 3/4 groups; this remains unresolved (causal attribution to patch not established). Active CPU differs +0.04pp. Strict CPU non-increase has not been met across all scenarios. 

| Benchmark (3 groups with comparable benchmark output) | Baseline FPS | Candidate FPS | Baseline P99 ms | Candidate P99 ms |
|---|---:|---:|---:|---:|
| active60 | 53.0–53.4 | 52.9–54.4 | 33.64–33.78 | 33.65–33.98 |
| idle | 9.73–10.12 | 9.87–10.03 | 100.5 | 100.4–100.5 |
| baked-cold | 56.0–56.6 | 55.0–56.3 | 33.5 | 33.5–33.6 |
| baked-warm | 59.9 | 59.8–59.9 | 17.41–17.67 | 17.33–17.76 |

FPS and P95/P99 substantially overlap; report found no sustained FPS regression. One candidate active60 max interval 216.7 ms (other cases <=83 ms), not proof of absence of wake stutter.

## Actual native settings window 
10 cycles per version, size 55, 30 bottom/top scrolls verified by scroll position. Actual DPI 96; **not** a visual screenshot test. 

| Phase | Baseline mean private MiB | Candidate mean private MiB | Baseline GDI/USER peak | Candidate GDI/USER peak |
|---|---:|---:|---:|---:|
| before_closed | 20.51 | 20.23 | 48/31 | 47/31 |
| open_static | 19.87 | 19.82 | 53/72 | 51/72 |
| open_bottom | 19.88 | 19.82 | 49/68 | 48/68 |
| open_top | 19.87 | 19.82 | 49/68 | 48/68 |
| after_close | 19.87 | 19.82 | 48/31 | 47/31 |

Reported private/GDI/USER/handle/thread counts returned to stable levels, no growth observed across 10 cycles. Both versions' normal control-window close did not exit tray process within script timeout; derived summaries used sampled CSV rather than absent official summary. 

## Candidate 20-minute physical baked monitor
252 samples, 1255 seconds, size 55, local baked cache ready after approximately 21 s, settings closed. Private mean **11.61 MiB** including startup (11.52 excluding first two samples; steady 11.49–11.58); startup peak 35.78 MiB. Working set mean 25.45 MiB. Total CPU 0.063 s (rounded single-core mean 0.01%); GDI 11 throughout, USER 10–12. Meets <=25 MiB private mean criterion.

## Remaining gates and test harness limitations
- All 50 actual visual DPI/theme/operation rows NOT RUN. No new before/after physical captures. Scroll position and resource checks prove interaction/return-to-top, **not** absence of residual rendering artifacts.
- Physical visual verification of original symptom at 100% and the other display scale/theme combinations remains necessary. 
- Cold-bake CPU difference requires a targeted controlled comparison; verify delay/wake visually and account for display rate discrepancy. No renderer/cache changes justified solely by these measurements.
- Test harness follow-up only: UTF-8 BOM needed on Windows PowerShell 5.1; actual Win32 tray menu accessibility differed from runner; both versions remained resident after normal control window close; oversized summary serialization. No evidence these are a scroll UI product regression.
- Previous code and cloud exact-pixel/cache tests unchanged (1,516 / 1,698). 
- **Release gate remains open**: no main merge/tag/release; physical visual acceptance and strict performance criterion outstanding. No Mica change.
