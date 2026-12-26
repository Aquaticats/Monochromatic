#![cfg(unix)]

//! What:
//!     Binary-boundary tests for `duplicate-prose passages`.
//! Why:
//!     Git tracking,
//!     the settings file,
//!     `file-enforcer outputs`,
//!     JSON Lines and the exit status only show when the built command runs in a real Git fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // duplicate-prose-command.test.ts: build a fixture repo and a stand-in file-enforcer on PATH
//! ```

/// Import the JSON value reader for checking printed lines.
/// What:
///     `serde_json::Value` reads each stdout line and lets a test inspect `path`,
/// `startLine` and `endLine`.
/// Why:
///     The command's output contract is JSON Lines,
/// not plain text.
use serde_json::Value;
/// Import the owned and borrowed OS string types for PATH values.
/// What:
///     `OsString` owns a PATH string and `OsStr` borrows a path or PATH for a child process.
/// Why:
///     PATH must include the stand-in folder without converting the inherited PATH through UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import file operations for fixture repositories and stand-in programs.
/// What:
///     `std::fs` creates fixture files,
/// folders and executable bits.
/// Why:
///     Each test builds a tiny Git checkout and a stand-in `file-enforcer` script.
use std::fs;
/// Import `PermissionsExt` for setting the stand-in script executable on Unix.
/// What:
///     `set_mode(0o755)` sets the read,
/// execute and write permission bits a shell script needs.
/// Why:
///     The operating system starts the stand-in script only when its executable bit is set.
use std::os::unix::fs::PermissionsExt as _;
/// Import owned and borrowed path types.
/// What:
///     `Path` borrows a file system path and `PathBuf` owns one.
/// Why:
///     Fixture folders own their repo and bin paths.
use std::path::PathBuf;
/// Import the child process types.
/// What:
///     `Command` starts git,
/// the stand-in and the built command;
///     `Output` holds the captured stdout,
/// stderr and exit status.
/// Why:
///     Every test checks the streams and status a caller receives.
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory,
///     and `TempDir` deletes it when dropped.
/// Why:
///     A failed assertion must not leave a fixture repository behind.
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     A disposable folder holding one fixture repository and one stand-in bin folder.
/// Why:
///     Each test gets its own repo and PATH so parallel tests cannot see each other's tracked files or scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { folder: TempDir; repo: PathBuf; bin: PathBuf };
/// ```
struct Fixture {
    /// The disposable parent folder that deletes both subfolders on drop;
    /// never read after construction.
    _folder: TempDir,
    /// The Git checkout the command runs in.
    repo: PathBuf,
    /// The folder placed first on PATH for the stand-in `file-enforcer`.
    bin: PathBuf,
}

/// What:
///     Creates,
///     configures and runs fixture repositories.
/// Why:
///     The setup repeated by every boundary test lives in one named place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { write(...); git(...); standIn(...); run(...); }
/// ```
impl Fixture {
    /// What:
    ///     Makes an empty fixture repository and bin folder under Cargo's build directory.
    /// Why:
    ///     Each test gets isolated state and automatic cleanup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fixture(label: string): Fixture { ... }
    /// ```
    fn new(label: &str) -> Fixture {
        // The prefix names the test that made the folder, so a leftover is easy to trace.
        let prefix: String = format!("duplicate-prose-cli-{label}-");
        let folder: TempDir = Builder::new()
            .prefix(prefix.as_str())
            .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("make the fixture folder");
        let repo: PathBuf = folder.path().join("repo");
        let bin: PathBuf = folder.path().join("bin");
        fs::create_dir_all(&repo).expect("make the fixture repository folder");
        fs::create_dir_all(&bin).expect("make the stand-in bin folder");
        return Fixture {
            _folder: folder,
            repo,
            bin,
        };
    }

    /// What:
    ///     Writes one file under the fixture repository,
    ///     creating parent folders.
    /// Why:
    ///     Tests place tracked,
    ///     generated and excluded files at repo-relative paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(relative, text) { mkdirSync(dirname(...), { recursive: true }); writeFileSync(...); }
    /// ```
    fn write(
        &self,
        relative: &str,
        text: &str,
    ) {
        let target: PathBuf = self.repo.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("make the fixture folder for a file");
        }
        fs::write(&target, text).expect("write a fixture file");
    }

    /// What:
    ///     Runs one git command inside the fixture repository with the caller's git config isolated.
    /// Why:
    ///     The fixture needs tracked files,
    ///     and no host git configuration should affect what is staged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// git(...args) { spawnSync('git', args, { cwd: repo, env: { PATH, HOME: repo, GIT_CONFIG_NOSYSTEM: '1' } }); }
    /// ```
    fn git(
        &self,
        args: &[&str],
    ) {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for git");
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", original_path)
            .env("HOME", &self.repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .status()
            .expect("start git in the fixture repository");
        assert!(status.success(), "git {args:?} must succeed");
    }

    /// What:
    ///     Writes an executable stand-in `file-enforcer` script in the fixture bin folder.
    /// Why:
    ///     The command tests must run without the real `file-enforcer outputs` subcommand.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standIn(body) { writeFileSync(bin + '/file-enforcer', '#!/bin/sh\n' + body + '\n'); chmodSync(..., 0o755); }
    /// ```
    fn stand_in(
        &self,
        body: &str,
    ) {
        let script: PathBuf = self.bin.join("file-enforcer");
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("write the stand-in script");
        let mut permissions = fs::metadata(&script)
            .expect("read the stand-in script metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).expect("make the stand-in script executable");
    }

    /// What:
    ///     Builds a PATH with the fixture bin folder first and the caller's PATH after it.
    /// Why:
    ///     The command finds the stand-in `file-enforcer` and still finds Git normally.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathWithStandIn(): string { return `${bin}:${process.env.PATH}`; }
    /// ```
    fn path_with_stand_in(&self) -> OsString {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for the test");
        let mut path: OsString = OsString::from(self.bin.as_os_str());
        path.push(":");
        path.push(original_path);
        return path;
    }

    /// What:
    ///     Builds a PATH with every directory holding `file-enforcer` removed.
    /// Why:
    ///     The missing-command test must be sure no real `file-enforcer` on the caller's PATH answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathWithoutFileEnforcer(): string { return PATH.split(':').filter((dir) => !existsSync(dir + '/file-enforcer')).join(':'); }
    /// ```
    fn path_without_file_enforcer() -> OsString {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for the test");
        let kept: Vec<PathBuf> = std::env::split_paths(&original_path)
            .filter(|directory| return !directory.join("file-enforcer").exists())
            .collect();
        return std::env::join_paths(kept).expect("join the PATH without file-enforcer");
    }

    /// What:
    ///     Runs the built `duplicate-prose passages` command inside the fixture repository.
    /// Why:
    ///     The test inspects the same stdout,
    ///     stderr and exit status a user receives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(path: string): Output { return spawnSync(BIN, ['passages'], { cwd: repo, env: { PATH: path, HOME: repo } }); }
    /// ```
    fn run(
        &self,
        path: &OsStr,
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_duplicate-prose"))
            .arg("passages")
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.repo)
            .output()
            .expect("run duplicate-prose in the fixture repository");
    }
}

/// What:
///     Builds a passage of enough distinct words for a test file.
/// Why:
///     Tests must pass the twelve-word minimum through the public setting rather than a guessed count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enoughWords(label: string): string { ... }
/// ```
fn enough_words(label: &str) -> String {
    // The words carry the label and their position so passages are easy to identify in failures.
    return (0..monochromatic_duplicate_prose::MINIMUM_PASSAGE_WORDS)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Decodes stdout as UTF-8 JSON lines.
/// Why:
///     Each test checks the contract fields on every printed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonLines(output: Output): JSON[] { return stdout.toString().trim().split('\n').filter(Boolean).map(JSON.parse); }
/// ```
fn json_lines(output: &Output) -> Vec<Value> {
    // `String::from_utf8` checks stdout is UTF-8 before splitting.
    let text: String =
        String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8 JSON lines");
    // `lines()` drops the trailing line break and never yields an empty final element.
    return text
        .lines()
        .map(|line| return serde_json::from_str::<Value>(line).expect("stdout line is JSON"))
        .collect::<Vec<Value>>();
}

/// What:
///     Turns stderr bytes into lossy text for assertion messages.
/// Why:
///     A failed assertion should show the command's exact diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrText(output: Output): string { return output.stderr.toString('utf8'); }
/// ```
fn stderr_text(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).to_string();
}

/// What:
///     Writes a valid empty settings file with comments for simple fixtures.
/// Why:
///     Most boundary tests need no exclusions or pairs and should still parse JSONC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeEmptySettings(fixture: Fixture) {
///   fixture.write('duplicate-prose.config.jsonc', '{\n  // No exclusions in this fixture.\n  "excludedPatterns": [],\n  // No pairs in this fixture.\n  "neverComparedPairs": []\n}\n');
/// }
/// ```
fn write_empty_settings(fixture: &Fixture) {
    fixture.write(
        "duplicate-prose.config.jsonc",
        "{\n  // No exclusions in this fixture.\n  \"excludedPatterns\": [],\n  // No pairs in this fixture.\n  \"neverComparedPairs\": []\n}\n",
    );
}

/// What:
///     A stand-in script that prints no lines and exits successfully.
/// Why:
///     A test that wants no generated paths still needs a working `file-enforcer outputs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_OUTPUTS = ':';
/// ```
const EMPTY_OUTPUTS: &str = ":";

/// What:
///     A fixture config with one pattern and one pair,
///     plus one pattern that matches nothing.
/// Why:
///     The success test checks exclusions,
///     pair validation and the unmatched-pattern case together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUCCESS_CONFIG = `{
///   "excludedPatterns": ["archived/**", "nothing-matches/**"],
///   "neverComparedPairs": [["AGENTS.md", "doc/philosophy/agents.md"]]
/// }`;
/// ```
const SUCCESS_CONFIG: &str = "{\n  // Archived fixture files repeat old prose.\n  \"excludedPatterns\": [\"archived/**\", \"nothing-matches/**\"],\n  // The page explains the rules, so this pair is never compared.\n  \"neverComparedPairs\": [[\"AGENTS.md\", \"doc/philosophy/agents.md\"]]\n}\n";

/// What:
///     Checks the full successful path through the command on a repository fixture.
/// Why:
///     This covers tracked-only reading,
///     exclusions,
///     generated whole files,
///     JSON lines,
///     line numbers and pair validation together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command prints passages and leaves out excluded generated and untracked files', () => { ... });
/// ```
#[test]
fn the_command_prints_passages_and_leaves_out_excluded_generated_and_untracked_files() {
    let fixture: Fixture = Fixture::new("success");
    fixture.write("duplicate-prose.config.jsonc", SUCCESS_CONFIG);
    fixture.write(
        "AGENTS.md",
        format!("{}\n", enough_words("agents")).as_str(),
    );
    fixture.write(
        "doc/philosophy/agents.md",
        format!("{}\n", enough_words("philosophy")).as_str(),
    );
    fixture.write(
        "archived/old.md",
        format!("{}\n", enough_words("archived")).as_str(),
    );
    fixture.write(
        "generated.md",
        format!("{}\n", enough_words("generated")).as_str(),
    );
    fixture.write(
        "half-generated.md",
        format!("{}\n", enough_words("half")).as_str(),
    );
    fixture.write(
        "untracked.md",
        format!("{}\n", enough_words("untracked")).as_str(),
    );
    fixture.write("empty.md", "");
    let paragraph_first: String = enough_words("paragraph");
    let paragraph_second: String = enough_words("second");
    let item_text: String = enough_words("item");
    let nested_text: String = enough_words("nested");
    let notes: String = format!(
        "---\ntitle: {front}\n---\n# {heading}\n\n<!-- {hidden} -->\n\n[ref]: https://example.com \"{link_title}\"\n\n{paragraph_first}\n{paragraph_second}\n\n- {item_text}\n  - {nested_text}\n\n```text\n{fenced}\n```\n\n    {indented}\n",
        front = enough_words("front"),
        heading = enough_words("heading"),
        hidden = enough_words("hidden"),
        link_title = enough_words("link"),
        fenced = enough_words("fenced"),
        indented = enough_words("indented"),
    );
    fixture.write("notes.md", notes.as_str());
    fixture.stand_in(
        "printf '%s\\n' '{\"schemaVersion\":1,\"sequence\":0,\"type\":\"outputs\",\"code\":\"generated-path\",\"path\":\"generated.md\",\"rule\":\"fixture\",\"kind\":\"whole\",\"wholeFile\":true}' '{\"schemaVersion\":1,\"sequence\":1,\"type\":\"outputs\",\"code\":\"generated-path\",\"path\":\"half-generated.md\",\"rule\":\"fixture\",\"kind\":\"part\",\"wholeFile\":false}'",
    );
    fixture.git(&["init", "--quiet"]);
    fixture.git(&[
        "add",
        "--",
        "duplicate-prose.config.jsonc",
        "AGENTS.md",
        "doc/philosophy/agents.md",
        "notes.md",
        "empty.md",
        "archived/old.md",
        "generated.md",
        "half-generated.md",
    ]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(output.status.success(), "stderr: {}", stderr_text(&output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr_text(&output));
    let records: Vec<Value> = json_lines(&output);
    // The untracked note, generated whole file and archived file are absent; empty.md yields no record.
    let paths: Vec<&str> = records
        .iter()
        .map(|record| return record["path"].as_str().expect("record has a path"))
        .collect::<Vec<&str>>();
    assert_eq!(
        paths,
        vec![
            "AGENTS.md",
            "doc/philosophy/agents.md",
            "half-generated.md",
            "notes.md",
            "notes.md",
            "notes.md",
        ]
    );
    let notes_records: Vec<&Value> = records
        .iter()
        .filter(|record| return record["path"] == "notes.md")
        .collect::<Vec<&Value>>();
    assert_eq!(notes_records.len(), 3);
    assert_eq!(
        notes_records[0]["text"],
        format!("{paragraph_first} {paragraph_second}")
    );
    assert_eq!(notes_records[1]["text"], item_text);
    assert_eq!(notes_records[2]["text"], nested_text);
    for record in records.iter() {
        let start_line: u64 = record["startLine"]
            .as_u64()
            .expect("record has a numeric startLine");
        let end_line: u64 = record["endLine"]
            .as_u64()
            .expect("record has a numeric endLine");
        assert!(start_line >= 1);
        assert!(end_line >= start_line);
        assert!(
            record["text"]
                .as_str()
                .is_some_and(|text| return !text.contains('\n'))
        );
    }
    assert!(
        records
            .iter()
            .all(|record| return record["path"] != "generated.md")
    );
    assert!(
        records
            .iter()
            .all(|record| return record["path"] != "archived/old.md")
    );
    assert!(
        records
            .iter()
            .all(|record| return record["path"] != "untracked.md")
    );
}

/// What:
///     Checks that a pattern matching no tracked file does not stop or empty the scan.
/// Why:
///     The repository settings may carry a pattern for a folder that is not present in a checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pattern matching nothing leaves other files in the scan', () => { ... });
/// ```
#[test]
fn a_pattern_that_matches_nothing_leaves_the_other_files_in_the_scan() {
    let fixture: Fixture = Fixture::new("unmatched-pattern");
    fixture.write(
        "duplicate-prose.config.jsonc",
        "{\n  // This folder does not exist in the fixture.\n  \"excludedPatterns\": [\"nothing-matches/**\"],\n  // No pairs in this fixture.\n  \"neverComparedPairs\": []\n}\n",
    );
    let paragraph: String = enough_words("kept");
    fixture.write("kept.md", format!("{paragraph}\n").as_str());
    fixture.stand_in(EMPTY_OUTPUTS);
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "kept.md"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(output.status.success(), "stderr: {}", stderr_text(&output));
    let records: Vec<Value> = json_lines(&output);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["path"], "kept.md");
    assert_eq!(records[0]["text"], paragraph);
}

/// What:
///     Checks that a broken settings file fails before printing any passage and names the file and fix.
/// Why:
///     The brief asks every error to name the file and say what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a broken settings file names the file and what to do', () => { ... });
/// ```
#[test]
fn a_broken_settings_file_is_reported_with_the_file_and_what_to_do() {
    let fixture: Fixture = Fixture::new("broken-settings");
    fixture.write(
        "duplicate-prose.config.jsonc",
        "{ \"excludedPatterns\": [\n",
    );
    fixture.stand_in(EMPTY_OUTPUTS);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let errors: String = stderr_text(&output);
    assert!(errors.contains("duplicate-prose.config.jsonc"));
    assert!(errors.contains("cannot read settings"));
    assert!(errors.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a missing `file-enforcer outputs` command stops the run with an error naming the command.
/// Why:
///     The scan may never proceed without the generated-path list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing file-enforcer outputs stops the run', () => { ... });
/// ```
#[test]
fn a_missing_file_enforcer_outputs_command_stops_the_run_with_an_error() {
    let fixture: Fixture = Fixture::new("missing-file-enforcer");
    write_empty_settings(&fixture);
    fixture.write("kept.md", format!("{}\n", enough_words("kept")).as_str());
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "kept.md"]);
    let path: OsString = Fixture::path_without_file_enforcer();
    let output: Output = fixture.run(path.as_os_str());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let errors: String = stderr_text(&output);
    assert!(errors.contains("file-enforcer outputs"));
    assert!(errors.contains("cannot run the command"));
    assert!(errors.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a failing `file-enforcer outputs` command stops the run with its stderr and the fix.
/// Why:
///     A list from a failed command is incomplete and must not be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a failing file-enforcer outputs stops the run', () => { ... });
/// ```
#[test]
fn a_failing_file_enforcer_outputs_command_stops_the_run_with_an_error() {
    let fixture: Fixture = Fixture::new("failing-file-enforcer");
    write_empty_settings(&fixture);
    fixture.write("kept.md", format!("{}\n", enough_words("kept")).as_str());
    fixture.stand_in("echo \"fixture producer failure\" >&2\nexit 7");
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "kept.md"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let errors: String = stderr_text(&output);
    assert!(errors.contains("file-enforcer outputs"));
    assert!(errors.contains("exited with status"));
    assert!(errors.contains("fixture producer failure"));
    assert!(errors.contains("fix file-enforcer outputs"));
    assert!(errors.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a malformed output line from the stand-in stops the run and names the line.
/// Why:
///     A producer that prints non-JSON must fail before any file is scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a malformed file-enforcer outputs line stops the run', () => { ... });
/// ```
#[test]
fn a_malformed_file_enforcer_outputs_line_stops_the_run_with_an_error() {
    let fixture: Fixture = Fixture::new("malformed-file-enforcer");
    write_empty_settings(&fixture);
    fixture.write("kept.md", format!("{}\n", enough_words("kept")).as_str());
    fixture.stand_in("printf '%s\\n' 'not json'");
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "kept.md"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let errors: String = stderr_text(&output);
    assert!(errors.contains("file-enforcer outputs"));
    assert!(errors.contains("line 1"));
    assert!(errors.contains("is not JSON"));
}

/// What:
///     Checks that only Git-tracked Markdown files are read.
/// Why:
///     An untracked draft in the same folder must not become a passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only tracked Markdown files are read', () => { ... });
/// ```
#[test]
fn only_tracked_markdown_files_are_read() {
    let fixture: Fixture = Fixture::new("tracked-only");
    write_empty_settings(&fixture);
    let tracked_text: String = enough_words("tracked");
    fixture.write("tracked.md", format!("{tracked_text}\n").as_str());
    fixture.write(
        "untracked.md",
        format!("{}\n", enough_words("untracked")).as_str(),
    );
    fixture.write(
        "tracked.txt",
        format!("{}\n", enough_words("textfile")).as_str(),
    );
    fixture.stand_in(EMPTY_OUTPUTS);
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "tracked.md", "tracked.txt"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(output.status.success(), "stderr: {}", stderr_text(&output));
    let records: Vec<Value> = json_lines(&output);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["path"], "tracked.md");
    assert_eq!(records[0]["text"], tracked_text);
}

/// What:
///     Checks that `wholeFile:true` paths are excluded while `wholeFile:false` paths stay in the scan.
/// Why:
///     Only a generated path that replaces the whole file is omitted from comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('whole-file generated paths are left out and other lines are not', () => { ... });
/// ```
#[test]
fn whole_file_generated_paths_are_left_out_and_other_output_lines_are_not() {
    let fixture: Fixture = Fixture::new("whole-file-generated");
    write_empty_settings(&fixture);
    fixture.write(
        "generated.md",
        format!("{}\n", enough_words("generated")).as_str(),
    );
    let partial_text: String = enough_words("partial");
    fixture.write("partial.md", format!("{partial_text}\n").as_str());
    fixture.stand_in(
        "printf '%s\\n' '{\"type\":\"outputs\",\"code\":\"generated-path\",\"path\":\"generated.md\",\"wholeFile\":true}' '{\"type\":\"outputs\",\"code\":\"generated-path\",\"path\":\"partial.md\",\"wholeFile\":false}' '{\"type\":\"summary\",\"count\":2}'",
    );
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "generated.md", "partial.md"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(output.status.success(), "stderr: {}", stderr_text(&output));
    let records: Vec<Value> = json_lines(&output);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["path"], "partial.md");
    assert_eq!(records[0]["text"], partial_text);
}

/// What:
///     Checks that a never-compared pair naming an untracked file stops the run and names the entry and file.
/// Why:
///     The brief requires this run to check the pairs,
///     not only store them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('never-compared pairs are checked against tracked Markdown', () => { ... });
/// ```
#[test]
fn never_compared_pairs_are_checked_against_tracked_markdown() {
    let fixture: Fixture = Fixture::new("bad-pair");
    fixture.write(
        "duplicate-prose.config.jsonc",
        "{\n  // No exclusions in this fixture.\n  \"excludedPatterns\": [],\n  // This pair names a file that is not tracked.\n  \"neverComparedPairs\": [[\"AGENTS.md\", \"missing.md\"]]\n}\n",
    );
    fixture.write(
        "AGENTS.md",
        format!("{}\n", enough_words("agents")).as_str(),
    );
    fixture.stand_in(EMPTY_OUTPUTS);
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "AGENTS.md"]);
    let path: OsString = fixture.path_with_stand_in();
    let output: Output = fixture.run(path.as_os_str());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let errors: String = stderr_text(&output);
    assert!(errors.contains("duplicate-prose.config.jsonc"));
    assert!(errors.contains("neverComparedPairs[0]"));
    assert!(errors.contains("missing.md"));
    assert!(errors.contains("not a file Git tracks"));
    assert!(errors.contains("run duplicate-prose again"));
}
