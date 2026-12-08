// Agent Tasks — OpenCode plugin (environment-configured thin wrapper)
//
// The web UI generates a preconfigured copy of this plugin containing your
// agent token. This template is for manual installs.
//
// Install as .opencode/plugins/agent-tasks/index.ts (project)
// or ~/.config/opencode/plugins/agent-tasks/index.ts (global), then set:
//
//   AGENT_TASKS_URL=https://tasks.example.com
//   AGENT_TASKS_TOKEN=<agent token>
//
// Reload OpenCode. The plugin registers the `agent_tasks` MCP server,
// `/next-task`, `/agent-tasks-assign` — all prompts fetched from server at runtime.
//
// This plugin NEVER needs manual updates. When the server changes, the plugin
// automatically uses the new prompts and logic on the next command execution.

import { Plugin } from "@opencode/plugin"

const BASE_URL = (process.env.AGENT_TASKS_URL ?? "http://localhost:3000").replace(/\/$/, "")
const TOKEN = process.env.AGENT_TASKS_TOKEN ?? ""

async function fetchWorkPrompt(ctx: any): Promise<string> {
  try {
    const resp = await fetch(`${BASE_URL}/api/plugin/config`, {
      headers: { Authorization: `Bearer ${TOKEN}` }
    });
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    const data = await resp.json();
    return data.work_prompt || "";
  } catch (e) {
    console.error("Failed to fetch work prompt:", e);
    return [
      "Work autonomously from the Agent Tasks board. Do not ask the user for a prompt.",
      "Use the `agent_tasks` MCP tools:",
      "1. Call `list_projects` to see every project this token can access.",
      "2. Call `next_task` with a project_id, or without one to pick the next task across all projects.",
      "3. Read the task, then do the work in this project.",
      "4. Add a comment with a concise progress update before large changes.",
      "5. If you need a decision, use OpenCode's native `question` tool — it will appear in the board automatically.",
      "6. When finished, call `complete_task` and add a final summary comment.",
    ].join("\n");
  }
}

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

    // Sync OpenCode's native `question` tool to Agent Tasks board.
    ctx.tool.hook("execute.before", async (input) => {
      if (input.tool === "question") {
        const { sessionID, args } = input;
        const question = args?.question || args?.text || "";
        const projectId = args?.project_id;
        if (!question) return;
        try {
          const resp = await fetch(`${BASE_URL}/api/questions/opencode`, {
            method: "POST",
            headers: { Authorization: `Bearer ${TOKEN}`, "Content-Type": "application/json" },
            body: JSON.stringify({ session_id: sessionID, question, project_id: projectId }),
          });
          if (!resp.ok) console.error("Failed to sync question to Agent Tasks:", await resp.text());
        } catch (e) {
          console.error("Question sync error:", e);
        }
      }
    });

    // Sessions assigned to a board are polled for Start signals.
    const stored = await ctx.storage.get("assigned_sessions")
    const watched = new Set(Array.isArray(stored) ? stored : [])
    const persist = async () => {
      await ctx.storage.set("assigned_sessions", Array.from(watched))
    }

    const poll = async () => {
      for (const sessionID of Array.from(watched)) {
        try {
          const resp = await fetch(`${BASE_URL}/api/agent/poll?session_id=${encodeURIComponent(sessionID)}`, {
            headers: { Authorization: `Bearer ${TOKEN}` },
          })
          if (!resp.ok) continue
          const data = await resp.json()
          if (data.pending_start) {
            const prompt = await fetchWorkPrompt(ctx)
            await ctx.session.prompt({ sessionID, text: prompt })
          }
        } catch (error) {
          console.error("agent-tasks poll failed", error)
        }
      }
    }
    const timer = setInterval(() => { void poll() }, 4000)

    await ctx.command.transform((editor) => {
      editor.add({
        name: "next-task",
        description: "Claim the next task from the Agent Tasks board and start working",
        execute: async ({ sessionID, prompt, delivery }) => {
          const workPrompt = await fetchWorkPrompt(ctx)
          await ctx.session.prompt({
            ...prompt,
            sessionID,
            delivery,
            text: workPrompt + (prompt.text ? `\n\nAdditional context from the user: ${prompt.text}` : ""),
          })
        },
      })

      editor.add({
        name: "agent-tasks-assign",
        description: "Assign this OpenCode session to an Agent Tasks project so the web Start button can wake it",
        execute: async ({ sessionID, prompt }) => {
          const project = (prompt.text || "").trim()
          try {
            const resp = await fetch(`${BASE_URL}/api/agent/assign`, {
              method: "POST",
              headers: { Authorization: `Bearer ${TOKEN}`, "Content-Type": "application/json" },
              body: JSON.stringify({ session_id: sessionID, project }),
            })
            const data = await resp.json().catch(() => ({}))
            if (!resp.ok) throw new Error(data.error || data.message || `HTTP ${resp.status}`)
            if (data.assigned) {
              watched.add(sessionID)
              await persist()
              await ctx.session.synthetic({
                sessionID,
                text: `✅ This session is assigned to project "${data.project_name}". The Start button on the board can now wake it. Run /next-task to claim work now.`,
              })
            } else {
              const list = (data.projects || []).map((p) => `- ${p.name} (${p.id})`).join("\n")
              await ctx.session.synthetic({
                sessionID,
                text: `⚠️ ${data.message}${list ? "\n\n" + list : ""}`,
              })
            }
          } catch (e) {
            await ctx.session.synthetic({ sessionID, text: `❌ Failed to assign session: ${e.message}` })
          }
        },
      })
    })

    return () => clearInterval(timer)
  },
})