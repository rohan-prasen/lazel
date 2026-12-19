use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn lazel(dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lazel"));
    cmd.current_dir(dir);
    cmd
}

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("git must be installed for affected tests");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn init_git_repo(dir: &Path) {
    git(dir, &["init"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["config", "user.name", "Lazel Test"]);
    git(dir, &["add", "."]);
    git(dir, &["commit", "-m", "initial"]);
}

fn ok_output(output: Output) -> (String, String) {
    assert!(
        output.status.success(),
        "expected success, got {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn setup_monorepo(root: &Path) {
    for dir in ["core", "mid", "app", "other"] {
        fs::create_dir_all(root.join(dir)).unwrap();
        fs::write(root.join(dir).join("src.txt"), format!("{dir} v1\n")).unwrap();
    }
    fs::write(root.join("shared.lock"), "lock v1\n").unwrap();
    fs::write(
        root.join("lazel.toml"),
        r#"
[workspace]
inputs = ["shared.lock"]

[projects.core]
dir = "core"
[projects.core.tasks.build]
command = "echo core-built"
cache = true
inputs = ["src.txt"]

[projects.mid]
dir = "mid"
depends_on = ["core"]
[projects.mid.tasks.lint]
command = "echo mid-lint"

[projects.app]
dir = "app"
depends_on = ["mid"]
[projects.app.tasks.build]
command = "echo app-built"
depends_on = ["^build"]
cache = true
inputs = ["src.txt"]

[projects.other]
dir = "other"
[projects.other.tasks.build]
command = "echo other-built"
cache = true
inputs = ["src.txt"]
"#,
    )
    .unwrap();
}

#[test]
fn affected_selects_dependents_leaves_unrelated_idle_and_handles_shared_inputs() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    setup_monorepo(root);
    init_git_repo(root);

    // Clean working tree -> 0 affected tasks, exits 0 cleanly.
    let (stdout, stderr) = ok_output(
        lazel(root)
            .args(["run", "--affected", "build"])
            .output()
            .unwrap(),
    );
    assert!(stdout.trim().is_empty(), "{stdout}");
    assert!(stderr.contains("no tasks selected"), "{stderr}");

    // Modify core/src.txt -> core (direct) + app (dependent via mid), other stays idle.
    fs::write(root.join("core/src.txt"), "core v2\n").unwrap();
    let (stdout, stderr) = ok_output(
        lazel(root)
            .args(["run", "--affected", "--dry=json", "build"])
            .output()
            .unwrap(),
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let ids: Vec<&str> = json["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["core:build", "app:build"]);
    assert_eq!(json["tasks"][0]["selection_reasons"][0], "affected:direct");
    assert_eq!(
        json["tasks"][1]["selection_reasons"][0],
        "affected:dependent"
    );
    // Dry run launches no commands -> no summary or running line.
    assert!(!stderr.contains("lazel: running"), "{stderr}");

    // Run for real and verify exact same task set runs.
    let (run_stdout, run_stderr) = ok_output(
        lazel(root)
            .args(["run", "--affected", "build"])
            .output()
            .unwrap(),
    );
    assert!(run_stdout.contains("core-built"), "{run_stdout}");
    assert!(run_stdout.contains("app-built"), "{run_stdout}");
    assert!(!run_stdout.contains("other-built"), "{run_stdout}");
    assert!(
        run_stderr.contains("lazel: summary (2 tasks:"),
        "{run_stderr}"
    );

    // Commit core change, then test --base / --head with a shared root input change.
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "core change"]);
    fs::write(root.join("shared.lock"), "lock v2\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "shared lock change"]);

    let (stdout, _) = ok_output(
        lazel(root)
            .args([
                "run",
                "--affected",
                "--base",
                "HEAD~1",
                "--head",
                "HEAD",
                "--dry=json",
                "build",
            ])
            .output()
            .unwrap(),
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let ids: Vec<&str> = json["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["core:build", "app:build", "other:build"]);
    assert_eq!(
        json["tasks"][2]["selection_reasons"][0],
        "affected:shared-input"
    );
}

#[test]
fn affected_handles_renames_deletions_untracked_and_fallback() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    setup_monorepo(root);

    // Before git init: non-git repo triggers conservative fallback selecting all projects.
    let (stdout, stderr) = ok_output(
        lazel(root)
            .args(["run", "--affected", "--dry=json", "build"])
            .output()
            .unwrap(),
    );
    assert!(stderr.contains("affected fallback"), "{stderr}");
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["tasks"].as_array().unwrap().len(), 3);
    assert_eq!(
        json["tasks"][0]["selection_reasons"][0],
        "affected:fallback"
    );

    init_git_repo(root);

    // Untracked file in other/ selects only other:build.
    fs::write(root.join("other/new.txt"), "untracked\n").unwrap();
    let (stdout, _) = ok_output(
        lazel(root)
            .args(["run", "--affected", "--dry=json", "build"])
            .output()
            .unwrap(),
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let ids: Vec<&str> = json["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["other:build"]);
    fs::remove_file(root.join("other/new.txt")).unwrap();

    // Rename file from other/ to app/ selects both other and app (plus app's prerequisite core:build).
    git(root, &["mv", "other/src.txt", "app/moved.txt"]);
    git(root, &["commit", "-m", "rename across projects"]);
    let (stdout, _) = ok_output(
        lazel(root)
            .args([
                "run",
                "--affected",
                "--base",
                "HEAD~1",
                "--head",
                "HEAD",
                "--dry=json",
                "build",
            ])
            .output()
            .unwrap(),
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let ids: Vec<&str> = json["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["core:build", "app:build", "other:build"]);
    assert_eq!(json["tasks"][0]["selection_reasons"][0], "prerequisite");

    // Invalid base ref triggers conservative fallback.
    let (stdout, stderr) = ok_output(
        lazel(root)
            .args([
                "run",
                "--affected",
                "--base",
                "nonexistent-ref",
                "--dry=json",
                "build",
            ])
            .output()
            .unwrap(),
    );
    assert!(stderr.contains("affected fallback"), "{stderr}");
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["tasks"].as_array().unwrap().len(), 3);
}

#[test]
fn graph_export_writes_dot_to_stdout_and_file_without_running() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    setup_monorepo(root);

    let (stdout, stderr) = ok_output(
        lazel(root)
            .args(["run", "--graph", "app:build"])
            .output()
            .unwrap(),
    );
    assert!(stdout.contains("digraph lazel"), "{stdout}");
    assert!(
        stdout.contains("\"app:build\" -> \"core:build\""),
        "{stdout}"
    );
    assert!(!stderr.contains("lazel: running"), "{stderr}");

    let dot_file = root.join("plan.dot");
    let (_, _) = ok_output(
        lazel(root)
            .args([
                "run",
                &format!("--graph={}", dot_file.display()),
                "app:build",
            ])
            .output()
            .unwrap(),
    );
    let written = fs::read_to_string(&dot_file).unwrap();
    assert_eq!(written, stdout);
}

#[test]
fn cache_replays_captured_logs_respects_opt_out_and_summarizes_failures() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("app")).unwrap();
    fs::write(root.join("app/in.txt"), "v1").unwrap();

    #[cfg(unix)]
    let (log_cmd, secret_cmd, fail_cmd) = (
        "echo stdout-line && echo stderr-line >&2",
        "echo top-secret-token",
        "echo failing && exit 7",
    );
    #[cfg(windows)]
    let (log_cmd, secret_cmd, fail_cmd) = (
        "echo stdout-line && echo stderr-line 1>&2",
        "echo top-secret-token",
        "echo failing && exit /b 7",
    );

    fs::write(
        root.join("lazel.toml"),
        format!(
            r#"
[projects.app]
dir = "app"

[projects.app.tasks.logged]
command = "{log_cmd}"
cache = true
inputs = ["in.txt"]

[projects.app.tasks.secret]
command = "{secret_cmd}"
cache = true
capture_logs = false
inputs = ["in.txt"]

[projects.app.tasks.fail]
command = "{fail_cmd}"

[projects.app.tasks.after_fail]
command = "echo never"
depends_on = ["fail"]
"#
        ),
    )
    .unwrap();

    // First run (cache miss) captures stdout + stderr.
    let (stdout1, stderr1) = ok_output(lazel(root).args(["run", "app:logged"]).output().unwrap());
    assert!(stdout1.contains("stdout-line"), "{stdout1}");
    assert!(stderr1.contains("stderr-line"), "{stderr1}");
    assert!(stderr1.contains("cache miss app:logged"), "{stderr1}");
    assert!(
        stderr1.contains("app:logged  passed (cache miss)"),
        "{stderr1}"
    );

    // Second run (cache hit) replays stdout + stderr without re-running.
    let (stdout2, stderr2) = ok_output(lazel(root).args(["run", "app:logged"]).output().unwrap());
    assert!(stdout2.contains("stdout-line"), "{stdout2}");
    assert!(stderr2.contains("stderr-line"), "{stderr2}");
    assert!(stderr2.contains("cache hit app:logged"), "{stderr2}");
    assert!(!stderr2.contains("lazel: running app:logged"), "{stderr2}");
    assert!(stderr2.contains("1 cached"), "{stderr2}");

    // Parallel cache hit replays with [app:logged] label.
    let (stdout3, stderr3) = ok_output(
        lazel(root)
            .args(["run", "--concurrency", "2", "app:logged"])
            .output()
            .unwrap(),
    );
    assert!(stdout3.contains("[app:logged] stdout-line"), "{stdout3}");
    assert!(stderr3.contains("[app:logged] stderr-line"), "{stderr3}");

    // Opt-out task (capture_logs = false) prints on miss, does NOT replay on hit.
    let (s_out1, _) = ok_output(lazel(root).args(["run", "app:secret"]).output().unwrap());
    assert!(s_out1.contains("top-secret-token"), "{s_out1}");
    let (s_out2, s_err2) = ok_output(lazel(root).args(["run", "app:secret"]).output().unwrap());
    assert!(s_err2.contains("cache hit app:secret"), "{s_err2}");
    assert!(!s_out2.contains("top-secret-token"), "{s_out2}");

    // Failing run still prints an accurate summary with failed and skipped counts.
    let fail_output = lazel(root)
        .args(["run", "app:after_fail"])
        .output()
        .unwrap();
    assert_eq!(fail_output.status.code(), Some(7));
    let fail_stderr = String::from_utf8_lossy(&fail_output.stderr);
    assert!(
        fail_stderr.contains("1 failed, 0 canceled, 1 skipped"),
        "{fail_stderr}"
    );
    assert!(
        fail_stderr.contains("app:fail  failed (exit 7)"),
        "{fail_stderr}"
    );
    assert!(
        fail_stderr.contains("app:after_fail  skipped"),
        "{fail_stderr}"
    );

    // Tampering with a cached log file causes the corrupt entry to be ignored and rebuilt.
    let cache_dir = root.join(".lazel/cache");
    let mut tampered = false;
    for entry in fs::read_dir(&cache_dir).unwrap() {
        let log = entry.unwrap().path().join("logs/stdout.log");
        if log.is_file() {
            fs::write(&log, b"tampered-log-bytes").unwrap();
            tampered = true;
        }
    }
    assert!(tampered, "expected at least one cached stdout.log");
    let (stdout4, stderr4) = ok_output(lazel(root).args(["run", "app:logged"]).output().unwrap());
    assert!(stdout4.contains("stdout-line"), "{stdout4}");
    assert!(
        stderr4.contains("ignoring invalid cache entry"),
        "{stderr4}"
    );
    assert!(stderr4.contains("cache miss app:logged"), "{stderr4}");
}

#[test]
fn dry_text_affected_filter_and_no_secret_leak_in_json() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    setup_monorepo(root);
    init_git_repo(root);

    // Modify core -> core + app are affected; --filter "app" narrows to app:build (+ prerequisite core:build).
    fs::write(root.join("core/src.txt"), "core v3\n").unwrap();
    let (text_out, _) = ok_output(
        lazel(root)
            .args(["run", "--affected", "--filter", "app", "--dry", "build"])
            .output()
            .unwrap(),
    );
    assert!(text_out.contains("core:build [prerequisite]"), "{text_out}");
    assert!(
        text_out.contains("app:build [affected:dependent] <- core:build"),
        "{text_out}"
    );
    assert!(!text_out.contains("other:build"), "{text_out}");

    // --dry=json never leaks environment secrets.
    let (json_out, _) = ok_output(
        lazel(root)
            .env("MY_SUPER_SECRET_TOKEN", "do-not-leak-12345")
            .args(["run", "--dry=json", "build"])
            .output()
            .unwrap(),
    );
    assert!(!json_out.contains("do-not-leak-12345"), "{json_out}");
}
