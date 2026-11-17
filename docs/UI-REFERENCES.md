# UI references for this project

## Inspiration for version 0.4 (design only, no code copied)

| Source | What we took | Where it shows |
| --- | --- | --- |
| shadcn/ui | Neutral tokens, 1 px subtle borders, radius scale, component naming | `index.css`, `components/ui/*` |
| Magic UI | Number ticker, bento style stat grid, staggered reveal | `AnimatedValue`, `.stagger` |
| Motion Primitives | Animated number, spotlight, short non bouncy transitions | `Stat` spotlight, tabs marker |
| Aceternity UI | Hover card spotlight idea (we dropped the decorative backgrounds) | `.spot`, `.card-hover` |
| 21st.dev | Stat card layout, dark first palette, command palette pattern | Dashboard tiles, `CommandPalette` |
| Uiverse | Switch and loader ideas | `components/ui/switch.tsx`, `Spinner` |

Each element was written for this project with Tailwind and CSS. Check the license of any element before you copy it from those sites. Design rules we followed are in docs/UI-DESIGN.md.

## Starting points per screen (from version 0.1)

| Screen | Library to start from | Note |
| --- | --- | --- |
| Tag mapping table | shadcn table, reference/sales-crm-mit/companies-table | Dense rows, keyboard friendly |
| Live values | Magic UI number-ticker, reference/sales-crm-mit/sliding-number.tsx | Animate only value changes |
| Ontology tree | shadcn, Motion Primitives for expand and collapse | Keep motion short |
| Plant layout (later) | MapCN with a floor image layer [x] check support | Optional |
| Empty and error states | Uiverse for loaders, UIAble for form blocks | Check license per element |

See reference/ui-registries/README.md for install commands.
