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
adds `/next-task`. The agent calls `list_projects`, passes `project_id` to
project-specific tools, and can call `next_task` without a project id to pick
work across all accessible projects.

**Plugin update**: Run `/agent-tasks-update` in OpenCode to fetch the latest
plugin from the server. The plugin source code is returned as the command
output — copy it from the OpenCode UI, paste into your plugin file, and reload
OpenCode.

## Project-scoped plugins

For restricted bots, create an agent under a project's **Agents** panel. Its
plugin is scoped to one project and uses unique names
(`agent_tasks_<suffix>`, `/next-task-<suffix>`) so it can coexist with the
workspace plugin and other project plugins.

`agent-tasks.ts` in this directory is the environment-configured template for
manual installs:

```env
AGENT_TASKS_URL=https://tasks.example.com
AGENT_TASKS_TOKEN=<agent token>
```

The token is tied to one project and a set of permissions managed in the web UI.
Revoke or rotate it there at any time.

**Plugin update**: Run `/agent-tasks-update` in OpenCode to fetch the latest
plugin from the server. The plugin source code is returned as the command
output — copy it from the OpenCode UI, paste into your plugin file, and reload
OpenCode.
