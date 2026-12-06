# `wiwitool-engine` Crate Guidelines

## Style & Architecture

- **Language:** Write all repository text (code, comments, error messages, and
  documentation) in English.
- Open every `.rs` file with a 1-2 line `//!` purpose header.
- No step-by-step comments (`// step 1...`). Comment only non-obvious *why*.
- Strict formatting: 4 spaces, 80 columns (`rustfmt.toml`), generous blank lines
  between logical blocks and before `if`/`match`/`for`.
- Keep functions short (<= 60 lines), single-purpose, with early returns and
  borrowed inputs (`&str`, `&[u8]`) unless ownership is required.
- Use `Option<T>` for absence and `Result<T, EngineError>` for domain failures.
  Never use `unwrap()`, `expect()`, or `panic!` in production code (tests only).
- Model closed sums as `enum` + `match`; use traits only for open extensions
  (`Pack`, `OggEncoder`, `LogSink`).
- Zero mutable globals, zero `println!`, zero `std::fs` inside packs.

## Adding a New `Pack`

1. Create `src/<pack>.rs` with its data types and `<Name>Pack` struct.
2. Implement `Pack`, writing via `PackContext` (`writer` + topic-scoped `log`).
3. Add its collection and optional `namespace` to `Workspace` and `Engine`.

## Mandatory Verification Loop

Run these commands inside `engine/` in a loop after every change until all exit
with code `0`, without silencing warnings via `#[allow(...)]` or skipping tests:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --no-default-features
```
