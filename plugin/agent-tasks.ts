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
// `/next-task` command.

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
              "1. Call `next_task` to claim the next available task.",
              "2. Read the task, then do the work in this project.",
              "3. Add a comment with a concise progress update before large changes.",
              "4. If you need a decision, call `ask_question` and then `block_task` with the reason. Stop and wait; the answer will appear in the board.",
              "5. When finished, call `complete_task` and add a final summary comment.",
              prompt.text ? `\nAdditional context from the user: ${prompt.text}` : "",
            ].filter(Boolean).join("\n"),
          })
        },
      })
    })
  },
})
