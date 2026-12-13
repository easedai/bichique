# AGENTS.md

## Verify
- Full gate: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check`.
- Focused test: `cargo test -p <crate> [test_name]`.
- Default tests must pass without Postgres or Docker. Worktree tests need `git`.
- DB/RLS smoke test is ignored:
  `BICHIQUE_TEST_DATABASE_URL=postgres://bichique:bichique@localhost:5432/bichique_test cargo test -p bichique-control -- --ignored`
  Compose creates `bichique_test` only on a fresh volume.
- Do not assume CI provisions Postgres; check `.github/workflows/ci.yml`.

## Run
- Web: `cargo run -p bichique-web` (http://127.0.0.1:3000).
- TUI: `cargo run -p bichique-tui`. This package produces the `bichique` binary;
  `bichique runner` is the JSONL demo and `bichique --version` works.
- Runner: `cargo run -p bichique-runner`; stdout is JSONL, logs go to stderr.
- Runner and TUI use a scripted `FakeProvider`; there is no model API or
  control-plane transport yet.

## Boundaries
- `bichique-proto` is the only source of wire types. Do not define parallel DTOs
  in UI crates.
- `bichique-web` and `bichique-tui` are thin clients; put logic in
  proto/core/control/memory/sandbox.
- `bichique-control` uses Toasty 0.12 + Postgres. Do not add SQLx. Toasty's
  optional MySQL driver may put SQLx in `Cargo.lock`; `cargo tree -i sqlx` should
  be empty.
- Configuration is env-only and `BICHIQUE_*`-prefixed;
  `bichique.toml.example` is not loaded.
- No auth yet: web uses `BICHIQUE_DEFAULT_ORG_ID` / the seeded demo org.
- Web intentionally starts without Postgres for local dev; `/health` reports
  `database:false`. Production readiness is a separate task.
- Web styling is inline CSS; no Tailwind/Node.

## DB and migrations
- `toasty-cli` 0.12.0 is required:
  `cargo install toasty-cli --version 0.12.0 --locked --no-default-features --features postgresql`.
- Config: `crates/bichique-control/Toasty.toml`; migrations/snapshots/history
  live under `crates/bichique-control/toasty/`.
- After model changes:
  `toasty -p bichique-control migrate generate --name describe_change`.
  Review the SQL and append RLS/pgvector/seed changes.
- Never edit an applied migration. Generated DDL does not include RLS, pgvector,
  or seed rows.
- RLS: every tenant table uses `FORCE ROW LEVEL SECURITY`; control sets
  `app.org_id` with `set_config` per transaction. `users` is global; tenant
  tables are org-scoped. Add policies for new tenant tables.
- `memory_entries.embedding vector(1536)` is hand-written and intentionally
  absent from the Toasty `MemoryEntry` model; access it via `toasty::sql`.
- Web auto-applies embedded migrations for dev; production must apply separately.

## Invariants
- Event `seq` starts at 1 and is monotonic per session; `PROTOCOL_VERSION`
  changes only for breaking wire changes.
- One task = one worktree `.worktrees/{task_id}` + branch
  `bichique/{task_id}`.
- Permissions decide whether a tool runs; the sandbox limits what it can touch.
  Keep them separate.
- Personal memory is only owner-writable; team memory only team members; reads
  enforce ACLs.
- IDs are proto newtypes over UUID v7; timestamps are `jiff::Timestamp` RFC3339.
- Libraries use `thiserror`, binaries `anyhow`; use `tracing`. Runner stdout is
  protocol JSONL only.
- `unsafe_code` is forbidden. Direct deps are pinned `=x.y.z` (Topcoat/Toasty/
  Ratatui are early-stage); update `docs/decisions.md` for dependency, protocol
  or persistence changes.

## Topcoat/Ratatui quirks
- Topcoat `view!` interpolation only accepts certain types. Use `.as_str()` for
  borrowed strings and `.to_string()` for IDs/timestamps/owned strings in loops.
- `view!` bodies are not rustfmt-formatted; `topcoat fmt` is optional and not in
  CI.
- Ratatui 0.30 uses `init()/restore()` and crossterm 0.29; do not bump one
  independently.
