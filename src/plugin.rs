/// A generated OpenCode V2 plugin together with the names it registers.
pub struct GeneratedPlugin {
    pub source: String,
    pub server: String,
    pub command: String,
    pub install_path: String,
}

fn project_suffix(project_id: &str) -> String {
    let alnum: String = project_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let keep = alnum.len().saturating_sub(6);
    alnum[keep..].to_string()
}

fn render_template(template: &str, replacements: &[(&str, &str)]) -> String {
    let mut result = template.to_string();
    for (placeholder, value) in replacements {
        result = result.replace(placeholder, value);
    }
    result
}

/// The recommended OpenCode V2 plugin: one workspace token, one MCP server,
/// and access to every project the owning user can see.
///
/// This plugin is a **thin wrapper** - it only contains the base URL and token.
/// All prompts, instructions and command logic are fetched from the server at runtime,
/// so the plugin never needs manual updates.
pub fn render_workspace_plugin(base_url: &str, token: &str) -> GeneratedPlugin {
    let base_url = base_url.trim_end_matches('/');
    let server = "agent_tasks".to_string();
    let command = "next-task".to_string();
    let install_path = ".opencode/plugins/agent-tasks/index.ts".to_string();

    let template = include_str!("../templates/workspace_plugin.ts");
    let source = render_template(
        template,
        &[
            (
                "{base_url}",
                &serde_json::to_string(base_url).unwrap_or_else(|_| "\"\"".into()),
            ),
            (
                "{token}",
                &serde_json::to_string(token).unwrap_or_else(|_| "\"\"".into()),
            ),
            ("{install_path}", &install_path),
        ],
    );

    GeneratedPlugin {
        source,
        server,
        command,
        install_path,
    }
}

/// Project-scoped plugin for restricted bots. Each project gets a unique
/// plugin id, MCP server key and command so several can be used on one device.
///
/// This plugin is a **thin wrapper** - it only contains the base URL and token.
/// All prompts, instructions and command logic are fetched from the server at runtime,
/// so the plugin never needs manual updates.
pub fn render_plugin(
    base_url: &str,
    token: &str,
    project_id: &str,
    project_name: &str,
) -> GeneratedPlugin {
    let base_url = base_url.trim_end_matches('/');
    let project_name = project_name.replace(['\r', '\n'], " ");
    let suffix = project_suffix(project_id);
    let plugin_id = format!("agent-tasks-{suffix}");
    let server = format!("agent_tasks_{suffix}");
    let command = format!("next-task-{suffix}");
    let assign_command = format!("agent-tasks-assign-{suffix}");
    let folder = format!("agent-tasks-{suffix}");
    let install_path = format!(".opencode/plugins/{folder}/index.ts");

    let template = include_str!("../templates/project_plugin.ts");
    let source = render_template(
        template,
        &[
            (
                "{base_url}",
                &serde_json::to_string(base_url).unwrap_or_else(|_| "\"\"".into()),
            ),
            (
                "{token}",
                &serde_json::to_string(token).unwrap_or_else(|_| "\"\"".into()),
            ),
            ("{project_name}", &project_name),
            ("{plugin_id}", &plugin_id),
            ("{server}", &server),
            ("{command}", &command),
            ("{assign_command}", &assign_command),
            ("{folder}", &folder),
            ("{install_path}", &install_path),
        ],
    );

    GeneratedPlugin {
        source,
        server,
        command,
        install_path,
    }
}
