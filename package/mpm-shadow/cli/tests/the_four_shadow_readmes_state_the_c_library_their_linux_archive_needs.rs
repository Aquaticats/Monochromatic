//! What:
//! The check that each of the four shadow tools' READMEs states the C library its Linux release archive needs,
//! and that the sentence still agrees with the release workflow and the decision it cites.
//! Why:
//! The four tools' build jobs take `ubuntu-24.04` for `x86_64-unknown-linux-gnu` and `ubuntu-24.04-arm` for
//! `aarch64-unknown-linux-gnu`,
//! so every Linux archive they release is linked against glibc 2.39 and no archive of them runs on a `musl` machine.
//! A person choosing one of the four tools needs that before installing,
//! and four sentences written once drift apart:
//! one README loses its floor,
//! one names a floor another release raised,
//! or a build job gains a `musl` target that makes "no archive of it runs on a `musl` machine" false.
//! This file reads the four READMEs at run time from paths built on `CARGO_MANIFEST_DIR`,
//! never with `include_str!`,
//! because three of them live outside this crate and an `include_str!` of a file outside the crate would make
//! `cargo test` of the unpacked crate fail to compile
//! (`src/shadow_identity_tests.rs`,
//! `every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships`).
//! The workflow and the decision page are read the same way,
//! so the sentence is held against the two files that decide it and not only against itself.
//! A path that is not there is skipped rather than failed:
//! the packaged crate carries this README and none of the other three,
//! nor the workflow and the decision page,
//! and a control of the crate cannot fail on files the crate does not ship.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const floor = 'glibc 2.39'
//! for (const readme of theReadmes()) expect(readText(readme)).toContain(floor)
//! for (const job of THE_FOUR_BUILD_JOBS) {
//!   const block = matrixBlock(workflow, job)
//!   expect(block).toContain('ubuntu-24.04'); expect(block).not.toContain('-musl')
//! }
//! ```

/// Imports the file-system module that reads a file's text and asks whether a path exists.
use std::fs;
/// Imports the owned path type,
/// which every path below is built as.
use std::path::PathBuf;

/// What:
/// The sentence every one of the four READMEs carries,
/// as the clauses a check can name.
/// Why:
/// The four statements are one statement,
/// and a clause is what a failure names so a reader knows which half of the sentence a document lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLAUSES = ['starts on a host with glibc 2.39 or newer', 'no archive of it runs on a `musl` machine']
/// ```
const THE_CLAUSES: [&str; 2] = [
    "starts on a host with glibc 2.39 or newer",
    "no archive of it runs on a `musl` machine",
];

/// What:
/// The floor the four statements name,
/// and the record they cite beside it.
/// Why:
/// A statement without its record is a figure nobody can check,
/// and the READMEs cite their records by the repository-relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FLOOR = 'glibc 2.39'; const THE_RECORD = 'doc/decision/container-base-distro.md'
/// ```
const THE_FLOOR: &str = "glibc 2.39";
const THE_RECORD: &str = "doc/decision/container-base-distro.md";

/// What:
/// The four build jobs of the release workflow whose runners set these archives' floor.
/// Why:
/// The four matrices are what makes the sentence true,
/// so a job renamed or a runner moved is a state this control has to report rather than pass by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOUR_BUILD_JOBS = ['ss-build-binary', 'ms-build-binary', 'ps-build-binary', 'cgs-build-binary']
/// ```
const THE_FOUR_BUILD_JOBS: [&str; 4] = [
    "ss-build-binary",
    "ms-build-binary",
    "ps-build-binary",
    "cgs-build-binary",
];

/// What:
/// The runner the four matrices name,
/// which is what fixes the floor at glibc 2.39.
/// Why:
/// A matrix that moved to another Ubuntu release would raise or lower every archive's floor,
/// and the README's figure would then be a memory instead of a statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RUNNER = 'ubuntu-24.04'
/// ```
const THE_RUNNER: &str = "ubuntu-24.04";

/// What:
/// The measurement `doc/decision/container-base-distro.md` records for the floor it names.
/// Why:
/// The decision page is where the figure comes from,
/// so a page that no longer holds this line is the drift this control has to report
/// instead of a README to edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MEASUREMENT = '`ldd --version` in `docker.io/library/ubuntu:24.04` printed `ldd (Ubuntu GLIBC 2.39-0ubuntu8.9) 2.39`'
/// ```
const THE_MEASUREMENT: &str = "`ldd --version` in `docker.io/library/ubuntu:24.04` printed `ldd (Ubuntu GLIBC 2.39-0ubuntu8.9) 2.39`";

/// What:
/// The folder of this crate (`package/<name>/cli`),
/// read while the program compiles.
/// Why:
/// Every path below is built from it,
/// so the control reads this checkout whether the test is started from the crate folder or the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateFolder = () => env('CARGO_MANIFEST_DIR')
/// ```
fn crate_folder() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
/// The four READMEs,
/// as this crate's own and the three tools' beside it.
/// Why:
/// The four statements are one statement,
/// so the four documents are the subject of one loop;
/// this crate's README is first because the package always carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadmes(): PathBuf[] { return ['README.md', '../../cargo-shadow/cli/README.md', '../../pnpm-shadow/cli/README.md', '../../search-shadow/cli/README.md'].map(p => join(crateFolder(), p)) }
/// ```
fn the_readmes() -> Vec<PathBuf> {
    let names: [&str; 4] = [
        "README.md",
        "../../cargo-shadow/cli/README.md",
        "../../pnpm-shadow/cli/README.md",
        "../../search-shadow/cli/README.md",
    ];
    let folder: PathBuf = crate_folder();
    return names.iter().map(|name| return folder.join(name)).collect();
}

/// What:
/// One job's matrix block of the release workflow,
/// which is the text from the job's name up to the line that gives its `runs-on`.
/// Why:
/// The targets and the runner are what decide the floor,
/// and a check over the whole workflow would read another job's `musl` target as this job's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixBlock(workflow: string, job: string): string | undefined { const start = workflow.indexOf(`  ${job}:`); if (start < 0) return undefined; const rest = workflow.slice(start); const end = rest.indexOf('    runs-on:'); return end < 0 ? undefined : rest.slice(0, end) }
/// ```
fn matrix_block<'a>(
    workflow: &'a str,
    job: &str,
) -> Option<&'a str> {
    let marker: String = format!("  {job}:");
    let start: usize = workflow.find(&marker)?;
    let rest: &str = &workflow[start..];
    let end: usize = rest.find("    runs-on:")?;
    return Some(&rest[..end]);
}

/// What:
/// Each of the four READMEs states the floor and its two clauses and cites the record,
/// and the record and the release workflow still say what the statements rest on.
/// Why:
/// This is the one file that holds all four sentences together;
/// a run of it is what keeps one README's floor from drifting away from the three others'.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findings = []
/// for (const readme of theReadmes()) { if (!exists(readme)) continue; const text = readText(readme); for (const clause of [THE_FLOOR, ...THE_CLAUSES, THE_RECORD]) if (!text.includes(clause)) findings.push(...) }
/// expect(findings).toEqual([])
/// ```
#[test]
fn the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs() {
    // What: the failures, one line per document and clause, so one run reports every one of them.
    // Why: Four documents can drift in four ways, and stopping at the first would hide the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = []
    // ```
    let mut findings: Vec<String> = Vec::new();
    // What: this crate's README, which the package carries, is read first and is required.
    // Why: The packaged crate holds this README and none of the other three,
    //  so it is the one arm of this control that runs wherever the crate is unpacked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(exists(theReadmes()[0])).toBe(true)
    // ```
    let readmes: Vec<PathBuf> = the_readmes();
    let required: &PathBuf = readmes
        .first()
        .expect("the list of four READMEs starts with this crate's own");
    assert!(
        required.exists(),
        "the README this crate ships is at `{}`",
        required.display()
    );
    for path in &readmes {
        if !path.exists() {
            continue;
        }
        let text: String = fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("`{}` is read: {error}", path.display()));
        for clause in [THE_FLOOR, THE_CLAUSES[0], THE_CLAUSES[1], THE_RECORD] {
            if !text.contains(clause) {
                findings.push(format!(
                    "`{}` states `{clause}`",
                    path.display()
                ));
            }
        }
    }
    // What: the release workflow, read at run time from the repository root this crate sits under.
    // Why: The four matrices are what makes the sentence true, and a file the packaged crate does not carry is skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workflowFile = crateFolder() + '/../../../.github/workflows/cargo-publish.yml'
    // ```
    let root: PathBuf = crate_folder().join("../../..");
    let workflow_file: PathBuf = root.join(".github/workflows/cargo-publish.yml");
    if workflow_file.exists() {
        let workflow: String = fs::read_to_string(&workflow_file).unwrap_or_else(|error| {
            panic!("`{}` is read: {error}", workflow_file.display())
        });
        for job in THE_FOUR_BUILD_JOBS {
            let Some(block) = matrix_block(&workflow, job) else {
                findings.push(format!(
                    "`{}` holds the job `{job}` that the four READMEs' floor rests on",
                    workflow_file.display()
                ));
                continue;
            };
            if !block.contains(THE_RUNNER) {
                findings.push(format!(
                    "the `{job}` matrix names the `{THE_RUNNER}` runner the floor rests on"
                ));
            }
            if block.contains("-musl") {
                findings.push(format!(
                    "the `{job}` matrix names no `musl` target, which is what makes `{}` true",
                    THE_CLAUSES[1]
                ));
            }
        }
    }
    // What: the decision page the four READMEs cite, with the measurement the floor rests on.
    // Why: A figure whose record lost its measurement is a figure nobody can check, and the record is not shipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decision = root + '/doc/decision/container-base-distro.md'
    // ```
    let decision_file: PathBuf = root.join(THE_RECORD);
    if decision_file.exists() {
        let decision: String = fs::read_to_string(&decision_file).unwrap_or_else(|error| {
            panic!("`{}` is read: {error}", decision_file.display())
        });
        if !decision.contains(THE_MEASUREMENT) {
            findings.push(format!(
                "`{}` records `{THE_MEASUREMENT}`",
                decision_file.display()
            ));
        }
    }
    // What: `assert!` stops the test with every line that failed, and passes when the list is empty.
    // Why: A red run has to name the document and the clause, and a green one has to mean all four still agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(findings).toEqual([])
    // ```
    assert!(
        findings.is_empty(),
        "the four READMEs and the records their floor rests on do not agree:\n{}",
        findings.join("\n")
    );
}
