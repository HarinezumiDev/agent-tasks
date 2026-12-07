# OpenCode plugin

The service generates a preconfigured `index.ts` for each agent token from the
**Agents** section of a project (or the admin panel). Download it and save it as:

```text
<project>/.opencode/plugins/agent-tasks/index.ts
```

or globally:

```text
~/.config/opencode/plugins/agent-tasks/index.ts
```

Then reload OpenCode. The plugin registers a remote MCP server named
`agent_tasks` pointing at `<PUBLIC_URL>/mcp`, authenticating with the scoped
agent token. It also adds `/next-task`.

`agent-tasks.ts` in this directory is the environment-configured template for
manual installs:

```env
AGENT_TASKS_URL=https://tasks.example.com
AGENT_TASKS_TOKEN=<agent token>
```

The token is tied to one project and a set of permissions managed in the web UI.
Revoke or rotate it there at any time.
