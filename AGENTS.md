# AGENTS.md

Instructions for agents working on the bichique repository.

## Build and test

Run these before committing:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
```

Database integration test (optional, requires Postgres with pgvector):

```bash
BICHIQUE_TEST_DATABASE_URL=postgres://bichique:bichique@localhost:5432/bichique_test \
  cargo test -p bichique-control -- --ignored
```

The default suite must pass without a database or Docker.

## Conventions

- **No business logic in UI crates.** `bichique-web` and `bichique-tui` are thin
  clients over `bichique-proto` and the control/core/sandbox libraries.
- **Errors:** libraries use `thiserror`; binaries use `anyhow`.
- **Logs:** use `tracing`. The runner binary reserves stdout for JSONL protocol
  events; logs go to stderr.
- **Unsafe:** workspace lints forbid `unsafe_code`. Do not add an allow.
- **Dependencies:** pin exact versions in `[workspace.dependencies]` with
  `=x.y.z`. Update `docs/decisions.md` whenever a dependency, protocol shape, or
  persistence decision changes.
- **IDs and timestamps:** use the newtypes in `bichique-proto`; timestamps are
  `jiff::Timestamp` serialized as RFC3339.
- **Small commits:** keep commits logical and run `cargo check --workspace`
  after each step.

## Database and migrations

The control plane uses Toasty 0.12 with PostgreSQL; there is no SQLx dependency.

- Generated model DDL lives in `crates/bichique-control/toasty/migrations/`.
- RLS policies, the pgvector extension/column/index, and seed rows are
  hand-written SQL appended to the generated migration.
- Never edit an applied migration. Add a new migration instead.
- When adding an org-scoped table, add `ENABLE ROW LEVEL SECURITY`,
  `FORCE ROW LEVEL SECURITY`, and select/insert policies using
  `app_current_org_id()`.
- After model changes:

  ```bash
  toasty -p bichique-control migrate generate --name describe_change
  ```

  Review the generated SQL and add any required RLS/pgvector statements.
- The web app applies embedded migrations on startup for local development.
  Production deployments must apply migrations separately.

## Critical invariants

- One task gets one worktree (`.worktrees/{task_id}`) and one branch
  (`bichique/{task_id}`).
- Event `seq` starts at 1 and is monotonic per session.
- `PROTOCOL_VERSION` only changes for breaking wire changes.
- Permissions and sandboxing are separate: permissions decide whether a tool may
  run; the sandbox limits what it can touch when it does.
- Personal memory is writable only by its owner; team memory only by team
  members. Reads must enforce ACLs.
