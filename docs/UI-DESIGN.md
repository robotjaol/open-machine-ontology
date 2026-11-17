# UI design system

Applies to FORTA Machine Ontology. Version 0.4. The same files are used in all three FORTA packs (`web/src/index.css`, `web/src/components/ui/*`, `web/src/components/shell.tsx`, `web/src/components/charts.tsx`).

## Goal

Modern, smooth and minimal. A plant or sales user should see numbers first. Chrome stays quiet.

## Tokens

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| surface | #f8f7f4 | #0f0e0d | Page background (about 60 percent of a screen) |
| panel | #ffffff | #171614 | Cards, tables, sidebar (about 30 percent) |
| accent | #c2410c | #ee8148 | Primary button, active nav, focus (about 10 percent) |
| ink / muted | #191816 / #66635b | #ecebe6 / #9d998d | Text |
| line | 10 percent ink | 9 percent white | 1 px borders on every raised surface |

Shadows are soft in light mode (alpha under 0.08). Dark mode uses a 1 px inset top highlight instead of shadow. Font: Geist and Geist Mono, self hosted through `@fontsource-variable`, no network call at run time.

## Motion

| Rule | Value |
| --- | --- |
| Durations | 100, 150, 200, 300 ms only |
| Easing | ease out on enter, ease in on exit |
| Animated properties | `transform` and `opacity` only |
| Page and card entry | 300 ms reveal, 40 ms step per child (max delay 240 ms), translate 6 px |
| Dialog | `@starting-style` enter 200 ms, exit 150 ms, blurred backdrop |
| Loading | Skeleton shimmer for loads over 100 ms, spinner inside buttons |
| Numbers | Count up over 600 ms on first paint. This is a documented exception to the duration list. |
| Reduced motion | `prefers-reduced-motion: reduce` sets every duration to 0.001 ms and the count up shows the final value |

Not used: bounce, spring overshoot, decorative infinite loops, parallax, blur in reveal animations.

## Components

| Part | File | Behavior |
| --- | --- | --- |
| App shell | `components/shell.tsx` | Sidebar with sliding active marker, search box that opens the command palette (Ctrl K or Cmd K), user chip, theme and sign out icon buttons with labels. Under 768 px it becomes a top bar with a scrolling nav. |
| Command palette | `components/shell.tsx` | Jump to any page by typing. Arrow keys, Enter, Esc. |
| Stat card | `components/ui/blocks.tsx` | Animated number, cursor following spotlight, hover border |
| Button | `components/ui/button.tsx` | Variants primary, outline, ghost, danger. `loading` prop. Press scale 0.98. |
| Tabs, Switch, Badge | `components/ui/*` | Sliding underline, accessible switch, status dot with text label |
| Dialog | `components/ui/dialog.tsx` | Native `dialog`, focus trap by the browser, close button with label |
| Table | `components/ui/table.tsx` | Framed card, hairline rows, hover row |
| Charts | `components/charts.tsx` | Chart and table toggle, dashed grid, crosshair tooltip, bar grow on enter |
| Empty and loading | `components/ui/blocks.tsx` | Skeleton rows, empty state with icon and next action |

Icons come from `lucide-react` (already a dependency): LayoutDashboard, Activity, Cable, Share2, Database, Network, Gauge.

## Check results (this build)

| Check | Result | Method |
| --- | --- | --- |
| Type check and build | Pass. JS 332.11 kB (101.66 kB gzip), CSS 8.38 kB gzip | `tsc --noEmit`, `vite build` |
| Existing tests | Pass: Rust workspace tests, 31 browser checks and 12 Insights checks | Vitest, cargo test, Playwright Chromium |
| Page overflow at 375 px | 0 px on all 7 pages | `scrollWidth - clientWidth` per page |
| Reduced motion | All remaining animations last 0.001 ms | `document.getAnimations()` with `reduced_motion=reduce` |
| Text contrast | Lowest pair 4.83:1 (accent on page, light). Muted text 5.60:1 or higher. All pairs pass WCAG AA 4.5:1 for normal text. | Computed from token values |

Not checked: screen reader run, Firefox and Safari, a full axe audit, color blind simulation of charts.

## Change it

1. Edit the tokens at the top of `web/src/index.css`. Everything else reads them.
2. Keep new motion inside the duration list above.
3. If you copy the files between packs, copy `index.css` and the `components` folder together.
