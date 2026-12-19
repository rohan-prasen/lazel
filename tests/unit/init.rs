use super::*;

#[test]
fn detects_each_supported_root_language_and_ignores_subdirectories() {
    let cases = [
        ("Cargo.toml", Template::Rust),
        ("package.json", Template::Js(JsPackageManager::Npm)),
        ("pyproject.toml", Template::Python(PythonRunner::Direct)),
        ("setup.py", Template::Python(PythonRunner::Direct)),
        ("requirements.txt", Template::Python(PythonRunner::Direct)),
        ("go.mod", Template::Go),
    ];

    for (marker, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(marker), "").unwrap();
        let nested = dir.path().join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("Cargo.toml"), "").unwrap();
        fs::write(nested.join("package.json"), "").unwrap();
        fs::write(nested.join("go.mod"), "").unwrap();

        assert_eq!(
            resolve_template(dir.path(), None).unwrap(),
            (expected, false)
        );
    }
}

#[test]
fn treats_multiple_python_markers_as_single_language() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("pyproject.toml"), "").unwrap();
    fs::write(dir.path().join("requirements.txt"), "").unwrap();
    fs::write(dir.path().join("setup.py"), "").unwrap();

    assert_eq!(
        resolve_template(dir.path(), None).unwrap(),
        (Template::Python(PythonRunner::Direct), false)
    );
}

#[test]
fn ignores_directories_named_like_markers() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("Cargo.toml")).unwrap();

    assert_eq!(
        resolve_template(dir.path(), None).unwrap(),
        (Template::Generic, true)
    );
}

#[test]
fn fails_on_multiple_root_languages_and_allows_override() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("Cargo.toml"), "").unwrap();
    fs::write(dir.path().join("package.json"), "").unwrap();
    fs::write(dir.path().join("pnpm-lock.yaml"), "").unwrap();

    let error = resolve_template(dir.path(), None).unwrap_err().to_string();
    assert!(error.contains("rust, js"), "{error}");
    assert!(error.contains("--lang"), "{error}");

    assert_eq!(
        resolve_template(dir.path(), Some(InitLanguage::Js)).unwrap(),
        (Template::Js(JsPackageManager::Pnpm), false)
    );
    assert_eq!(
        resolve_template(dir.path(), Some(InitLanguage::Generic)).unwrap(),
        (Template::Generic, false)
    );
}

#[test]
fn falls_back_to_generic_when_no_marker_is_present() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        resolve_template(dir.path(), None).unwrap(),
        (Template::Generic, true)
    );
}

#[test]
fn detects_js_lockfile_precedence() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("package.json"), "{}").unwrap();
    assert_eq!(detect_js_manager(dir.path()), JsPackageManager::Npm);

    fs::write(dir.path().join("bun.lockb"), "").unwrap();
    assert_eq!(
        detect_js_manager(dir.path()),
        JsPackageManager::Bun("bun.lockb")
    );

    fs::write(dir.path().join("bun.lock"), "").unwrap();
    assert_eq!(
        detect_js_manager(dir.path()),
        JsPackageManager::Bun("bun.lock")
    );

    fs::write(dir.path().join("yarn.lock"), "").unwrap();
    assert_eq!(detect_js_manager(dir.path()), JsPackageManager::Yarn);

    fs::write(dir.path().join("pnpm-lock.yaml"), "").unwrap();
    assert_eq!(detect_js_manager(dir.path()), JsPackageManager::Pnpm);
}

#[test]
fn detects_python_lockfile_precedence() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("pyproject.toml"), "").unwrap();
    assert_eq!(detect_python_runner(dir.path()), PythonRunner::Direct);

    fs::write(dir.path().join("poetry.lock"), "").unwrap();
    assert_eq!(detect_python_runner(dir.path()), PythonRunner::Poetry);

    fs::write(dir.path().join("uv.lock"), "").unwrap();
    assert_eq!(detect_python_runner(dir.path()), PythonRunner::Uv);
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
        let rendered = render_config("demo_app", template);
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
