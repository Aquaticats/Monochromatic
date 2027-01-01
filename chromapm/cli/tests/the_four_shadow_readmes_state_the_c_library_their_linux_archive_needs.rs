//! What:
//! The check that each of the four shadow tools' READMEs states the C libraries its Linux release archives need,
//! and that the sentence still agrees with the release registry the publish workflow builds from and the records it
//! cites.
//! Why:
//! The four tools' release builds take `ubuntu-24.04` for `x86_64-unknown-linux-gnu` and `ubuntu-24.04-arm` for
//! `aarch64-unknown-linux-gnu`,
//! so the GNU Linux archives they release are linked against glibc 2.39,
//! and the project decided on 2026-12-13 that releases also carry static `musl` archives for
//! `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`,
//! with the first published versions named in the READMEs.
//! A person choosing one of the four tools needs that before installing,
//! and four sentences written once drift apart:
//! one README loses its floor,
//! one names a floor another release raised,
//! one keeps the claim that no archive of the tool runs on a `musl` machine,
//! or one names a `musl` platform the other three do not.
//! The chromapm matrix also builds the macOS arm64 archive,
//! which has no glibc floor and is built on an arm64 Mac of Namespace.
//! Each matrix entry is read as a target and the runner it is built on,
//! and the runner is compared as a whole value:
//! `ubuntu-24.04-arm` holds `ubuntu-24.04` inside itself,
//! so a check for that substring passes while the `x86_64` runner has moved to `ubuntu-latest`,
//! and the archive then links a newer glibc than the four READMEs name.
//! A `musl` entry's runner sets no floor,
//! so only the platform it is built for is checked:
//! one of the two the four READMEs name,
//! and no third `musl` target.
//! An entry the reader cannot read is a finding rather than a line it steps over,
//! so a matrix written in another shape (a one-line flow mapping,
//! say) cannot carry a runner the check never sees.
//! This file reads the four READMEs at run time from paths built on `CARGO_MANIFEST_DIR`,
//! never with `include_str!`,
//! because three of them live outside this crate and an `include_str!` of a file outside the crate would make
//! `cargo test` of the unpacked crate fail to compile
//! (`src/shadow_identity_tests.rs`,
//! `every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships`).
//! The release registry and the decision page are read the same way,
//! so the sentence is held against the two files that decide it and not only against itself.
//! The release workflow is also what tells a workspace checkout from a crate unpacked on its own:
//! where it sits above this crate,
//! the three sibling READMEs and the decision page are files the checkout holds,
//! so one of them renamed or moved is a finding rather than a run that checked three of four documents,
//! and where it does not,
//! the packaged crate carries this README alone and the four other files are skipped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const inWorkspace = exists(repoRoot + '/.github/workflows/cargo-publish.yml')
//! const readmes = theReadmes()
//! const findings = theReadmeFindings({ own: readmes[0], siblings: readmes.slice(1), in_a_workspace_checkout: inWorkspace })
//! const named = [...THE_LINUX_ARCHIVES.map(a => a.target), ...THE_MUSL_TARGETS]
//! for (const crate of THE_FOUR_SHADOW_CRATES) {
//!   for (const { target, runner } of theMatrixEntries(matrixBlock(registry, crate))) {
//!     expect(named).toContain(target)
//!     if (!target.includes('musl')) expect(THE_LINUX_ARCHIVES).toContainEqual({ target, runner })
//!   }
//! }
//! expect(findings).toEqual([])
//! ```

use monochromatic_empty_home as _;

/// Imports the file-system module that reads a file's text and asks whether a path exists.
use std::fs;
/// Imports the owned path type,
/// which every path below is built as.
use std::path::PathBuf;

/// What:
/// The clauses every one of the four READMEs carries for the C libraries its Linux archives need,
/// each as a phrase a check can name.
/// Why:
/// The four statements are one statement,
/// and a clause is what a failure names so a reader knows which half of the sentence a document lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLAUSES = [
///   'start on a host with glibc 2.39 or newer',
///   'static `musl` archives',
///   '`linux-x64-musl` and `linux-arm64-musl`',
///   "Older versions ship GNU archives only",
///   'The first release with both static archives is',
/// ]
/// ```
const THE_CLAUSES: [&str; 5] = [
    "start on a host with glibc 2.39 or newer",
    "static `musl` archives",
    "`linux-x64-musl` and `linux-arm64-musl`",
    "Older versions ship GNU archives only",
    "The first release with both static archives is",
];

/// What:
/// The obsolete claims about the releases and their availability,
/// which may stand in none of them now.
/// Why:
/// A `musl` archive for each tool now exists on GitHub,
/// and a README that puts one back tells a `musl` reader that no release of that tool will ever run there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STALE_CLAIMS = [
///   'no archive of it runs on a `musl` machine',
///   'because no build job of it names a `musl` target',
///   'That release work and its verification are open',
/// ]
/// ```
const THE_STALE_CLAIMS: [&str; 3] = [
    "no archive of it runs on a `musl` machine",
    "because no build job of it names a `musl` target",
    "That release work and its verification are open",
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
/// The record of the release choice the four READMEs' `musl` paragraph rests on.
/// Why:
/// The paragraphs state a decision and a status,
/// so each README links the page that holds both,
/// and a page renamed or moved is a finding rather than a claim nobody can check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MUSL_RECORD = 'doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md'
/// ```
const THE_MUSL_RECORD: &str =
    "doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md";

/// What:
/// The two sentences of the release choice's record that the four READMEs' `musl` paragraphs rest on.
/// Why:
/// The paragraphs state a decision and a status,
/// so the page they cite has to keep both,
/// and a page that lost one leaves the four READMEs citing a record that no longer says what they say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MUSL_DECISION = ['The project made the release choice at 2026-12-13T11:56:32+00:00', 'The four releases and their checksums are on GitHub.']
/// ```
const THE_MUSL_DECISION: [&str; 2] = [
    "The project made the release choice at 2026-12-13T11:56:32+00:00",
    "The four releases and their checksums are on GitHub.",
];

/// What:
/// The four crates whose release builds set these archives' floor,
/// by their names in the release registry.
/// Why:
/// Their registry entries are what make the sentence true,
/// so an entry renamed or a runner moved is a state this control has to report rather than pass by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOUR_SHADOW_CRATES = ['monochromatic-search-shadow', 'monochromatic-chromapm', 'monochromatic-pnpm-shadow', 'monochromatic-cargo-shadow']
/// ```
const THE_FOUR_SHADOW_CRATES: [&str; 4] = [
    "monochromatic-search-shadow",
    "monochromatic-chromapm",
    "monochromatic-pnpm-shadow",
    "monochromatic-cargo-shadow",
];

/// What:
/// The release registry,
/// whose entries list the targets the publish workflow builds and the runner of each.
/// Why:
/// The publish workflow holds one build job for every crate and reads its rows from here,
/// so this file and not the workflow is where a runner of one of the four would move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RELEASE_REGISTRY = 'package/crate-release/cli/releasable-crates.json'
/// ```
const THE_RELEASE_REGISTRY: &str = "package/crate-release/cli/releasable-crates.json";

/// What:
/// The two GNU Linux archives the four matrices build,
/// each as the target it is built for and the runner it is built on.
/// Why:
/// The floor sentence names one figure for both archives,
/// so a target and its runner are what decide the floor together:
/// a runner that moved and a pair of runners swapped between the two targets are both states the four READMEs
/// would then state wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINUX_ARCHIVES = [
///   { target: 'x86_64-unknown-linux-gnu', runner: 'ubuntu-24.04' },
///   { target: 'aarch64-unknown-linux-gnu', runner: 'ubuntu-24.04-arm' },
/// ]
/// ```
const THE_LINUX_ARCHIVES: [(&str, &str); 2] = [
    ("x86_64-unknown-linux-gnu", "ubuntu-24.04"),
    ("aarch64-unknown-linux-gnu", "ubuntu-24.04-arm"),
];

/// What:
/// The two `musl` targets the four READMEs state a static archive for.
/// Why:
/// A `musl` archive is released for the platforms the decision named and no other,
/// so a third `musl` target in one of the four matrices is a platform no README prepares a reader for;
/// the runner is not checked here because a static archive carries no glibc floor for it to break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MUSL_TARGETS = ['x86_64-unknown-linux-musl', 'aarch64-unknown-linux-musl']
/// ```
const THE_MUSL_TARGETS: [&str; 2] = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"];

/// What:
/// The macOS arm64 archive a build matrix may carry,
/// as the target it is built for and the arm64 Mac of Namespace it is built on.
/// Why:
/// The macOS archive carries no glibc floor,
/// so its runner is not one of the two Linux runners,
/// and Apple targets are arm64 only (`AGENTS.md` rule `IMB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MACOS_ARCHIVES = [{ target: 'aarch64-apple-darwin', runner: 'nscloud-macos-sequoia-arm64-6x14' }]
/// ```
const THE_MACOS_ARCHIVES: [(&str, &str); 1] =
    [("aarch64-apple-darwin", "nscloud-macos-sequoia-arm64-6x14")];

/// What:
/// The measurement `doc/decision/container-base-distro.md` records for the floor it names.
/// Why:
/// The decision page is where the figure comes from,
/// so a page that no longer holds this line is the drift this control has to report instead of a README to edit.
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
/// The repository root this crate sits under,
/// which is three folders above `package/<name>/cli`.
/// Why:
/// The release workflow and the decision page sit at fixed paths under it,
/// and one of the two is read in every checkout that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryRoot = () => join(crateFolder(), '../../..')
/// ```
fn repository_root() -> PathBuf {
    return crate_folder().join("../../..");
}

/// What:
/// The publish workflow,
/// whose presence marks a workspace checkout.
/// Why:
/// Its presence is what tells a workspace checkout from a crate unpacked on its own:
/// the checkout holds it and the three sibling crates' READMEs beside this one,
/// and a tarball of this crate holds neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theReleaseWorkflow = () => join(repositoryRoot(), '.github/workflows/cargo-publish.yml')
/// ```
fn the_release_workflow() -> PathBuf {
    return repository_root().join(".github/workflows/cargo-publish.yml");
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
/// The builds of one crate's release as the publish workflow's matrix gets them:
/// every row of `githubRelease.builds` as a `- target:` line and the `runner:` line under it,
/// or nothing for a crate the registry gives no release.
/// Why:
/// The targets and the runners are what decide the floor,
/// and a check over every entry would read another crate's `musl` target as this crate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixBlock(registry: Registry, crate: string): string | undefined { const builds = registry[crate]?.githubRelease?.builds; return builds && Object.entries(builds).map(([target, runner]) => `- target: ${target}\n runner: ${runner}\n`).join('') }
/// ```
fn matrix_block(
    registry: &serde_json::Value,
    crate_name: &str,
) -> Option<String> {
    let builds: &serde_json::Map<String, serde_json::Value> = registry
        .get(crate_name)?
        .get("githubRelease")?
        .get("builds")?
        .as_object()?;
    return Some(
        builds
            .iter()
            .map(|(target, runner)| {
                return format!(
                    "        - target: {target}\n          runner: {}\n",
                    runner.as_str().unwrap_or_default()
                );
            })
            .collect(),
    );
}

/// What:
/// One entry of a job's matrix:
/// the target it builds and the runner it builds on.
/// Why:
/// The two words decide an archive's floor together,
/// and a finding names both so a reader knows which build moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AMatrixEntry = { target: string; runner: string };
/// ```
struct AMatrixEntry<'a> {
    /// What:
    /// The Rust target the archive is built for.
    /// Why:
    /// The `musl` clause is about the word this value holds.
    target: &'a str,
    /// What:
    /// The GitHub runner the entry builds that target on.
    /// Why:
    /// The value is compared whole,
    /// because one runner's label sits inside the other's.
    runner: &'a str,
}

/// What:
/// Every matrix entry of one job's block,
/// read from the `- target:` and `runner:` lines in the order the block writes them.
/// Why:
/// Reading the two lines as pairs is what makes a moved runner a finding even when another runner's label
/// holds the moved value inside itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMatrixEntries(block: string): AMatrixEntry[] {
///   const entries = []; let target = ''
///   for (const line of block.split('\n')) {
///     const word = line.trim()
///     const targetWord = word.startsWith('- target:') ? word.slice('- target:'.length).trim() : undefined
///     if (targetWord !== undefined) { target = targetWord; continue }
///     if (word.startsWith('runner:')) entries.push({ target, runner: word.slice('runner:'.length).trim() })
///   }
///   return entries
/// }
/// ```
fn the_matrix_entries(block: &str) -> Vec<AMatrixEntry<'_>> {
    let mut entries: Vec<AMatrixEntry<'_>> = Vec::new();
    let mut target: &str = "";
    for line in block.lines() {
        let word: &str = line.trim();
        let target_word: Option<&str> = word.strip_prefix("- target:");
        if let Some(value) = target_word {
            target = value.trim();
            continue;
        }
        let runner_word: Option<&str> = word.strip_prefix("runner:");
        let Some(value) = runner_word else {
            continue;
        };
        entries.push(AMatrixEntry {
            target,
            runner: value.trim(),
        });
    }
    return entries;
}

/// What:
/// One crate's name and the build rows its archives come from.
/// Why:
/// A finding names the crate whose rows it read,
/// and the runner and target words of one crate are read together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ABuildJobMatrix = { crate_name: string; block: string };
/// ```
struct ABuildJobMatrix<'a> {
    /// What:
    /// The crate's name as the release registry spells it (`monochromatic-chromapm`).
    /// Why:
    /// A failure sends its reader to that crate's entry.
    crate_name: &'a str,
    /// What:
    /// The crate's build rows.
    /// Why:
    /// The entries below are read from this text alone.
    block: &'a str,
}

/// What:
/// Every finding one crate's matrix gives:
/// a target no README states an archive for,
/// a `musl` target the four READMEs name no archive for,
/// a GNU archive built on a runner other than the one its floor rests on,
/// an entry written in a shape the reader cannot read,
/// or one of the two GNU archives the floor is stated for missing from the matrix.
/// Why:
/// One run of the control reports every state of that matrix instead of the first,
/// and each line names the crate and the value that broke the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMatrixFindings(matrix: ABuildJobMatrix): string[] {
///   const findings = []; const entries = theMatrixEntries(matrix.block)
///   for (const line of matrix.block.split('\n')) {
///     const word = line.trim()
///     if (word.startsWith('- ') && !word.startsWith('- target:')) findings.push(`the ${matrix.crate_name} matrix holds the entry ${word}`)
///   }
///   for (const entry of entries) {
///     if (THE_MUSL_TARGETS.includes(entry.target)) continue
///     if (entry.target.includes('musl')) { findings.push(`the ${matrix.crate_name} matrix names the ${entry.target} target, and the READMEs name musl archives for ${THE_MUSL_TARGETS.join(' and ')} alone`); continue }
///     const stated = THE_LINUX_ARCHIVES.find(a => a.target === entry.target)
///     if (stated && stated.runner !== entry.runner) findings.push(`that archive's floor is the ${stated.runner} runner`)
///     if (!stated) findings.push(`the ${matrix.crate_name} matrix names the ${entry.target} target, and the four READMEs state the C library of the ${THE_LINUX_ARCHIVES.map(a => a.target).join(' and ')} archives alone`)
///   }
///   for (const archive of THE_LINUX_ARCHIVES) if (!entries.some(e => e.target === archive.target)) findings.push(`the matrix builds the ${archive.target} archive`)
///   return findings
/// }
/// ```
fn the_matrix_findings(matrix: &ABuildJobMatrix<'_>) -> Vec<String> {
    let entries: Vec<AMatrixEntry<'_>> = the_matrix_entries(matrix.block);
    let the_musl_targets: String = THE_MUSL_TARGETS.join("` and `");
    let the_gnu_targets: String = THE_LINUX_ARCHIVES
        .iter()
        .map(|archive| return archive.0)
        .collect::<Vec<&str>>()
        .join("` and `");
    let mut findings: Vec<String> = Vec::new();
    for line in matrix.block.lines() {
        let word: &str = line.trim();
        if !word.starts_with("- ") || word.starts_with("- target:") {
            continue;
        }
        findings.push(format!(
            "the `{}` matrix holds the entry `{word}`, and this control reads an entry only as a `- target:` line and the `runner:` line under it",
            matrix.crate_name
        ));
    }
    for entry in &entries {
        // What: a `musl` target the four READMEs name, which is no finding however its job is run.
        // Why: a static `musl` archive carries no glibc floor, so the runner it is built on is not a fact the four
        //  READMEs state; the platform it is built for is.
        if THE_MUSL_TARGETS.contains(&entry.target) {
            continue;
        }
        if entry.target.contains("musl") {
            findings.push(format!(
                "the `{}` matrix names the `{target}` target, and the four READMEs name `musl` archives for `{the_musl_targets}` alone",
                matrix.crate_name,
                target = entry.target
            ));
            continue;
        }
        let stated_macos_runner: Option<&str> = THE_MACOS_ARCHIVES
            .iter()
            .find(|archive| return archive.0 == entry.target)
            .map(|archive| return archive.1);
        if let Some(expected_runner) = stated_macos_runner {
            if entry.runner != expected_runner {
                findings.push(format!(
                    "the `{}` matrix builds `{}` on the `{}` runner, and that macOS archive is built on the `{expected_runner}` runner",
                    matrix.crate_name, entry.target, entry.runner
                ));
            }
            continue;
        }
        let stated_runner: Option<&str> = THE_LINUX_ARCHIVES
            .iter()
            .find(|archive| return archive.0 == entry.target)
            .map(|archive| return archive.1);
        match stated_runner {
            Some(expected_runner) if entry.runner != expected_runner => findings.push(format!(
                "the `{}` matrix builds `{}` on the `{}` runner, and that archive's floor is the `{}` runner",
                matrix.crate_name, entry.target, entry.runner, expected_runner
            )),
            Some(_) => {}
            None => findings.push(format!(
                "the `{}` matrix names the `{}` target, and the four READMEs state the C library of the `{the_gnu_targets}` archives alone",
                matrix.crate_name, entry.target
            )),
        }
    }
    for (target, _) in THE_LINUX_ARCHIVES {
        let present: bool = entries.iter().any(|entry| return entry.target == target);
        if !present {
            findings.push(format!(
                "the `{}` matrix builds the `{target}` archive, which is one of the two the floor is stated for",
                matrix.crate_name
            ));
        }
    }
    return findings;
}

/// What:
/// The READMEs one run of this file holds the floor sentence against,
/// and whether that run reads a workspace checkout.
/// Why:
/// This crate's README is carried by every unpacked copy of the crate and its three siblings' only by the checkout
/// that holds all four crates,
/// so an absence is a finding in one case and expected in the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheShadowReadmes = { own: string; siblings: string[]; in_a_workspace_checkout: boolean };
/// ```
struct TheShadowReadmes<'a> {
    /// What:
    /// The README this crate ships.
    /// Why:
    /// Every unpacked copy of the crate carries it,
    /// so its absence is a finding wherever this file runs.
    own: &'a PathBuf,
    /// What:
    /// The three READMEs of the sibling shadow crates.
    /// Why:
    /// A workspace checkout holds them and a tarball of this crate holds none of them.
    siblings: &'a [PathBuf],
    /// What:
    /// Whether the release workflow sits above this crate,
    /// which is what a workspace checkout holds and an unpacked crate does not.
    /// Why:
    /// The workflow's own presence is the one fact that tells the two apart without a list of folders.
    in_a_workspace_checkout: bool,
}

/// What:
/// Every finding one document's text gives:
/// a phrase of the floor paragraph or of the `musl` paragraph it lost,
/// a record path it lost,
/// or a claim the release decision made false that it kept.
/// Why:
/// The four READMEs are held to the same phrases,
/// and the controls that prove this reading goes red read a text rather than a file,
/// so one function answers both a fixture and a real document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSentenceFindings(document: string, text: string): string[] {
///   const findings = []
///   for (const clause of [THE_FLOOR, ...THE_CLAUSES, THE_RECORD, THE_MUSL_RECORD]) if (!text.includes(clause)) findings.push(`the document states ${clause}`)
///   for (const claim of THE_STALE_CLAIMS) if (text.includes(claim)) findings.push(`the document still says ${claim}`)
///   return findings
/// }
/// ```
fn the_sentence_findings(
    document: &str,
    text: &str,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();
    let mut clauses: Vec<&str> = vec![THE_FLOOR, THE_RECORD, THE_MUSL_RECORD];
    clauses.extend(THE_CLAUSES);
    for clause in clauses {
        if !text.contains(clause) {
            findings.push(format!("`{document}` states `{clause}`"));
        }
    }
    for claim in THE_STALE_CLAIMS {
        if text.contains(claim) {
            findings.push(format!(
                "`{document}` still says `{claim}`, which the release decision of 2026-12-13 made false"
            ));
        }
    }
    return findings;
}

/// What:
/// Every finding the READMEs give:
/// a document that is absent where this run should hold it,
/// and a document that exists but lost a phrase of its two paragraphs,
/// or kept a claim the release decision made false.
/// Why:
/// A renamed or moved sibling folder used to leave three of four READMEs checked and the run green,
/// and a document that exists with a stale sentence is the drift a person reads before installing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadmeFindings(readmes: TheShadowReadmes): string[] {
///   const findings = []
///   if (!exists(readmes.own)) findings.push(`this crate's README is at ${readmes.own}`)
///   for (const sibling of readmes.siblings) {
///     if (!exists(sibling) && readmes.in_a_workspace_checkout) findings.push(`this checkout holds ${sibling}`)
///   }
///   for (const path of theDocumentsThatExist(readmes)) findings.push(...theSentenceFindings(path, readText(path)))
///   return findings
/// }
/// ```
fn the_readme_findings(readmes: &TheShadowReadmes<'_>) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();
    let mut documents: Vec<&PathBuf> = Vec::new();
    if readmes.own.exists() {
        documents.push(readmes.own);
    } else {
        findings.push(format!(
            "`{}` is the README this crate ships, which every unpacked copy of the crate carries",
            readmes.own.display()
        ));
    }
    for sibling in readmes.siblings {
        if sibling.exists() {
            documents.push(sibling);
            continue;
        }
        if readmes.in_a_workspace_checkout {
            findings.push(format!(
                "`{}` is the README of a sibling shadow crate, which this checkout holds",
                sibling.display()
            ));
        }
    }
    for document in documents {
        let text: String = fs::read_to_string(document)
            .unwrap_or_else(|error| panic!("`{}` is read: {error}", document.display()));
        findings.extend(the_sentence_findings(
            &document.display().to_string(),
            &text,
        ));
    }
    return findings;
}

/// What:
/// Each of the four READMEs states the floor,
/// the `musl` release decision and its clauses,
/// and cites both records;
/// the four matrices build each GNU archive on the runner that fixes the floor and each `musl` archive for one of the
/// two platforms the READMEs name;
/// and both records still say what the statements rest on.
/// Why:
/// This is the one file that holds all four sentences together;
/// a run of it is what keeps one README's floor from drifting away from the three others'.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findings = theReadmeFindings(theReadmesOfThisRun())
/// for (const crate of THE_FOUR_SHADOW_CRATES) findings.push(...theMatrixFindings({ crate, block: matrixBlock(registry, crate) }))
/// expect(findings).toEqual([])
/// ```
#[test]
fn the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs() {
    // What: the failures, one line per document, clause and matrix, so one run reports every one of them.
    // Why: Four documents and four matrices can drift in many ways, and stopping at the first would hide the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = []
    // ```
    let mut findings: Vec<String> = Vec::new();
    // What: the release workflow's path, whose presence tells a workspace checkout from a crate unpacked on its own.
    // Why: The three sibling READMEs and the decision page are required where it sits and expected to be absent where
    //  it does not, and one fact decides both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workflowFile = theReleaseWorkflow(); const inWorkspace = exists(workflowFile)
    // ```
    let workflow_file: PathBuf = the_release_workflow();
    let in_a_workspace_checkout: bool = workflow_file.exists();
    // What: the four READMEs, this crate's own first, and the findings their presence and their sentences give.
    // Why: This crate's README is required everywhere and the three siblings only where the checkout holds them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [own, ...siblings] = theReadmes()
    // findings.push(...theReadmeFindings({ own, siblings, in_a_workspace_checkout }))
    // ```
    let readmes: Vec<PathBuf> = the_readmes();
    let (own, siblings): (&PathBuf, &[PathBuf]) = readmes
        .split_first()
        .expect("the list of four READMEs starts with this crate's own");
    findings.extend(the_readme_findings(&TheShadowReadmes {
        own,
        siblings,
        in_a_workspace_checkout,
    }));
    // What: the four crates' build rows, read from the release registry the checkout holds.
    // Why: An entry renamed and a runner moved are what make the four sentences false, and a crate unpacked on its own
    //  carries no registry to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const crate of THE_FOUR_SHADOW_CRATES) findings.push(...theMatrixFindings({ crate, block: matrixBlock(registry, crate) }))
    // ```
    if in_a_workspace_checkout {
        let registry_file: PathBuf = repository_root().join(THE_RELEASE_REGISTRY);
        let registry_text: String = fs::read_to_string(&registry_file)
            .unwrap_or_else(|error| panic!("`{}` is read: {error}", registry_file.display()));
        let registry: serde_json::Value = serde_json::from_str(&registry_text)
            .unwrap_or_else(|error| panic!("`{}` is JSON: {error}", registry_file.display()));
        for crate_name in THE_FOUR_SHADOW_CRATES {
            let Some(block) = matrix_block(&registry, crate_name) else {
                findings.push(format!(
                    "`{}` lists the builds of `{crate_name}` that the four READMEs' floor rests on",
                    registry_file.display()
                ));
                continue;
            };
            findings.extend(the_matrix_findings(&ABuildJobMatrix {
                crate_name,
                block: &block,
            }));
        }
    }
    // What: the decision page the four READMEs cite, with the measurement the floor rests on.
    // Why: A figure whose record lost its measurement is a figure nobody can check, and a checkout that holds the
    //  record and lost the page or the line is the drift this control exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decision = join(repositoryRoot(), THE_RECORD)
    // if (exists(decision)) expect(readText(decision)).toContain(THE_MEASUREMENT)
    // else if (in_a_workspace_checkout) findings.push(`this checkout holds ${decision}`)
    // ```
    let decision_file: PathBuf = repository_root().join(THE_RECORD);
    if decision_file.exists() {
        let decision: String = fs::read_to_string(&decision_file)
            .unwrap_or_else(|error| panic!("`{}` is read: {error}", decision_file.display()));
        if !decision.contains(THE_MEASUREMENT) {
            findings.push(format!(
                "`{}` records `{THE_MEASUREMENT}`",
                decision_file.display()
            ));
        }
    } else if in_a_workspace_checkout {
        findings.push(format!(
            "`{}` is the decision page the four READMEs cite, which this checkout holds",
            decision_file.display()
        ));
    }
    // What: the release choice's record, which the four READMEs' `musl` paragraphs cite.
    // Why: A citation of a page this checkout holds is checked against the page, and a crate unpacked on its own
    //  carries neither the page nor the three sibling READMEs the citation stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const muslRecord = join(repositoryRoot(), THE_MUSL_RECORD)
    // if (exists(muslRecord)) for (const clause of THE_MUSL_DECISION) if (!readText(muslRecord).includes(clause)) findings.push(`the record states ${clause}`)
    // else if (in_a_workspace_checkout) findings.push(`this checkout holds ${muslRecord}`)
    // ```
    let musl_record_file: PathBuf = repository_root().join(THE_MUSL_RECORD);
    if musl_record_file.exists() {
        let musl_record: String = fs::read_to_string(&musl_record_file)
            .unwrap_or_else(|error| panic!("`{}` is read: {error}", musl_record_file.display()));
        for clause in THE_MUSL_DECISION {
            if !musl_record.contains(clause) {
                findings.push(format!(
                    "`{}` records `{clause}`",
                    musl_record_file.display()
                ));
            }
        }
    } else if in_a_workspace_checkout {
        findings.push(format!(
            "`{}` is the release choice's record the four READMEs cite, which this checkout holds",
            musl_record_file.display()
        ));
    }
    // What: `assert!` stops the test with every line that failed, and passes when the list is empty.
    // Why: A red run has to name the document, the clause or the matrix, and a green one has to mean all four still
    //  agree with the three files that decide them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(findings).toEqual([])
    // ```
    assert!(
        findings.is_empty(),
        "the four READMEs and the records their sentences rest on do not agree:\n{}",
        findings.join("\n")
    );
}

/// What:
/// The runner each of the two Linux archives would be built on,
/// as a fixture for the matrix check.
/// Why:
/// A control names the one runner that moved and leaves the other at the value the floor rests on,
/// so a failure is about one move and not about a fixture that drifted on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRunnersOfTheTwoArchives = { x86_64: string; aarch64: string };
/// ```
struct TheRunnersOfTheTwoArchives<'a> {
    /// What:
    /// The runner for the `x86_64-unknown-linux-gnu` archive.
    /// Why:
    /// A control that moves it has to name it here and nowhere else.
    x86_64: &'a str,
    /// What:
    /// The runner for the `aarch64-unknown-linux-gnu` archive.
    /// Why:
    /// A control that moves it has to name it here and nowhere else.
    aarch64: &'a str,
}

/// What:
/// The two runners the table says the floor rests on,
/// which is the state a control starts from and moves one runner of.
/// Why:
/// A control overrides the runner it moves and keeps the other one true,
/// so the fixture says what a move is against the checked table and not against a second copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTwoRunnersTheFloorRestsOn = () => ({ x86_64: THE_LINUX_ARCHIVES[0].runner, aarch64: THE_LINUX_ARCHIVES[1].runner })
/// ```
fn the_two_runners_the_floor_rests_on() -> TheRunnersOfTheTwoArchives<'static> {
    return TheRunnersOfTheTwoArchives {
        x86_64: THE_LINUX_ARCHIVES[0].1,
        aarch64: THE_LINUX_ARCHIVES[1].1,
    };
}

/// What:
/// A crate's build rows holding the two Linux archives with the runners given,
/// laid out the way `matrix_block` writes them.
/// Why:
/// The fixture spells the block the way `matrix_block` does,
/// so a control is read on the same lines the check reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aMatrixWith = (runners: TheRunnersOfTheTwoArchives): string =>
///   `        include:\n        - target: x86_64-unknown-linux-gnu\n          runner: ${runners.x86_64}\n` +
///   `        - target: aarch64-unknown-linux-gnu\n          runner: ${runners.aarch64}\n`
/// ```
fn a_matrix_with(runners: &TheRunnersOfTheTwoArchives<'_>) -> String {
    return format!(
        "        include:\n        - target: {}\n          runner: {}\n        - target: {}\n          runner: {}\n",
        THE_LINUX_ARCHIVES[0].0, runners.x86_64, THE_LINUX_ARCHIVES[1].0, runners.aarch64
    );
}

/// What:
/// The control that the matrix check passes on the two archives the floor rests on,
/// which is what shows that its other controls fail for a move and not for the fixture.
/// Why:
/// A check that reports every matrix says nothing about a moved runner,
/// so this arm proves the reader can be green,
/// and the three arms that prove it goes red rest on that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theMatrixFindings({ job, block: aMatrixWith(theTwoRunnersTheFloorRestsOn()) })).toEqual([])
/// ```
#[test]
fn the_floor_control_passes_on_the_two_archives_the_glibc_floor_rests_on() {
    let matrix: String = a_matrix_with(&the_two_runners_the_floor_rests_on());
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert!(
        findings.is_empty(),
        "a matrix of the two archives, each on the runner its floor rests on, is no finding: {findings:?}"
    );
}

/// What:
/// The control that the `x86_64` runner moved to `ubuntu-latest` is a finding,
/// while the `aarch64` runner keeps `ubuntu-24.04-arm`.
/// Why:
/// `ubuntu-24.04-arm` holds `ubuntu-24.04` inside it,
/// so a check for that substring passed while this runner moved and every `x86_64` archive linked a newer glibc
/// than the four READMEs name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith({ ...theTwoRunnersTheFloorRestsOn(), x86_64: 'ubuntu-latest' })
/// expect(theMatrixFindings({ job, block })).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_the_x86_64_runner_moved_off_the_runner_the_floor_rests_on() {
    let matrix: String = a_matrix_with(&TheRunnersOfTheTwoArchives {
        x86_64: "ubuntu-latest",
        ..the_two_runners_the_floor_rests_on()
    });
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert_eq!(
        findings.len(),
        1,
        "a matrix whose x86_64 runner moved and whose aarch64 runner kept its own is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains("ubuntu-latest") && findings[0].contains(THE_FOUR_SHADOW_CRATES[0]),
        "the finding names the runner that moved and the crate it moved in: {findings:?}"
    );
}

/// What:
/// The control that the `aarch64` runner moved to `ubuntu-26.04-arm` is a finding,
/// while the `x86_64` runner keeps `ubuntu-24.04`.
/// Why:
/// The `aarch64` archive's floor moves with its runner,
/// and a check on the `x86_64` label alone would stay green through that move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith({ ...theTwoRunnersTheFloorRestsOn(), aarch64: 'ubuntu-26.04-arm' })
/// expect(theMatrixFindings({ job, block })).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_the_aarch64_runner_moved_off_the_runner_the_floor_rests_on() {
    let matrix: String = a_matrix_with(&TheRunnersOfTheTwoArchives {
        aarch64: "ubuntu-26.04-arm",
        ..the_two_runners_the_floor_rests_on()
    });
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert_eq!(
        findings.len(),
        1,
        "a matrix whose aarch64 runner moved and whose x86_64 runner kept its own is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains("ubuntu-26.04-arm") && findings[0].contains(THE_FOUR_SHADOW_CRATES[0]),
        "the finding names the runner that moved and the crate it moved in: {findings:?}"
    );
}

/// What:
/// A `musl` target the four READMEs name no archive for:
/// a third CPU's,
/// which no release of these tools builds.
/// Why:
/// The control that holds the reader to the two platforms the decision named needs a target that is neither of them,
/// and a CPU word no other fixture uses keeps that control about the platform and not about the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MUSL_TARGET_THE_READMES_DO_NOT_NAME = 'riscv64gc-unknown-linux-musl'
/// ```
const A_MUSL_TARGET_THE_READMES_DO_NOT_NAME: &str = "riscv64gc-unknown-linux-musl";

/// What:
/// The control that a matrix carrying both `musl` targets the four READMEs name is no finding.
/// Why:
/// The project decided on 2026-12-13 that releases of the four tools carry static `musl` archives,
/// so the matrices gaining those two rows is the state the READMEs describe and not a state they contradict;
/// a control that could only go red on that addition would fail the release work for doing what was decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith(theTwoRunnersTheFloorRestsOn()) + `        - target: ${THE_MUSL_TARGETS[0]}\n          runner: ${THE_LINUX_ARCHIVES[0].1}\n        - target: ${THE_MUSL_TARGETS[1]}\n          runner: ${THE_LINUX_ARCHIVES[1].1}\n`
/// expect(theMatrixFindings({ job, block })).toEqual([])
/// ```
#[test]
fn the_control_accepts_a_matrix_that_carries_both_musl_targets() {
    let matrix: String = format!(
        "{}        - target: {}\n          runner: {}\n        - target: {}\n          runner: {}\n",
        a_matrix_with(&the_two_runners_the_floor_rests_on()),
        THE_MUSL_TARGETS[0],
        THE_LINUX_ARCHIVES[0].1,
        THE_MUSL_TARGETS[1],
        THE_LINUX_ARCHIVES[1].1
    );
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert!(
        findings.is_empty(),
        "a matrix of the two GNU archives and the two `musl` archives the READMEs name is no finding: {findings:?}"
    );
}

/// What:
/// The control that a matrix carrying the macOS arm64 archive on GitHub's arm64 macOS runner is no finding.
/// Why:
/// `chromapm` releases its macOS arm64 archive beside the Linux ones,
/// so its matrix gaining that row is the state the control has to accept;
/// a check that could only go red on that addition would fail the release work for doing what was decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith(theTwoRunnersTheFloorRestsOn()) + `        - target: ${THE_MACOS_ARCHIVES[0][0]}\n          runner: ${THE_MACOS_ARCHIVES[0][1]}\n`
/// expect(theMatrixFindings({ job, block })).toEqual([])
/// ```
#[test]
fn the_control_accepts_a_matrix_that_carries_the_macos_arm64_archive() {
    let matrix: String = format!(
        "{}        - target: {}\n          runner: {}\n",
        a_matrix_with(&the_two_runners_the_floor_rests_on()),
        THE_MACOS_ARCHIVES[0].0,
        THE_MACOS_ARCHIVES[0].1
    );
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[1],
        block: &matrix,
    });
    assert!(
        findings.is_empty(),
        "a matrix of the two GNU archives and the macOS arm64 archive on its arm64 runner is no finding: {findings:?}"
    );
}

/// What:
/// The control that the macOS arm64 archive built on a Linux runner is a finding.
/// Why:
/// The macOS archive has to come from GitHub's arm64 macOS runner;
/// a matrix entry that put the target on another runner is the state this control reports by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith(theTwoRunnersTheFloorRestsOn()) + `        - target: ${THE_MACOS_ARCHIVES[0][0]}\n          runner: ${THE_LINUX_ARCHIVES[0][1]}\n`
/// expect(theMatrixFindings({ job, block })).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_the_macos_archive_on_another_runner() {
    let matrix: String = format!(
        "{}        - target: {}\n          runner: {}\n",
        a_matrix_with(&the_two_runners_the_floor_rests_on()),
        THE_MACOS_ARCHIVES[0].0,
        THE_LINUX_ARCHIVES[0].1
    );
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[1],
        block: &matrix,
    });
    assert_eq!(
        findings.len(),
        1,
        "a matrix whose macOS archive uses a Linux runner is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains(THE_MACOS_ARCHIVES[0].0)
            && findings[0].contains(THE_MACOS_ARCHIVES[0].1)
            && findings[0].contains(THE_FOUR_SHADOW_CRATES[1]),
        "the finding names the target, the macOS runner and the crate: {findings:?}"
    );
}

/// What:
/// The control that a matrix which gained a `musl` target the four READMEs name no archive for is a finding.
/// Why:
/// The four READMEs prepare a reader for `musl` archives of two CPUs alone,
/// so a third `musl` platform that a release builds is one no README warns a reader about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith(theTwoRunnersTheFloorRestsOn()) + `        - target: ${A_MUSL_TARGET_THE_READMES_DO_NOT_NAME}\n          runner: ${THE_LINUX_ARCHIVES[0].1}\n`
/// expect(theMatrixFindings({ job, block })).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_a_musl_target_the_readmes_name_no_archive_for() {
    let matrix: String = format!(
        "{}        - target: {A_MUSL_TARGET_THE_READMES_DO_NOT_NAME}\n          runner: {}\n",
        a_matrix_with(&the_two_runners_the_floor_rests_on()),
        THE_LINUX_ARCHIVES[0].1
    );
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert_eq!(
        findings.len(),
        1,
        "a matrix of the two GNU archives that gained a third CPU's `musl` target is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains(A_MUSL_TARGET_THE_READMES_DO_NOT_NAME)
            && findings[0].contains(THE_MUSL_TARGETS[0])
            && findings[0].contains(THE_FOUR_SHADOW_CRATES[0]),
        "the finding names the target that was added, the two platforms the READMEs name and the crate: {findings:?}"
    );
}

/// What:
/// The sentence a control hands the reading,
/// made of every clause and record path it requires,
/// with no stale claim in it.
/// Why:
/// The control below adds one stale claim to this text,
/// so the one finding it reports is the claim and not a clause the fixture never carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aSentenceOfEveryClause = () => [THE_FLOOR, ...THE_CLAUSES, THE_RECORD, THE_MUSL_RECORD].join(' ')
/// ```
fn a_sentence_of_every_clause() -> String {
    let mut clauses: Vec<&str> = vec![THE_FLOOR, THE_RECORD, THE_MUSL_RECORD];
    clauses.extend(THE_CLAUSES);
    return clauses.join(" ");
}

/// What:
/// The control that the stale claim that no archive of a tool runs on a `musl` machine is a finding,
/// and that the same sentence without it is none.
/// Why:
/// The claim was true while no build job named a `musl` target,
/// and the release decision made it false,
/// so a README that keeps it tells a `musl` reader that no release of that tool will ever run there;
/// a check nobody has seen go red proves nothing about the claim it forbids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theSentenceFindings(document, aSentenceOfEveryClause())).toEqual([])
/// const stale = aSentenceOfEveryClause() + ' ' + THE_STALE_CLAIMS[0]
/// expect(theSentenceFindings(document, stale)).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_the_claim_that_no_archive_of_the_tool_runs_where_none_can_exist() {
    // What: the document name the two readings are reported under, which is the file a red run sends its reader to.
    // Why: the reading takes a name rather than a path, so the control can hand it a text alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = 'README.md'
    // ```
    let document: &str = "README.md";
    let clean: String = a_sentence_of_every_clause();
    let clean_findings: Vec<String> = the_sentence_findings(document, &clean);
    assert!(
        clean_findings.is_empty(),
        "a sentence of every clause and with no stale claim is no finding: {clean_findings:?}"
    );
    let stale: String = format!("{clean} {}", THE_STALE_CLAIMS[0]);
    let findings: Vec<String> = the_sentence_findings(document, &stale);
    assert_eq!(
        findings.len(),
        1,
        "a sentence of every clause that keeps the stale claim is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains(THE_STALE_CLAIMS[0]) && findings[0].contains(document),
        "the finding quotes the claim it forbids and names the document: {findings:?}"
    );
}

/// What:
/// The control that a matrix entry written in a shape this reader cannot read is a finding.
/// Why:
/// One line of flow mapping can hold a `musl` target and a runner the check never sees,
/// so an entry the reader steps over has to be as loud as a runner that moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = aMatrixWith(theTwoRunnersTheFloorRestsOn()) + '        - { target: x86_64-unknown-linux-musl, runner: ubuntu-24.04 }\n'
/// expect(theMatrixFindings({ job, block })).toHaveLength(1)
/// ```
#[test]
fn the_floor_control_sees_a_matrix_entry_it_cannot_read() {
    let matrix: String = format!(
        "{}        - {{ target: x86_64-unknown-linux-musl, runner: {} }}\n",
        a_matrix_with(&the_two_runners_the_floor_rests_on()),
        THE_LINUX_ARCHIVES[0].1
    );
    let findings: Vec<String> = the_matrix_findings(&ABuildJobMatrix {
        crate_name: THE_FOUR_SHADOW_CRATES[0],
        block: &matrix,
    });
    assert_eq!(
        findings.len(),
        1,
        "a matrix whose two archives are readable and which gained one flow-mapping entry is one finding: {findings:?}"
    );
    assert!(
        findings[0].contains("x86_64-unknown-linux-musl")
            && findings[0].contains(THE_FOUR_SHADOW_CRATES[0]),
        "the finding quotes the entry it cannot read and names the crate: {findings:?}"
    );
}

/// What:
/// The control that a sibling shadow README absent from a workspace checkout is a finding,
/// and that the same absence in a crate unpacked on its own is not.
/// Why:
/// A renamed or moved `package/<name>/cli` used to leave three of four READMEs checked and the run green,
/// and a tarball of this crate carries this README alone,
/// so the two runs have to be told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absent = theReadmes().slice(1).map(path => join(dirname(path), 'a-readme-this-checkout-does-not-hold.md'))
/// expect(theReadmeFindings({ own, siblings: absent, in_a_workspace_checkout: true })).toHaveLength(3)
/// expect(theReadmeFindings({ own, siblings: absent, in_a_workspace_checkout: false })).toEqual([])
/// ```
#[test]
fn the_floor_control_sees_a_sibling_readme_missing_from_a_workspace_checkout() {
    let readmes: Vec<PathBuf> = the_readmes();
    let (own, siblings): (&PathBuf, &[PathBuf]) = readmes
        .split_first()
        .expect("the list of four READMEs starts with this crate's own");
    let absent: Vec<PathBuf> = siblings
        .iter()
        .map(|sibling| return sibling.with_file_name("a-readme-this-checkout-does-not-hold.md"))
        .collect();
    let findings_in_a_workspace_checkout: Vec<String> = the_readme_findings(&TheShadowReadmes {
        own,
        siblings: &absent,
        in_a_workspace_checkout: true,
    });
    assert_eq!(
        findings_in_a_workspace_checkout.len(),
        absent.len(),
        "a workspace checkout that lost each sibling README is one finding per document: {findings_in_a_workspace_checkout:?}"
    );
    for finding in &findings_in_a_workspace_checkout {
        assert!(
            finding.contains("a-readme-this-checkout-does-not-hold.md")
                && finding.contains("sibling shadow crate"),
            "the finding names the document this checkout lost: {finding}"
        );
    }
    let findings_in_an_unpacked_crate: Vec<String> = the_readme_findings(&TheShadowReadmes {
        own,
        siblings: &absent,
        in_a_workspace_checkout: false,
    });
    assert!(
        findings_in_an_unpacked_crate.is_empty(),
        "a crate unpacked on its own carries this README alone, so its siblings' absence is no finding: {findings_in_an_unpacked_crate:?}"
    );
}
