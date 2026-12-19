use super::*;

#[test]
fn diamond_plan_releases_each_task_after_all_dependencies() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("lazel.toml"),
        r#"
[projects.app]
dir = "."
[projects.app.tasks.base]
command = "echo base"
[projects.app.tasks.left]
command = "echo left"
depends_on = ["app:base", "app:base"]
[projects.app.tasks.right]
command = "echo right"
depends_on = ["app:base"]
[projects.app.tasks.build]
command = "echo build"
depends_on = ["app:left", "app:right"]
"#,
    )
    .unwrap();
    let workspace = Workspace::load(root.path()).unwrap();
    let mut plan = workspace
        .plan(&["app:build".into(), "app:base".into()], None, None)
        .unwrap();
    assert_eq!(
        plan.tasks.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        ["app:base", "app:left", "app:right", "app:build"]
    );
    assert_eq!(plan.ready.pop_first(), Some(0));
    assert!(plan.ready.is_empty());
    plan.complete(0);
    assert_eq!(plan.ready.pop_first(), Some(1));
    assert_eq!(plan.ready.pop_first(), Some(2));
    assert!(plan.ready.is_empty());
    plan.complete(2);
    assert!(plan.ready.is_empty());
    plan.complete(1);
    assert_eq!(plan.ready.pop_first(), Some(3));
    plan.complete(3);
    assert!(plan.ready.is_empty());
}

#[test]
fn rejects_project_cycles_self_dependencies_and_unknown_projects() {
    for (config, expected) in [
        (
            r#"
[projects.a]
dir = "."
depends_on = ["missing"]
[projects.a.tasks.build]
command = "echo a"
"#,
            "unknown project dependency 'missing'",
        ),
        (
            r#"
[projects.a]
dir = "."
depends_on = ["a"]
[projects.a.tasks.build]
command = "echo a"
"#,
            "project dependency cycle: a -> a",
        ),
        (
            r#"
[projects.a]
dir = "."
depends_on = ["b"]
[projects.a.tasks.build]
command = "echo a"
[projects.b]
dir = "."
depends_on = ["a"]
[projects.b.tasks.build]
command = "echo b"
"#,
            "project dependency cycle:",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("lazel.toml"), config).unwrap();
        let error = Workspace::load(root.path()).err().unwrap();
        assert!(error.to_string().contains(expected), "{error:#}");
    }
}

#[test]
fn expands_caret_through_intermediaries_stops_at_defining_dep_and_supports_bare_shorthand() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("lazel.toml"),
        r#"
[projects.core]
dir = "."
[projects.core.tasks.build]
command = "echo core"

[projects.mid]
dir = "."
depends_on = ["core"]
[projects.mid.tasks.lint]
command = "echo mid-lint"

[projects.ui]
dir = "."
depends_on = ["core"]
[projects.ui.tasks.build]
command = "echo ui"

[projects.app]
dir = "."
depends_on = ["mid", "ui"]
[projects.app.tasks.codegen]
command = "echo codegen"
[projects.app.tasks.build]
command = "echo app"
depends_on = ["^build", "codegen"]
"#,
    )
    .unwrap();
    let workspace = Workspace::load(root.path()).unwrap();
    let plan = workspace.plan(&["app:build".into()], None, None).unwrap();
    // app -> mid (no build) -> core:build; app -> ui (has build, stops before core:build again);
    // plus same-project shorthand "codegen" -> app:codegen.
    assert_eq!(
        plan.tasks.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        ["core:build", "ui:build", "app:codegen", "app:build"]
    );
    assert_eq!(
        plan.tasks[3].1.depends_on,
        vec!["core:build", "ui:build", "app:codegen"]
    );
}
