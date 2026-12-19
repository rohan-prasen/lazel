use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, Result};
use clap::ValueEnum;
use serde::Serialize;

use crate::workspace::{AffectedReason, AffectedSelection, Plan, Workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum DryFormat {
    Text,
    Json,
}

#[derive(Serialize)]
struct DryRunReport<'a> {
    version: u32,
    workspace_root: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    affected: Option<AffectedSummary<'a>>,
    tasks: Vec<DryRunTask<'a>>,
}

#[derive(Serialize)]
struct AffectedSummary<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    fallback_reason: Option<&'a str>,
    projects: &'a BTreeMap<String, AffectedReason>,
}

#[derive(Serialize)]
struct DryRunTask<'a> {
    id: &'a str,
    project: &'a str,
    task: &'a str,
    dir: String,
    command: &'a str,
    depends_on: &'a [String],
    interactive: bool,
    cache: bool,
    outputs: Vec<String>,
    selection_reasons: &'a [String],
}

pub(crate) fn write_dry(
    workspace: &Workspace,
    plan: &Plan<'_>,
    affected: Option<&AffectedSelection>,
    format: DryFormat,
) -> Result<()> {
    let output = match format {
        DryFormat::Json => {
            let tasks = plan
                .tasks
                .iter()
                .zip(&plan.reasons)
                .map(|((id, task), reasons)| {
                    let (project, task_name) = id.split_once(':').unwrap_or(("", id));
                    let dir = if task.project.as_os_str().is_empty() {
                        ".".to_owned()
                    } else {
                        task.project.to_string_lossy().into_owned()
                    };
                    DryRunTask {
                        id,
                        project,
                        task: task_name,
                        dir,
                        command: &task.command,
                        depends_on: &task.depends_on,
                        interactive: task.interactive,
                        cache: task.cache.is_some(),
                        outputs: task
                            .outputs
                            .iter()
                            .map(|path| path.to_string_lossy().into_owned())
                            .collect(),
                        selection_reasons: reasons,
                    }
                })
                .collect();
            let report = DryRunReport {
                version: 1,
                workspace_root: workspace.root.to_string_lossy().into_owned(),
                affected: affected.map(|selection| AffectedSummary {
                    fallback_reason: selection.fallback_reason.as_deref(),
                    projects: &selection.projects,
                }),
                tasks,
            };
            format!("{}\n", serde_json::to_string_pretty(&report)?)
        }
        DryFormat::Text => {
            if plan.tasks.is_empty() {
                "No tasks selected.\n".to_owned()
            } else {
                let mut text = String::new();
                for ((id, task), reasons) in plan.tasks.iter().zip(&plan.reasons) {
                    let reasons = reasons.join(", ");
                    text.push_str(id);
                    if !reasons.is_empty() {
                        text.push_str(" [");
                        text.push_str(&reasons);
                        text.push(']');
                    }
                    if !task.depends_on.is_empty() {
                        text.push_str(" <- ");
                        text.push_str(&task.depends_on.join(", "));
                    }
                    text.push('\n');
                }
                text
            }
        }
    };
    let mut stdout = io::stdout().lock();
    stdout.write_all(output.as_bytes())?;
    Ok(())
}

pub(crate) fn write_graph(plan: &Plan<'_>, target: &str) -> Result<()> {
    let dot = render_dot(plan);
    if target.is_empty() || target == "-" {
        let mut stdout = io::stdout().lock();
        stdout.write_all(dot.as_bytes())?;
    } else {
        let path = Path::new(target);
        fs::write(path, dot)
            .with_context(|| format!("could not write graph to '{}'", path.display()))?;
    }
    Ok(())
}

fn render_dot(plan: &Plan<'_>) -> String {
    let mut out = String::from("digraph lazel {\n");
    for (id, _) in &plan.tasks {
        let escaped = escape_dot(id);
        out.push_str(&format!("  \"{escaped}\";\n"));
    }
    for (id, task) in &plan.tasks {
        let from = escape_dot(id);
        for dep in &task.depends_on {
            let to = escape_dot(dep);
            out.push_str(&format!("  \"{from}\" -> \"{to}\";\n"));
        }
    }
    out.push_str("}\n");
    out
}

fn escape_dot(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
