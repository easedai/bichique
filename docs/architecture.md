# Architecture

## System shape

```text
┌──────────────────────┐        ┌──────────────────────┐
│  bichique-tui        │        │  bichique-web        │
│  Ratatui client      │        │  Topcoat server      │
└──────────┬───────────┘        └──────────┬───────────┘
           │  bichique-proto types         │
           └──────────────┬────────────────┘
                          │
                ┌─────────▼──────────┐
                │  control plane     │
                │  bichique-control  │
                │  Toasty + Postgres │
                └─────────┬──────────┘
                          │ tasks / approvals / events
                ┌─────────▼──────────┐
                │  runner            │
                │  bichique-core     │
                │  bichique-sandbox  │
                └─────────┬──────────┘
                          │
                 one worktree + branch
                 per task and agent
```

The TUI and web app are thin clients. They depend on `bichique-proto` for wire
types and on `bichique-control` for control-plane operations; they do not
implement agent or database logic themselves.

The runner owns execution. It runs a `bichique-core` session inside a sandbox
and streams `Event` values. In this scaffold the TUI embeds a demo runner and
the runner binary prints JSONL; there is no network transport between runner and
control plane yet.

## One agent, one worktree, one branch

`bichique-sandbox::WorktreeManager` enforces the isolation rule:

- task `{task_id}` gets the worktree `.worktrees/{task_id}`
- the branch is `bichique/{task_id}`
- the worktree is created from the repository's current `HEAD`
- teardown removes the worktree but leaves the branch for review

This keeps concurrent agents from sharing a working directory. Docker and
Firecracker backends will provide stronger process/filesystem/network isolation
later, but they keep the same one-task-per-environment rule.

## Memory model

Memory is scoped and author-attributed:

- **Personal** memory belongs to one user (`MemoryScope::Personal { owner }`).
- **Team** memory belongs to a team (`MemoryScope::Team { team_id }`).
- Every entry records its `author`, `created_at`, optional `updated_at`, and an
  `MemoryAcl`.
- ACL visibility is `private`, `team`, or `org`, with explicit `allow_users`
  and `allow_teams` grants.
- Reads are hidden unless the principal is the author/owner, matches the scope,
  appears in an allow list, or the entry is org-visible.
- Writes are rejected for personal memory written by anyone other than its
  owner, and for team memory written by a non-member.

The scaffold implements these rules in `bichique-memory::InMemoryStore`. The
PostgreSQL schema already has `memory_entries` with `scope`, `team_id`,
`owner_user_id`, `author_id`, `acl`, `tags`, and an `embedding vector(1536)`
column for the future pgvector store.

## Sandboxing vs permissions

These are separate controls and both are required:

- **Sandboxing** limits *where* code can run: filesystem view, processes,
  network, resources, and lifetime. A sandbox protects the host even when a
  command is allowed.
- **Permissions** decide *whether* a tool call should run: `Allow`, `Ask`, or
  `Deny` based on policy rules such as `Bash(git *)`.

An allowed command still runs inside the sandbox. A denied command never
reaches it. The TUI demonstrates the approval path: the demo asks before
`echo`, and `a`/`d` resolve the request.

## Multi-tenancy

Every tenant-owned table has an `org_id` and PostgreSQL row-level security:

- `bichique-control` opens a Toasty transaction.
- It sets `app.org_id` with `set_config('app.org_id', $1, true)`.
- Toasty queries in that transaction are filtered by the RLS policies.
- `FORCE ROW LEVEL SECURITY` also applies to the table owner.

`users` is a global identity table; membership and all tenant data are
org-scoped. The demo org is seeded by the initial migration.

## Database and migrations

The control plane uses Toasty 0.12 with the PostgreSQL driver. Toasty owns model
DDL and migration snapshots. RLS policies, the pgvector extension/column/index,
and demo seed rows are hand-written SQL appended to the generated initial
migration because Toasty does not model those database features.

See [`decisions.md`](decisions.md) for versions and the full rationale.
