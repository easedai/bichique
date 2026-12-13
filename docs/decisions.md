# Architecture decisions

This file records decisions that are costly to reverse. Update it whenever a
dependency, protocol shape, persistence choice, or isolation rule changes.

## 0001 — Rust 1.100.1 and edition 2024

**Status:** accepted · **Date:** 2026-12-13

Use the latest stable toolchain at scaffold time: Rust `1.100.1`, edition 2024.
Topcoat 0.12.1 requires Rust 1.99; Toasty 0.12 requires 1.95; Ratatui 0.30.2
requires 1.88. None of the selected dependencies requires falling back to 2021.

## 0002 — Toasty for the control plane/CRM

**Status:** accepted · **Date:** 2026-12-13

Use `toasty = "=0.12.0"` with the PostgreSQL driver for `bichique-control`.
Toasty is the only database client; there is no SQLx dependency.

Why Toasty works here:

- PostgreSQL support through `tokio-postgres`, with UUID, `jiff` timestamps,
  JSONB, native arrays, indexes and transactions.
- `uuid::Uuid` keys with `#[key] #[auto]` generate UUID v7.
- Raw SQL through `toasty::sql` uses the same transaction handle as Toasty
  queries.
- `toasty-cli` generates migration DDL and `embed_migrations!` applies it at
  startup.

Consequences:

- Toasty owns the model-generated table/index DDL.
- RLS, pgvector and seed SQL are appended to the generated initial migration and
  must be reviewed by hand.
- The Toasty snapshot does not represent RLS, pgvector or seed rows.
- Applied migrations are never edited; add a new migration for model changes and
  add policies for new tenant tables.
- Toasty's optional MySQL driver declares SQLx as a dependency. It is not
  enabled or compiled by bichique (`cargo tree -i sqlx` prints nothing), but
  Cargo may list it as an optional transitive package in `Cargo.lock`.

## 0003 — jiff timestamps

**Status:** accepted · **Date:** 2026-12-13

Use `jiff = "=1.1.1"` for protocol and model timestamps. Toasty 0.12 uses jiff
1.1 for `TIMESTAMPTZ` mapping, so using jiff in `bichique-proto` avoids a
conversion layer between the wire protocol and the database. Jiff serializes as
RFC3339 through serde.

## 0004 — UUID v7 identifiers

**Status:** accepted · **Date:** 2026-12-13

All entity IDs are newtypes over `uuid::Uuid`, generated with `Uuid::now_v7()`.
Toasty also generates UUID v7 for `uuid::Uuid` key fields with `#[auto]`.
Time-ordered keys keep B-tree indexes friendlier than random UUID v4 values.

## 0005 — Event envelope and protocol version

**Status:** accepted · **Date:** 2026-12-13

`PROTOCOL_VERSION` is `1`. Each `Event` variant carries a shared `EventMeta`
(`session_id`, `seq`, `timestamp`) which is flattened into the JSON object. The
enum is internally tagged with `"type"`.

`seq` starts at 1 and increases monotonically per session. A breaking wire change
requires a new protocol version and a note in `docs/event-protocol.md`; additive
fields stay in v1 and clients must tolerate unknown fields.

## 0006 — Row-level security through Toasty raw SQL

**Status:** accepted · **Date:** 2026-12-13

Tenant tables use PostgreSQL RLS with `FORCE ROW LEVEL SECURITY`. The control
plane opens a Toasty transaction and runs:

```sql
SELECT set_config('app.org_id', $1, true)
```

before any tenant query. Policies compare `org_id` with
`nullif(current_setting('app.org_id', true), '')::uuid`.

The local owner is also subject to RLS because of `FORCE`. Migrations run as the
owner before policies are enabled; the seed rows are inserted before RLS is
turned on.

## 0007 — pgvector via custom SQL

**Status:** accepted · **Date:** 2026-12-13

The local database image is `pgvector/pgvector:pg18`. Toasty 0.12 does not expose
PostgreSQL's `vector` type as a model field. The scaffold therefore:

- creates the `vector` extension in the initial migration,
- adds `memory_entries.embedding vector(1536)` and an HNSW cosine index by hand,
- omits `embedding` from the Toasty model,
- will read/write embeddings through `toasty::sql` until Toasty supports the
  type.

This preserves pgvector availability without adding SQLx.

## 0008 — Worktree and branch per task

**Status:** accepted · **Date:** 2026-12-13

`WorktreeManager` creates `.worktrees/{task_id}` on branch
`bichique/{task_id}`. Teardown removes the worktree and intentionally leaves the
branch for review. Docker and Firecracker backends will follow the same
one-environment-per-task rule.

## 0009 — Optional database in the web scaffold

**Status:** accepted · **Date:** 2026-12-13

`bichique-web` attempts to connect to `BICHIQUE_DATABASE_URL` and applies
embedded Toasty migrations. If the database is unavailable it logs a warning and
serves empty Projects/Sessions pages. `/health` reports whether the database is
connected. This keeps `cargo run -p bichique-web` useful before Postgres is
started.

A production deployment should run migrations as a separate step and fail
readiness when the database is unavailable.

## 0010 — No Tailwind requirement

**Status:** accepted · **Date:** 2026-12-13

Topcoat's docs make Tailwind optional. The scaffold uses a small inline
stylesheet so `cargo run -p bichique-web` needs no Node toolchain.

## 0011 — Workspace conventions

**Status:** accepted · **Date:** 2026-12-13

- `unsafe_code = "forbid"` at workspace level.
- Clippy pedantic is enabled with narrowly scoped allowances.
- Libraries use `thiserror`; binaries use `anyhow`.
- Libraries and services use `tracing`; the runner binary reserves stdout for
  machine-readable JSONL.
- `bichique-web` and `bichique-tui` are thin clients over `bichique-proto` and
  `bichique-control`.

## Pinned dependency versions

| Crate | Version | Why pinned |
|---|---:|---|
| `topcoat` | `=0.12.1` | Early-stage framework with frequent breaking changes |
| `toasty` | `=0.12.0` | Early-stage ORM; migrations and raw SQL are version-sensitive |
| `toasty-cli` | `=0.12.0` | Must match the ORM's migration format |
| `ratatui` | `=0.30.2` | TUI API |
| `crossterm` | `=0.29.0` | Must match Ratatui's backend |
| `jiff` | `=1.1.1` | Must match Toasty's jiff 1.1 line |
| `uuid` | `=1.29.3` | UUID v7 and serde |
| `tokio` | `=1.54.2` | Async runtime |
| `serde` / `serde_json` | `=1.0.230` / `=1.0.157` | Wire protocol |
| `thiserror` / `anyhow` | `=2.0.21` / `=1.0.105` | Library/binary errors |
| `clap` | `=4.6.10` | TUI CLI |
| `tracing` / `tracing-subscriber` | `=0.1.44` / `=0.3.23` | Logging |
| `async-trait` | `=0.1.92` | Async traits in core/sandbox/memory |
| `futures` | `=0.3.34` | Crossterm event stream |
| `dotenvy` | `=0.15.7` | `.env` loading in the web app |
| `tempfile` | `=3.27.0` | Worktree tests |
