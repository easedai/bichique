# Event protocol

Current version: **1** (`PROTOCOL_VERSION = 1`).

The runner and the control plane exchange newline-delimited JSON (JSONL) in the
scaffold. A future transport (HTTP/SSE or WebSocket) will carry the same objects.

## Envelope

Every event is an internally tagged object:

```json
{
  "type": "message",
  "session_id": "01a26f33-a3f0-759c-8f2c-c865c294c23e",
  "seq": 2,
  "timestamp": "2026-12-13T11:39:45.008829Z",
  "role": "assistant",
  "content": "Working on the task..."
}
```

Common fields:

| Field | Type | Meaning |
|---|---|---|
| `type` | string | Event variant in `snake_case` |
| `session_id` | UUID v7 | Session that produced the event |
| `seq` | u64 | Monotonic sequence within the session, starting at 1 |
| `timestamp` | RFC3339 UTC | Event creation time |

`seq` is assigned by `AgentSession` before the event is sent. Gaps are a bug;
clients may use `seq` to deduplicate or detect missed events after reconnect.

## Event types

| `type` | Extra fields | Purpose |
|---|---|---|
| `session_started` | `task_id?`, `runner_id?` | Session execution began |
| `message` | `role`, `content` | User, assistant, system or tool message |
| `tool_call` | `call_id`, `tool`, `arguments` | The model requested a tool |
| `tool_result` | `call_id`, `ok`, `output`, `duration_ms?` | Tool completed or failed |
| `approval_requested` | `approval_id`, `call_id`, `tool`, `arguments`, `reason?` | Human decision required |
| `approval_resolved` | `approval_id`, `decision`, `resolved_by?` | Allow/Ask/Deny resolved |
| `diff_produced` | `path`, `diff` | Agent produced a reviewable diff |
| `memory_read` | `memory_id`, `scope` | Agent read a memory entry |
| `memory_written` | `memory_id`, `scope`, `author` | Agent wrote a memory entry |
| `error` | `code`, `message`, `retryable` | Recoverable or terminal error |
| `session_ended` | `reason`, `summary?` | Terminal event |

`role` is one of `system`, `user`, `assistant`, `tool`; `decision` is `allow`,
`ask` or `deny`; `reason` for session end is `completed`, `cancelled`, `failed`
or `timeout`.

## Approval handshake

```text
model -> tool_call
session -> approval_requested { approval_id }
client -> approval_resolved { approval_id, decision }
session -> tool_result
```

The TUI shows the pending request in the right pane. `a` resolves it with
`allow`; `d` resolves it with `deny`. If the client disappears, the session
treats the pending approval as denied.

In the control plane, `ResolveApprovalRequest` is persisted as the next
`approval_resolved` event for the session. Live delivery to a runner is a later
task.

## Scopes

`memory_read` and `memory_written` carry a `MemoryScope`:

```json
{"kind": "personal", "owner": "00000000-0000-7000-8000-000000000002"}
{"kind": "team", "team_id": "00000000-0000-7000-8000-000000000003"}
```

## Versioning

- Additive fields stay within version 1. Consumers must ignore unknown fields.
- Removing or re-typing a field, or changing the event envelope, requires a new
  `PROTOCOL_VERSION`.
- Servers and clients must reject a stream whose protocol version they do not
  support. Version negotiation will be added with the runner transport.
- The TypeScript/JavaScript client does not exist yet; only Rust consumers are
  implemented in this repo.

## Control-plane messages

The same protocol crate defines create-project, create-task, list-sessions and
resolve-approval requests/responses. They are serialized with serde and use the
same UUIDv7 IDs and RFC3339 timestamps as events.
