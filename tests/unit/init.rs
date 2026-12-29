use super::*;

#[test]
fn discovers_root_and_nested_projects_and_deduplicates_markers() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let web = dir.join("apps/web");
    fs::create_dir_all(&web).unwrap();
    fs::write(web.join("package.json"), "{}").unwrap();
    assert_eq!(
        discover_projects(dir).unwrap(),
        [(web.clone(), InitLanguage::Js)]
    );
    for name in [
        "Cargo.toml",
        "go.mod",
        "pyproject.toml",
        "setup.py",
        "requirements.txt",
    ] {
        fs::write(dir.join(name), "").unwrap();
    }
    assert_eq!(
        discover_projects(dir).unwrap(),
        [
            (dir.to_path_buf(), InitLanguage::Rust),
            (dir.to_path_buf(), InitLanguage::Python),
            (dir.to_path_buf(), InitLanguage::Go),
            (web, InitLanguage::Js),
        ]
    );
}

#[test]
fn excludes_unrelated_trees_and_non_regular_markers() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    fs::create_dir(dir.join("Cargo.toml")).unwrap();
    for name in [
        ".cache",
        "node_modules",
        "target",
        "venv",
        "__pycache__",
        "dist",
        "build",
        "nested-git",
        "nested-workspace",
    ] {
        let skipped = dir.join(name);
        fs::create_dir_all(skipped.join("child")).unwrap();
        fs::write(skipped.join("Cargo.toml"), "").unwrap();
        fs::write(skipped.join("child/package.json"), "{}").unwrap();
    }
    fs::write(dir.join("nested-git/.git"), "gitdir: elsewhere").unwrap();
    fs::write(dir.join("nested-workspace/lazel.toml"), "").unwrap();
    #[cfg(unix)]
    let _outside = {
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("Cargo.toml"), "").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.join("linked-dir")).unwrap();
        std::os::unix::fs::symlink(outside.path().join("Cargo.toml"), dir.join("go.mod")).unwrap();
        outside
    };
    assert!(discover_projects(dir).unwrap().is_empty());
}

#[test]
fn chooses_nearest_lockfiles_without_crossing_target_boundary() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("workspace");
    let child = root.join("apps/web");
    fs::create_dir_all(&child).unwrap();
    fs::write(parent.path().join("yarn.lock"), "").unwrap();
    let js = || template_for(&child, &root, InitLanguage::Js).unwrap();
    let python = || template_for(&child, &root, InitLanguage::Python).unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Npm));
    assert_eq!(python(), Template::Python(PythonRunner::Direct));

    fs::write(root.join("pnpm-lock.yaml"), "").unwrap();
    fs::write(root.join("uv.lock"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Pnpm));
    assert_eq!(python(), Template::Python(PythonRunner::Uv));

    fs::write(child.join("package-lock.json"), "").unwrap();
    fs::write(child.join("poetry.lock"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Npm));
    assert_eq!(python(), Template::Python(PythonRunner::Poetry));

    fs::write(child.join("bun.lockb"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Bun("bun.lockb")));
    fs::write(child.join("bun.lock"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Bun("bun.lock")));
    fs::write(child.join("yarn.lock"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Yarn));
    fs::write(child.join("pnpm-lock.yaml"), "").unwrap();
    fs::write(child.join("uv.lock"), "").unwrap();
    assert_eq!(js(), Template::Js(JsPackageManager::Pnpm));
    assert_eq!(python(), Template::Python(PythonRunner::Uv));
}

#[test]
fn sanitizes_directory_names_and_falls_back_to_app() {
    assert_eq!(sanitize_project_name("lazel"), "lazel");
    assert_eq!(sanitize_project_name("My.Cool App"), "my-cool-app");
    assert_eq!(sanitize_project_name("my_service-1"), "my_service-1");
    assert_eq!(sanitize_project_name("___Api_Server___"), "api_server");
    assert_eq!(sanitize_project_name(".hidden"), "hidden");
    assert_eq!(sanitize_project_name("123-demo"), "app");
    assert_eq!(sanitize_project_name("---"), "app");
    assert_eq!(sanitize_project_name(""), "app");
    assert_eq!(sanitize_project_name("日本語"), "app");
    assert_eq!(project_name_from_dir(Path::new("/")), "app");
}

#[test]
fn every_rendered_template_loads_cleanly_and_includes_caching_hints() {
    let cases: &[(Template, &[(&str, &str)])] = &[
        (
            Template::Rust,
            &[
                ("build", "cargo build"),
                ("test", "cargo test"),
                ("lint", "cargo clippy --all-targets"),
            ],
        ),
        (
            Template::Js(JsPackageManager::Pnpm),
            &[
                ("build", "pnpm run build"),
                ("test", "pnpm test"),
                ("lint", "pnpm run lint"),
            ],
        ),
        (
            Template::Js(JsPackageManager::Yarn),
            &[
                ("build", "yarn build"),
                ("test", "yarn test"),
                ("lint", "yarn lint"),
            ],
        ),
        (
            Template::Js(JsPackageManager::Bun("bun.lock")),
            &[
                ("build", "bun run build"),
                ("test", "bun test"),
                ("lint", "bun run lint"),
            ],
        ),
        (
            Template::Js(JsPackageManager::Bun("bun.lockb")),
            &[
                ("build", "bun run build"),
                ("test", "bun test"),
                ("lint", "bun run lint"),
            ],
        ),
        (
            Template::Js(JsPackageManager::Npm),
            &[
                ("build", "npm run build"),
                ("test", "npm test"),
                ("lint", "npm run lint"),
            ],
        ),
        (
            Template::Python(PythonRunner::Uv),
            &[("test", "uv run pytest"), ("lint", "uv run ruff check .")],
        ),
        (
            Template::Python(PythonRunner::Poetry),
            &[
                ("test", "poetry run pytest"),
                ("lint", "poetry run ruff check ."),
            ],
        ),
        (
            Template::Python(PythonRunner::Direct),
            &[("test", "pytest"), ("lint", "ruff check .")],
        ),
        (
            Template::Go,
            &[
                ("build", "go build ./..."),
                ("test", "go test ./..."),
                ("lint", "go vet ./..."),
            ],
        ),
        (
            Template::Generic,
            &[
                ("build", "echo Configure your build command in lazel.toml"),
                ("test", "echo Configure your test command in lazel.toml"),
            ],
        ),
    ];

    for &(template, expected_tasks) in cases {
        let dir = tempfile::tempdir().unwrap();
        let rendered = format!(
            "{CONFIG_HEADER}\n\n{}",
            render_project("demo_app", ".", template)
        );
        assert!(rendered.contains(".lazel/"), "{rendered}");
        assert!(rendered.contains(".gitignore"), "{rendered}");
        assert!(rendered.contains("# cache = true"), "{rendered}");
        assert!(rendered.contains("# inputs = ["), "{rendered}");
        assert!(rendered.contains("# outputs = ["), "{rendered}");
        assert!(rendered.contains("# env = ["), "{rendered}");
        if template == Template::Generic {
            assert!(
                rendered.contains("# depends_on = [\"demo_app:build\"]"),
                "{rendered}"
            );
        }

        fs::write(dir.path().join("lazel.toml"), &rendered).unwrap();
        let workspace = workspace::Workspace::load(dir.path()).unwrap();
        for &(task_name, expected_command) in expected_tasks {
            let selector = format!("demo_app:{task_name}");
            let plan = workspace
                .plan(std::slice::from_ref(&selector), None, None)
                .unwrap();
            assert_eq!(plan.tasks.len(), 1);
            let (name, task) = plan.tasks[0];
            assert_eq!(name, selector);
            assert_eq!(task.command, expected_command);
            assert!(task.cache.is_none());
            assert_eq!(task.project, Path::new(""));
        }

        // Also confirm that uncommenting the caching hint lines yields a valid config.
        let uncommented: String = rendered
            .lines()
            .map(|line| {
                if line.starts_with("# cache =")
                    || line.starts_with("# inputs =")
                    || line.starts_with("# outputs =")
                    || line.starts_with("# env =")
                    || line.starts_with("# depends_on =")
                {
                    &line[2..]
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(dir.path().join("lazel.toml"), &uncommented).unwrap();
        let cached = workspace::Workspace::load(dir.path()).unwrap();
        let first_selector = format!("demo_app:{}", expected_tasks[0].0);
        let plan = cached.plan(&[first_selector], None, None).unwrap();
        assert!(plan.tasks[0].1.cache.is_some());
    }
}
