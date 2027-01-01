//! What:
//!  The linter the executable gives `markdown/autofix`:
//!  `monochromatic-lint`,
//!  linked into the executable and run in-process once per candidate,
//!  on a guarded thread with a quiet window.
//! Why:
//!  The owner's rule is that the wrapper embeds the repository's own tools
//!  and starts other programs as rarely as possible.
//!  The linter's library entry `monochromatic_lint::run_embedded::fix_source` is the executable's
//!  `--config --stdin --stdin-filename --fix` run without the program start
//!  (`package/linter/monochromatic-lint/src/run_embedded.rs`),
//!  so there is no program to find on a search path,
//!  no configuration file to write and no stream contract to parse.
//!  The engine in `markdown_linter_engine.rs` holds the guarded runs,
//!  the parallel batch and the configuration cache.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const run = embeddedLinter().lint({ topLevel, options, path, source });
//! ```

/// Import the engine behind the guarded runs and what one run returns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_engine::LinterEngine;
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::LintRun;
/// Import the interface this linter provides.
use crate::running_every_check_in_order::fixing_markdown_in_process::policy_markdown::{
    LintRequest,
    MarkdownLinter,
};
/// Import the linked linter entry.
use monochromatic_lint::run_embedded::{
    EmbeddedFailure,
    EmbeddedRequest,
    EmbeddedRun,
    fix_source,
};
/// When a long run prints its notices.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// The sink of notices.
use std::io::Write;
/// `Duration` is a span of time.
use std::time::Duration;

/// What:
///  How long the linter of one candidate may show no sign of work before the wrapper stops waiting for it.
/// Why:
///   A linter that works is waited for however long it takes (owner,
/// 2026-11-03:
/// "Stop only on no progress";
/// pick 9 of `doc/planning/cli-git-shipped-limits-audit.md`,
/// the coordinator's under the owner's delegation and open to the owner's veto),
/// and one that shows nothing is a hang.
///  Citation:
/// none,
/// and **unmeasured as a quiet window**.
/// Measured on the host with the former child process,
/// one run takes about 11 milliseconds warm and 227 cold,
/// and the host has run at load averages of 40 to 90;
/// those are whole times,
/// and a whole time is an upper bound of a quiet gap,
/// not the gap.
/// The longest quiet gap of every run is now kept in the ledger
///  (`quiet_ledger.rs`) and the number waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINT_QUIET_WINDOW_MS = 60_000;
/// ```
pub const LINT_QUIET_WINDOW: Duration = Duration::from_secs(60);

/// What:
///  The signature of what fixes one source:
///  the linter library's entry in production,
///  a planted function in the controls of the guard.
/// Why:
///  A plain function pointer is `Send`,
/// so it moves onto the guarded thread without capturing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixFunction = (request: EmbeddedRequest) => EmbeddedRun; // throws EmbeddedFailure
/// ```
pub type FixFunction = fn(&EmbeddedRequest<'_>) -> Result<EmbeddedRun, EmbeddedFailure>;

/// What:
///  The linter of one invocation:
///  its guarded engine and the options its interface exposes.
/// Why:
///   The window and the function are fields of the engine so the controls can plant a stalled or panicking fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EmbeddedLinter implements MarkdownLinter { constructor(fix, window, cadence, notices) {} }
/// ```
pub struct EmbeddedLinter {
    /// The guarded runs and parallel batch.
    engine: LinterEngine,
}

/// What:
///  The linter of the running executable:
///  the linked linter,
/// `LINT_QUIET_WINDOW`,
/// and notices on standard error.
/// Why:
///   Checks built before an environment is known get one too;
///  making it touches nothing,
///  and a command with no Markdown candidate never runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const embeddedLinter = () => new EmbeddedLinter(fixSource, LINT_QUIET_WINDOW, cadenceFromEnvironment(), stderr);
/// ```
pub fn embedded_linter() -> EmbeddedLinter {
    return EmbeddedLinter {
        engine: LinterEngine::new(
            fix_source,
            LINT_QUIET_WINDOW,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LINT_CEILING,
            Cadence::from_environment(
                crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
            ),
            Some(Box::new(std::io::stderr())),
        ),
    };
}

/// What:
///  A linter over `fix` with this quiet window.
/// Why:
///   Controls plant a fix that panics or never returns,
/// with a short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const embeddedLinterWith = (fix, window) => new EmbeddedLinter(fix, window, cadenceFromEnvironment(), stderr);
/// ```
pub fn embedded_linter_with(
    fix: FixFunction,
    window: Duration,
) -> EmbeddedLinter {
    return EmbeddedLinter {
        engine: LinterEngine::new(
            fix,
            window,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LINT_CEILING,
            Cadence::from_environment(
                crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
            ),
            Some(Box::new(std::io::stderr())),
        ),
    };
}

/// What:
///  `impl MarkdownLinter for EmbeddedLinter` runs the linked linter for each request.
/// Why:
///   The engine owns the guarded run and the batch;
///  this interface forwards both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EmbeddedLinter implements MarkdownLinter {}
/// ```
impl MarkdownLinter for EmbeddedLinter {
    /// Lint one candidate in-process.
    fn lint(
        &mut self,
        request: &LintRequest<'_>,
    ) -> Result<LintRun, String> {
        return self.engine.lint(request);
    }

    /// Lint a batch of candidates,
    ///  in parallel when the host allows it.
    fn lint_many(
        &mut self,
        requests: &[LintRequest<'_>],
    ) -> Vec<Result<LintRun, String>> {
        return self.engine.lint_many(requests);
    }
}

impl EmbeddedLinter {
    /// The same linter with another ceiling;
    /// controls plant a fix that keeps working with a short one.
    pub fn with_ceiling(
        mut self,
        ceiling: Duration,
    ) -> Self {
        self.engine.set_ceiling(ceiling);
        return self;
    }

    /// The same linter with another notice cadence and sink;
    ///  tests choose a short cadence and read the notices from a buffer that a thread can hold.
    pub fn with_notices(
        mut self,
        cadence: Cadence,
        notices: Option<Box<dyn Write + Send>>,
    ) -> Self {
        self.engine.set_notices(cadence, notices);
        return self;
    }

    /// The quiet window this linter uses.
    #[cfg(test)]
    pub(crate) fn window(&self) -> Duration {
        return self.engine.window();
    }
}

/// Guard,
/// reason and contract controls stay out of the release executable.
#[cfg(test)]
#[path = "markdown_linter_tests.rs"]
mod tests;
