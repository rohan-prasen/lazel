use std::collections::HashSet;
use std::env;
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::ValueEnum;

use crate::workspace;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum InitLanguage {
    Rust,
    #[value(
        name = "js",
        aliases = ["ts", "javascript", "typescript", "node"]
    )]
    Js,
    #[value(alias = "py")]
    Python,
    Go,
    Generic,
}

impl InitLanguage {
    fn as_str(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Js => "js",
            Self::Python => "python",
            Self::Go => "go",
            Self::Generic => "generic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JsPackageManager {
    Pnpm,
    Yarn,
    Bun(&'static str),
    Npm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PythonRunner {
    Uv,
    Poetry,
    Direct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Template {
    Rust,
    Js(JsPackageManager),
    Python(PythonRunner),
    Go,
    Generic,
}

impl Template {
    fn label(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Js(JsPackageManager::Pnpm) => "js (pnpm)",
            Self::Js(JsPackageManager::Yarn) => "js (yarn)",
            Self::Js(JsPackageManager::Bun(_)) => "js (bun)",
            Self::Js(JsPackageManager::Npm) => "js (npm)",
            Self::Python(PythonRunner::Uv) => "python (uv)",
            Self::Python(PythonRunner::Poetry) => "python (poetry)",
            Self::Python(PythonRunner::Direct) => "python",
            Self::Go => "go",
            Self::Generic => "generic",
        }
    }
}

const CONFIG_HEADER: &str = "\
# Lazel workspace configuration (https://github.com/rohan-prasen/lazel)
# Tasks run uncached by default with your inherited environment.
# When enabling `cache = true` on a task, add `.lazel/` to `.gitignore`.";

pub fn execute(path: Option<&Path>, lang: Option<InitLanguage>, force: bool) -> Result<i32> {
    let dir = resolve_target_dir(path)?;
    let dest = dir.join("lazel.toml");
    let existing = inspect_destination(&dest, force)?;
    let mut discovered = match lang {
        Some(language) => vec![(dir.clone(), language)],
        None => discover_projects(&dir)?,
    };
    let fell_back_to_generic = discovered.is_empty();
    if fell_back_to_generic {
        discovered.push((dir.clone(), InitLanguage::Generic));
    }
    let (contents, projects) = render_config(&dir, &discovered)?;

    write_config(&dir, &dest, &contents, existing)?;

    if fell_back_to_generic {
        eprintln!(
            "lazel: no supported language detected in '{}'; using generic template",
            dir.display()
        );
    }
    if let Some(ancestor) = find_ancestor_config(&dir) {
        eprintln!(
            "lazel: warning: found ancestor workspace config at '{}'; Lazel will use '{}' when run from this directory",
            ancestor.display(),
            dest.display()
        );
    }
    if let [(name, template)] = projects.as_slice() {
        println!(
            "Created {} ({}, project '{}').",
            dest.display(),
            template.label(),
            name
        );
    } else {
        println!("Created {} ({} projects).", dest.display(), projects.len());
    }
    Ok(0)
}

fn resolve_target_dir(path: Option<&Path>) -> Result<PathBuf> {
    let target = match path {
        Some(path) => path.to_path_buf(),
        None => env::current_dir().context("could not determine working directory")?,
    };
    let metadata = fs::metadata(&target)
        .with_context(|| format!("could not inspect target directory '{}'", target.display()))?;
    ensure!(
        metadata.is_dir(),
        "target path '{}' is not a directory",
        target.display()
    );
    target
        .canonicalize()
        .with_context(|| format!("could not resolve target directory '{}'", target.display()))
}

fn inspect_destination(dest: &Path, force: bool) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(dest) {
        Ok(metadata) => {
            if !force {
                bail!(
                    "workspace config '{}' already exists; pass --force to overwrite",
                    dest.display()
                );
            }
            check_regular_file(dest, &metadata)?;
            Ok(Some(metadata))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("could not inspect '{}'", dest.display())),
    }
}

fn check_regular_file(path: &Path, metadata: &Metadata) -> Result<()> {
    ensure!(
        metadata.is_file(),
        "refusing to overwrite '{}': expected a regular file",
        path.display()
    );
    ensure!(
        !is_reparse_point(metadata),
        "refusing to overwrite '{}': must not be a reparse point",
        path.display()
    );
    Ok(())
}

#[cfg(windows)]
fn is_reparse_point(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &Metadata) -> bool {
    false
}

fn write_config(dir: &Path, dest: &Path, contents: &str, existing: Option<Metadata>) -> Result<()> {
    if let Some(existing) = existing {
        let mut temp = tempfile::Builder::new()
            .prefix(".lazel-init.")
            .tempfile_in(dir)
            .with_context(|| format!("could not stage '{}'", dest.display()))?;
        temp.as_file_mut()
            .write_all(contents.as_bytes())
            .with_context(|| format!("could not write '{}'", dest.display()))?;
        #[cfg(unix)]
        temp.as_file()
            .set_permissions(existing.permissions())
            .with_context(|| format!("could not preserve permissions on '{}'", dest.display()))?;
        #[cfg(not(unix))]
        let _ = existing;
        temp.as_file()
            .sync_all()
            .with_context(|| format!("could not sync '{}'", dest.display()))?;
        temp.persist(dest)
            .map_err(|error| error.error)
            .with_context(|| format!("could not replace '{}'", dest.display()))?;
    } else {
        let mut file = File::options()
            .write(true)
            .create_new(true)
            .open(dest)
            .map_err(|error| {
                if error.kind() == ErrorKind::AlreadyExists {
                    anyhow!(
                        "workspace config '{}' already exists; pass --force to overwrite",
                        dest.display()
                    )
                } else {
                    anyhow::Error::new(error)
                        .context(format!("could not create '{}'", dest.display()))
                }
            })?;
        file.write_all(contents.as_bytes())
            .with_context(|| format!("could not write '{}'", dest.display()))?;
        file.sync_all()
            .with_context(|| format!("could not sync '{}'", dest.display()))?;
    }
    Ok(())
}

fn find_ancestor_config(dir: &Path) -> Option<PathBuf> {
    for ancestor in dir.ancestors().skip(1) {
        let candidate = ancestor.join("lazel.toml");
        match fs::symlink_metadata(&candidate) {
            Ok(_) => return Some(candidate),
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => return None,
        }
    }
    None
}

fn render_config(
    root: &Path,
    discovered: &[(PathBuf, InitLanguage)],
) -> Result<(String, Vec<(String, Template)>)> {
    let mut contents = format!("{CONFIG_HEADER}\n");
    let mut used_names = HashSet::new();
    let mut projects = Vec::with_capacity(discovered.len());
    for (dir, language) in discovered {
        let relative = dir.strip_prefix(root)?;
        let relative = if relative.as_os_str().is_empty() {
            "."
        } else {
            relative
                .to_str()
                .with_context(|| format!("project path '{}' is not valid UTF-8", dir.display()))?
        };
        let base = project_name_from_dir(dir);
        let mut name = base.clone();
        if !used_names.insert(name.clone()) {
            let with_language = format!("{base}-{}", language.as_str());
            name.clone_from(&with_language);
            let mut suffix = 2;
            while !used_names.insert(name.clone()) {
                name = format!("{with_language}-{suffix}");
                suffix += 1;
            }
        }
        let template = template_for(dir, root, *language)?;
        contents.push('\n');
        contents.push_str(&render_project(&name, relative, template));
        projects.push((name, template));
    }
    Ok((contents, projects))
}

fn render_project(project: &str, dir: &str, template: Template) -> String {
    debug_assert!(workspace::valid_name(project));
    let dir = toml::Value::String(dir.to_owned());
    match template {
        Template::Rust => format!(
            "\
[projects.{project}]
dir = {dir}

[projects.{project}.tasks.build]
command = \"cargo build\"
# cache = true
# inputs = [\"Cargo.toml\", \"Cargo.lock\", \"src/**/*.rs\"]
# outputs = [\"target/debug\"]
# env = [\"HOME\", \"CARGO_HOME\", \"RUSTUP_HOME\", \"RUSTUP_TOOLCHAIN\"]

[projects.{project}.tasks.test]
command = \"cargo test\"
# cache = true
# inputs = [\"Cargo.toml\", \"Cargo.lock\", \"src/**/*.rs\", \"tests/**/*.rs\"]
# env = [\"HOME\", \"CARGO_HOME\", \"RUSTUP_HOME\", \"RUSTUP_TOOLCHAIN\"]

[projects.{project}.tasks.lint]
command = \"cargo clippy --all-targets\"
# cache = true
# inputs = [\"Cargo.toml\", \"Cargo.lock\", \"src/**/*.rs\", \"tests/**/*.rs\"]
# env = [\"HOME\", \"CARGO_HOME\", \"RUSTUP_HOME\", \"RUSTUP_TOOLCHAIN\"]
"
        ),
        Template::Js(manager) => {
            let (build, test, lint, lockfile) = match manager {
                JsPackageManager::Pnpm => (
                    "pnpm run build",
                    "pnpm test",
                    "pnpm run lint",
                    "pnpm-lock.yaml",
                ),
                JsPackageManager::Yarn => ("yarn build", "yarn test", "yarn lint", "yarn.lock"),
                JsPackageManager::Bun(lockfile) => {
                    ("bun run build", "bun test", "bun run lint", lockfile)
                }
                JsPackageManager::Npm => (
                    "npm run build",
                    "npm test",
                    "npm run lint",
                    "package-lock.json",
                ),
            };
            format!(
                "\
[projects.{project}]
dir = {dir}

[projects.{project}.tasks.build]
command = \"{build}\"
# cache = true
# inputs = [\"package.json\", \"{lockfile}\", \"src/**/*\"]
# outputs = [\"dist\"]
# env = [\"NODE_ENV\"]

[projects.{project}.tasks.test]
command = \"{test}\"
# cache = true
# inputs = [\"package.json\", \"{lockfile}\", \"src/**/*\"]
# env = [\"NODE_ENV\"]

[projects.{project}.tasks.lint]
command = \"{lint}\"
# cache = true
# inputs = [\"package.json\", \"{lockfile}\", \"src/**/*\"]
"
            )
        }
        Template::Python(runner) => {
            let (test, lint, inputs) = match runner {
                PythonRunner::Uv => (
                    "uv run pytest",
                    "uv run ruff check .",
                    "\"pyproject.toml\", \"uv.lock\", \"**/*.py\"",
                ),
                PythonRunner::Poetry => (
                    "poetry run pytest",
                    "poetry run ruff check .",
                    "\"pyproject.toml\", \"poetry.lock\", \"**/*.py\"",
                ),
                PythonRunner::Direct => (
                    "pytest",
                    "ruff check .",
                    "\"pyproject.toml\", \"requirements.txt\", \"**/*.py\"",
                ),
            };
            format!(
                "\
[projects.{project}]
dir = {dir}

[projects.{project}.tasks.test]
command = \"{test}\"
# cache = true
# inputs = [{inputs}]
# outputs = []
# env = [\"HOME\", \"VIRTUAL_ENV\"]

[projects.{project}.tasks.lint]
command = \"{lint}\"
# cache = true
# inputs = [{inputs}]
# env = [\"HOME\", \"VIRTUAL_ENV\"]
"
            )
        }
        Template::Go => format!(
            "\
[projects.{project}]
dir = {dir}

[projects.{project}.tasks.build]
command = \"go build ./...\"
# cache = true
# inputs = [\"go.mod\", \"go.sum\", \"**/*.go\"]
# outputs = [\"bin\"]
# env = [\"HOME\", \"GOPATH\", \"GOCACHE\", \"GOOS\", \"GOARCH\"]

[projects.{project}.tasks.test]
command = \"go test ./...\"
# cache = true
# inputs = [\"go.mod\", \"go.sum\", \"**/*.go\"]
# env = [\"HOME\", \"GOPATH\", \"GOCACHE\"]

[projects.{project}.tasks.lint]
command = \"go vet ./...\"
# cache = true
# inputs = [\"go.mod\", \"go.sum\", \"**/*.go\"]
# env = [\"HOME\", \"GOPATH\", \"GOCACHE\"]
"
        ),
        Template::Generic => format!(
            "\
[projects.{project}]
dir = {dir}

[projects.{project}.tasks.build]
command = \"echo Configure your build command in lazel.toml\"
# cache = true
# inputs = [\"src/**/*\"]
# outputs = [\"dist\"]
# env = []

[projects.{project}.tasks.test]
command = \"echo Configure your test command in lazel.toml\"
# depends_on = [\"{project}:build\"]
"
        ),
    }
}

fn entry_metadata(path: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("could not inspect '{}'", path.display())),
    }
}

fn has_file(dir: &Path, name: &str) -> Result<bool> {
    Ok(entry_metadata(&dir.join(name))?
        .is_some_and(|metadata| metadata.is_file() && !is_reparse_point(&metadata)))
}

fn detect_languages(dir: &Path) -> Result<Vec<InitLanguage>> {
    let markers: &[(InitLanguage, &[&str])] = &[
        (InitLanguage::Rust, &["Cargo.toml"]),
        (InitLanguage::Js, &["package.json"]),
        (
            InitLanguage::Python,
            &["pyproject.toml", "setup.py", "requirements.txt"],
        ),
        (InitLanguage::Go, &["go.mod"]),
    ];
    let mut detected = Vec::new();
    for &(language, names) in markers {
        for name in names {
            if has_file(dir, name)? {
                detected.push(language);
                break;
            }
        }
    }
    Ok(detected)
}

fn discover_projects(root: &Path) -> Result<Vec<(PathBuf, InitLanguage)>> {
    let mut pending = vec![root.to_path_buf()];
    let mut projects = Vec::new();
    while let Some(dir) = pending.pop() {
        if dir != root
            && (entry_metadata(&dir.join(".git"))?.is_some()
                || entry_metadata(&dir.join("lazel.toml"))?.is_some())
        {
            continue;
        }
        projects.extend(
            detect_languages(&dir)?
                .into_iter()
                .map(|lang| (dir.clone(), lang)),
        );
        let context = || format!("could not read directory '{}'", dir.display());
        for entry in fs::read_dir(&dir).with_context(context)? {
            let entry = entry.with_context(context)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.')
                || matches!(
                    name.as_ref(),
                    "node_modules" | "target" | "venv" | "__pycache__" | "dist" | "build"
                )
            {
                continue;
            }
            let path = entry.path();
            let metadata = entry
                .metadata()
                .with_context(|| format!("could not inspect '{}'", path.display()))?;
            if metadata.is_dir() && !is_reparse_point(&metadata) {
                pending.push(path);
            }
        }
    }
    projects.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(projects)
}

fn nearest_lockfile<T: Copy>(
    dir: &Path,
    root: &Path,
    lockfiles: &[(&str, T)],
    fallback: T,
) -> Result<T> {
    for ancestor in dir.ancestors() {
        for &(lockfile, tool) in lockfiles {
            if has_file(ancestor, lockfile)? {
                return Ok(tool);
            }
        }
        if ancestor == root {
            break;
        }
    }
    Ok(fallback)
}

fn template_for(dir: &Path, root: &Path, language: InitLanguage) -> Result<Template> {
    Ok(match language {
        InitLanguage::Rust => Template::Rust,
        InitLanguage::Js => Template::Js(nearest_lockfile(
            dir,
            root,
            &[
                ("pnpm-lock.yaml", JsPackageManager::Pnpm),
                ("yarn.lock", JsPackageManager::Yarn),
                ("bun.lock", JsPackageManager::Bun("bun.lock")),
                ("bun.lockb", JsPackageManager::Bun("bun.lockb")),
                ("package-lock.json", JsPackageManager::Npm),
            ],
            JsPackageManager::Npm,
        )?),
        InitLanguage::Python => Template::Python(nearest_lockfile(
            dir,
            root,
            &[
                ("uv.lock", PythonRunner::Uv),
                ("poetry.lock", PythonRunner::Poetry),
            ],
            PythonRunner::Direct,
        )?),
        InitLanguage::Go => Template::Go,
        InitLanguage::Generic => Template::Generic,
    })
}

fn project_name_from_dir(dir: &Path) -> String {
    let Some(name) = dir.file_name() else {
        return "app".to_owned();
    };
    sanitize_project_name(&name.to_string_lossy())
}

fn sanitize_project_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_invalid = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
            out.push(ch.to_ascii_lowercase());
            last_invalid = false;
        } else if !last_invalid {
            out.push('-');
            last_invalid = true;
        }
    }
    let trimmed = out.trim_matches(['-', '_']);
    if workspace::valid_name(trimmed) {
        trimmed.to_owned()
    } else {
        "app".to_owned()
    }
}

#[cfg(test)]
#[path = "../../tests/unit/init.rs"]
mod tests;
