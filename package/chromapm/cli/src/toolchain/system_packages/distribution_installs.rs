//! What:
//! Installs the distribution package of a row that declares `options.systemPackage`
//! when a mutable Linux has no executable for it.
//! Why:
//! Such a row never falls back to a locked archive on a mutable Linux.
//! The install runs the package manager directly when chromapm was launched with `sudo`,
//! else through password-free `sudo`,
//! else through the desktop authorization prompt when a desktop session is present outside an agent run,
//! else prints the command to copy and stops.
//! Every command is named before it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // distribution-installs.ts
//! export function installMissingDistributionPackages(ctx: Context): [string, string][];
//! ```

/// Imports the context of one install.
use super::super::context::Context;
/// Imports the OS family a row applies to.
use super::super::layout::applies_to_family;
/// Imports the locked row and OS family enum.
use super::super::model::{
    LockedTool,
    OsFamily,
};
/// Imports the request shape a child program receives.
use super::super::runner::RunRequest;
/// Imports the system package selection of this module's parent.
use super::for_install_or_list;
/// Imports the detected distribution package manager.
use super::linux::{
    mutable_root,
    package_manager,
};
/// Imports the sudo identity of the process and the temporary root elevation.
use crate::privileges;
/// Imports the borrowed path type the package manager check reads.
use std::path::Path;

/// A request with the prefix words and the manager words.
fn request_with(
    program: &str,
    prefix: &[&str],
    suffix: &[String],
) -> RunRequest {
    let mut words: Vec<String> = Vec::new();
    for word in prefix {
        words.push((*word).to_string());
    }
    words.extend(suffix.iter().cloned());
    let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
    return RunRequest::new(program, &borrowed);
}

/// Says the command before it runs and returns what it answered.
fn run_announced(
    ctx: &Context,
    request: &RunRequest,
) -> super::super::runner::RunOutcome {
    crate::notices::report_line(&format!("chromapm install: running {}", request.line()));
    return ctx.run(request);
}

/// Whether an environment names a desktop session that can show a polkit prompt.
fn has_desktop_session(ctx: &Context) -> bool {
    return ctx.env.get("DISPLAY").is_some() || ctx.env.get("WAYLAND_DISPLAY").is_some();
}

/// Whether a control-group path is one the machine's polkit rule refuses as an agent run.
pub(super) fn cgroup_marks_agent_run(text: &str) -> bool {
    for line in text.lines() {
        let Some(path) = line.strip_prefix("0::") else {
            continue;
        };
        if path.contains("/agent.slice/")
            || path.contains("/app.slice/pi-")
            || path.ends_with("/app.slice/claude-code-bash")
            || path.contains("/app.slice/claude-code-bash/")
        {
            return true;
        }
    }
    return false;
}

/// Whether this process runs inside an agent run.
fn inside_an_agent_run(ctx: &Context) -> bool {
    if ctx
        .env
        .get("MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING")
        .is_some()
        || ctx.env.get("CLAUDECODE").is_some()
        || ctx.env.get("CLAUDE_CODE_ENTRYPOINT").is_some()
    {
        return true;
    }
    if let Some(text) = ctx.runner.cgroup_of_this_process()
        && cgroup_marks_agent_run(&text)
    {
        return true;
    }
    return false;
}

/// The command a person pastes to install the package with their own password.
fn copy_command(suffix: &[String]) -> String {
    return format!("sudo {}", suffix.join(" "));
}

/// Whether the process is already root or was launched through sudo.
fn runs_as_launched_root(ctx: &Context) -> bool {
    if privileges::sudo_caller_of(ctx.env).is_some() {
        return true;
    }
    return rustix::process::geteuid().as_raw() == 0;
}

/// One install line for every missing distribution package row.
/// No package manager or password prompt runs.
pub(super) fn missing_lines(ctx: &Context) -> Vec<(String, String)> {
    let Some(root) = ctx.runner.system_root() else {
        return Vec::new();
    };
    if ctx.host.family != Some(OsFamily::Linux) || !mutable_root(root) {
        return Vec::new();
    }
    let manager = package_manager(root);
    let mut lines: Vec<(String, String)> = Vec::new();
    for tool in ctx.tools {
        if !applies_to_family(&tool.declaration.os, Some(OsFamily::Linux)) {
            continue;
        }
        let Some(package) = tool.declaration.options.system_package.clone() else {
            continue;
        };
        let current = for_install_or_list(ctx);
        if current.system_tools.contains_key(&tool.declaration.id) {
            continue;
        }
        let way: String = match manager {
            Some(known) => {
                let args: Vec<String> = known.install_args(&package);
                let mut suffix: Vec<String> = vec![known.program().to_string()];
                suffix.extend(args);
                format!("by running: {}", copy_command(&suffix))
            }
            None => String::from("with the package manager of this system"),
        };
        lines.push((
            tool.declaration.id.clone(),
            format!(
                "install the distribution package {package} for {} {way}",
                tool.declaration.id
            ),
        ));
    }
    return lines;
}

/// What:
/// Installs the distribution package of one missing row and checks it supplies the row's commands.
/// Why:
/// One unavailable row answers its own failure sentence without stopping another row,
/// and a package that landed without the row's commands still fails the row rather than choosing an archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installOne(ctx: Context, root: string, tool: LockedTool, package: string): void  // throws string
/// ```
fn install_one(
    ctx: &Context,
    root: &Path,
    tool: &LockedTool,
    package: &str,
) -> Result<(), String> {
    let Some(manager) = package_manager(root) else {
        return Err(format!(
            "this mutable Linux has no {} under /usr/bin and no supported distribution package manager was found; install the distribution package {package}, then run install again",
            tool.declaration.bins.join(", ")
        ));
    };
    let args: Vec<String> = manager.install_args(package);
    let mut suffix: Vec<String> = vec![manager.program().to_string()];
    suffix.extend(args.iter().cloned());
    let copy: String = copy_command(&suffix);
    let installed: bool;
    if runs_as_launched_root(ctx) {
        let request: RunRequest = request_with(manager.program(), &[], &args);
        let outcome = privileges::with_launched_root(|| return run_announced(ctx, &request))?;
        if !outcome.succeeded() {
            return Err(format!(
                "the distribution package {package} could not be installed by {}: {}\ninstall it by running: {copy}",
                request.line(),
                outcome.failure_text()
            ));
        }
        installed = true;
    } else {
        let sudo_probe: RunRequest = RunRequest::new("sudo", &["--non-interactive", "true"]);
        let probe = run_announced(ctx, &sudo_probe);
        if probe.succeeded() {
            let request: RunRequest = request_with("sudo", &["--non-interactive"], &suffix);
            let outcome = run_announced(ctx, &request);
            if !outcome.succeeded() {
                return Err(format!(
                    "the distribution package {package} could not be installed by {}: {}\ninstall it by running: {copy}",
                    request.line(),
                    outcome.failure_text()
                ));
            }
            installed = true;
        } else {
            let mut prompt_failure: Option<String> = None;
            let mut prompted: bool = false;
            if !inside_an_agent_run(ctx) && has_desktop_session(ctx) {
                prompted = true;
                let request: RunRequest = request_with("pkexec", &[], &suffix);
                let outcome = run_announced(ctx, &request);
                if outcome.succeeded() {
                    installed = true;
                } else {
                    prompt_failure = Some(format!(
                        "the desktop authorization of {} failed: {}",
                        request.line(),
                        outcome.failure_text()
                    ));
                    installed = false;
                }
            } else {
                installed = false;
            }
            if !installed {
                let reason: String = match prompt_failure {
                    Some(failure) => failure,
                    None if prompted => "the desktop authorization did not run".to_string(),
                    None if inside_an_agent_run(ctx) => {
                        "the desktop authorization prompt is skipped inside an agent run".to_string()
                    }
                    None => {
                        "the desktop authorization prompt is skipped because there is no desktop session".to_string()
                    }
                };
                crate::notices::report_line(&format!(
                    "chromapm install: install the distribution package {package} by running:"
                ));
                crate::notices::report_line(&copy);
                return Err(format!(
                    "this mutable Linux has no {} and installing the distribution package {package} needs a person: {reason}; install it by running: {copy}",
                    tool.declaration.bins.join(", ")
                ));
            }
        }
    }
    if installed {
        let refreshed = for_install_or_list(ctx);
        if !refreshed.system_tools.contains_key(&tool.declaration.id) {
            return Err(format!(
                "the distribution package {package} was installed but /usr/bin does not hold {} from that package, so no archive was installed",
                tool.declaration.bins.join(", ")
            ));
        }
    }
    return Ok(());
}

/// What:
/// Ensures every applicable row with `options.systemPackage` has its package executable,
/// installing the distribution package when it is missing.
/// Why:
/// Answers one failure per row that stayed unavailable,
/// and checks every such row so one failed package never hides another;
/// the caller reports each of them and chooses no managed archive for those rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installMissingDistributionPackages(ctx: Context): [string, string][]
/// ```
pub(super) fn install_missing(ctx: &Context) -> Vec<(String, String)> {
    let Some(root) = ctx.runner.system_root() else {
        return Vec::new();
    };
    if ctx.host.family != Some(OsFamily::Linux) || !mutable_root(root) {
        return Vec::new();
    }
    let mut failures: Vec<(String, String)> = Vec::new();
    for tool in ctx.tools {
        if !applies_to_family(&tool.declaration.os, Some(OsFamily::Linux)) {
            continue;
        }
        let Some(package) = tool.declaration.options.system_package.clone() else {
            continue;
        };
        let current = for_install_or_list(ctx);
        if current.system_tools.contains_key(&tool.declaration.id) {
            continue;
        }
        if let Err(message) = install_one(ctx, root, tool, &package) {
            failures.push((tool.declaration.id.clone(), message));
        }
    }
    return failures;
}

/// The controls of the distribution package install commands and the agent-run cgroup paths.
/// `#[path]` keeps its file beside this one and named for what it holds.
#[cfg(test)]
#[path = "distribution_installs_tests.rs"]
mod distribution_installs_tests;
