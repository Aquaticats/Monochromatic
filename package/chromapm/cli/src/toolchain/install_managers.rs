//! What:
//! Install pinned packages via pnpm,
//! uv and Go.
//! The uv route can also install a verified wheel.
//! Why:
//! Each manager receives the version selected by the lock.
//! Every route reads its tool back after the manager reported success,
//! because an exit status is not evidence that a tool is there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-managers.ts
//! export function installPnpm(ctx: Context, tool: LockedTool): void
//! export function installUv(ctx: Context, tool: LockedTool): void
//! export function installGoInstall(ctx: Context, tool: LockedTool): void
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map the child environment is carried in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports the answer of an installer that could only build.
use super::compiling_on_this_computer::would_compile;
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::install_support`.
use super::install_support::{
    artifact_for_host,
    download_verified,
    failed_step,
    run_checked,
};
/// Imports `go_bin_dir_of` from `super::layout`.
use super::layout::go_bin_dir_of;
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports what this module uses from `super::observe`.
use super::observe::{
    observe_tool,
    package_name,
    satisfies_lock,
};
/// Imports the request a program is started with and the answer it gives.
use super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports the folder that refuses compilers,
/// the environment that puts it first on `PATH`,
/// and the reader of the refusal lines in `uv`'s error output.
use super::the_folder_that_refuses_compilers::{
    refused_compiler_lines,
    the_environment_that_refuses_compilers,
    the_folder_that_refuses_compilers,
};

/// The directories added to the search for the prerequisite tool (`pnpm`,
/// `uv`,
/// `go`):
/// the scope's bin directory.
fn extra_dirs(ctx: &Context) -> Vec<PathBuf> {
    return vec![ctx.scope.toolchain_bin_dir.clone()];
}

/// The path of a prerequisite tool's program,
/// or an error saying which stage must run first.
fn prerequisite(
    ctx: &Context,
    tool_id: &str,
) -> Result<PathBuf, ToolchainError> {
    // What:
    // the manager's own program, or the failure of a `rustup` question this command ended,
    // which no manager's row asks because none of them is a `rustup-toolchain` row.
    // Why:
    // `?` keeps that failure travelling,
    // and the absent arm below stays the one that says which stage has to run first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = findBinOf(ctx, toolId, toolId, extraDirs(ctx));  // throws the deadline failure
    // if (found === undefined) throw failure(`${toolId} is not installed in the toolchain; ...`);
    // ```
    return match ctx.find_bin_of(tool_id, tool_id, &extra_dirs(ctx))? {
        Some(found) => Ok(found),
        None => Err(ToolchainError::failure(format!(
            "{tool_id} is not installed in the toolchain; the {tool_id} stage must run first"
        ))),
    };
}

/// What:
/// What a read-back saw,
/// in the words every route's failure text uses:
/// `absent`,
/// or `listed at version <version>`.
/// Why:
/// Each of the three manager routes fails the install on the same two observations,
/// so the phrase that names them has one spelling.
fn observed_state(observed: Option<&str>) -> String {
    return match observed {
        Some(version) => format!("listed at version {version}"),
        None => "absent".to_string(),
    };
}

/// What:
/// `pnpm add --global [--allow-build <package>]... <package>@<locked version>`,
/// then the same `pnpm list --global` reading that `list` uses.
/// Why:
/// `pnpm add --global` exits 0 when the links it wrote cannot be read back
/// (a home spelled through a symbolic link wrote dangling ones),
/// so the exit status alone would report an unreadable package as installed.
/// A package that is still absent,
/// or listed at another version,
/// fails the install with the package and what was observed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installPnpm(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_pnpm(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let pnpm: PathBuf = prerequisite(ctx, "pnpm")?;
    let mut args: Vec<String> = vec!["add".to_string(), "--global".to_string()];
    for allowed in tool
        .declaration
        .options
        .allow_builds
        .clone()
        .unwrap_or_default()
    {
        args.push("--allow-build".to_string());
        args.push(allowed);
    }
    args.push(format!("{}@{}", package_name(tool), tool.version));
    let request: RunRequest = RunRequest {
        command: pnpm.to_string_lossy().to_string(),
        args,
        env: Some(ctx.pnpm_env()),
        cwd: None,
        // `pnpm add --global` downloads and builds, so it is waited for however long it needs;
        // only the two read-only `rustup` questions carry a deadline.
        deadline: None,
    };
    run_checked(ctx, &request, "pnpm add --global", &tool.declaration.id)?;
    let package: String = package_name(tool);
    // What:
    // the read-back's own answer, or the failure of a `rustup` question this command ended.
    // Why:
    // The read-back exists to prove the install landed where the manager's own listing can see it,
    // and a question nobody answered proves nothing either way:
    // it travels out as the failure it is rather than as "the listing does not name it".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = observeTool(ctx, tool);  // throws the deadline failure
    // ```
    let observed: Option<String> = observe_tool(ctx, tool)?;
    if let Some(version) = observed.as_deref()
        && satisfies_lock(tool, version)
    {
        return Ok(());
    }
    return Err(ToolchainError::failure(format!(
        "pnpm add --global exited 0 for {package}@{} (tool {}), but pnpm list --global then reports {package} {}; \
         pnpm wrote the package where its own listing cannot read it (a link that resolves nowhere, for one). \
         Check that the `node_modules/{package}` link in the group directory under pnpm's global home resolves \
         (`pnpm root --global` names the current group's `node_modules`), then run the install again",
        tool.version,
        tool.declaration.id,
        observed_state(observed.as_deref())
    )));
}

/// What:
/// `uv tool install --force` of a verified wheel (when the plan marks the tool a wheel bootstrap) or of
///           `<package>==<locked version>`,
/// with the folder that refuses compilers first on `PATH` and named in the compiler variables unless this run may
/// compile,
/// and then the same `uv tool list` reading that `list` uses.
/// Why:
/// Verify the digest of a pinned wheel before giving it to uv.
/// The exit status alone is not evidence that a tool is there:
/// `pnpm add --global` reported eleven npm tools installed that the next listing read as absent
/// (`doc/troubleshooting/pnpm-symlinked-store-path.md`),
/// so the route that reads a tool back is the one that fails at `install` instead of at the next `list`,
/// and `uv` gets the same read for the same reason.
/// A plain Python package may build from its source distribution,
/// while a build that reaches a compiler fails on a stand-in that prints the compiler's name,
/// so the tool stays behind instead of compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installUv(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_uv(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let uv: PathBuf = prerequisite(ctx, "uv")?;
    let uv_text: String = uv.to_string_lossy().to_string();
    let what_to_install: String = if tool.declaration.options.is_wheel() {
        let artifact = artifact_for_host(ctx.scope, ctx.tools, tool, &ctx.host.platform)?;
        let file_name: String = super::install_archive::safe_file_name(&artifact.url);
        let wheel_path: PathBuf = ctx.scope.toolchain_root.join("downloads").join(file_name);
        download_verified(ctx, &artifact.url, &wheel_path, &artifact.sha256)?;
        wheel_path.to_string_lossy().to_string()
    } else {
        format!("{}=={}", package_name(tool), tool.version)
    };
    // What: the arguments as a growable list, with no `--no-build` because uv may build a plain Python package.
    // Why: `--no-build` refused more than compiling, holding back a tool whose dependency is plain Python with no wheel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['tool', 'install', '--force', whatToInstall];
    // ```
    let may_compile: bool = ctx.scope.compile_on_this_computer;
    let args: Vec<&str> = vec!["tool", "install", "--force", &what_to_install];
    // What: the environment `uv` runs with, with the compiler refusal folder unless this run may compile.
    // Why: uv's isolated build environment inherits this process's PATH and the variables build tools read,
    //  so plain Python builds while every compiler a build might start fails with a line naming it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = mayCompile ? ctx.pathEnv() : theEnvironmentThatRefusesCompilers(ctx.pathEnv(), theFolderThatRefusesCompilers(ctx.scope.stateDir));
    // ```
    let mut env: BTreeMap<String, String> = ctx.path_env();
    if !may_compile {
        let folder: std::path::PathBuf =
            the_folder_that_refuses_compilers(&ctx.scope.state_dir)?;
        env = the_environment_that_refuses_compilers(env, &folder);
    }
    let request: RunRequest = RunRequest::new(&uv_text, &args).with_env(env);
    let outcome: RunOutcome = ctx.run(&request);
    if !outcome.succeeded() {
        let refused: Vec<String> = refused_compiler_lines(&outcome.stderr);
        if !may_compile && !refused.is_empty() {
            // What: the stand-in's line naming the refused compiler first, then what uv was doing.
            // Why: the stay-behind sentence carries its first line after the colon, so that line names the compiler
            //  a person has to answer for, and the rest follows for a reader who wants uv's side.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const why = [...refused, 'uv would have had to build it, or a package it depends on, from source, and no compiler was started'];
            // ```
            let mut why: Vec<String> = refused;
            why.push(
                "uv would have had to build it, or a package it depends on, from source, and no compiler was started"
                    .to_string(),
            );
            return Err(would_compile(why));
        }
        return Err(failed_step(
            "uv tool install",
            &tool.declaration.id,
            &outcome,
        ));
    }
    return read_back_installed_uv_tool(ctx, tool);
}

/// What:
/// Reads the tool back with `uv tool list` after `uv tool install` exited 0,
/// and fails the install when the package is absent or listed at another version.
/// Why:
/// The listing is the same one `list` reads,
/// so a tool `uv` wrote where its own listing cannot read it fails here,
/// naming the package,
/// the version the lock pins,
/// what the listing said and the directory to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBackInstalledUvTool(ctx: Context, tool: LockedTool): void  // throws
/// ```
fn read_back_installed_uv_tool(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let package: String = package_name(tool);
    // What:
    // the read-back's own answer, or the failure of a `rustup` question this command ended.
    // Why:
    // The read-back exists to prove the install landed where the manager's own listing can see it,
    // and a question nobody answered proves nothing either way:
    // it travels out as the failure it is rather than as "the listing does not name it".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = observeTool(ctx, tool);  // throws the deadline failure
    // ```
    let observed: Option<String> = observe_tool(ctx, tool)?;
    if let Some(version) = observed.as_deref()
        && satisfies_lock(tool, version)
    {
        return Ok(());
    }
    return Err(ToolchainError::failure(format!(
        "`uv tool install` exited 0 for {package} {} (tool {}), but `uv tool list` then reports {package} {}; \
         uv left nothing its own listing can read. Check that the tool's directory, which `uv tool dir` names, resolves \
         and that `uv tool list` names {package}, then run the install again",
        tool.version,
        tool.declaration.id,
        observed_state(observed.as_deref())
    )));
}

/// What:
/// `go install <module>@v<locked version>` with `GOBIN` set to the tool's `bin` directory under the version's install
/// directory,
/// and then the executables that directory holds.
/// Why:
/// `go` writes no record of an install and no manager lists a Go tool,
/// so the exit status alone would report a tool whose binaries are missing as installed;
/// the read-back is the same observation `list` reads,
/// so such a tool fails at `install` instead of at the next `list`.
pub fn install_go_install(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    // What: an early return before the version's directory is made.
    // Why: `go install` compiles whatever it installs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!ctx.scope.compileOnThisComputer) throw wouldCompile([...]);
    // ```
    if !ctx.scope.compile_on_this_computer {
        return Err(would_compile(vec![
            "the go-install route builds every tool from source, and no compiler was started"
                .to_string(),
        ]));
    }
    let go: PathBuf = prerequisite(ctx, "go")?;
    let gobin: PathBuf = go_bin_dir_of(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?;
    if let Err(error) = fs::create_dir_all(&gobin) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            gobin.display()
        )));
    }
    let module_version: String = if tool.version.starts_with('v') {
        tool.version.clone()
    } else {
        format!("v{}", tool.version)
    };
    let target: String = format!("{}@{module_version}", package_name(tool));
    let mut env = ctx.path_env();
    env.insert("GOBIN".to_string(), gobin.to_string_lossy().to_string());
    let request: RunRequest = RunRequest {
        command: go.to_string_lossy().to_string(),
        args: vec!["install".to_string(), target],
        env: Some(env),
        cwd: None,
        // `go install` downloads and builds, so it is waited for however long it needs;
        // only the two read-only `rustup` questions carry a deadline.
        deadline: None,
    };
    run_checked(ctx, &request, "go install", &tool.declaration.id)?;
    return read_back_installed_go_tool(ctx, tool);
}

/// What:
/// Reads the tool back after `go install` exited 0,
/// and fails the install when the `bin` directory it was given as `GOBIN` does not hold the executables `go` was to
/// write there.
/// Why:
/// Those executables are all a Go install leaves behind,
/// and they are what the exposure step links,
/// so naming them is the only check that the install produced a usable tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBackInstalledGoTool(ctx: Context, tool: LockedTool): void  // throws
/// ```
fn read_back_installed_go_tool(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let package: String = package_name(tool);
    // What:
    // the read-back's own answer, or the failure of a `rustup` question this command ended.
    // Why:
    // The read-back exists to prove the install landed where the manager's own listing can see it,
    // and a question nobody answered proves nothing either way:
    // it travels out as the failure it is rather than as "the listing does not name it".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = observeTool(ctx, tool);  // throws the deadline failure
    // ```
    let observed: Option<String> = observe_tool(ctx, tool)?;
    if let Some(version) = observed.as_deref()
        && satisfies_lock(tool, version)
    {
        return Ok(());
    }
    let gobin: PathBuf = go_bin_dir_of(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?;
    let gobin_text: String = gobin.display().to_string();
    let expected: String = if tool.declaration.bins.is_empty() {
        "any executable file".to_string()
    } else {
        let mut named: Vec<String> = Vec::new();
        for name in &tool.declaration.bins {
            named.push(format!("`{name}`"));
        }
        format!("the executables it declares ({})", named.join(", "))
    };
    return Err(ToolchainError::failure(format!(
        "`go install` exited 0 for {package} at version {version} (tool {id}), but {gobin_text} then holds none of \
         {expected}, so the toolchain reads {package} {state}; a Go install writes one executable per main package into \
         the `GOBIN` this route gives it and leaves no record anywhere else, so the exposure step has nothing to link. \
         Check that {gobin_text} is a directory `go install` can write to, then run the install again",
        version = tool.version,
        id = tool.declaration.id,
        state = observed_state(observed.as_deref()),
    )));
}
