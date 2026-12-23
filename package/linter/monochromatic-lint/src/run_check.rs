//! What:
//!  Check one exact snapshot of a host file:
//!  its own rules,
//!  then every embedded virtual file.
//! Why:
//!  Processors are always on.
//!  Each virtual file is matched against configuration by its own logical path,
//!  and every finding and fix is mapped back to the host before it leaves this module,
//! so the fix loop and the output only ever see host coordinates.
//!  Virtual-file checking lives in `run_check_virtual.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class HostChecker implements SourceChecker { check(source) { return [...root(source), ...virtualFiles(source)]; } }
//! ```

/// Import the finding and fix models.
/// Import Markdown parsing,
///  typed selection and dispatch.
/// Import Rust syntax dispatch,
///  the semantic engine and typed selection.
use crate::{
    diagnostic::Diagnostic,
    edits::FixError,
    fix_loop::SourceChecker,
    markdown_dispatch::check_markdown_rules,
    markdown_lfs_context::LfsImageContext,
    markdown_rule_settings::MarkdownRuleSettings,
    markdown_source::MarkdownSource,
    run_failure::{
        host_span,
        processing_failure,
    },
    run_lfs::LfsRepos,
    run_paths::Language,
    run_plan::FilePlan,
    rust_dispatch::check_syntax_rules,
    rust_file_engine::RustFileEngine,
    rust_rule_settings::RustRuleSettings,
    rust_source::RustSource,
};

/// What:
///  A per-file checking session the fix loop can call once per source snapshot.
/// Why:
///  The plan is fixed for the file;
///  only the source text changes between fix passes,
///  and virtual files are re-extracted from each new snapshot.
/// `'run` is a lifetime:
///  these borrowed values must outlive the checker,
///  which the caller guarantees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HostChecker { constructor(plan: FilePlan, lfs: LfsRepos, engine?: RustFileEngine) }
/// ```
pub struct HostChecker<'run> {
    /// Immutable facts about the file under check.
    plan: &'run FilePlan,
    /// Shared LFS repository facts for this run.
    lfs: &'run LfsRepos,
    /// The semantic engine,
    ///  present only on the thread that owns it.
    engine: Option<&'run mut RustFileEngine>,
    /// Debug explanations collected while checking,
    ///  such as a fix that could not be mapped.
    pub notes: Vec<String>,
}

/// What:
///  Construct the session and run each stage of a check.
/// Why:
///  Every stage appends host-coordinate findings to one list;
///  a stage that cannot run appends a processing failure instead of returning early with a clean-looking result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new HostChecker(plan, lfs, engine).check(source)
/// ```
impl<'run> HostChecker<'run> {
    /// Bind a plan to the run's shared state.
    pub fn new(
        plan: &'run FilePlan,
        lfs: &'run LfsRepos,
        engine: Option<&'run mut RustFileEngine>,
    ) -> HostChecker<'run> {
        return HostChecker {
            plan,
            lfs,
            engine,
            notes: Vec::<String>::new(),
        };
    }

    /// What:
    ///  Run the host's Rust rules.
    /// Why:
    ///  Syntax rules need no workspace.
    ///  When the semantic rule is selected but cannot run,
    ///  the syntax rules still report and the unavailable coverage becomes a processing failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private checkRustRoot(source, settings, findings): void
    /// ```
    fn check_rust_root(
        &mut self,
        source: &str,
        settings: &RustRuleSettings,
        findings: &mut Vec<Diagnostic>,
    ) {
        if settings.explicit_types.is_some() {
            let outcome: Result<Vec<Diagnostic>, String> = match self.engine.as_mut() {
                Some(engine) => match engine.check(
                    &self.plan.absolute,
                    String::from(source),
                    self.plan.display.clone(),
                    settings.clone(),
                ) {
                    Ok(found) => Ok(found),
                    Err(error) => Err(error.to_string()),
                },
                None => Err(String::from(
                    "rust/require-explicit-types was selected, but this file was not routed to the semantic engine.",
                )),
            };
            match outcome {
                Ok(found) => {
                    findings.extend(found);
                    return;
                }
                Err(message) => {
                    findings.push(processing_failure(
                        self.plan.display.as_str(),
                        host_span(Language::Rust, source, 0),
                        message,
                    ));
                }
            }
        }
        // `check_syntax_rules` reads only the three syntax selections and never the semantic one,
        // so the full settings pass through unchanged.
        let parsed: RustSource = RustSource::new(self.plan.display.clone(), String::from(source));
        findings.extend(check_syntax_rules(&parsed, settings));
    }

    /// What:
    ///  Prepare the LFS rule's context for a parsed document,
    ///  when that rule is selected.
    /// Why:
    ///  A repository whose facts cannot be read is a processing failure for this file;
    ///  the other Markdown rules still run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private lfsContext(document, settings, source, findings): LfsImageContext | undefined
    /// ```
    fn lfs_context(
        &self,
        document: &MarkdownSource,
        settings: &MarkdownRuleSettings,
        source: &str,
        findings: &mut Vec<Diagnostic>,
    ) -> Option<LfsImageContext> {
        let setting = settings.lfs_image_url.as_ref()?;
        match self.lfs.context_for(&self.plan.absolute, document, setting) {
            Ok(context) => return context,
            Err(error) => {
                findings.push(processing_failure(
                    self.plan.display.as_str(),
                    host_span(self.plan.language, source, 0),
                    format!("markdown/lfs-image-url could not check this file: {error}"),
                ));
                return None;
            }
        }
    }

    /// What:
    ///  Run the host's Markdown or MDX rules;
    ///  returns false when the host did not parse.
    /// Why:
    ///  A parse failure or MDX error is one processing finding;
    ///  extraction would only repeat it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private checkMarkdownRoot(source, settings, findings): boolean
    /// ```
    fn check_markdown_root(
        &mut self,
        source: &str,
        settings: &MarkdownRuleSettings,
        findings: &mut Vec<Diagnostic>,
    ) -> bool {
        let mdx: bool = self.plan.language == Language::Mdx;
        let document: MarkdownSource =
            match MarkdownSource::new(self.plan.display.clone(), String::from(source), mdx) {
                Ok(parsed) => parsed,
                Err(error) => {
                    findings.push(processing_failure(
                        self.plan.display.as_str(),
                        host_span(self.plan.language, source, error.offset),
                        error.message,
                    ));
                    return false;
                }
            };
        let lfs: Option<LfsImageContext> = self.lfs_context(&document, settings, source, findings);
        findings.extend(check_markdown_rules(
            &document,
            settings,
            false,
            lfs.as_ref(),
        ));
        return true;
    }

}

/// Virtual-file checking:
///  draft projection and per-language rule dispatch.
#[path = "run_check_virtual.rs"]
mod virtual_files;

/// The snapshot check:
///  host rules,
///  then every virtual file,
///  then the host's directives.
#[path = "run_check_snapshot.rs"]
mod snapshot;

/// What:
///  The fix loop's view of a host file.
/// Why:
///  The loop's interface allows a checker to refuse;
///  this checker reports refusals as findings instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// check(source: string): Diagnostic[]
/// ```
impl SourceChecker for HostChecker<'_> {
    /// Wrap the infallible snapshot check in the loop's result type.
    fn check(
        &mut self,
        source: &str,
    ) -> Result<Vec<Diagnostic>, FixError> {
        let mut findings: Vec<Diagnostic> = self.check_snapshot(source);
        // A fix outside this run's scope is withheld; its finding is still reported.
        for finding in &mut findings {
            let Some(fix) = &finding.fix else {
                continue;
            };
            if !self.plan.fix_scope.allows(fix.class) {
                finding.fix = None;
            }
        }
        return Ok(findings);
    }
}

/// Host and virtual checking controls stay outside release artifacts.
#[cfg(test)]
#[path = "run_check_tests.rs"]
mod tests;

/// Cost controls count the work a check or fix repeats per finding.
#[cfg(test)]
#[path = "run_check_cost_tests.rs"]
mod cost_tests;
