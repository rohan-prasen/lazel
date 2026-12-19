use std::collections::BTreeMap;
use std::env;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use glob::Pattern;

use crate::affected;
use crate::cache::{
    CapturedLogs, Fingerprint, LocalCache, TaskEnvironment, check_output, fingerprint,
};
use crate::workspace::{Task, Workspace};

mod inspect;
#[cfg_attr(unix, path = "run/unix.rs")]
#[cfg_attr(windows, path = "run/windows.rs")]
mod platform;
mod streams;

pub use inspect::DryFormat;

pub struct RunOptions<'a> {
    pub selectors: &'a [String],
    pub filter: Option<&'a str>,
    pub affected: bool,
    pub base: Option<&'a str>,
    pub head: Option<&'a str>,
    pub dry: Option<DryFormat>,
    pub graph: Option<&'a str>,
    pub concurrency: usize,
    pub no_cache: bool,
}

pub fn execute(options: RunOptions<'_>) -> Result<i32> {
    let cwd = env::current_dir().context("could not determine working directory")?;
    let workspace = Workspace::load(&cwd)?;
    let affected_selection = options
        .affected
        .then(|| affected::detect(&workspace, options.base, options.head));
    let mut plan = workspace.plan(
        options.selectors,
        options.filter,
        affected_selection.as_ref(),
    )?;
    if options.concurrency > 1 {
        plan.check_parallel_outputs(&workspace.root)?;
    }

    if let Some(format) = options.dry {
        inspect::write_dry(&workspace, &plan, affected_selection.as_ref(), format)?;
        return Ok(0);
    }
    if let Some(target) = options.graph {
        inspect::write_graph(&plan, target)?;
        return Ok(0);
    }

    let started = Instant::now();
    if plan.tasks.is_empty() {
        eprintln!("lazel: no tasks selected");
        let summary = RunSummary::new(&plan.tasks, started);
        summary.print();
        return Ok(0);
    }

    let mut summary = RunSummary::new(&plan.tasks, started);
    let _interrupt = (options.concurrency > 1)
        .then(platform::Interrupt::install)
        .transpose()?;
    let local = plan
        .tasks
        .iter()
        .any(|(_, task)| task.cache.is_some())
        .then(|| {
            LocalCache::lock(
                &workspace.root,
                (options.concurrency > 1).then_some(platform::interrupted),
            )
        })
        .transpose();
    if platform::interrupted() {
        summary.print();
        return Ok(130);
    }
    let mut cache = RunCache {
        root: &workspace.root,
        workspace_inputs: &workspace.workspace_inputs,
        local: local?,
        completed: BTreeMap::new(),
        no_cache: options.no_cache,
    };
    let mut active = BTreeMap::<usize, ActiveRecipe>::new();
    let mut failure = None;
    let mut canceled = None;
    let labeled = options.concurrency > 1;

    loop {
        if canceled.is_none()
            && (platform::interrupted()
                || active.values_mut().any(|recipe| recipe.child.interrupted()))
        {
            canceled = Some(Instant::now());
            for recipe in active.values_mut() {
                recipe.child.terminate(false);
            }
        }
        if canceled.is_some_and(|start| start.elapsed() >= Duration::from_millis(250)) {
            for recipe in active.values_mut() {
                recipe.child.terminate(true);
            }
        }
        let mut completed = Vec::new();
        for (&index, recipe) in &mut active {
            let (name, _) = plan.tasks[index];
            if recipe.code.is_none() {
                match recipe.child.try_wait() {
                    Ok(Some(status)) => {
                        let code = report_status(name, status);
                        if code != 0 {
                            failure.get_or_insert(Ok(code));
                        }
                        recipe.code = Some(code);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        recipe.child.terminate(true);
                        recipe.child.reap();
                        recipe.code = Some(1);
                        failure.get_or_insert_with(|| {
                            Err(error).with_context(|| format!("could not wait for task '{name}'"))
                        });
                    }
                }
            }
            if recipe.code.is_some() && recipe.readers.iter().all(|reader| reader.is_finished()) {
                completed.push(index);
            }
        }
        for index in completed {
            let (name, task) = plan.tasks[index];
            let recipe = active.remove(&index).expect("completed task is active");
            let duration = recipe.started.elapsed();
            let capture = recipe.prepared.should_capture(task);
            match streams::finish(recipe.readers) {
                Err(error) => {
                    summary.record(index, TaskOutcome::Failed { code: 1 }, duration);
                    failure.get_or_insert_with(|| {
                        Err(error)
                            .with_context(|| format!("could not stream output from task '{name}'"))
                    });
                }
                Ok(logs) => {
                    if canceled.is_some() || platform::interrupted() {
                        summary.record(index, TaskOutcome::Canceled, duration);
                    } else if recipe.code == Some(0) {
                        let cache_outcome = recipe.prepared.cache_outcome(task);
                        let stored_logs = capture.then_some(logs).flatten();
                        cache.finish(name, task, recipe.prepared, stored_logs.as_ref());
                        summary.record(
                            index,
                            TaskOutcome::Passed {
                                cache: cache_outcome,
                            },
                            duration,
                        );
                        plan.complete(index);
                    } else {
                        summary.record(
                            index,
                            TaskOutcome::Failed {
                                code: recipe.code.unwrap_or(1),
                            },
                            duration,
                        );
                    }
                }
            }
        }

        if platform::interrupted() && canceled.is_none() {
            continue;
        }
        if failure.is_none()
            && canceled.is_none()
            && active.len() < options.concurrency
            && let Some(&index) = plan.ready.first()
            && (active.is_empty()
                || (!plan.tasks[index].1.interactive
                    && !active
                        .keys()
                        .any(|&running| plan.tasks[running].1.interactive)))
        {
            plan.ready.remove(&index);
            let (name, task) = plan.tasks[index];
            let task_start = Instant::now();
            let recipe = match cache.prepare(name, task, labeled) {
                Ok(Some(recipe)) => recipe,
                Ok(None) => {
                    summary.record(index, TaskOutcome::CacheHit, task_start.elapsed());
                    plan.complete(index);
                    continue;
                }
                Err(error) => {
                    summary.record(index, TaskOutcome::Failed { code: 1 }, task_start.elapsed());
                    failure = Some(Err(error));
                    continue;
                }
            };
            if platform::interrupted() {
                continue;
            }
            eprintln!("lazel: running {name}");
            if options.concurrency == 1 {
                let capture = recipe.should_capture(task);
                let cache_outcome = recipe.cache_outcome(task);
                let (status, logs) = if capture {
                    run_serial_captured(name, task, recipe.environment.as_ref())
                        .with_context(|| launch_error(name, task))?
                } else {
                    let status = Shell {
                        task,
                        environment: recipe.environment.as_ref(),
                    }
                    .command()
                    .status()
                    .with_context(|| launch_error(name, task))?;
                    (status, None)
                };
                let duration = task_start.elapsed();
                let code = report_status(name, status);
                if code != 0 {
                    summary.record(index, TaskOutcome::Failed { code }, duration);
                    summary.print();
                    return Ok(code);
                }
                cache.finish(name, task, recipe, logs.as_ref());
                summary.record(
                    index,
                    TaskOutcome::Passed {
                        cache: cache_outcome,
                    },
                    duration,
                );
                plan.complete(index);
            } else {
                match ActiveRecipe::spawn(name, task, recipe, task_start)
                    .with_context(|| launch_error(name, task))
                {
                    Ok(recipe) => {
                        active.insert(index, recipe);
                    }
                    Err(error) => {
                        summary.record(
                            index,
                            TaskOutcome::Failed { code: 1 },
                            task_start.elapsed(),
                        );
                        failure = Some(Err(error));
                    }
                }
            }
        } else if active.is_empty() {
            summary.print();
            if canceled.is_some() {
                return Ok(130);
            }
            return failure.unwrap_or(Ok(0));
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn run_serial_captured(
    name: &str,
    task: &Task,
    environment: Option<&TaskEnvironment>,
) -> Result<(ExitStatus, Option<CapturedLogs>)> {
    let mut command = Shell { task, environment }.command();
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let readers = vec![
        streams::start(name, stdout, false, false, true)?,
        streams::start(name, stderr, true, false, true)?,
    ];
    let status = child.wait()?;
    let logs = streams::finish(readers)?;
    Ok((status, logs))
}

#[derive(Clone, Copy)]
enum CacheOutcome {
    Miss,
    Bypass,
    Uncached,
}

#[derive(Clone, Copy)]
enum TaskOutcome {
    CacheHit,
    Passed { cache: CacheOutcome },
    Failed { code: i32 },
    Canceled,
    Skipped,
}

struct RunSummary<'a> {
    started: Instant,
    tasks: Vec<(&'a str, TaskOutcome, Duration)>,
}

impl<'a> RunSummary<'a> {
    fn new(tasks: &[(&'a str, &Task)], started: Instant) -> Self {
        Self {
            started,
            tasks: tasks
                .iter()
                .map(|(name, _)| (*name, TaskOutcome::Skipped, Duration::ZERO))
                .collect(),
        }
    }

    fn record(&mut self, index: usize, outcome: TaskOutcome, duration: Duration) {
        if let Some(entry) = self.tasks.get_mut(index) {
            entry.1 = outcome;
            entry.2 = duration;
        }
    }

    fn print(&self) {
        let mut passed = 0usize;
        let mut cached = 0usize;
        let mut failed = 0usize;
        let mut canceled = 0usize;
        let mut skipped = 0usize;
        for (_, outcome, _) in &self.tasks {
            match outcome {
                TaskOutcome::CacheHit => cached += 1,
                TaskOutcome::Passed { .. } => passed += 1,
                TaskOutcome::Failed { .. } => failed += 1,
                TaskOutcome::Canceled => canceled += 1,
                TaskOutcome::Skipped => skipped += 1,
            }
        }
        let total = self.tasks.len();
        eprintln!(
            "lazel: summary ({total} tasks: {passed} passed, {cached} cached, {failed} failed, {canceled} canceled, {skipped} skipped; {})",
            format_duration(self.started.elapsed())
        );
        for (name, outcome, duration) in &self.tasks {
            let status = match outcome {
                TaskOutcome::CacheHit => "cache hit".to_owned(),
                TaskOutcome::Passed {
                    cache: CacheOutcome::Miss,
                } => "passed (cache miss)".to_owned(),
                TaskOutcome::Passed {
                    cache: CacheOutcome::Bypass,
                } => "passed (cache bypass)".to_owned(),
                TaskOutcome::Passed {
                    cache: CacheOutcome::Uncached,
                } => "passed".to_owned(),
                TaskOutcome::Failed { code } => format!("failed (exit {code})"),
                TaskOutcome::Canceled => "canceled".to_owned(),
                TaskOutcome::Skipped => "skipped".to_owned(),
            };
            eprintln!("  {name}  {status}  {}", format_duration(*duration));
        }
    }
}

fn format_duration(duration: Duration) -> String {
    let millis = duration.as_millis();
    if millis < 1000 {
        format!("{millis}ms")
    } else {
        format!("{:.2}s", duration.as_secs_f64())
    }
}

struct RunCache<'a> {
    root: &'a Path,
    workspace_inputs: &'a [Pattern],
    local: Option<LocalCache<'a>>,
    completed: BTreeMap<&'a str, Fingerprint>,
    no_cache: bool,
}

struct ActiveRecipe {
    child: platform::Process,
    prepared: PreparedRecipe,
    started: Instant,
    code: Option<i32>,
    readers: Vec<streams::Reader>,
}

impl ActiveRecipe {
    fn spawn(name: &str, task: &Task, prepared: PreparedRecipe, started: Instant) -> Result<Self> {
        let capture = prepared.should_capture(task);
        let shell = Shell {
            task,
            environment: prepared.environment.as_ref(),
        };
        let (mut child, pipes) = platform::Process::spawn(&shell)?;
        let mut readers = Vec::with_capacity(2);
        let attach = (|| {
            if let Some([stdout, stderr]) = pipes {
                readers.push(streams::start(name, stdout, false, true, capture)?);
                readers.push(streams::start(name, stderr, true, true, capture)?);
            }
            Ok(())
        })();
        if let Err(error) = attach {
            child.terminate(true);
            child.reap();
            let _ = streams::finish(readers);
            return Err(error);
        }
        Ok(Self {
            child,
            prepared,
            started,
            code: None,
            readers,
        })
    }
}

#[derive(Default)]
struct PreparedRecipe {
    environment: Option<TaskEnvironment>,
    miss: Option<CacheMiss>,
}

impl PreparedRecipe {
    fn should_capture(&self, task: &Task) -> bool {
        self.miss.is_some()
            && !task.interactive
            && task
                .cache
                .as_ref()
                .is_some_and(crate::cache::CacheConfig::capture_logs)
    }

    fn cache_outcome(&self, task: &Task) -> CacheOutcome {
        if task.cache.is_none() {
            CacheOutcome::Uncached
        } else if self.miss.is_some() {
            CacheOutcome::Miss
        } else {
            CacheOutcome::Bypass
        }
    }
}

struct CacheMiss {
    key: Fingerprint,
    prerequisites: Vec<Fingerprint>,
}

impl<'a> RunCache<'a> {
    fn prepare(
        &mut self,
        name: &'a str,
        task: &Task,
        labeled: bool,
    ) -> Result<Option<PreparedRecipe>> {
        let Some((local, config)) = self.local.as_ref().zip(task.cache.as_ref()) else {
            return Ok(Some(PreparedRecipe::default()));
        };
        for output in &task.outputs {
            check_output(self.root, &task.project.join(output))?;
        }
        let environment = (!self.no_cache).then(|| config.environment());
        let miss = environment.as_ref().and_then(|environment| {
            let prerequisites = task
                .depends_on
                .iter()
                .map(|dependency| self.completed.get(dependency.as_str()).copied())
                .collect::<Option<Vec<_>>>()?;
            match fingerprint(
                self.root,
                name,
                task,
                config,
                self.workspace_inputs,
                environment,
                &prerequisites,
            ) {
                Ok(key) => Some(CacheMiss { key, prerequisites }),
                Err(error) => {
                    eprintln!("lazel: could not fingerprint {name}: {error:#}");
                    None
                }
            }
        });
        if let Some(miss) = &miss {
            if let Some((result, logs)) = local.restore(task, &task.outputs, &miss.key)? {
                eprintln!("lazel: cache hit {name}");
                if config.capture_logs()
                    && let Some(logs) = logs
                {
                    streams::replay(name, &logs, labeled)
                        .with_context(|| format!("could not replay cached output for '{name}'"))?;
                }
                self.completed.insert(name, result);
                return Ok(None);
            }
            eprintln!("lazel: cache miss {name}");
        } else {
            eprintln!("lazel: cache bypass {name}");
        }
        Ok(Some(PreparedRecipe { environment, miss }))
    }

    fn finish(
        &mut self,
        name: &'a str,
        task: &Task,
        recipe: PreparedRecipe,
        logs: Option<&CapturedLogs>,
    ) {
        let (Some(local), Some(config), Some(environment), Some(miss)) =
            (&self.local, &task.cache, recipe.environment, recipe.miss)
        else {
            return;
        };
        let result = fingerprint(
            self.root,
            name,
            task,
            config,
            self.workspace_inputs,
            &environment,
            &miss.prerequisites,
        );
        if result.is_ok_and(|after| after == miss.key) {
            let stored_logs = config.capture_logs().then_some(logs).flatten();
            match local.store(task, &task.outputs, &miss.key, stored_logs) {
                Ok(result) => {
                    self.completed.insert(name, result);
                }
                Err(error) => eprintln!("lazel: could not cache {name}: {error:#}"),
            }
        } else {
            eprintln!("lazel: cache inputs changed for {name}; result not stored");
        }
    }
}

struct Shell<'a> {
    task: &'a Task,
    environment: Option<&'a TaskEnvironment>,
}

impl Shell<'_> {
    #[cfg(windows)]
    const CMD_SWITCHES: &str = "/D /V:OFF /S /C";

    #[cfg(windows)]
    fn quoted_recipe(&self) -> String {
        // cmd /S strips the outer quotes and parses the recipe inside them.
        format!("\"{}\"", self.task.command)
    }

    fn command(&self) -> Command {
        #[cfg(unix)]
        let mut shell = Command::new("/bin/sh");
        #[cfg(unix)]
        shell.args(["-c", &self.task.command]);
        #[cfg(windows)]
        let mut shell = Command::new("cmd.exe");
        #[cfg(windows)]
        shell
            .args(Self::CMD_SWITCHES.split_ascii_whitespace())
            .raw_arg(self.quoted_recipe());

        if let Some(environment) = self.environment {
            shell.env_clear();
            shell.envs(
                environment
                    .iter()
                    .filter_map(|(name, value)| value.as_ref().map(|value| (name, value))),
            );
        }
        shell.current_dir(&self.task.dir);
        shell
    }
}

fn launch_error(name: &str, task: &Task) -> String {
    format!("could not launch task '{name}' in '{}'", task.dir.display())
}

fn report_status(name: &str, status: ExitStatus) -> i32 {
    if status.success() {
        return 0;
    }
    let code = status.code();
    #[cfg(unix)]
    let code = code.or_else(|| status.signal().map(|signal| 128 + signal));
    let code = code.unwrap_or(1);
    eprintln!("lazel: task '{name}' failed with exit code {code}");
    code
}
