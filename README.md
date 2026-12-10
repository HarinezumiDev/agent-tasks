# Agent Tasks

A minimal self-hosted task board for humans and AI agents. Think Planka's board
workflow, but with scoped agent tokens, an MCP server, and an OpenCode plugin
so an agent can pick up tasks without being prompted for every step.

- Rust backend (Axum + SQLite), single binary, embedded frontend — no Node build step.
- Dark, minimal UI in the spirit of [h-net.work](https://h-net.work) / [tools.h-net.work](https://tools.h-net.work).
- Projects with lists (Backlog, In Progress, Blocked, Done by default).
- Agents connect through MCP, work autonomously, block tasks with a reason, and
  ask questions that humans answer in the board.
- Admin panel for users, projects, agent tokens, statistics and instance settings.
- In-app notifications plus optional browser notifications.
- Unauthenticated visitors see only the login form.

## Quick start

### Docker (recommended)

```bash
cp .env.example .env
# edit ADMIN_PASSWORD and PUBLIC_URL
docker compose up -d --build
```

Open <http://localhost:3000> and sign in with `admin` / the password you set.
Change the password in **Settings** immediately.

### From source

```bash
cp .env.example .env
cargo run --release
```

Requires Rust 1.85+ (edition 2021). The SQLite database and WAL files are created
in `./storage/`.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:3000` | Listen address. |
| `DATABASE_URL` | `sqlite://storage/agent-tasks.db` | SQLite path. `sqlite:///data/...` for absolute paths. |
| `ADMIN_USERNAME` | `admin` | Used only when the users table is empty. |
| `ADMIN_PASSWORD` | `admin` | Initial admin password. Change it after first login. |
| `PUBLIC_URL` | derived from request | Public base URL, used in generated plugins. Set it behind a proxy. |
| `COOKIE_SECURE` | `false` | Set to `true` when served over HTTPS. |
| `RUST_LOG` | `info,tower_http=warn` | Log filter. |

Example `.env`:

```env
BIND_ADDR=0.0.0.0:3000
DATABASE_URL=sqlite://storage/agent-tasks.db
ADMIN_USERNAME=admin
ADMIN_PASSWORD=change-me-now
PUBLIC_URL=https://tasks.example.com
COOKIE_SECURE=true
```

When running behind Caddy/Nginx, forward `Host` and `X-Forwarded-Proto`; the app
uses them to build plugin URLs when `PUBLIC_URL` is unset. SQLite is used with WAL
and foreign keys enabled.

## Using agents

### Recommended: one workspace token per device

A workspace token is tied to your user account and can access every project you
own or belong to. One plugin, one MCP server, all boards.

1. Open **Settings → OpenCode integration → Workspace tokens**.
2. Create a token and choose permissions: read, create tasks, move tasks, edit
   tasks, comment, ask questions, complete tasks, delete tasks.
3. Download the generated plugin and save it as:

   ```text
   .opencode/plugins/agent-tasks/index.ts
   ```

   or globally at `~/.config/opencode/plugins/agent-tasks/index.ts`. Reload
   OpenCode. The plugin registers the `agent_tasks` MCP server, a
   `/next-task` command and an `/agent-tasks-assign` command.
4. Run `/next-task`. The agent calls `list_projects`, then works with a
   `project_id`; `next_task` without a project id picks work across all
   accessible projects. Tokens follow your project membership automatically.
5. Optional: run `/agent-tasks-assign <project>` to attach the current OpenCode
   session to a board. The web **Start** button then wakes that session, and
   the agent claims work itself with `next_task`.

### Project agents: account-wide by default

Open a project → **Agents** to create an agent token from that board. Project
agents are account-wide by default: one OpenCode client can switch the same
token between every project you own or belong to, and each chat/session is
bound to its own board. Their generated plugins use unique names
(`agent_tasks_<suffix>`, `/next-task-<suffix>` and
`/agent-tasks-assign-<suffix>`) so they do not collide with a workspace plugin.

Your own account-wide agents also appear in the **Agents** panel of every
project you can access, marked with their home board, so one laptop agent can
be reused everywhere without creating duplicates.

Tick **Restrict this token to this project only** when creating or editing an
agent to keep a bot locked to its home board. A restricted token refuses to
assign its session to any other project.

Switch the current chat between boards at any time:

```text
/agent-tasks-assign <project name or id>
```

The board shows every connected OpenCode session under the project it is bound
to, with a **Start** button for that exact chat. **Start all** wakes every
session bound to the project.

### Agent visibility on the board

- **Task cards** show a green "working" indicator only while the agent is online.
- **Project board sidebar** lists all agents, their session status and assigned tasks.
- **Connected sessions** lists the OpenCode chats bound to the project. Each row
  can be started individually, so one client can serve several boards with
  different sessions.

The MCP server exposes these tools:

`list_projects`, `project_info`, `list_lists`, `list_tasks`, `get_task`,
`next_task`, `claim_task`, `move_task`, `block_task`, `unblock_task`,
`complete_task`, `update_task`, `add_comment`, `ask_question`,
`list_questions`, `create_task`, `delete_task`.

Suggested agent loop:

```text
list_projects → next_task → work → add_comment
              → ask_question + block_task (if a decision is needed) → wait
              → list_questions (read the human answer) → unblock_task
              → complete_task
```

The **Blocked** list keeps the previous list id, so `unblock_task` returns the
task to where it came from. The board records blocked reasons and blocker
references.

## Admin panel

- Overview statistics (users, projects, tasks, blocked/done, open questions, agents).
- Create/disable users, set roles, reset passwords. Account creation is
  admin-only; project owners invite existing users by username.
- Inspect all projects and agents.
- Generate an OpenCode token for any project/owner and download the plugin.
- Configure the instance name and whether agents may create tasks.
- Recent activity feed across all projects.

## Security notes

- All board APIs require a session cookie; session tokens are HTTP-only and
  SameSite=Lax. Use HTTPS and `COOKIE_SECURE=true` in production.
- Passwords are hashed with Argon2.
- Agent tokens are random 256-bit values, stored as SHA-256 hashes; the plaintext
  is only returned when a token is created or rotated.
- A project agent token follows its owning user's project access and a set of
  permissions. Tick **Restrict** to lock it to one project. Revoke a token to
  cut off a running agent immediately.
- The generated plugin embeds a token in a file. Keep it out of version control
  and treat it as a secret.
- **Plugin updates**: the generated plugin is a thin wrapper that fetches work
  prompts and instructions from `/api/plugin/config` at runtime. Server-side
  logic changes need no re-download. Re-download only if the token changes
  (rotation) or the plugin file itself is lost.

## Development

```bash
cargo check
cargo run
```

Frontend files live in `assets/` and are embedded into the binary at compile time
with `rust-embed`. Edit `assets/app.js`, `assets/styles.css` or
`assets/index.html`; recompile to serve the new versions.

The SQLite schema is created idempotently on startup (see `src/db.rs`). There is
no separate migration tool; for schema changes during development, recreate the
database or add idempotent `ALTER TABLE` statements.

## License

MIT
