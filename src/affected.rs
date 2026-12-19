use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cache;
use crate::workspace::{AffectedReason, AffectedSelection, Workspace};

pub(crate) fn detect(
    workspace: &Workspace,
    base: Option<&str>,
    head: Option<&str>,
) -> AffectedSelection {
    match changed_paths(workspace, base, head) {
        Ok(paths) => map_paths(workspace, &paths),
        Err(reason) => fallback(workspace, reason),
    }
}

fn fallback(workspace: &Workspace, reason: String) -> AffectedSelection {
    eprintln!("lazel: affected fallback ({reason}); selecting all projects");
    let projects = workspace
        .projects
        .keys()
        .map(|name| (name.clone(), AffectedReason::Fallback))
        .collect();
    AffectedSelection {
        projects,
        fallback_reason: Some(reason),
    }
}

fn changed_paths(
    workspace: &Workspace,
    base: Option<&str>,
    head: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
    let toplevel = git_stdout(&workspace.root, &["rev-parse", "--show-toplevel"])?;
    let git_root = PathBuf::from(
        String::from_utf8(toplevel)
            .map_err(|_| "git repository path is not valid UTF-8".to_owned())?
            .trim(),
    );
    let git_root = git_root
        .canonicalize()
        .map_err(|error| format!("could not resolve git root: {error}"))?;
    let workspace_prefix = workspace
        .root
        .strip_prefix(&git_root)
        .map_err(|_| "workspace root is outside git repository".to_owned())?;

    let diff_bytes = match (base, head) {
        (Some(base), Some(head)) => {
            let triple = format!("{base}...{head}");
            match git_stdout(
                &git_root,
                &["diff", "--name-status", "-M", "-z", &triple, "--"],
            ) {
                Ok(out) => out,
                Err(_) => {
                    let double = format!("{base}..{head}");
                    git_stdout(
                        &git_root,
                        &["diff", "--name-status", "-M", "-z", &double, "--"],
                    )?
                }
            }
        }
        (Some(base), None) => git_stdout(
            &git_root,
            &["diff", "--name-status", "-M", "-z", base, "--"],
        )?,
        (None, None) => git_stdout(
            &git_root,
            &["diff", "--name-status", "-M", "-z", "HEAD", "--"],
        )?,
        (None, Some(_)) => {
            return Err("--head requires --base".to_owned());
        }
    };

    let mut repo_paths = parse_name_status_z(&diff_bytes)?;

    if head.is_none() {
        let untracked = git_stdout(
            &git_root,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        )?;
        for entry in untracked.split(|&byte| byte == 0) {
            if !entry.is_empty() {
                let path = std::str::from_utf8(entry)
                    .map_err(|_| "git reported non-UTF-8 path".to_owned())?;
                repo_paths.push(PathBuf::from(path));
            }
        }
    }

    let mut workspace_paths = Vec::new();
    for path in repo_paths {
        if workspace_prefix.as_os_str().is_empty() {
            workspace_paths.push(path);
        } else if let Ok(stripped) = path.strip_prefix(workspace_prefix) {
            workspace_paths.push(stripped.to_path_buf());
        }
    }
    Ok(workspace_paths)
}

fn git_stdout(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        return Err(if detail.is_empty() {
            format!("git {} failed", args.first().copied().unwrap_or_default())
        } else {
            detail.lines().next().unwrap_or(detail).to_owned()
        });
    }
    Ok(output.stdout)
}

fn parse_name_status_z(bytes: &[u8]) -> Result<Vec<PathBuf>, String> {
    let mut tokens = bytes.split(|&byte| byte == 0).peekable();
    let mut paths = Vec::new();
    while let Some(status_bytes) = tokens.next() {
        if status_bytes.is_empty() {
            continue;
        }
        let status = std::str::from_utf8(status_bytes)
            .map_err(|_| "git diff status is not valid UTF-8".to_owned())?;
        if status.starts_with('R') || status.starts_with('C') {
            let old = tokens
                .next()
                .ok_or_else(|| "truncated git rename status".to_owned())?;
            let new = tokens
                .next()
                .ok_or_else(|| "truncated git rename target".to_owned())?;
            let old =
                std::str::from_utf8(old).map_err(|_| "git reported non-UTF-8 path".to_owned())?;
            let new =
                std::str::from_utf8(new).map_err(|_| "git reported non-UTF-8 path".to_owned())?;
            paths.push(PathBuf::from(old));
            paths.push(PathBuf::from(new));
        } else {
            let path = tokens
                .next()
                .ok_or_else(|| "truncated git diff path".to_owned())?;
            let path =
                std::str::from_utf8(path).map_err(|_| "git reported non-UTF-8 path".to_owned())?;
            paths.push(PathBuf::from(path));
        }
    }
    Ok(paths)
}

fn map_paths(workspace: &Workspace, paths: &[PathBuf]) -> AffectedSelection {
    let options = cache::match_options();
    let shared_changed = paths.iter().any(|path| {
        path.as_os_str().eq_ignore_ascii_case("lazel.toml")
            || workspace
                .workspace_inputs
                .iter()
                .any(|pattern| pattern.matches_path_with(path, options))
    });

    if shared_changed {
        let projects = workspace
            .projects
            .keys()
            .map(|name| (name.clone(), AffectedReason::SharedInput))
            .collect();
        return AffectedSelection {
            projects,
            fallback_reason: None,
        };
    }

    let mut affected = BTreeMap::<String, AffectedReason>::new();
    for path in paths {
        let mut best_depth: Option<usize> = None;
        let mut owners = Vec::new();
        for (name, project) in &workspace.projects {
            let matches =
                project.relative.as_os_str().is_empty() || path.starts_with(&project.relative);
            if !matches {
                continue;
            }
            let depth = project.relative.components().count();
            match best_depth {
                None => {
                    best_depth = Some(depth);
                    owners.push(name.as_str());
                }
                Some(current) if depth > current => {
                    best_depth = Some(depth);
                    owners.clear();
                    owners.push(name.as_str());
                }
                Some(current) if depth == current => {
                    owners.push(name.as_str());
                }
                Some(_) => {}
            }
        }
        for owner in owners {
            affected.insert(owner.to_owned(), AffectedReason::Direct);
        }
    }

    let mut queue: VecDeque<String> = affected.keys().cloned().collect();
    while let Some(project) = queue.pop_front() {
        if let Some(info) = workspace.projects.get(&project) {
            for dependent in &info.dependents {
                if !affected.contains_key(dependent) {
                    affected.insert(dependent.clone(), AffectedReason::Dependent);
                    queue.push_back(dependent.clone());
                }
            }
        }
    }

    AffectedSelection {
        projects: affected,
        fallback_reason: None,
    }
}
