//! What:
//!  Disposable stand-in folders,
//!  program tokens and text normalization for the live base controls.
//! Why:
//!  The captured cases name platform-independent program roles and tokens,
//!  and each replay must map them to real stand-in paths and disposable working directories.
//!  No test changes the process working directory or environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const standin = { root, bin, nodeLink, inheritedCwd };
//! ```

/// Import ordered environment maps from the fixture records.
///
/// What:
///     `BTreeMap` owns the explicit environment map the request borrows;
///     its sibling `HashMap` would not keep the fixture's key order.
/// Why:
///     token substitution builds the same map shape the runtime request takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Record<string, string>
/// ```
use std::collections::BTreeMap;
/// Import filesystem helpers for the stand-in bin and crate materialization.
///
/// What:
///     `std::fs` creates directories,
///     symlinks the helper and writes crate files;
///     its sibling async filesystem would complicate synchronous setup.
/// Why:
///     all fixture preparation happens before any command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import path types for fixture paths and token replacement.
///
/// What:
///     `Path` and `PathBuf` build and compare filesystem paths;
///     their sibling `String` loses path joining and parent rules.
/// Why:
///     the stand-in folder,
///     node link and crate destination are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import temporary directory ownership for one isolated case.
///
/// What:
///     `TempDir` removes the disposable tree when dropped;
///     its sibling a bare path would leave scratch folders behind.
/// Why:
///     each test replay owns its stand-in folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await using root = await mkdtemp(...);
/// ```
use tempfile::TempDir;

/// Import the fixture byte reader and selection fixture record.
///
/// What:
///     `read_fixture_bytes` reads each crate input from the committed corpus,
///     and `SelectionFixture` carries the target-to-source mapping;
///     their sibling hardcoded paths would drift from the fixture index.
/// Why:
///     crate materialization uses the same bytes the TypeScript capture read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(join(fixtureRoot, source))
/// ```
use crate::gate_live_base_corpus::{
    SelectionFixture,
    read_fixture_bytes,
};

/// The disposable stand-in folder for one case.
///
/// What:
///     `StandinFixture` owns the temporary root,
///     its bin folder,
///     the node link and the inherited cwd;
///     its sibling a bare `PathBuf` would leave the root after the test.
/// Why:
///     all child processes resolve the helper through this folder without process-wide changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandinFixture = { root: string; bin: string; nodeLink: string; inheritedCwd: string };
/// ```
pub struct StandinFixture {
    /// The temporary root that owns this case's folders.
    pub root: TempDir,
    /// The bin folder containing the `node` symlink.
    pub bin: PathBuf,
    /// The symlink path to the recording stand-in helper.
    pub node_link: PathBuf,
    /// The test process's inherited working directory.
    pub inherited_cwd: PathBuf,
}

/// Make one disposable stand-in folder with a `node` symlink to the native helper.
///
/// What:
///     `make_standin` creates a temporary root under the package target,
///     makes its bin folder and symlinks the helper as `node`,
///     and records the current working directory;
///     its sibling a shared root would let parallel tests interfere.
/// Why:
///     every replay needs real program paths without touching the host or the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeStandin(prefix) {
///   const root = mkdtempSync(join(target, prefix));
///   const bin = join(root, 'bin');
///   mkdirSync(bin);
///   symlinkSync(helper, join(bin, 'node'));
///   return { root, bin, nodeLink: join(bin, 'node'), inheritedCwd: process.cwd() };
/// }
/// ```
pub fn make_standin(prefix: &str) -> StandinFixture {
    // What: `base` is the build directory holding fixture scratch folders.
    // Why:  Scratch stays under the package target rather than /tmp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(packageRoot, 'target/gate-live-base-reference-tests');
    // ```
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-live-base-reference-tests");
    // What: ensures the scratch base exists before making a child folder.
    // Why:  `tempdir_in` needs its parent directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(base, { recursive: true });
    // ```
    fs::create_dir_all(base.as_path()).expect("gate live base scratch base exists");
    // What: `root` owns one isolated temporary folder for the replay.
    // Why:  Dropping it removes every stand-in artifact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(base, prefix));
    // ```
    let root: TempDir = tempfile::Builder::new()
        .prefix(format!("{prefix}-").as_str())
        .tempdir_in(base.as_path())
        .expect("gate live base stand-in folder is made");
    // What: `bin` is the disposable program folder.
    // Why:  Explicit PATH cases point only at this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(root, 'bin');
    // ```
    let bin: PathBuf = root.path().join("bin");
    // What: makes the bin folder before linking the helper inside it.
    // Why:  A symlink cannot be created in a missing folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(bin, { recursive: true });
    // ```
    fs::create_dir_all(bin.as_path()).expect("stand-in bin folder is made");
    // What: `node_link` is the `node` name the recorded cases invoke.
    // Why:  Child step names and program lookup match the TypeScript capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nodeLink = join(bin, 'node');
    // ```
    let node_link: PathBuf = bin.join("node");
    // What: links the native helper under the `node` name.
    // Why:  Real process execution uses the native helper, not Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(helper, nodeLink);
    // ```
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_gate_live_base_recording_stand_in"),
        node_link.as_path(),
    )
    .expect("node link to the recording stand-in is made");
    // What: `inherited_cwd` is the directory a child inherits when none is requested.
    // Why:  The captured inherited-cwd cases compare against this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inheritedCwd = process.cwd();
    // ```
    let inherited_cwd: PathBuf =
        std::env::current_dir().expect("test process working directory is readable");
    // What: returns the assembled stand-in folder record.
    // Why:  The replay receives all paths it needs in one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, bin, nodeLink, inheritedCwd };
    // ```
    return StandinFixture {
        // What: stores the owning temporary root.
        // Why:  Its drop removes every folder made under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // root
        // ```
        root,
        // What: stores the disposable bin folder path.
        // Why:  Explicit PATH values point at it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bin
        // ```
        bin,
        // What: stores the `node` symlink path.
        // Why:  Absolute fixture-node cases start this exact path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // nodeLink
        // ```
        node_link,
        // What: stores the inherited working directory.
        // Why:  Expected outputs use this path for `<inherited-cwd>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // inheritedCwd
        // ```
        inherited_cwd,
    };
}

/// Resolve one recorded program role to a real program string.
///
/// What:
///     `resolve_program` maps `fixture-node` to the absolute symlink path,
///     `node-on-path` to the literal `node` and `missing` to the captured missing name;
///     its sibling a hardcoded program would break one role.
/// Why:
///     each role exercises a different resolution and refusal path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveProgram(kind) {
///   if (kind === 'fixture-node') return nodeLink;
///   if (kind === 'node-on-path') return 'node';
///   if (kind === 'missing') return 'definitely-no-such-program-gate-live-base-fixture';
///   throw new Error(kind);
/// }
/// ```
pub fn resolve_program(
    kind: &str,
    fixture: &StandinFixture,
) -> String {
    // What: matches the recorded program role token.
    // Why:  An unknown role must fail rather than silently run another program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    match kind {
        "fixture-node" => {
            // What: returns the absolute symlink path to the native helper.
            // Why:  Inherited-environment cases resolve it without PATH.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fixture.nodeLink;
            // ```
            return fixture.node_link.to_string_lossy().into_owned();
        }
        "node-on-path" => {
            // What: returns `node` for lookup through the explicit PATH.
            // Why:  Step names in refusals quote `node`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'node';
            // ```
            return String::from("node");
        }
        "missing" => {
            // What: returns the captured name no host program holds.
            // Why:  The missing-program cases assert refusal wording.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'definitely-no-such-program-gate-live-base-fixture';
            // ```
            return String::from("definitely-no-such-program-gate-live-base-fixture");
        }
        other => {
            // What: reports an unrecorded program role.
            // Why:  A fixture edit must fail visibly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unknown program kind ${kind}`);
            // ```
            panic!("unknown program kind {other}");
        }
    }
}

/// Resolve token placeholders in one explicit environment map.
///
/// What:
///     `resolve_environment` replaces `<standin-bin>` in every value with the fixture bin path;
///     its sibling a whole process environment would leak host variables.
/// Why:
///     explicit environment cases run with exactly the recorded names and values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveEnvironment(environment) {
///   if (environment === null) return undefined;
///   return Object.fromEntries(Object.entries(environment).map(([k, v]) => [k, v.replaceAll('<standin-bin>', bin)]));
/// }
/// ```
pub fn resolve_environment(
    environment: Option<&BTreeMap<String, String>>,
    fixture: &StandinFixture,
) -> Option<BTreeMap<String, String>> {
    // What: `recorded` is the optional environment from the fixture case.
    // Why:  Nothing means the command inherits this process's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = input.environment;
    // ```
    let recorded: &BTreeMap<String, String> = match environment {
        Some(found) => found,
        None => {
            // What: returns nothing because no explicit environment was recorded.
            // Why:  The command inherits the test process environment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
    };
    // What: `bin_text` is the disposable bin path as text.
    // Why:  Token replacement works on string values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binText = fixture.bin;
    // ```
    let bin_text: String = fixture.bin.to_string_lossy().into_owned();
    // What: `resolved` owns the substituted environment pairs.
    // Why:  The child command borrows it for one run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = new Map();
    // ```
    let mut resolved: BTreeMap<String, String> = BTreeMap::new();
    // What: visits each recorded pair in key order.
    // Why:  Every value may carry the bin token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(recorded)) { ... }
    // ```
    for (name, value) in recorded {
        // What: inserts the name with every `<standin-bin>` replaced.
        // Why:  A child PATH points at the disposable helper folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // resolved.set(name, value.split('<standin-bin>').join(binText));
        // ```
        resolved.insert(
            name.clone(),
            value
                .split("<standin-bin>")
                .collect::<Vec<&str>>()
                .join(bin_text.as_str()),
        );
    }
    // What: returns the explicit environment map.
    // Why:  The child receives exactly these pairs and no inherited ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return Some(resolved);
}

/// Create the disposable working directory for one gate command case.
///
/// What:
///     `make_working_directory` makes a fresh folder under the stand-in root;
///     its sibling the stand-in root itself would mix cases.
/// Why:
///     the explicit-directory case proves child CWD forwarding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const working = mkdtempSync(join(root, 'working-'));
/// ```
pub fn make_working_directory(
    fixture: &StandinFixture,
    case_name: &str,
) -> PathBuf {
    // What: `directory` is the case-specific working folder path.
    // Why:  Each case gets its own disposable directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(fixture.root, 'working', caseName);
    // ```
    let directory: PathBuf = fixture.root.path().join("working").join(case_name);
    // What: creates the working folder and any parent.
    // Why:  The child's `current_dir` requires an existing path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(directory, { recursive: true });
    // ```
    fs::create_dir_all(directory.as_path()).expect("case working directory is made");
    // What: returns the disposable working directory path.
    // Why:  The request and expected output both use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return directory;
    // ```
    return directory;
}

/// Replace disposable path tokens in actual command output text.
///
/// What:
///     `normalize_text` replaces the explicit working directory with `<working-directory>`
///     and this process's inherited directory with `<inherited-cwd>`;
///     its sibling returning raw output would vary with the checkout path.
/// Why:
///     the corpus normalizes only these two documented path fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeText(text, workingDirectory) {
///   let result = text.replaceAll(repo, '<inherited-cwd>');
///   if (workingDirectory) result = result.replaceAll(workingDirectory, '<working-directory>');
///   return result;
/// }
/// ```
pub fn normalize_text(
    text: &str,
    fixture: &StandinFixture,
    working_directory: Option<&Path>,
) -> String {
    // What: `result` starts as the actual text.
    // Why:  Substitutions below replace only disposable path strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = text;
    // ```
    let mut result: String = String::from(text);
    // What: checks whether this case used an explicit working directory.
    // Why:  Only then is that path present in the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (workingDirectory !== undefined) { ... }
    // ```
    if let Some(directory) = working_directory {
        // What: `directory_text` is the explicit working directory as text.
        // Why:  The replacement works on string slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directoryText = String(workingDirectory);
        // ```
        let directory_text: String = directory.to_string_lossy().into_owned();
        // What: replaces the working directory with its token.
        // Why:  The corpus records `<working-directory>` instead of a scratch path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result = result.replaceAll(directoryText, '<working-directory>');
        // ```
        result = result.replace(directory_text.as_str(), "<working-directory>");
    }
    // What: `inherited_text` is the test process directory as text.
    // Why:  Inherited-cwd cases print this exact path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inheritedText = String(fixture.inheritedCwd);
    // ```
    let inherited_text: String = fixture.inherited_cwd.to_string_lossy().into_owned();
    // What: replaces the inherited directory with its token.
    // Why:  The corpus records `<inherited-cwd>` instead of a checkout path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result = result.replaceAll(inheritedText, '<inherited-cwd>');
    // ```
    result = result.replace(inherited_text.as_str(), "<inherited-cwd>");
    // What: returns the normalized text.
    // Why:  The caller compares it with the captured record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// Check one actual error sentence against a recorded sentence with `<spawn-error>`.
///
/// What:
///     `assert_message_matches` compares directly when no token is present,
///     and around a non-empty middle when `<spawn-error>` stands for an OS diagnostic;
///     its sibling equality alone would depend on Rust's spawn wording.
/// Why:
///     the corpus documents that only the spawn detail is normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (expected.includes('<spawn-error>')) {
///   const [prefix, suffix] = expected.split('<spawn-error>');
///   expect(actual.startsWith(prefix) && actual.endsWith(suffix)).toBe(true);
/// } else expect(actual).toBe(expected);
/// ```
pub fn assert_message_matches(
    actual: &str,
    expected: &str,
    label: &str,
) {
    // What: checks whether the expected sentence contains the spawn-error token.
    // Why:  Only that token permits a platform-specific middle section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = '<spawn-error>';
    // ```
    if let Some((prefix, suffix)) = expected.split_once("<spawn-error>") {
        // What: checks the stable prefix before the operating-system detail.
        // Why:  The refusal names the step and the same cause prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual.startsWith(prefix)).toBe(true);
        // ```
        assert!(
            actual.starts_with(prefix),
            "{label}: {actual:?} starts with {prefix:?}"
        );
        // What: checks the stable suffix after the operating-system detail.
        // Why:  Any wording after the detail stays pinned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual.endsWith(suffix)).toBe(true);
        // ```
        assert!(
            actual.ends_with(suffix),
            "{label}: {actual:?} ends with {suffix:?}"
        );
        // What: checks at least one character stands for the spawn detail.
        // Why:  An omitted detail would pass prefix and suffix vacuously.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual.length).toBeGreaterThan(prefix.length + suffix.length);
        // ```
        assert!(
            actual.len() > prefix.len() + suffix.len(),
            "{label}: {actual:?} carries a spawn detail"
        );
        return;
    }
    // What: compares the full sentence when no token is present.
    // Why:  Every deterministic refusal sentence stays exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toBe(expected);
    // ```
    assert_eq!(actual, expected, "{label}");
}

/// Materialize the synthetic crate from committed fixture bytes.
///
/// What:
///     `materialize_crate` writes each mapped source file under the destination folder,
///     keeping the `.fixture` source bytes unchanged;
///     its sibling parsing fixture JSON into source text would risk byte changes.
/// Why:
///     pass one scans real sample Rust and manifest files in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [target, source] of Object.entries(crateInputs)) {
///   writeFileSync(join(crateDirectory, target), readFileSync(join(fixtureRoot, source)));
/// }
/// ```
pub fn materialize_crate(
    fixture: &SelectionFixture,
    crate_directory: &Path,
) {
    // What: visits each target relative path and its fixture source path.
    // Why:  The mapping pairs a materialized file with its committed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [target, source] of Object.entries(fixture.crateInputs)) { ... }
    // ```
    for (relative_target, source_fixture) in &fixture.crate_inputs {
        // What: reads the committed fixture bytes without altering them.
        // Why:  The sample Rust and manifest bytes stay exactly as captured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = readFileSync(join(fixtureRoot, sourceFixture));
        // ```
        let bytes: Vec<u8> = read_fixture_bytes(source_fixture.as_str());
        // What: `target_path` is the materialized file path under the crate folder.
        // Why:  The scanner expects the manifest and source paths without the fixture suffix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targetPath = join(crateDirectory, relativeTarget);
        // ```
        let target_path: PathBuf = crate_directory.join(relative_target);
        // What: makes the target's parent folder when it exists.
        // Why:  `src` and `tests` folders must exist before writing files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(dirname(targetPath), { recursive: true });
        // ```
        if let Some(parent) = target_path.parent() {
            // What: creates the file's parent folder recursively.
            // Why:  Nested source and test files need their folders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.mkdirSync(parent, { recursive: true });
            // ```
            fs::create_dir_all(parent).expect("crate fixture parent folder is made");
        }
        // What: writes the unchanged fixture bytes to the target path.
        // Why:  Pass one reads the materialized crate sources.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(targetPath, bytes);
        // ```
        fs::write(target_path.as_path(), bytes.as_slice()).expect("crate fixture file is written");
    }
}
