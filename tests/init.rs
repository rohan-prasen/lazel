use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn lazel_init(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lazel"))
        .current_dir(cwd)
        .arg("init")
        .args(args)
        .output()
        .unwrap()
}

fn assert_error(output: &Output, expected_stderr: &str) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(expected_stderr), "{stderr:?}");
    assert!(
        output.stdout.is_empty(),
        "expected empty stdout on error, got {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn initializes_current_directory_and_sanitizes_project_name() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("My.Cool App");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();

    let output = lazel_init(&project, &[]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stdout.contains("lazel.toml"), "{stdout}");
    assert!(stdout.contains("rust"), "{stdout}");
    assert!(stdout.contains("my-cool-app"), "{stdout}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");

    let config = fs::read_to_string(project.join("lazel.toml")).unwrap();
    assert!(
        config.contains("[projects.my-cool-app]\ndir = \".\""),
        "{config}"
    );
    assert!(config.contains("command = \"cargo build\""), "{config}");
    assert!(config.contains("command = \"cargo test\""), "{config}");
    assert!(
        config.contains("command = \"cargo clippy --all-targets\""),
        "{config}"
    );
    assert!(!project.join(".gitignore").exists());
}

#[test]
fn initializes_explicit_path_and_falls_back_to_app_for_invalid_dir_name() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("123-demo");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("go.mod"), "module example.com/demo\n").unwrap();

    let output = lazel_init(root.path(), &["123-demo"]);
    assert!(output.status.success(), "{output:?}");
    assert!(!root.path().join("lazel.toml").exists());

    let config = fs::read_to_string(target.join("lazel.toml")).unwrap();
    assert!(config.contains("[projects.app]\ndir = \".\""), "{config}");
    assert!(config.contains("command = \"go build ./...\""), "{config}");
    assert!(config.contains("command = \"go test ./...\""), "{config}");
    assert!(config.contains("command = \"go vet ./...\""), "{config}");
}

#[test]
fn rejects_missing_and_non_directory_paths() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("plain.txt");
    fs::write(&file, "hello").unwrap();

    let missing = lazel_init(root.path(), &["does-not-exist"]);
    assert_error(&missing, "could not inspect target directory");
    assert!(!root.path().join("does-not-exist").exists());

    let not_dir = lazel_init(root.path(), &["plain.txt"]);
    assert_error(&not_dir, "is not a directory");
    assert!(!root.path().join("lazel.toml").exists());
}

#[test]
fn writes_one_loadable_config_for_a_mixed_workspace() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("hybrid");
    let fixtures = [
        ("", "Cargo.toml"),
        ("", "pyproject.toml"),
        ("", "requirements.txt"),
        ("", "pnpm-lock.yaml"),
        ("", "uv.lock"),
        ("apps/ui", "package.json"),
        ("apps/ui", "tsconfig.json"),
        ("apps/Space ü", "package.json"),
        ("packages/ui", "package.json"),
        ("packages/ui", "package-lock.json"),
        ("packages/api", "pyproject.toml"),
    ];
    for (relative, name) in fixtures {
        let project = dir.join(relative);
        fs::create_dir_all(&project).unwrap();
        fs::write(project.join(name), "").unwrap();
    }
    let output = lazel_init(&dir, &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("6 projects"));

    let config = fs::read_to_string(dir.join("lazel.toml")).unwrap();
    let parsed: toml::Value = toml::from_str(&config).unwrap();
    let projects = parsed["projects"].as_table().unwrap();
    assert_eq!(projects.len(), 6);
    for (id, relative, command) in [
        ("hybrid", ".", "cargo test"),
        ("hybrid-python", ".", "uv run pytest"),
        ("ui", "apps/ui", "pnpm test"),
        ("space", "apps/Space ü", "pnpm test"),
        ("ui-js", "packages/ui", "npm test"),
        ("api", "packages/api", "uv run pytest"),
    ] {
        let project = &projects[id];
        assert_eq!(
            Path::new(project["dir"].as_str().unwrap()),
            Path::new(relative)
        );
        assert_eq!(project["tasks"]["test"]["command"].as_str(), Some(command));
        if relative != "." {
            assert!(!dir.join(relative).join("lazel.toml").exists());
        }
    }
    assert!(!dir.join(".gitignore").exists());
    let rerun = lazel_init(&dir, &["--force"]);
    assert!(rerun.status.success(), "{rerun:?}");
    assert_eq!(fs::read_to_string(dir.join("lazel.toml")).unwrap(), config);

    let dry = Command::new(env!("CARGO_BIN_EXE_lazel"))
        .current_dir(&dir)
        .args(["run", "--dry=json", "test"])
        .output()
        .unwrap();
    assert!(dry.status.success(), "{dry:?}");
    let plan = String::from_utf8(dry.stdout).unwrap();
    for name in projects.keys() {
        assert!(plan.contains(&format!("\"{name}:test\"")), "{plan}");
    }
}

#[test]
fn language_overrides_bypass_workspace_discovery() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("hybrid");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("Cargo.toml"), "").unwrap();
    fs::write(dir.join("package.json"), "{}").unwrap();
    fs::write(dir.join("pnpm-lock.yaml"), "").unwrap();

    fs::create_dir(dir.join("api")).unwrap();
    fs::write(dir.join("api/pyproject.toml"), "").unwrap();

    let override_ts = lazel_init(&dir, &["--lang", "ts"]);
    assert!(override_ts.status.success(), "{override_ts:?}");
    let stdout = String::from_utf8(override_ts.stdout).unwrap();
    assert!(stdout.contains("js (pnpm)"), "{stdout}");

    let config = fs::read_to_string(dir.join("lazel.toml")).unwrap();
    assert!(config.contains("command = \"pnpm run build\""), "{config}");
    assert!(config.contains("command = \"pnpm test\""), "{config}");
    assert!(config.contains("command = \"pnpm run lint\""), "{config}");
    assert!(!config.contains("cargo build"), "{config}");
    assert!(!config.contains("[projects.api]"), "{config}");

    fs::write(dir.join("uv.lock"), "").unwrap();
    let override_py = lazel_init(&dir, &["--lang", "py", "--force"]);
    assert!(override_py.status.success(), "{override_py:?}");
    let config = fs::read_to_string(dir.join("lazel.toml")).unwrap();
    assert!(config.contains("command = \"uv run pytest\""), "{config}");
    assert!(
        config.contains("command = \"uv run ruff check .\""),
        "{config}"
    );
}

#[test]
fn falls_back_to_generic_with_notice_and_runs_end_to_end() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("empty-workspace");
    fs::create_dir(&dir).unwrap();

    let init = lazel_init(&dir, &[]);
    assert!(init.status.success(), "{init:?}");
    let stderr = String::from_utf8(init.stderr).unwrap();
    assert!(
        stderr.contains("no supported language detected"),
        "{stderr}"
    );
    assert!(stderr.contains("generic"), "{stderr}");

    let run = Command::new(env!("CARGO_BIN_EXE_lazel"))
        .current_dir(&dir)
        .args(["run", "build"])
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    let stdout = String::from_utf8(run.stdout).unwrap();
    assert!(
        stdout.contains("Configure your build command in lazel.toml"),
        "{stdout}"
    );
}

#[test]
fn explicit_generic_override_omits_fallback_notice() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("blank");
    fs::create_dir_all(dir.join("api")).unwrap();
    fs::write(dir.join("api/pyproject.toml"), "").unwrap();

    let output = lazel_init(&dir, &["--lang", "generic"]);
    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    let config = fs::read_to_string(dir.join("lazel.toml")).unwrap();
    assert!(config.contains("Configure your build command"), "{config}");
    assert!(!config.contains("[projects.api]"), "{config}");
}

#[test]
fn protects_existing_config_unless_force_is_set_and_leaves_gitignore_untouched() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("keep-config");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("Cargo.toml"), "").unwrap();
    fs::write(dir.join(".gitignore"), "target/\n").unwrap();
    fs::write(dir.join("lazel.toml"), "# original custom config\n").unwrap();

    let refused = lazel_init(&dir, &[]);
    assert_error(&refused, "already exists");
    assert_eq!(
        fs::read_to_string(dir.join("lazel.toml")).unwrap(),
        "# original custom config\n"
    );

    let overwritten = lazel_init(&dir, &["--force"]);
    assert!(overwritten.status.success(), "{overwritten:?}");
    let updated = fs::read_to_string(dir.join("lazel.toml")).unwrap();
    assert!(updated.contains("command = \"cargo build\""), "{updated}");
    assert_eq!(
        fs::read_to_string(dir.join(".gitignore")).unwrap(),
        "target/\n"
    );
}

#[test]
fn refuses_to_overwrite_directory_even_with_force() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("dir-target");
    fs::create_dir_all(dir.join("lazel.toml")).unwrap();

    let output = lazel_init(&dir, &["--force"]);
    assert_error(&output, "expected a regular file");
    assert!(dir.join("lazel.toml").is_dir());
}

#[cfg(unix)]
#[test]
fn refuses_to_overwrite_symlink_even_with_force() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().unwrap();
    let outside = root.path().join("secret.toml");
    let dir = root.path().join("symlink-target");
    fs::create_dir(&dir).unwrap();
    fs::write(&outside, "# untouched\n").unwrap();
    symlink(&outside, dir.join("lazel.toml")).unwrap();

    let output = lazel_init(&dir, &["--force"]);
    assert_error(&output, "expected a regular file");
    assert!(
        fs::symlink_metadata(dir.join("lazel.toml"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "# untouched\n");
}

#[test]
fn warns_when_ancestor_directory_already_has_lazel_toml() {
    let root = tempfile::tempdir().unwrap();
    let child = root.path().join("packages").join("service");
    fs::create_dir_all(&child).unwrap();
    fs::write(root.path().join("lazel.toml"), "[projects]\n").unwrap();
    fs::write(child.join("go.mod"), "module example.com/service\n").unwrap();

    let output = lazel_init(&child, &[]);
    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    let expected_parent = root.path().canonicalize().unwrap().join("lazel.toml");
    assert!(stderr.contains("warning"), "{stderr}");
    assert!(
        stderr.contains(&expected_parent.display().to_string()),
        "{stderr}"
    );
    assert!(child.join("lazel.toml").is_file());
}
