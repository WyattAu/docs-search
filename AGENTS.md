# AGENTS.md — docs-search

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: Rust, Apache-2.0. Client-side search index for docs sites: FST + roaring postings, BM25-shaped ranking, wasm32-clean. docs-core extension program (REQ-Q). Measured 2026-11-10 via gh api (public, not archived/fork). Published 0.1.0 2026-11-10.

| Registry | |
|---|---|
| area | docs |
| status | support |
| crates.io | `docs-search` |
| site | https://docs-search.wyattau.com/ |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->

## Where the truth lives

| Concern | File |
|---|---|
| Crate manifest | `Cargo.toml` |
| Implementation | `src/` |
| Tests (property, integration) | `tests/` |
| Pattern adoption notes | `PATTERN_ADOPTION.md` |
| Supply-chain policy | `deny.toml` |
| Imports registry | `supply-chain/imports.lock` |
| History | `CHANGELOG.md` |
