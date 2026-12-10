---
name: cosmic-ui-ux
description: >-
  Design and refine Pulse's COSMIC panel button, symbolic icons, popup layout,
  typography, spacing, and accessibility (a11y). Use when building or reviewing
  applet UI components, visual hierarchy, themes, or SVG assets.
---

# COSMIC Panel Applet UI/UX & Accessibility

Use this runbook when designing or auditing Pulse's visual interface and assets.

## 1. Native COSMIC Panel Behavior

- **Panel orientation & size:** Respect both horizontal (Top/Bottom) and vertical (Left/Right) panels via `self.core.applet.is_horizontal()`, `suggested_size(true)`, and `suggested_padding(true)`.
- **Shrinkable & hoverable:** Keep `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`, and `X-OverflowMinSize=1` in the `.desktop` entry so `cosmic-panel` classifies Pulse as shrinkable and sends `SuggestedBounds` for smooth overflow shedding instead of parent-surface eviction.
- **Transparent applet surface:** Always return `Some(cosmic::applet::style())` from `Application::style` so the panel button matches panel transparency and dock styling.

## 2. Theme Coherence, Frosted Glass & Overview Bento Dashboard

- Use `libcosmic` semantic text styles (`widget::text::title4`, `body`, `caption`), monospace numerals (`font::mono()`), and spacing tokens (`theme.cosmic().space_*`) rather than hardcoded pixel colors or magic light/dark hex values.
- **440 px Popover, Shared Primitive Kit & Frosted Glass Surface Hygiene:** Render inside Pulse's widened `440 px` (`420–460 px` overridden `popup_container` / `size_limits`) COSMIC popover opened via `Action::Surface(app_popup)`. Reuse the shared non-generic COSMIC primitive kit in `src/widgets/primitives.rs` (re-exported via `src/widgets/mod.rs`: `bento_card*`, `inset_panel`, `stat_row`, `severity_pill`, `inline_ratio_bar`, `notice_card`, `segmented_pill_strip`, zero-capture ZST style functions) using alpha-blended COSMIC surface tokens (`cosmic.background(theme.transparent).component.*`) — **NEVER** hard opaque card backgrounds or redundant nested `.clip(` masks, so native `theme.frosted_applets` compositor blur remains sharp and legible across Dark, Light, High-Contrast, and Solid modes.
- **Overview Bento Grid (`src/views/{header,footer,overview/*}`):**
  - Header (`src/views/header.rs`): brand icon + `Pulse`, `PowerProfile` pill badge (incl. `Power Saver`), Pause/Resume toggle, Settings gear, Close `×` (with `Position::Left` `300 ms`-delayed elevated tooltips so they never collide with the tab bar or top edge), and 8-tab navigation bar (`Overview`, `CPU`, `GPU`, `Sensors`, `Storage`, `Memory`, `Net`, `Power`) fitting cleanly inside `416 px` inner width.
  - 2-Column + Full-Width Bento Grid (`src/views/overview/{mod.rs, *_card/}`): Row 1 (`cpu_card` | `gpu_card`, flush `182 px` across hybrid/single-GPU/D3cold modes via `sparkline + optional VRAM + optional companion == 75 px`), Row 2 (`fans_thermals_card` | `memory_card`, flush `174 px` with `status_badge` header parity preventing Normal↔Warn vertical bounce), Row 3 (`storage_card`, full width with dual-series I/O sparkline, SMART badges, and Flatpak `UDisks2` fallback).
  - Footer (`src/views/footer.rs`): live physical NIC `↓`/`↑` rates, `Customize Top Bar`, and `System Monitor` buttons.
  - Keep normal temperature pills in `cpu_card` and `gpu_card` consistently tinted with module accent (`resolved.icon`), elevating cleanly to `warn` / `critical`.
- **7 Deep-Dive Diagnostic Tabs (`src/views/tabs/`):**
  - Shared `TabContext`, `TabUiState` (with zero-clone `record_snapshot` & active-tab `invalidate_caches_for_active_tab`), `HistoryRange` (`60s`/`5m`), and Frosted-Glass helpers (`tab_scroll` capped at `500 px`, `section_card`, `section_header`, `kv_row`, `history_range_toggle`, `filter_pill_button`, `action_button`, `is_sensor_pinned`) in `src/views/tabs/mod.rs`.
  - Modular tab packages (`tab_cpu/`, `tab_gpu/`, `tab_sensors/`, `tab_storage/`, `tab_memory/`, `tab_net/`, `tab_power/`): adapt to `DeviceCapabilities` across desktops/laptops/ARM64/VMs, covering per-core matrix + top-5 CPU procs, multi-GPU selector + `Sleeping (D3)` + `Software Display` + opt-in DRM `fdinfo`, grouped `hwmon` chip tree + Pin to Top Bar, NVMe/ATA SMART + per-disk R/W sparklines + Flatpak UDisks2 fallback, RAM donut + ZRAM/Zswap/swap + top-5 RAM, per-NIC sparklines + Virtual/VPN filters, and AC/dual-battery/profiles/charge thresholds.
  - Use `crate::sandbox::flatpak_banner` for subtle Frosted-Glass sandbox notices with one-click `Message::LaunchSystemMonitor`.
- **Inline Settings & Space-Budget Studio (`src/views/settings/{mod,top_bar/*,colors,sensors,alerts,general}.rs`) & `src/widgets/color_studio.rs`:**
  - Segmented 5-section studio inside the `440 px` popover (`TopBar`, `Colors`, `Sensors`, `Alerts`, `General`), keeping all controls within `<= 416 px` inner width and resolving popover chrome WCAG-guarded against `popup_theme_ctx`.
  - `src/views/settings/top_bar/{mod,preview,presets,module_list,editors,global_controls,tests}.rs` wires live `ctx.panel_fit()` (`TopBarFitPlan`) into a Space Budget progress meter + `Fits` / `N hidden for space` / `Icon fallback` status pill, orientation-aware preset width tiles, priority guidance, and amber `Hidden — no space` badges on shed modules.
  - `src/widgets/color_studio.rs` provides a 3-tier popover-native RGBA/HSVA/Hex & WCAG 2.1 contrast studio (zero `ColorPickerModel`, with `#RRGGBB`/`#RRGGBBAA` editing, curated swatches, and RON/JSON theme bundle import/export).
- **Cached `tiny-skia` Chart Primitives (`src/widgets/charts/{mod,primitives,caches,tests}.rs`):**
  - Reuse unified `ChartProgram` primitives: `area_sparkline` (with zero-heap downsampling & flat-run simplification), `semicircle_gauge` (with dome-centered value/RPM text + `spacing(3)` clearance above fan labels), `segmented_donut`, batched `per_core_bar_grid` (handles 24-core `2 × 12` P/E grids cleanly), and `thin_progress_bar`.
  - Pair Overview canvases with quantized `OverviewChartCaches` (`invalidate_for_update()` only when `TabId::Overview` is active) and detail-tab canvases with selective `TabChartCaches` (`invalidate_for_active_tab()` clearing only mutated slots of the active tab, plus full clear on theme/tab switches and popup close).
- Provide clear `DeviceCapabilities`-driven fallback states (`sampling…`, `D3cold`, `Software Display`, `No fan sensors`, `UDisks2` sandbox fallback) instead of blank rows or flickering layouts.
- **Multi-Locale 440 px Fit (`i18n/`):** All 11 Wave-1 Fluent locales (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`) must keep panel prefixes `<= 32` UTF-8 bytes (`PanelStr`), a11y strings `<= 64` bytes (`A11yStr`), and header tabs / settings sub-tabs / tooltips within `440 px` visual width budgets enforced by `just check-i18n`.

## 3. Clean-Room Symbolic Assets

- Author all SVG icons clean-room from scratch; never copy SVGs or paths from System76 (`pop-os/cosmic-icons`) or GNOME themes.
- Keep `io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg` strictly monochrome on a `16x16` viewBox with `.symbolic(true)` so COSMIC automatically tints it for light, dark, and high-contrast themes.
- Ensure stroke geometry stays comfortably inside the `0..16` viewBox without clipping at 1× or 2× scale.

## 4. Accessibility (`a11y`)

- Keep the `a11y` feature enabled on `libcosmic`.
- Use real interactive button widgets (`button_from_element`, `menu_button`) with clear labels rather than raw mouse-area containers so keyboard navigation and screen readers work out of the box.
- Avoid conveying sensor states solely by color; pair icons/bars with explicit numeric units (`%`, `GiB`, `°C` / `°F`).
