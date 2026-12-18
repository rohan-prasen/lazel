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
    let (template, fell_back_to_generic) = resolve_template(&dir, lang)?;
    let project = project_name_from_dir(&dir);
    let contents = render_config(&project, template);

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
    println!(
        "Created {} ({}, project '{}').",
        dest.display(),
        template.label(),
        project
    );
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
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        ensure!(
            metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
            "refusing to overwrite '{}': must not be a reparse point",
            path.display()
        );
    }
    Ok(())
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

fn render_config(project: &str, template: Template) -> String {
    debug_assert!(workspace::valid_name(project));
    let body = match template {
        Template::Rust => format!(
            "\
[projects.{project}]
dir = \".\"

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
dir = \".\"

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
dir = \".\"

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
dir = \".\"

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
dir = \".\"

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
    };
    format!("{CONFIG_HEADER}\n\n{body}")
}

fn has_file(dir: &Path, name: &str) -> bool {
    fs::metadata(dir.join(name)).is_ok_and(|metadata| metadata.is_file())
}

fn detect_languages(dir: &Path) -> Vec<InitLanguage> {
    let mut detected = Vec::new();
    if has_file(dir, "Cargo.toml") {
        detected.push(InitLanguage::Rust);
    }
    if has_file(dir, "package.json") {
        detected.push(InitLanguage::Js);
    }
    if ["pyproject.toml", "setup.py", "requirements.txt"]
        .into_iter()
        .any(|marker| has_file(dir, marker))
    {
        detected.push(InitLanguage::Python);
    }
    if has_file(dir, "go.mod") {
        detected.push(InitLanguage::Go);
    }
    detected
}

fn detect_js_manager(dir: &Path) -> JsPackageManager {
    if has_file(dir, "pnpm-lock.yaml") {
        JsPackageManager::Pnpm
    } else if has_file(dir, "yarn.lock") {
        JsPackageManager::Yarn
    } else if has_file(dir, "bun.lock") {
        JsPackageManager::Bun("bun.lock")
    } else if has_file(dir, "bun.lockb") {
        JsPackageManager::Bun("bun.lockb")
    } else {
        JsPackageManager::Npm
    }
}

fn detect_python_runner(dir: &Path) -> PythonRunner {
    if has_file(dir, "uv.lock") {
        PythonRunner::Uv
    } else if has_file(dir, "poetry.lock") {
        PythonRunner::Poetry
    } else {
        PythonRunner::Direct
    }
}

fn template_for(dir: &Path, language: InitLanguage) -> Template {
    match language {
        InitLanguage::Rust => Template::Rust,
        InitLanguage::Js => Template::Js(detect_js_manager(dir)),
        InitLanguage::Python => Template::Python(detect_python_runner(dir)),
        InitLanguage::Go => Template::Go,
        InitLanguage::Generic => Template::Generic,
    }
}

fn resolve_template(dir: &Path, override_lang: Option<InitLanguage>) -> Result<(Template, bool)> {
    if let Some(language) = override_lang {
        return Ok((template_for(dir, language), false));
    }
    let detected = detect_languages(dir);
    match detected.as_slice() {
        [] => Ok((Template::Generic, true)),
        [language] => Ok((template_for(dir, *language), false)),
        multiple => {
            let names = multiple
                .iter()
                .map(|language| language.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            bail!(
                "multiple languages detected in '{}': {names}; pass --lang <language> to choose one",
                dir.display()
            );
        }
    }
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
