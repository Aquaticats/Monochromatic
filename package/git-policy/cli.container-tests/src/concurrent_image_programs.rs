//! Inputs and destinations of the compiled concurrent commit suite.
//! Source,
//! manifest and lock bytes travel together.
//! Only the executables and the versioned trace need to reach the runtime image.

/// Import the snapshot module's refusal type.
///
/// What:
///     `SourceSnapshotError` carries snapshot copy and cargo vendor refusals;
///     its sibling `std::io::Error` covers only the filesystem branches.
/// Why:
///     the program list is copied into the image through that snapshot module and answers this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SourceSnapshotError } from './source-snapshot-error.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// Import the snapshot entries the image's executables are copied into.
///
/// What:
///     `SnapshotEntry` is one file copied into the image with its destination path,
///     and `copy_wrapper_snapshot` copies a listed snapshot into the build context;
///     their sibling a direct copy per file would repeat the entries here.
/// Why:
///     this module declares which programs and traces reach the runtime image and copies that list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyWrapperSnapshot, type SnapshotEntry } from './source-snapshot-wrapper.ts';
/// ```
use crate::source_snapshot_wrapper::{
    SnapshotEntry,
    copy_wrapper_snapshot,
};
/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path;
///     its sibling `PathBuf` is an owned path for one that must outlive the call that made it.
/// Why:
///     the copy functions lend the source root and the build context paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root: string;
/// ```
use std::path::Path;

/// Cargo resolves the verifier,
/// wrapper and campaign utilities through path dependencies.
const SUITE_CRATE: &str = "git-policy/cli.e2e";
/// The additional lock has its own workspace even though it depends on the same wrapper.
pub(crate) const SUITE_MANIFEST: &str = "package/git-policy/cli.e2e/Cargo.toml";
/// The independent catalog is compiled into the checker and consulted before filtering.
const EXPECTED_NAMES: &str = "fixtures/concurrent-commit-suite/current-service/catalog.json";
/// Both consumers replay the committed trace from the same location.
const TRACE_SOURCE: &str = "git-policy/cli/e2e/commit-shape-trace.json";
/// The trace is available even when no checkout is mounted in the container.
pub const TRACE_PATH: &str = "/fixture/e2e/commit-shape-trace.json";
/// Keep the same directory for all programs so they can locate one another without PATH.
const INSTALLED: &str = "/fixture/e2e";
/// The executable which starts the catalog inside the container.
pub const CONSUMER: &str = "run_commit_catalog";
/// A real Git program invokes this hook through its configured hook path.
pub const HOOK_PROGRAM_FILE_NAME: &str = "commit_helper_hook_that_records_and_can_hold";
/// Hold an editor until the triggering worker closes its barrier.
pub const HOLDING_EDITOR_FILE_NAME: &str = "commit_helper_editor_that_holds_until_released";
/// Record both the beginning and completion of an edit.
pub const SCRIPTED_EDITOR_FILE_NAME: &str = "commit_helper_editor_that_marks_two_points";

/// This list drives both compilation and installation.
/// No stand-in or host program is copied.
const BINARIES: &[&str] = &[
    CONSUMER,
    HOOK_PROGRAM_FILE_NAME,
    HOLDING_EDITOR_FILE_NAME,
    SCRIPTED_EDITOR_FILE_NAME,
];

/// The command uses the same location as the final image stage.
pub fn installed_consumer() -> String {
    return format!("{INSTALLED}/{CONSUMER}");
}

/// Place one path at the corresponding package-relative location in the offline tree.
fn entry(
    package_root: &Path,
    context: &Path,
    relative: &Path,
) -> SnapshotEntry {
    return SnapshotEntry {
        from: package_root.join(relative),
        to: context.join("package").join(relative),
    };
}

/// The project is a collection of individual Cargo workspaces.
/// Copy only what the suite,
/// its path dependencies and the embedded catalog read.
pub(crate) fn copy_compiled_suite_sources(
    package_root: &Path,
    context: &Path,
) -> Result<(), SourceSnapshotError> {
    let mut extra = vec![
        entry(package_root, context, Path::new(TRACE_SOURCE)),
        entry(
            package_root,
            context,
            &Path::new(SUITE_CRATE).join(EXPECTED_NAMES),
        ),
    ];
    for directory in [
        SUITE_CRATE,
        "git-policy/cli.container-tests",
        "mutation-test/cli-cargo-mutants",
    ] {
        for item in ["Cargo.toml", "Cargo.lock", "src"] {
            extra.push(entry(
                package_root,
                context,
                &Path::new(directory).join(item),
            ));
        }
    }
    return copy_wrapper_snapshot(package_root, context, &extra);
}

/// Reuse the release build directory for dependencies shared with the wrapper.
pub(crate) fn compile_suite(lines: &mut Vec<String>) {
    lines.push(format!("WORKDIR /work/package/{SUITE_CRATE}"));
    let mut arguments = vec![
        "cargo",
        "build",
        "--offline",
        "--locked",
        "--release",
        "--target-dir",
        "../cli/target",
    ];
    for &program in BINARIES {
        arguments.push("--bin");
        arguments.push(program);
    }
    // Containerfile exec form is a JSON array. Only constant UTF-8 strings are encoded.
    let words: Vec<String> = arguments
        .iter()
        .map(|word| {
            return serde_json::to_string(word)
                .expect("a UTF-8 command word encodes as a JSON string");
        })
        .collect();
    lines.push(format!("RUN [{}]", words.join(", ")));
}

/// Copy just the built suite and trace from the compiler image.
pub(crate) fn install_suite(lines: &mut Vec<String>) {
    for &program in BINARIES {
        lines.push(format!(
            "COPY --from=compile /work/package/git-policy/cli/target/release/{program} {INSTALLED}/{program}"
        ));
    }
    lines.push(format!(
        "COPY --from=compile /work/package/{TRACE_SOURCE} {TRACE_PATH}"
    ));
}
