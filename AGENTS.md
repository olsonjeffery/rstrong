# AGENTS.md

## Toolchain

Requires **Rust nightly-2025-10-22**. No `rust-toolchain.toml` exists — set it manually:

```
rustup override set nightly-2025-10-22-x86_64-unknown-linux-gnu
```

Cargo lock version 4 and edition 2024 features require this nightly. Builds will fail on stable.

## Commands

| Task | Command |
| ----- | -------- |
| Run all specs | `make specs` |
| Run WIP-tagged specs only | `make specs-wip` |
| Serve docs | `make serve-book` |

Under the hood, `make specs` runs:

```
cargo test --test features -- -vvv --fail-fast
```

## Workspace Structure

```
rstrong_lib/       — shared types (Lexeme, LexemeKind, CorpusSpan, primitives)
enlatdef_lexer/  — lexer for the "en-lat-def" charset
parser/          — parser producing a flat AST (Vec<Expr> with arena indices)
tests/           — Cucumber/Gherkin BDD harness (all testing lives here)
book/            — mdbook documentation
```

Dependency flow: `rstrong_lib` <- `enlatdef_lexer` <- `parser` <- `tests`

No binary crate yet — this is all libraries plus a test harness.

## Code Constraints

- `#![deny(warnings)]` in all crates — warnings are errors.
- `#![deny(clippy::expect_used, clippy::unwrap_used)]` in library crates — use
`anyhow` Result returns instead of `.unwrap()`/`.expect()`.
- The `tests` crate (edition 2021) does not have the unwrap/expect restriction.

## Testing Strategy

All automated tests are Gherkin `.feature` files under `tests/features/`.

Step definitions live in `tests/src/steps/`.

- Tag in-progress scenarios with `@wip` to run them in isolation via `make specs-wip`.
- Test runner entrypoint: `tests/tests/features.rs`.
- Output goes to `specs-results.json` (gitignored).

There are no unit tests — everything goes through the BDD harness.

## Architecture Notes

- **Flat AST**: The parser uses `Vec<Expr>` with `FastRef(usize)` indices for
parent-child links, not recursive/nested types.
- **Charset abstraction**: Lexer rules are parameterized by a `CharSet`
trait. Only `EnLatDefCharSet` is implemented.
- **No codegen yet**: The compiler targets Rust output eventually, but
only lexing and parsing exist today.

## VCS

This repo uses **Jujutsu** (`.jj/` present). Use `jj` commands, not raw `git`.
