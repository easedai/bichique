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

### Running a task in Docker

Pass the task's `worktree.path()` and a trusted image name to
`DockerSandbox::start`. The backend uses the Docker CLI and a local Linux
daemon with the image already loaded (`--pull=never`). The worktree is the
only host bind mount and is writable at `/workspace`, the initial working
directory. The image root is read-only and `/tmp` is a disposable tmpfs.
On Unix, processes run as the worktree owner's numeric UID and GID. The image
must provide `sh`, `sleep`, `cat`, `mktemp`, `cp`, `mv` and `rm` on PATH.

`DockerConfig::new(image)` uses one CPU, 512 MiB memory, a 30-second command
deadline, a 15-minute container lifetime and no network. Supply
`DockerNetwork::Bridge` only when the task's policy permits networking.
Configure the limits before calling `start`. The sleeping entrypoint and
Docker auto-removal bound the lifetime if the runner exits unexpectedly.

`exec` returns the command's status, stdout and stderr, including nonzero
exits. Each output stream is limited to 16 MiB. An operation that times out
or exceeds that bound force-removes the container, including its processes.
File methods transfer bytes through the container, accept workspace-relative
UTF-8 paths and require an existing parent directory. They reject symlink
leaves. Writes replace the destination after all bytes have been received.
Call `teardown().await` before removing the worktree. Teardown preserves
the host files and the branch.

Run the live backend tests with a local Docker daemon:

```sh
docker pull alpine:3.22
cargo test -p bichique-sandbox --test docker -- --ignored
```

Set `BICHIQUE_TEST_DOCKER_IMAGE` to use another loaded image with the
utilities above and `hostname`. The runner demo remains scripted.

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
