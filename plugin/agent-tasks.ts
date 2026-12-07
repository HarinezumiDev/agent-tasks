// Agent Tasks — OpenCode plugin (environment-configured template)
//
// The web UI generates a preconfigured copy of this plugin containing your
// project token. This template is for manual installs.
//
// Install as .opencode/plugins/agent-tasks/index.ts (project)
// or ~/.config/opencode/plugins/agent-tasks/index.ts (global), then set:
//
//   AGENT_TASKS_URL=https://tasks.example.com
//   AGENT_TASKS_TOKEN=<project agent token>
//
// Reload OpenCode. The plugin registers the `agent_tasks` MCP server and a
// `/next-task` command. Also provides `/agent-tasks-update` to fetch the
// latest plugin from the server.

import { Plugin } from "@opencode/plugin"

const BASE_URL = (process.env.AGENT_TASKS_URL ?? "http://localhost:3000").replace(/\/$/, "")
const TOKEN = process.env.AGENT_TASKS_TOKEN ?? ""

export default Plugin.define({
  id: "agent-tasks",
  async setup(ctx) {
    await ctx.mcp.transform((editor) => {
      editor.set("agent_tasks", {
        type: "remote",
        url: `${BASE_URL}/mcp`,
        oauth: false,
        protocol: "legacy",
        headers: { Authorization: `Bearer ${TOKEN}` },
      })
    })

    await ctx.command.transform((editor) => {
      editor.add({
        name: "next-task",
        description: "Claim the next task from the Agent Tasks board and start working",
        execute: async ({ sessionID, prompt, delivery }) => {
          await ctx.session.prompt({
            ...prompt,
            sessionID,
            delivery,
            text: [
              "Work autonomously from the Agent Tasks board. Do not ask the user for a prompt.",
              "Use the `agent_tasks` MCP tools:",
              "1. Call `list_projects` to see every project this token can access.",
              "2. Call `next_task` with a project_id, or without one to pick the next task across all projects.",
              "3. Read the task, then do the work in this project.",
              "4. Add a comment with a concise progress update before large changes.",
              "5. If you need a decision, call `ask_question` and then `block_task` with the reason. Stop and wait; the answer will appear in the board.",
              "6. When finished, call `complete_task` and add a final summary comment.",
              prompt.text ? `\nAdditional context from the user: ${prompt.text}` : "",
            ].filter(Boolean).join("\n"),
          })
        },
      })

      editor.add({
        name: "agent-tasks-update",
        description: "Fetch the latest Agent Tasks plugin from the server and copy to clipboard",
        execute: async ({ sessionID, prompt, delivery }) => {
          try {
            const resp = await fetch(`${BASE_URL}/api/plugin/update`, {
              headers: { Authorization: `Bearer ${TOKEN}` }
            });
            if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
            const data = await resp.json();
            if (data.plugin) {
              await navigator.clipboard.writeText(data.plugin);
              await ctx.session.prompt({
                ...prompt,
                sessionID,
                delivery,
                text: "✅ Latest plugin copied to clipboard. Paste it into your plugin file and reload OpenCode.",
              });
            } else {
              throw new Error("No plugin in response");
            }
          } catch (e) {
            await ctx.session.prompt({
              ...prompt,
              sessionID,
              delivery,
              text: `❌ Failed to update plugin: ${e.message}`,
            });
          }
        },
      })
    })
  },
})
