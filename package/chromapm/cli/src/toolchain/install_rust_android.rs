//! What:
//! The `rustup-toolchain` route (`rustup toolchain install --no-self-update <channel>`,
//! then components and targets) and the `android-sdk` route (command-line tools from a verified zip,
//! then `android sdk install` packages).
//! Why:
//! Rustup receives the locked channel directly.
//!
//! The parts question and the adds it drives live in `the_parts_a_rust_toolchain_lacks.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-rust-android.ts
//! export function installRustToolchain(ctx: Context, tool: LockedTool): void
//! export function installRustComponents(ctx: Context, tool: LockedTool): void
//! export function installAndroidSdk(ctx: Context, tool: LockedTool): void
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports the marker file a finished copy carries last,
/// and the write of it for a copy whose archive is only part of what it holds,
/// from `super::archive_staging`.
use super::archive_staging::{
    COMPLETE_MARKER,
    write_completion_marker_without_a_digest,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `safe_file_name` from `super::install_archive`.
use super::install_archive::safe_file_name;
/// Imports what this module uses from `super::install_support`.
use super::install_support::{
    artifact_for_host,
    download_verified,
    extract_archive,
    run_checked,
};
/// Imports `tool_install_dir` from `super::layout`.
use super::layout::tool_install_dir;
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports what this module uses from `super::runner`.
use super::runner::RunRequest;

/// The account's default toolchain as the `rustupDefault` option reads and changes it.
mod the_accounts_default_toolchain;
/// The declared parts a toolchain lacks,
/// and the adds that put them there.
mod the_parts_a_rust_toolchain_lacks;
/// Re-exports the account-default option's refusal,
/// scope check,
/// reconciliation and drift reading.
pub(crate) use self::the_accounts_default_toolchain::{
    check_the_default_scope,
    reconcile_rustup_default,
    the_default_option_refusal,
    the_default_toolchain_drift,
};
/// Re-exports the two questions `install` and `list` ask of those parts.
pub use self::the_parts_a_rust_toolchain_lacks::{
    missing_rust_parts,
    reconcile_rust_parts,
};
/// Re-exports the comparison one `rustup` answer goes through,
/// and the readers of that answer,
/// which the `rustup-components` route reuses without an install behind it,
/// kept crate-internal because no caller outside the crate needs them.
pub(crate) use self::the_parts_a_rust_toolchain_lacks::{
    the_components_on_each_line,
    the_parts_a_toolchain_lacks,
    the_targets_whose_standard_library_it_holds,
};

/// `rustup toolchain install --no-self-update <package id, or the locked version>`.
pub fn install_rust_toolchain(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let channel: &str = tool.rustup_channel();
    let request: RunRequest = ctx.request(
        "rustup",
        &["toolchain", "install", "--no-self-update", channel],
    );
    run_checked(
        ctx,
        &request,
        "rustup toolchain install",
        &tool.declaration.id,
    )?;
    return Ok(());
}

/// What:
/// `rustup component add <name> --toolchain <version>` for each declared component,
/// then `rustup target add
///           <triple> --toolchain <version>` for each declared target.
/// Why:
/// The toolchain install above brings the default profile;
/// the plan names the extras.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installRustComponents(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_rust_components(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    for component in tool
        .declaration
        .options
        .rust_components
        .clone()
        .unwrap_or_default()
    {
        let request: RunRequest = ctx.request(
            "rustup",
            &[
                "component",
                "add",
                &component,
                "--toolchain",
                tool.rustup_channel(),
            ],
        );
        run_checked(
            ctx,
            &request,
            &format!("rustup component add ({component})"),
            &tool.declaration.id,
        )?;
    }
    for target in tool
        .declaration
        .options
        .rust_targets
        .clone()
        .unwrap_or_default()
    {
        let request: RunRequest = ctx.request(
            "rustup",
            &[
                "target",
                "add",
                &target,
                "--toolchain",
                tool.rustup_channel(),
            ],
        );
        run_checked(
            ctx,
            &request,
            &format!("rustup target add ({target})"),
            &tool.declaration.id,
        )?;
    }
    return Ok(());
}

/// What:
/// Installs the Android command-line tools from the locked zip into `<install dir>/cmdline-tools/<version>`,
///           runs `android sdk install <packages>` with `ANDROID_HOME` and `ANDROID_SDK_ROOT` set,
///           and writes the completion marker into the version directory last.
/// Why:
/// The zip unpacks a top-level `cmdline-tools` directory;
/// `sdkmanager` insists on finding itself at `cmdline-tools/<version>/bin`.
/// The package step is the last thing this route writes,
/// and nothing it leaves afterwards shows that step ended,
/// which is why `store prune` used to keep every copy of this route.
/// The marker says the step ended,
/// and it is written after the step rather than beside it,
/// so a process killed at any instruction of this install leaves no marked half copy.
/// A version directory that already carries a marker loses it before this install writes anything inside it:
/// the step is about to run again,
/// and a marked half-rewritten copy would read as finished to that prune.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installAndroidSdk(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_android_sdk(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let artifact = artifact_for_host(ctx.scope, ctx.tools, tool, &ctx.host.platform)?;
    let download_path: PathBuf = ctx.scope.toolchain_root.join("downloads").join(format!(
        "android-sdk-{}-{}",
        tool.version,
        safe_file_name(&artifact.url)
    ));
    download_verified(ctx, &artifact.url, &download_path, &artifact.sha256)?;
    let sdk_root: PathBuf = tool_install_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?;
    let staging: PathBuf = sdk_root.join(".cmdline-tools-staging");
    let destination: PathBuf = sdk_root.join("cmdline-tools").join(&tool.version);
    // What: the marker an earlier install of this version wrote, taken away before this install changes anything
    //  inside the version directory (TS: `fs.rmSync(marker, { force: true })`).
    // Why: the package step is about to run again, so the copy stops being finished here; a kill at any later
    //  instruction then leaves a copy no marker calls finished, which the prune keeps rather than takes for another
    //  install's job. A marker that cannot be removed fails the install, because a marked copy being rewritten is the
    //  one state this step exists to keep off the disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.rmSync(join(sdkRoot, COMPLETE_MARKER), { force: true });
    // ```
    let marker: PathBuf = sdk_root.join(COMPLETE_MARKER);
    if let Err(error) = fs::remove_file(&marker)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(ToolchainError::failure(format!(
            "cannot remove {} before reinstalling this version: {error}",
            marker.display()
        )));
    }
    // Best effort: a staging directory left by a killed run is cleared; absence is the normal case.
    let _ = fs::remove_dir_all(&staging);
    extract_archive(ctx, &download_path, &staging)?;
    if let Err(error) = fs::create_dir_all(sdk_root.join("cmdline-tools")) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            sdk_root.join("cmdline-tools").display()
        )));
    }
    let _ = fs::remove_dir_all(&destination);
    if let Err(error) = fs::rename(staging.join("cmdline-tools"), &destination) {
        return Err(ToolchainError::failure(format!(
            "the Android command-line tools archive did not hold a cmdline-tools directory to move into {}: {error}",
            destination.display()
        )));
    }
    let _ = fs::remove_dir_all(&staging);
    let android_cli: PathBuf = destination.join("bin").join("android");
    let mut args: Vec<String> = vec!["sdk".to_string(), "install".to_string()];
    args.extend(
        tool.declaration
            .options
            .android_packages
            .clone()
            .unwrap_or_default(),
    );
    let mut env = ctx.path_env();
    env.insert(
        "ANDROID_HOME".to_string(),
        sdk_root.to_string_lossy().to_string(),
    );
    env.insert(
        "ANDROID_SDK_ROOT".to_string(),
        sdk_root.to_string_lossy().to_string(),
    );
    let request: RunRequest = RunRequest {
        command: android_cli.to_string_lossy().to_string(),
        args,
        env: Some(env),
        cwd: None,
        // `android sdk install` downloads packages, so it is waited for however long it needs;
        // only the two read-only `rustup` questions carry a deadline.
        deadline: None,
    };
    run_checked(ctx, &request, "android sdk install", &tool.declaration.id)?;
    // What: the completion marker, written into the version directory now that the package step has succeeded
    //  (TS: `writeFileSync(join(sdkRoot, COMPLETE_MARKER), `${id} ${version}\n`)`).
    // Why: it is the only record this route leaves that the package step ended, and `store prune` reads it to
    //  tell a finished copy from one an install may still be writing. It records no digest: the copy holds packages
    //  fetched after the archive was verified, so the archive's SHA-256 would not describe what is on disk, and no
    //  later install publishes a copy of this route anyway.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeCompletionMarkerWithoutADigest(sdkRoot, tool.id, tool.version);
    // ```
    write_completion_marker_without_a_digest(&sdk_root, &tool.declaration.id, &tool.version)?;
    return Ok(());
}
