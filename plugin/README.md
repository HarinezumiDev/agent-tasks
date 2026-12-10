# OpenCode plugin

The recommended setup is one **workspace token** per device. It can access every
project the owning user can see, and OpenCode installs only one plugin.

Create it in **Settings → OpenCode integration → Workspace tokens**, then save
the generated file as:

```text
<project>/.opencode/plugins/agent-tasks/index.ts
```

or globally:

```text
~/.config/opencode/plugins/agent-tasks/index.ts
```

Reload OpenCode. The plugin registers a remote MCP server named `agent_tasks`
pointing at `<PUBLIC_URL>/mcp`, authenticating with the workspace token. It also
adds `/next-task` and `/agent-tasks-assign`.

Bind the current chat to a board with `/agent-tasks-assign <project>` or start
work immediately with `/next-task`. The board then shows the connected session
under that project, and its **Start** button wakes this exact chat.

The plugin is a thin wrapper: it only stores the server URL and token, and
fetches prompts and instructions from `/api/plugin/config` at runtime. Server
logic updates therefore need no plugin re-download.

## Project agents

Create an agent under a project's **Agents** panel to get a plugin with unique
names (`agent_tasks_<suffix>`, `/next-task-<suffix>`,
`/agent-tasks-assign-<suffix>`) so it can coexist with a workspace plugin and
other project plugins.

Project agents are account-wide by default: one OpenCode client can switch the
same token between every project the owning user can access, while each chat is
bound to its own board. Tick **Restrict this token to this project only** to
lock a bot to its home project.

`agent-tasks.ts` in this directory is the environment-configured template for
manual installs:

```env
AGENT_TASKS_URL=https://tasks.example.com
AGENT_TASKS_TOKEN=<agent token>
```

Revoke or rotate a token in the web UI at any time.
