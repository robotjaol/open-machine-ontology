# UI registries

Run `scripts/install-ui-refs.sh` inside `web/` to add components.
All of them install as source files into `web/src/components`.
You own the code after install, so check each license on the library site.

| Library | How it installs | Status |
| --- | --- | --- |
| shadcn/ui | `npx shadcn@latest add <name>` | Official CLI |
| Magic UI | `npx shadcn@latest add @magicui/<name>` | Registry namespace set in components.json |
| Aceternity UI | `npx shadcn@latest add @aceternity/<name>` | Registry namespace set in components.json. Some parts are paid. |
| MapCN | `npx shadcn@latest add @mapcn/map` | Uses MapLibre GL, no API key |
| 21st.dev | `npx @21st-dev/cli@latest init --client claude` | Needs an API key from 21st.dev/mcp |
| Motion Primitives | Copy per component from the site, or the 21st.dev library page | sliding-number is already in reference/sales-crm-mit |
| UIAble | shadcn registry published at uiable.com | Check the registry URL on the site, then add it to components.json |
| Uiverse | Copy HTML and CSS from uiverse.io | No CLI. Check the license shown on each element. |

Verified from public docs on 2026-11-17: shadcn, Magic UI, Aceternity, MapCN, 21st.dev.
Not verified here: exact Motion Primitives CLI form and the UIAble registry URL.
