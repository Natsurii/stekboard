# Connection file

`.stek/connection` is issued once per project directory and **gitignored**. A
committed `connection.example` sits beside it.

```json
{ "server_url": "https://stek.example.dev", "project_id": "<uuid>", "enrollment_token": "<single-use>" }
```

## Rules

- The token is **single use**. First exchange mints a scoped agent bearer and sets
  `consumed_at`; a second exchange is `ENROLLMENT_CONSUMED`.
- The MCP server reads this file and keeps the token from the model. The agent
  sees `server_url` and `project_id` only.
- The dashboard passphrase is **not** in this file. It is a session mint gate, so
  rotating it does not invalidate enrolled directories.
- Identity comes from the server-issued token, never from file text — a process
  cannot become an agent by renaming itself.

## Sub-agents

A spawned sub-agent calls `register_agent` with `owner_parent_id` and a capped
TTL. Revoking the parent releases the children's held cards immediately rather
than on TTL expiry, so a dead chain cannot leave a live lease behind.