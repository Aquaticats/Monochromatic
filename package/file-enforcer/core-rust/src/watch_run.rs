//! What:
//!  Run one watch round's check or write with the persistent watch cache.
//! Why:
//!  Only watch reuses copies and rule plans between rounds;
//! `check` and `write` still call `run_detailed` and read everything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runWatchDetailed(request, registry, sink, paths, cache: WatchCache): number
//! ```

/// Imports `EventSink` from `crate::event`.
use crate::event::EventSink;
/// Imports `OutputScope` from `crate::output_scope`.
use crate::output_scope::OutputScope;
/// Imports `plan_and_diff_with_cache` from `crate::run`.
use crate::run::plan_and_diff_with_cache;
/// Imports `EXIT_CLEAN`,
/// `EXIT_DRIFT`,
/// `RunMode`,
/// `RunRequest`,
/// `WatchPaths`,
/// `emit_errors`,
/// `emit_warnings`,
/// `load_rules` from `crate::run`.
use crate::run::{
    EXIT_DRIFT,
    RunMode,
    RunRequest,
    WatchPaths,
    emit_errors,
    emit_warnings,
    load_rules,
};
/// Imports `finish_check`,
/// `finish_write` from `crate::run_finish`.
use crate::run_finish::{
    finish_check,
    finish_write,
};
/// Imports `RuleRegistry` from `crate::registry`.
use crate::registry::RuleRegistry;
/// Imports `sha256_hex` from `crate::real_fs`.
use crate::real_fs::sha256_hex;
/// Imports `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::WatchCache;

/// What:
///  The digest of the config file bytes,
/// or `None` when the file cannot be read.
/// Why:
///  Rules are rebuilt when the config changes;
/// unchanged config lets the cached rule plans stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configDigest(path: string): string | undefined
/// ```
fn config_digest(path: &std::path::Path) -> Option<String> {
    match std::fs::read(path) {
        Ok(bytes) => return Some(sha256_hex(&bytes)),
        Err(_) => return None,
    }
}

/// What:
///  Run a request for a watch round using and updating the cache.
/// Why:
///  The check and write of one watch cycle share the same cache,
/// so the round after one change reads only what that change invalidated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWatchDetailed(request, registry, sink, paths, cache: WatchCache): number
/// ```
pub(crate) fn run_watch_detailed(
    request: &RunRequest,
    registry: &RuleRegistry,
    sink: &mut dyn EventSink,
    paths: &mut WatchPaths,
    cache: &mut WatchCache,
) -> i32 {
    let digest = config_digest(&request.config_path);
    let same = cache.config_path.as_deref() == Some(request.config_path.as_path())
        && cache.config_digest == digest;
    if !same {
        cache.clear_rules();
    }
    let rules = match load_rules(request, registry, sink) {
        Ok(rules) => rules,
        Err(code) => {
            cache.clear_rules();
            return code;
        }
    };
    cache.config_path = Some(request.config_path.clone());
    cache.config_digest = digest;
    let is_write = request.mode == RunMode::Write;
    let outputs = if matches!(request.mode, RunMode::Explain { .. }) {
        OutputScope::All
    } else {
        request.outputs
    };
    let (report, drifts) = match plan_and_diff_with_cache(
        &request.root,
        &rules,
        is_write,
        outputs,
        Some(cache),
    ) {
        Ok(pair) => pair,
        Err(error) => {
            emit_errors(sink, &[error]);
            return EXIT_DRIFT;
        }
    };
    let (read_files, read_directories) = report.view.read_paths();
    paths.files = read_files;
    paths.directories = read_directories;
    paths.unsettled_sources = report.view.unsettled_sources();
    emit_warnings(sink, &report);
    if !report.errors.is_empty() {
        emit_errors(sink, &report.errors);
        return EXIT_DRIFT;
    }
    match &request.mode {
        RunMode::Check {
            expected_dir,
        } => return finish_check(request, sink, &drifts, expected_dir),
        _ => return finish_write(request, sink, &report, &drifts, paths),
    }
}
