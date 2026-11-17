# Contributing

## Setup

1. Rust 1.80 or newer, Node 22.
2. `cargo test --workspace` must pass before you start.
3. `cd web && npm install && npm run build`.

## Code style

- Plain code with clear names. Prefer a loop over a clever chain.
- Comments are short labels, three words at most per line.
- No emojis or decorative text in code, comments or docs.
- Rust: `cargo fmt` and no new `unwrap` on user input. Return a typed error.
- Web: TypeScript strict, `npm run typecheck` clean, shared parts in `web/src/components/ui`.

## Where things go

| Change | Place |
| --- | --- |
| Hierarchy rules, units, matching | `crates/ontology-core` with unit tests |
| New protocol | `crates/ontology-acquire` (config kind, source, `AnySource` arm, validation) |
| Routes and storage | `crates/ontology-server` with a test in `tests/` |
| Screens | `web/src/pages` |

## Add a source type

1. Write the codec in `ontology-core` and test frames with byte arrays.
2. Add the config struct and a `SourceKind` variant, extend `validate` and `build`.
3. Add an `AnySource` arm and the `Source` impl.
4. Test with a fake device on `127.0.0.1:0` like `tests/sources.rs`.
5. Add a form in `web/src/pages/sources.tsx` and a row in docs/API.md.

## Pull request checklist

- [ ] `cargo test --workspace` passes
- [ ] `npm run build` passes
- [ ] New route has a test for success, bad input and missing token
- [ ] Docs updated (API.md, FEATURES.md)
- [ ] No secret in the diff

## Security reports

Open a private report with the maintainer. Do not post tokens or plant addresses in issues.

## License

Contributions are accepted under the project license (see LICENSE).
