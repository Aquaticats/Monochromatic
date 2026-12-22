//! What:
//!  Build the normalized outcome object of one captured fuzz command case.
//! Why:
//!  Both the library replay and the CLI binary replay compare status,
//!  streams,
//!  evidence,
//!  context cleanup,
//!  invocations and Containerfiles against the same fixture shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // { status, stdout, stderr, evidence, contextEntries, invocations, containerfiles }
//! ```

use git_policy_cli_container_tests::fuzz_command_containerfile::{
    build_image_containerfile_text,
    run_image_containerfile_text,
};
use crate::fuzz_command_support::normalize::{
    EvidenceRow,
    InvocationRecord,
    NormalizeContext,
    normalize_logger_lines,
    normalize_stderr,
    normalize_stream_ending,
    normalize_text,
    read_invocations,
    walk_evidence,
};
use crate::fuzz_command_support::DisposableProject;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

#[derive(Serialize)]
struct OutcomeRecord {
    status: i64,
    stdout: String,
    stderr: String,
    evidence: Vec<EvidenceRow>,
    #[serde(rename = "contextEntries")]
    context_entries: Vec<String>,
    invocations: Vec<InvocationRecord>,
    containerfiles: Vec<String>,
}

fn campaign_directory(source: &Path) -> Option<PathBuf> {
    let verification: PathBuf = source.join("target/verification");
    let entries = fs::read_dir(verification).ok()?;
    let mut found: Option<PathBuf> = None;
    for entry_result in entries {
        let entry = entry_result.ok()?;
        if entry.file_name().to_string_lossy().starts_with("campaign-") {
            found = Some(entry.path());
        }
    }
    return found;
}

fn context_path_from_state(
    state: &Path,
    source: &Path,
) -> Option<PathBuf> {
    let text: String = fs::read_to_string(state.join("invocations.jsonl")).ok()?;
    let scratch_base: PathBuf = source.join("node_modules/.monochromatic/git-policy-fuzz");
    let prefix: String = format!("{}/git-policy-cli-fuzz-", scratch_base.to_string_lossy());
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line).ok()?;
        let args = value.get("args")?.as_array()?;
        for argument in args {
            let text_arg: &str = argument.as_str()?;
            let Some(index) = text_arg.find(prefix.as_str()) else {
                continue;
            };
            let after: &str = &text_arg[index + prefix.len()..];
            let suffix_length: usize = after.find('/').unwrap_or(after.len());
            if suffix_length == 0 {
                continue;
            }
            let end: usize = index + prefix.len() + suffix_length;
            return Some(PathBuf::from(&text_arg[index..end]));
        }
    }
    return None;
}

fn context_entries(source: &Path) -> Vec<String> {
    let scratch_base: PathBuf = source.join("node_modules/.monochromatic/git-policy-fuzz");
    let entries = match fs::read_dir(scratch_base) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        if let Ok(read_entry) = entry {
            names.push(read_entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    return names;
}

pub fn outcome_value(
    project: &DisposableProject,
    status: i64,
    stdout_raw: &str,
    stderr_raw: &str,
) -> Value {
    let evidence_path: Option<PathBuf> = campaign_directory(project.source.as_path());
    let context_path: Option<PathBuf> =
        context_path_from_state(project.state.as_path(), project.source.as_path());
    let context = NormalizeContext {
        root: project.root.clone(),
        context_path,
        evidence_path: evidence_path.clone(),
    };
    let stdout_normalized: String = normalize_stream_ending(
        normalize_logger_lines(normalize_text(stdout_raw, &context).as_str()).as_str(),
    );
    let stderr_normalized: String = normalize_stderr(stderr_raw, &context);
    let evidence: Vec<EvidenceRow> = match evidence_path.as_ref() {
        Some(directory) => walk_evidence(directory.as_path(), &context),
        None => Vec::new(),
    };
    let invocations: Vec<InvocationRecord> =
        read_invocations(project.state.as_path(), &context);
    let mut build_containerfile: bool = false;
    let mut run_containerfile: bool = false;
    for invocation in &invocations {
        if invocation.program != "podman"
            || invocation.args.first().map(String::as_str) != Some("build")
        {
            continue;
        }
        for (index, argument) in invocation.args.iter().enumerate() {
            if argument == "--tag"
                && let Some(tag) = invocation.args.get(index + 1)
            {
                build_containerfile = build_containerfile
                    || tag.starts_with("localhost/git-policy-cli-fuzz-build:");
                run_containerfile = run_containerfile
                    || tag.starts_with("localhost/git-policy-cli-fuzz-run:");
            }
        }
    }
    let mut containerfiles: Vec<String> = Vec::new();
    if build_containerfile {
        containerfiles.push(normalize_text(
            build_image_containerfile_text().as_str(),
            &context,
        ));
    }
    if run_containerfile {
        containerfiles.push(normalize_text(
            run_image_containerfile_text().as_str(),
            &context,
        ));
    }
    let outcome = OutcomeRecord {
        status,
        stdout: stdout_normalized,
        stderr: stderr_normalized,
        evidence,
        context_entries: context_entries(project.source.as_path()),
        invocations,
        containerfiles,
    };
    return serde_json::to_value(&outcome).expect("outcome serializes to JSON");
}
