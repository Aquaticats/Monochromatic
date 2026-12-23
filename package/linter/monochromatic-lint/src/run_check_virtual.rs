//! What:
//!  Check one virtual file under the rules its logical path resolves to,
//!  and project its findings back to the host.
//! Why:
//!  The host checker owns the plan and notes,
//!  so this half of its methods lives in a child module under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class HostChecker { project, checkVirtualMarkdown, checkVirtualRules, checkVirtual }
//! ```

/// Import the host checker this module extends.
use super::HostChecker;
/// Import the configuration outcome for virtual paths and the finding model.
use crate::config_match::FileConfiguration;
/// Import the finding model.
use crate::diagnostic::Diagnostic;
/// Import Markdown parsing,
///  typed selection and dispatch.
use crate::markdown_dispatch::check_markdown_rules;
/// Import the LFS rule context shared with the host checker.
use crate::markdown_lfs_context::LfsImageContext;
/// Import the Markdown rule selection and its reader.
use crate::markdown_rule_settings::{
    MarkdownRuleSettings,
    markdown_rule_settings,
};
/// Import the semantic line-break rule identifier.
use crate::markdown_semantic_breaks;
/// Import the parsed Markdown source.
use crate::markdown_source::MarkdownSource;
/// Import the processor seam.
use crate::processors::{
    ProcessorLanguage,
    VirtualSource,
};
/// Import the shell rules over one extracted workflow step.
use crate::run_check_shell::shell_findings;
/// Import the processing-failure construction helpers.
use crate::run_failure::{
    host_span,
    processing_failure,
    processor_failure,
};
/// Import the logical path computation and language tags.
use crate::run_paths::{
    Language,
    logical_path,
};
/// Import the Rust rule selection and its reader.
use crate::rust_rule_settings::{
    RustRuleSettings,
    rust_rule_settings,
};
/// Import the JSONC value that carries a virtual file's resolved rules.
use monochromatic_jsonc_edit::JsoncValue;
/// Import owned native paths for virtual logical names.
use std::path::PathBuf;

/// What:
///  Project and check one virtual file for the host checker.
/// Why:
///  Findings and failures of embedded sources must reach the host in its own coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class HostChecker { project, checkVirtualMarkdown, checkVirtualRules, checkVirtual }
/// ```
impl HostChecker<'_> {
    /// What:
    ///  Map one virtual Markdown finding to the host,
    ///  keeping it when only its fix cannot be mapped.
    /// Why:
    ///  A fix the processor refuses to project is unavailable,
    ///  not a reason to hide the finding;
    /// a finding whose position cannot be mapped at all is a processing failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private project(input, finding, source, findings): void
    /// ```
    fn project(
        &mut self,
        input: &VirtualSource,
        mut finding: Diagnostic,
        source: &str,
        findings: &mut Vec<Diagnostic>,
    ) {
        // A listing quotes source word for word: the rule's subject is this document's own prose,
        //  so a fenced listing reports no finding of it and loses nothing to a fix.
        if input.is_inside_fence() && finding.code == markdown_semantic_breaks::ID {
            return;
        }
        // A listing quotes source word for word; its other findings are reported and never rewritten.
        if input.is_inside_fence() && finding.fix.is_some() {
            finding.fix = None;
        }
        let mut without_fix: Option<Diagnostic> = None;
        if finding.fix.is_some() {
            let mut copy: Diagnostic = finding.clone();
            copy.fix = None;
            without_fix = Some(copy);
        }
        let refusal = match input.project_diagnostic(finding) {
            Ok(Some(mapped)) => {
                findings.push(mapped);
                return;
            }
            Ok(None) => return,
            Err(error) => error,
        };
        let Some(retry): Option<Diagnostic> = without_fix else {
            findings.push(processor_failure(self.plan.language, source, &refusal));
            return;
        };
        match input.project_diagnostic(retry) {
            Ok(Some(mapped)) => {
                self.notes.push(format!(
                    "{}: reported {} without its fix: {}",
                    input.filename(),
                    mapped.code,
                    refusal.message
                ));
                findings.push(mapped);
            }
            Ok(None) => {}
            Err(error) => findings.push(processor_failure(self.plan.language, source, &error)),
        }
    }

    /// What:
    ///  Check one virtual Markdown file (a rustdoc comment) under its own resolved rules.
    /// Why:
    ///  Rustdoc is Markdown,
    ///  never MDX;
    ///  its unlabeled fences are doc tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private checkVirtualMarkdown(input, rules, source, findings): void
    /// ```
    fn check_virtual_markdown(
        &mut self,
        input: &VirtualSource,
        settings: &MarkdownRuleSettings,
        source: &str,
        findings: &mut Vec<Diagnostic>,
    ) {
        let document: MarkdownSource = match MarkdownSource::new(
            String::from(input.filename()),
            String::from(input.source()),
            false,
        ) {
            // The host's own prefix is part of every line the fix writes, so the rule is told its width.
            Ok(parsed) => parsed.with_host_prefix_chars(input.host_prefix_chars()),
            Err(error) => {
                let failure: Diagnostic = processing_failure(
                    input.filename(),
                    host_span(Language::Markdown, input.source(), error.offset),
                    error.message,
                );
                self.project(input, failure, source, findings);
                return;
            }
        };
        let lfs: Option<LfsImageContext> = self.lfs_context(&document, settings, source, findings);
        let virtual_findings: Vec<Diagnostic> =
            check_markdown_rules(&document, settings, input.is_rustdoc(), lfs.as_ref());
        for finding in virtual_findings {
            self.project(input, finding, source, findings);
        }
    }

    /// What:
    ///  Check one virtual file under the rules its logical path resolves to.
    /// Why:
    ///  `**/*.rs` reaches fenced Rust and `**/*.md` reaches rustdoc unless a block's `ignores` says otherwise;
    ///  an unconfigured or ignored virtual path is simply not checked.
    /// `Err` carries the reason the virtual file's rules could not be determined.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private checkVirtualRules(input, source, findings): void // throws when rules cannot be resolved
    /// ```
    fn check_virtual_rules(
        &mut self,
        input: &VirtualSource,
        source: &str,
        findings: &mut Vec<Diagnostic>,
    ) -> Result<(), String> {
        let Some(suffix): Option<&str> = input.filename().strip_prefix(self.plan.display.as_str())
        else {
            return Err(String::from("its name is not under its host file's name"));
        };
        let logical: PathBuf = logical_path(&self.plan.relative, suffix);
        let rules: JsoncValue = match self.plan.config.resolve(&logical) {
            Ok(FileConfiguration::Configured {
                rules,
            }) => rules,
            Ok(FileConfiguration::Ignored) | Ok(FileConfiguration::Unconfigured) => return Ok(()),
            Err(error) => return Err(error.to_string()),
        };
        if input.language() == ProcessorLanguage::Shell {
            // A workflow step's findings are in the step's coordinates; the processor maps them to the workflow.
            for finding in shell_findings(input, &rules)? {
                self.project(input, finding, source, findings);
            }
            return Ok(());
        }
        if input.language() == ProcessorLanguage::Rust {
            let settings: RustRuleSettings = match rust_rule_settings(&rules) {
                Ok(typed) => typed,
                Err(error) => return Err(error.to_string()),
            };
            match input.check_rust(settings) {
                Ok(found) => findings.extend(found),
                Err(error) => findings.push(processor_failure(self.plan.language, source, &error)),
            }
            return Ok(());
        }
        let settings: MarkdownRuleSettings = match markdown_rule_settings(&rules) {
            Ok(typed) => typed,
            Err(error) => return Err(error.to_string()),
        };
        self.check_virtual_markdown(input, &settings, source, findings);
        return Ok(());
    }

    /// What:
    ///  Check one virtual file,
    ///  turning an unresolvable rule selection into a processing failure.
    /// Why:
    ///  A virtual file whose rules cannot be determined was not checked,
    ///  and the run must say so.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private checkVirtual(input, source, findings): void
    /// ```
    pub(super) fn check_virtual(
        &mut self,
        input: &VirtualSource,
        source: &str,
        findings: &mut Vec<Diagnostic>,
    ) {
        if let Err(message) = self.check_virtual_rules(input, source, findings) {
            findings.push(processing_failure(
                self.plan.display.as_str(),
                host_span(self.plan.language, source, 0),
                format!("Cannot resolve rules for {}: {message}", input.filename()),
            ));
        }
    }
}
