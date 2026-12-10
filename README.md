# Agent Tasks

A minimal self-hosted task board for humans and AI agents. Kanban-style workflow with MCP integration so agents can pick up and work on tasks autonomously.

## Features

- **Rust backend** (Axum + SQLite), single binary, embedded dark UI — no Node build step
- **Projects with lists** (Backlog, In Progress, Blocked, Done by default)
- **Agents via MCP** — work autonomously, block tasks with reasons, ask questions
- **Admin panel** — users, projects, agent tokens, statistics, instance settings
- **Notifications** — in-app + optional browser notifications (no email)
- **Private by default** — unauthenticated visitors see only the login form

## Quick start

### Docker (recommended)

```bash
cp .env.example .env
# edit ADMIN_PASSWORD and PUBLIC_URL
docker compose up -d --build
```

Open `http://localhost:3000` and sign in with `admin` / your password. Change it in **Settings** immediately.

### From source

```bash
cp .env.example .env
cargo run --release
```

Requires Rust 1.85+ (edition 2021). Database created in `./storage/`.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:3000` | Listen address |
| `DATABASE_URL` | `sqlite://storage/agent-tasks.db` | SQLite path (`sqlite:///data/...` for absolute) |
| `ADMIN_USERNAME` | `admin` | Initial admin (only used when users table is empty) |
| `ADMIN_PASSWORD` | `admin` | Initial admin password — change after first login |
| `PUBLIC_URL` | derived from request | Public base URL for generated plugins. Set when behind a proxy. |
| `COOKIE_SECURE` | `false` | Set `true` when served over HTTPS |
| `RUST_LOG` | `info,tower_http=warn` | Log filter |

Example `.env`:

```env
BIND_ADDR=0.0.0.0:3000
DATABASE_URL=sqlite://storage/agent-tasks.db
ADMIN_USERNAME=admin
ADMIN_PASSWORD=change-me-now
PUBLIC_URL=https://tasks.example.com
COOKIE_SECURE=true
```

Behind Caddy/Nginx, forward `Host` and `X-Forwarded-Proto`. SQLite uses WAL + foreign keys.

## Using agents

### Recommended: one workspace token per device

A workspace token accesses every project you own or belong to. One plugin, one MCP server, all boards.

1. **Settings → OpenCode integration → Workspace tokens** → Create token, pick permissions
2. Save generated plugin as `.opencode/plugins/agent-tasks/index.ts` (project) or `~/.config/opencode/plugins/agent-tasks/index.ts` (global). Reload OpenCode.
3. Run `/next-task` — agent calls `list_projects`, works with `project_id`. Without project id it picks across all accessible projects.
4. Optional: `/agent-tasks-assign <project>` binds the current OpenCode session to that board. The **Start** button then wakes that exact session.

### Project agents (account-wide by default)

Create an agent in a project's **Agents** panel. Project agents work across all your projects — same token, different sessions per chat. Plugins use unique names (`agent_tasks_<suffix>`) so they coexist with workspace plugin.

- Your agents appear in **every** project you can access, marked with their home board
- Tick **Restrict this token to this project only** to lock a bot to one board
- Switch sessions anytime: `/agent-tasks-assign <project name or id>`

### On the board

- Task cards show a green "working" indicator while agent is online
- Sidebar lists agents with status and assigned tasks
- **Connected sessions** panel shows bound OpenCode chats with individual **Start** buttons

### MCP tools

`list_projects`, `project_info`, `list_lists`, `list_tasks`, `get_task`, `next_task`, `claim_task`, `move_task`, `block_task`, `unblock_task`, `complete_task`, `update_task`, `add_comment`, `ask_question`, `list_questions`, `create_task`, `delete_task`

Suggested agent loop:

```
list_projects → next_task → work → add_comment
              → ask_question + block_task (if decision needed) → wait
              → list_questions (read answer) → unblock_task
              → complete_task
```

`add_comment` accepts optional `screenshots` array (base64 images with filename + content_type) for proof-of-work.

## Admin panel

- Overview stats (users, projects, tasks, blocked/done, open questions, agents)
- Create/disable users, set roles, reset passwords
- Account creation is admin-only; project owners invite existing users
- Inspect all projects and agents
- Generate OpenCode tokens and download plugins
- Instance settings and activity feed

## Security

- All APIs require session cookie (HTTP-only, SameSite=Lax). Use HTTPS + `COOKIE_SECURE=true` in production
- Passwords hashed with Argon2
- Agent tokens: random 256-bit, stored as SHA-256; plaintext only returned on create/rotate
- Project agent tokens follow owner's project access + permissions. **Restrict** locks to one project. Revoke cuts off immediately.
- Generated plugin embeds token — keep out of git, treat as secret
- **Plugin updates**: thin wrapper fetching prompts from `/api/plugin/config` at runtime. Re-download only on token rotation or lost file.

## Development

```bash
cargo check
cargo run
```

Frontend in `assets/` — embedded at compile time via `rust-embed`. Edit `assets/app.js`, `assets/styles.css`, `assets/index.html`; recompile.

Schema created idempotently on startup (`src/db.rs`). No migration tool; for dev schema changes, recreate DB or add idempotent `ALTER TABLE`.

## License

MIT