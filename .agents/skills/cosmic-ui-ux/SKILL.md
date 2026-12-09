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
- **Shrinkable & hoverable:** Keep `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, and `X-OverflowPriority=10` in the `.desktop` entry so the COSMIC panel manages overflow and hover gracefully.
- **Transparent applet surface:** Always return `Some(cosmic::applet::style())` from `Application::style` so the panel button matches panel transparency and dock styling.

## 2. Theme Coherence & Typography

- Use `libcosmic` semantic text styles (`widget::text::title4`, `body`, `caption`) and spacing tokens (`theme.cosmic().space_*`) rather than hardcoded pixel colors or magic light/dark hex values.
- Use crisp, scannable layouts inside Pulse's widened `440 px` (`420–460 px` overridden `popup_container` / `size_limits`) COSMIC popover width: Frosted-Glass-safe translucent bento cards (`cosmic.background(theme.transparent).component.*`), aligned numeric readouts, and clear dividers between sensor groups.
- Provide clear fallback states (`sampling…`, `unavailable`, `none detected`) instead of blank rows or flickering layouts.

## 3. Clean-Room Symbolic Assets

- Author all SVG icons clean-room from scratch; never copy SVGs or paths from System76 (`pop-os/cosmic-icons`) or GNOME themes.
- Keep `io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg` strictly monochrome on a `16x16` viewBox with `.symbolic(true)` so COSMIC automatically tints it for light, dark, and high-contrast themes.
- Ensure stroke geometry stays comfortably inside the `0..16` viewBox without clipping at 1× or 2× scale.

## 4. Accessibility (`a11y`)

- Keep the `a11y` feature enabled on `libcosmic`.
- Use real interactive button widgets (`button_from_element`, `menu_button`) with clear labels rather than raw mouse-area containers so keyboard navigation and screen readers work out of the box.
- Avoid conveying sensor states solely by color; pair icons/bars with explicit numeric units (`%`, `GiB`, `°C` / `°F`).
