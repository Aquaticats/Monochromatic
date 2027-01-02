#![cfg(unix)]

//! What:
//!     Binary-boundary tests for `duplicate-prose report`.
//! Why:
//!     Grouping,
//!     dismissal,
//!     ordering,
//!     JSON lines and missing-data failures only show when the built command runs in a real Git fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report-command.test.ts: build a fixture repo, insert vectors and scores, run the command.
//! ```

use monochromatic_empty_home as _;

/// Import the statement cutter for planting step 5 statement scores.
/// What:
///     `statements_of_place` cuts a place text into statements with paragraph indices;
///     its sibling is the place rule in the crate root.
/// Why:
///     Fixture score rows must key the same statement texts the report asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace } from '../src/statements.ts';
/// ```
use monochromatic_duplicate_prose::statements::statements_of_place;
/// Import the crate's public names and settings.
/// What:
///     These are the database names,
///     model names,
///     instruction and report settings the command uses;
///     their siblings are the private module helpers.
/// Why:
///     Tests derive fixture keys and expected values from these names instead of repeating literals.
use monochromatic_duplicate_prose::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    DEFAULT_REPORT_FROM,
    IGNORE_FILE_NAME,
    MINIMUM_PASSAGE_WORDS,
    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    PLACE_RULE_SHOW_CUTOFF,
    REPORT_PASSAGE_TEXT_CHARS,
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
    SCHEMA_VERSION,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
};
/// Import the vector collection that quantizes fixture vectors.
/// What:
///     `Vectors` turns float vectors into the signed bytes SQLite stores;
///     its sibling `Neighbour` is a search answer entry.
/// Why:
///     Fixture vectors must match what the real embed command stores.
use monochromatic_nearest_vectors::Vectors;
/// Import the SQLite connection and parameter macro to plant fixture rows.
/// What:
///     `Connection` opens the fixture database and `params!` binds query values;
///     its sibling `Transaction` groups writes.
/// Why:
///     The report reads vectors and scores the earlier commands would have stored.
use rusqlite::{
    Connection,
    params,
};
/// Import the JSON value reader for checking printed lines.
/// What:
///     `serde_json::Value` reads each stdout line and lets a test inspect fields;
///     its sibling `serde_json::from_str::<Record>` would need typed test structs.
/// Why:
///     The report's public contract is plain text or JSON Lines.
use serde_json::Value;
/// Import the SHA-256 hasher that builds the database text keys.
/// What:
///     `Sha256` and `Digest` hash one passage text into the 32-byte key;
///     its sibling `Sha1` has a shorter digest.
/// Why:
///     Fixture score rows must use the same key the program reads.
use sha2::{
    Digest,
    Sha256,
};
/// Import the owned and borrowed OS string types for PATH values.
/// What:
///     `OsString` owns a PATH string and `OsStr` borrows one;
///     their siblings `String` and `&str` are UTF-8 text only.
/// Why:
///     PATH must reach the child process and include the stand-in folder.
use std::ffi::OsString;
/// Import file operations for fixture repositories and stand-in programs.
/// What:
///     `std::fs` creates fixture files,
///     folders and executable bits;
///     its sibling `std::fs::File` is an open file handle.
/// Why:
///     Each test builds a tiny Git checkout and a stand-in `file-enforcer` script.
use std::fs;
/// Import `PermissionsExt` for setting the stand-in script executable on Unix.
/// What:
///     `set_mode(0o755)` sets the permission bits a shell script needs;
///     its siblings describe owner and group bits separately.
/// Why:
///     The operating system starts the stand-in script only when its executable bit is set.
use std::os::unix::fs::PermissionsExt as _;
/// Import owned and borrowed path types.
/// What:
///     `Path` borrows a file system path and `PathBuf` owns one;
///     their siblings are `&str` and `String`.
/// Why:
///     Fixture folders own their repo and bin paths,
///     and helpers borrow them for child directories.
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
///     and `TempDir` deletes it when dropped;
///     its sibling `tempdir()` uses the system temporary folder.
/// Why:
///     A failed assertion must not leave a fixture repository behind.
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     A disposable folder holding one fixture repository and one stand-in bin folder.
/// Why:
///     Each test gets its own repo and PATH so parallel tests cannot see each other's files.
struct Fixture {
    /// The disposable parent folder that deletes both subfolders on drop.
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
impl Fixture {
    /// Makes an empty fixture repository and bin folder under Cargo's build directory.
    fn new(label: &str) -> Fixture {
        // The prefix names the test that made the folder, so a leftover is easy to trace.
        let prefix: String = format!("duplicate-prose-report-{label}-");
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

    /// Writes one file under the fixture repository,
    /// creating parent folders.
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

    /// Runs one git command inside the fixture repository with isolated configuration.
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
            .env(
                "GIT_CONFIG_GLOBAL",
                monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
            )
            .status()
            .expect("start git in the fixture repository");
        assert!(status.success(), "git {args:?} must succeed");
    }

    /// Writes an executable stand-in `file-enforcer` script in the fixture bin folder.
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

    /// Builds a PATH with the fixture bin folder first and the caller's PATH after it.
    fn path_with_stand_in(&self) -> OsString {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for the test");
        let mut path: OsString = OsString::from(self.bin.as_os_str());
        path.push(":");
        path.push(original_path);
        return path;
    }

    /// Builds the command that runs `duplicate-prose report` in this fixture.
    fn report_command(
        &self,
        args: &[&str],
    ) -> Command {
        let path: OsString = self.path_with_stand_in();
        let mut command = Command::new(env!("CARGO_BIN_EXE_duplicate-prose"));
        command
            .arg("report")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.repo);
        return command;
    }

    /// Runs `duplicate-prose report` to completion and returns its captured streams.
    fn run_report(
        &self,
        args: &[&str],
    ) -> Output {
        return self
            .report_command(args)
            .output()
            .expect("run duplicate-prose report in the fixture repository");
    }

    /// Returns the database path at the repository root.
    fn database_path(&self) -> PathBuf {
        return self.repo.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME);
    }

    /// Opens the fixture database for planting and assertions.
    fn open_database(&self) -> Connection {
        return Connection::open(self.database_path()).expect("open the fixture database");
    }

    /// Creates a schema version 3 fixture database with all tables.
    fn create_database(&self) {
        let database_path: PathBuf = self.database_path();
        fs::create_dir_all(
            database_path
                .parent()
                .expect("the database path has a parent folder"),
        )
        .expect("make the database folder");
        let connection: Connection =
            Connection::open(&database_path).expect("create the fixture database");
        let sql: String = format!(
            "CREATE TABLE vectors (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                text_sha256 BLOB NOT NULL,
                vector BLOB NOT NULL,
                UNIQUE (model, text_sha256)
            );
            CREATE TABLE requests (
                id INTEGER PRIMARY KEY,
                requested_at TEXT NOT NULL,
                model TEXT NOT NULL,
                text_count INTEGER NOT NULL,
                tokens INTEGER NOT NULL,
                us_dollars REAL NOT NULL
            );
            CREATE TABLE rerank_score_keys (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                instruction TEXT NOT NULL,
                UNIQUE (model, instruction)
            );
            CREATE TABLE rerank_scores (
                score_key_id INTEGER NOT NULL,
                query_sha256 BLOB NOT NULL,
                document_sha256 BLOB NOT NULL,
                score REAL NOT NULL,
                PRIMARY KEY (score_key_id, query_sha256, document_sha256)
            ) WITHOUT ROWID;
            PRAGMA user_version = {SCHEMA_VERSION};"
        );
        connection
            .execute_batch(sql.as_str())
            .expect("create the version 3 schema");
    }

    /// Stores one fixture vector for a passage text along one axis.
    fn insert_vector_at(
        &self,
        text: &str,
        axis: usize,
    ) {
        let mut vectors: Vectors =
            Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 1).expect("the model width is nonzero");
        let mut values: Vec<f32> = vec![0.0; VOYAGE_VECTOR_WIDTH];
        values[axis] = 1.0;
        vectors
            .add_f32(values.as_slice())
            .expect("the fixture vector quantizes");
        let bytes: Vec<u8> = vectors
            .bytes_of(0)
            .expect("index zero exists")
            .iter()
            .map(|value| return *value as u8)
            .collect();
        self.open_database()
            .execute(
                "INSERT OR REPLACE INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
                params![VOYAGE_MODEL, text_hash(text), bytes],
            )
            .expect("insert one fixture vector");
    }

    /// Stores one fixture vector for a passage text along the first axis.
    fn insert_vector(
        &self,
        text: &str,
    ) {
        self.insert_vector_at(text, 0);
    }

    /// Stores one directional rerank score.
    fn insert_score(
        &self,
        query_text: &str,
        document_text: &str,
        model: &str,
        instruction: &str,
        score: f64,
    ) {
        let connection: Connection = self.open_database();
        connection
            .execute(
                "INSERT OR IGNORE INTO rerank_score_keys (model, instruction) VALUES (?1, ?2)",
                params![model, instruction],
            )
            .expect("insert one fixture rerank score key");
        connection
            .execute(
                "INSERT OR REPLACE INTO rerank_scores (score_key_id, query_sha256, document_sha256, score) VALUES ((SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2), ?3, ?4, ?5)",
                params![
                    model,
                    instruction,
                    text_hash(query_text),
                    text_hash(document_text),
                    score
                ],
            )
            .expect("insert one fixture rerank score");
    }

    /// Stores both directions of one model's score for an unordered pair.
    fn insert_pair_score(
        &self,
        first_text: &str,
        second_text: &str,
        model: &str,
        instruction: &str,
        score: f64,
    ) {
        self.insert_score(first_text, second_text, model, instruction, score);
        self.insert_score(second_text, first_text, model, instruction, score);
    }

    /// Stores the first-model scores of a pair.
    fn insert_lite_pair(
        &self,
        first_text: &str,
        second_text: &str,
        score: f64,
    ) {
        self.insert_pair_score(
            first_text,
            second_text,
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            score,
        );
    }

    /// Stores the instructed second-model scores of a pair.
    fn insert_instructed_pair(
        &self,
        first_text: &str,
        second_text: &str,
        score: f64,
    ) {
        self.insert_pair_score(
            first_text,
            second_text,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            score,
        );
    }

    /// Stores step 3 and step 4 scores above their cut-offs and one statement score for every statement.
    fn insert_scored_pair(
        &self,
        first_text: &str,
        second_text: &str,
        instructed_score: f64,
    ) {
        self.insert_scored_pair_with_statement_score(
            first_text,
            second_text,
            instructed_score,
            HIGH_STATEMENT_SCORE,
        );
    }

    /// Stores one complete scored pair with the same step 5 statement score on every statement.
    fn insert_scored_pair_with_statement_score(
        &self,
        first_text: &str,
        second_text: &str,
        instructed_score: f64,
        statement_score: f64,
    ) {
        self.insert_lite_pair(
            first_text,
            second_text,
            PLACE_RULE_FIRST_PASS_LITE_AT_LEAST + 0.05,
        );
        self.insert_instructed_pair(first_text, second_text, instructed_score);
        for statement in statements_of_place(first_text) {
            self.insert_score(
                statement.text.as_str(),
                second_text,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_SAYS,
                statement_score,
            );
        }
        for statement in statements_of_place(second_text) {
            self.insert_score(
                statement.text.as_str(),
                first_text,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_SAYS,
                statement_score,
            );
        }
    }

    /// Stores one directional step 5 statement score.
    fn insert_says_score(
        &self,
        statement_text: &str,
        document_text: &str,
        score: f64,
    ) {
        self.insert_score(
            statement_text,
            document_text,
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            score,
        );
    }

    /// Stores many first-model pairs in one transaction for large report fixtures.
    fn insert_lite_pairs(
        &self,
        pairs: &[(&str, &str, f64)],
    ) {
        let mut connection: Connection = self.open_database();
        let transaction = connection
            .transaction()
            .expect("start the fixture score transaction");
        {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO rerank_score_keys (model, instruction) VALUES (?1, ?2)",
                    params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE],
                )
                .expect("insert the fixture lite score key");
            let score_key_id: i64 = transaction
                .query_row(
                    "SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2",
                    params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE],
                    |row| return row.get::<_, i64>(0),
                )
                .expect("read the fixture lite score key");
            let mut insert = transaction
                .prepare(
                    "INSERT OR REPLACE INTO rerank_scores (score_key_id, query_sha256, document_sha256, score) VALUES (?1, ?2, ?3, ?4)",
                )
                .expect("prepare the fixture score insert");
            for (first_text, second_text, score) in pairs {
                insert
                    .execute(params![
                        score_key_id,
                        text_hash(first_text),
                        text_hash(second_text),
                        *score
                    ])
                    .expect("insert one forward fixture lite score");
                insert
                    .execute(params![
                        score_key_id,
                        text_hash(second_text),
                        text_hash(first_text),
                        *score
                    ])
                    .expect("insert one reverse fixture lite score");
            }
        }
        transaction
            .commit()
            .expect("commit the fixture lite scores");
    }
}

/// What:
///     Turns stderr bytes into lossy text for assertion messages.
fn stderr_text(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).to_string();
}

/// What:
///     Turns stdout bytes into UTF-8 text,
///     failing the test if the program cut a character.
fn stdout_text(output: &Output) -> String {
    return String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8 text");
}

/// What:
///     Decodes stdout as UTF-8 JSON lines.
fn json_lines(output: &Output) -> Vec<Value> {
    return stdout_text(output)
        .lines()
        .map(|line| return serde_json::from_str::<Value>(line).expect("stdout line is JSON"))
        .collect::<Vec<Value>>();
}

/// What:
///     The step 5 statement score planted on every statement unless a test asks for another.
/// Why:
///     A high statement score keeps a fixture pair above the report cut-off
///     while the test varies step 3 or step 4 scores.
const HIGH_STATEMENT_SCORE: f64 = 0.8;

/// What:
///     Builds a passage of enough distinct words for a test file.
fn passage_text(label: &str) -> String {
    return words_text(label, MINIMUM_PASSAGE_WORDS);
}

/// What:
///     Builds a space-separated text of the requested number of distinct words.
/// Why:
///     Tests need paragraphs just over the 12-word place minimum and statements short enough to print whole.
fn words_text(
    label: &str,
    count: usize,
) -> String {
    return (0..count)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Computes the 32-byte SHA-256 of one text for database rows.
fn text_hash(text: &str) -> [u8; 32] {
    return Sha256::digest(text.as_bytes()).into();
}

/// What:
///     Creates a fixture with settings,
///     the stand-in and the listed tracked files.
fn fixture_with(
    label: &str,
    files: &[(&str, &str)],
    settings: &str,
) -> Fixture {
    let fixture: Fixture = Fixture::new(label);
    fixture.write("duplicate-prose.config.jsonc", settings);
    fixture.stand_in(":");
    let mut added: Vec<&str> = vec!["duplicate-prose.config.jsonc"];
    for (path, text) in files {
        let content: String = format!("{text}\n");
        fixture.write(path, content.as_str());
        added.push(path);
    }
    fixture.git(&["init", "--quiet"]);
    let mut add_args: Vec<&str> = vec!["add", "--"];
    add_args.extend(added.iter());
    fixture.git(add_args.as_slice());
    return fixture;
}

/// What:
///     Runs the report and asserts success with empty stderr.
fn expect_success(output: &Output) {
    assert!(output.status.success(), "stderr: {}", stderr_text(output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr_text(output));
}

/// What:
///     Reads the first `group <id> score <value>` identifier from plain output.
fn first_group_id(output: &Output) -> String {
    let text: String = stdout_text(output);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("group ") {
            let identifier: &str = rest
                .split_whitespace()
                .next()
                .expect("a group line carries an identifier");
            return identifier.to_string();
        }
    }
    panic!("no group line in report:\n{text}");
}

/// What:
///     Checks a group identifier is hexadecimal digits of the named width.
fn assert_group_id(identifier: &str) {
    assert_eq!(
        identifier.len(),
        monochromatic_duplicate_prose::GROUP_ID_HEX_DIGITS
    );
    assert!(
        identifier
            .chars()
            .all(|character| return character.is_ascii_hexdigit()),
        "identifier {identifier:?} is hexadecimal"
    );
}

/// What:
///     Checks three passages whose pairs join through the middle passage form one group.
#[test]
fn three_passages_joined_through_one_form_one_group() {
    let text_a: String = passage_text("alpha");
    let text_b: String = passage_text("beta");
    let text_c: String = passage_text("gamma");
    let fixture: Fixture = fixture_with(
        "joined",
        &[
            ("a.md", text_a.as_str()),
            ("b.md", text_b.as_str()),
            ("c.md", text_c.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_vector(text_a.as_str());
    fixture.insert_vector(text_b.as_str());
    fixture.insert_vector(text_c.as_str());
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.80);
    fixture.insert_scored_pair(text_b.as_str(), text_c.as_str(), 0.75);
    fixture.insert_lite_pair(text_a.as_str(), text_c.as_str(), 0.10);
    let before: Vec<u8> = fs::read(fixture.database_path()).expect("read the fixture database");
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(
        text.starts_with("groups: 1, places: 3, files: 3, dismissed: 0\n"),
        "first line differs:\n{text}"
    );
    assert!(
        text.lines()
            .any(|line| return line.starts_with("group ") && line.contains(" score ")),
        "group keeps its score line:\n{text}"
    );
    assert!(
        text.contains("  a.md:1: "),
        "first file passage addressed:\n{text}"
    );
    assert!(
        text.contains("  b.md:1: "),
        "middle file passage addressed:\n{text}"
    );
    assert!(
        text.contains("  c.md:1: "),
        "third file passage addressed:\n{text}"
    );
    let identifier: String = first_group_id(&output);
    assert_group_id(identifier.as_str());
    let after: Vec<u8> = fs::read(fixture.database_path()).expect("read the fixture database");
    assert_eq!(
        before, after,
        "the report must leave the database byte for byte as it was"
    );
}

/// What:
///     Checks two groups with nearly the same score put the far-apart files first.
#[test]
fn groups_with_nearly_the_same_score_put_far_apart_files_first() {
    let text_a: String = passage_text("nearalpha");
    let text_b: String = passage_text("nearbeta");
    let text_c: String = passage_text("faralpha");
    let text_d: String = passage_text("farbeta");
    let fixture: Fixture = fixture_with(
        "distance",
        &[
            ("near/one.md", text_a.as_str()),
            ("near/two.md", text_b.as_str()),
            ("deep/x/y/far.md", text_c.as_str()),
            ("far-root.md", text_d.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    for text in [&text_a, &text_b, &text_c, &text_d] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.800);
    fixture.insert_scored_pair(text_c.as_str(), text_d.as_str(), 0.799);
    for (left, right) in [
        (&text_a, &text_c),
        (&text_a, &text_d),
        (&text_b, &text_c),
        (&text_b, &text_d),
    ] {
        fixture.insert_lite_pair(left.as_str(), right.as_str(), 0.10);
    }
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(
        text.starts_with("groups: 2, places: 4, files: 4, dismissed: 0\n"),
        "first line differs:\n{text}"
    );
    let far_position: usize = text
        .find("deep/x/y/far.md")
        .expect("far-apart group appears");
    let near_position: usize = text.find("near/one.md").expect("near group appears");
    assert!(
        far_position < near_position,
        "far-apart group must come before near group:\n{text}"
    );
}

/// What:
///     Checks dismissal hides a group,
///     survives lines added before its passage,
///     and stops hiding when the text changes.
#[test]
fn dismissed_group_stays_hidden_when_lines_move_and_returns_when_text_changes() {
    let text_a: String = passage_text("left");
    let text_b: String = passage_text("right");
    let fixture: Fixture = fixture_with(
        "dismiss",
        &[("one.md", text_a.as_str()), ("two.md", text_b.as_str())],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_vector(text_a.as_str());
    fixture.insert_vector(text_b.as_str());
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.85);
    let first: Output = fixture.run_report(&[]);
    expect_success(&first);
    let identifier: String = first_group_id(&first);
    fixture.write(
        IGNORE_FILE_NAME,
        format!("{identifier} # deliberate copy between two files\n").as_str(),
    );
    let dismissed: Output = fixture.run_report(&[]);
    expect_success(&dismissed);
    let dismissed_text: String = stdout_text(&dismissed);
    assert!(
        dismissed_text.starts_with("groups: 0, places: 0, files: 0, dismissed: 1\n"),
        "dismissed summary differs:\n{dismissed_text}"
    );
    assert!(
        !dismissed_text.contains("group "),
        "dismissed group must not print:\n{dismissed_text}"
    );
    assert!(
        !dismissed_text.contains(identifier.as_str()),
        "a matched dismissal is not named as unmatched:\n{dismissed_text}"
    );
    fixture.write("one.md", format!("# Heading\n\n{text_a}\n").as_str());
    let moved: Output = fixture.run_report(&[]);
    expect_success(&moved);
    let moved_text: String = stdout_text(&moved);
    assert!(
        moved_text.starts_with("groups: 0, places: 0, files: 0, dismissed: 1\n"),
        "moving lines must not bring the group back:\n{moved_text}"
    );
    let changed: String = passage_text("changed");
    fixture.write("one.md", changed.as_str());
    fixture.insert_vector(changed.as_str());
    fixture.insert_scored_pair(changed.as_str(), text_b.as_str(), 0.85);
    let returned: Output = fixture.run_report(&[]);
    expect_success(&returned);
    let returned_text: String = stdout_text(&returned);
    assert!(
        returned_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"),
        "changed text must bring a new group back:\n{returned_text}"
    );
    let returned_identifier: String = first_group_id(&returned);
    assert_ne!(returned_identifier, identifier);
    assert!(
        returned_text
            .contains(format!("{IGNORE_FILE_NAME}: {identifier} matches no group").as_str()),
        "old dismissal must be named for cleanup:\n{returned_text}"
    );
}

/// What:
///     Checks dismissal stops hiding a group when its file path changes.
#[test]
fn dismissed_group_returns_when_a_file_path_changes() {
    let text_a: String = passage_text("pathleft");
    let text_b: String = passage_text("pathright");
    let fixture: Fixture = fixture_with(
        "pathchange",
        &[("one.md", text_a.as_str()), ("two.md", text_b.as_str())],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_vector(text_a.as_str());
    fixture.insert_vector(text_b.as_str());
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.85);
    let first: Output = fixture.run_report(&[]);
    expect_success(&first);
    let identifier: String = first_group_id(&first);
    fixture.write(
        IGNORE_FILE_NAME,
        format!("{identifier} # deliberate copy to ignore\n").as_str(),
    );
    let dismissed: Output = fixture.run_report(&[]);
    expect_success(&dismissed);
    assert!(stdout_text(&dismissed).starts_with("groups: 0, places: 0, files: 0, dismissed: 1\n"));
    fs::create_dir_all(fixture.repo.join("deep")).expect("make destination folder");
    fixture.git(&["mv", "--", "two.md", "deep/two.md"]);
    let moved: Output = fixture.run_report(&[]);
    expect_success(&moved);
    let moved_text: String = stdout_text(&moved);
    assert!(
        moved_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"),
        "path change must bring the group back:\n{moved_text}"
    );
    assert_ne!(first_group_id(&moved), identifier);
    assert!(
        moved_text.contains(format!("{IGNORE_FILE_NAME}: {identifier} matches no group").as_str())
    );
}

/// What:
///     Checks a dismissal without a reason fails and names the file and line.
#[test]
fn a_dismissal_without_a_reason_is_an_error() {
    let fixture: Fixture = fixture_with(
        "noreason",
        &[],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.write(IGNORE_FILE_NAME, "abcdef012345\n");
    let bare: Output = fixture.run_report(&[]);
    assert!(!bare.status.success(), "bare dismissal must fail");
    let bare_error: String = stderr_text(&bare);
    assert!(
        bare_error.contains(IGNORE_FILE_NAME),
        "error names file: {bare_error}"
    );
    assert!(
        bare_error.contains("line 1"),
        "error names line: {bare_error}"
    );
    assert!(
        bare_error.contains("no reason"),
        "error names reason: {bare_error}"
    );
    fixture.write(IGNORE_FILE_NAME, "abcdef012345 #\n");
    let empty_reason: Output = fixture.run_report(&[]);
    assert!(!empty_reason.status.success(), "empty reason must fail");
    assert!(stderr_text(&empty_reason).contains("no reason"));
}

/// What:
///     Checks a dismissal identifier that matches no group is named in the report.
#[test]
fn a_dismissal_that_matches_nothing_is_named() {
    let text_a: String = passage_text("matchleft");
    let text_b: String = passage_text("matchright");
    let fixture: Fixture = fixture_with(
        "unmatched",
        &[("one.md", text_a.as_str()), ("two.md", text_b.as_str())],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_vector(text_a.as_str());
    fixture.insert_vector(text_b.as_str());
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.85);
    fixture.write(
        IGNORE_FILE_NAME,
        "deadbeefcafe # old group that no longer exists\n",
    );
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"));
    assert!(
        text.contains(format!("{IGNORE_FILE_NAME}: deadbeefcafe matches no group").as_str()),
        "unmatched dismissal must be named:\n{text}"
    );
}

/// What:
///     Checks passages and pairs without a score are counted while the rest is shown.
/// Why:
///     Other sessions edit documents all the time,
///     so a report that refused to start over one new paragraph would never start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what has no score yet is counted and the rest is shown', () => { ... });
/// ```
#[test]
fn what_has_no_score_yet_is_counted_and_the_rest_is_shown() {
    let text_a: String = passage_text("knownleft");
    let text_b: String = passage_text("knownright");
    let text_c: String = passage_text("waiting");
    let text_d: String = passage_text("brandnew");
    let fixture: Fixture = fixture_with(
        "notscored",
        &[
            ("a.md", text_a.as_str()),
            ("b.md", text_b.as_str()),
            ("c.md", text_c.as_str()),
            ("d.md", text_d.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    let without_database: Output = fixture.run_report(&[]);
    expect_success(&without_database);
    let empty: String = stdout_text(&without_database);
    assert!(
        empty.contains("not compared yet: places: 4, pairs: 0; run duplicate-prose score"),
        "every place waits:\n{empty}"
    );
    fixture.create_database();
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.80);
    fixture.insert_lite_pair(
        text_a.as_str(),
        text_c.as_str(),
        PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    );
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(
        text.starts_with(
            "groups: 1, places: 2, files: 2, dismissed: 0\nnot compared yet: places: 1, pairs: 1; run duplicate-prose score"
        ),
        "first lines differ:\n{text}"
    );
    let as_json: Output = fixture.run_report(&["--json"]);
    expect_success(&as_json);
    let lines: Vec<Value> = json_lines(&as_json);
    assert_eq!(lines[0]["placesNotScored"], 1);
    assert_eq!(lines[0]["pairsNotScored"], 1);
    fixture.insert_instructed_pair(text_a.as_str(), text_c.as_str(), 0.10);
    fixture.insert_lite_pair(text_a.as_str(), text_d.as_str(), 0.10);
    let complete: String = stdout_text(&fixture.run_report(&[]));
    assert!(
        !complete.contains("not compared yet"),
        "nothing waits:\n{complete}"
    );
}

/// What:
///     Checks a text that stands in several files is printed once,
///     and its other places name the first one.
/// Why:
///     One note stood in more than thirty files in the first report over this repository,
///     and its repeated text hid everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an equal text is printed once', () => { ... });
/// ```
#[test]
fn an_equal_text_is_printed_once() {
    let shared: String = passage_text("sharednote");
    let fixture: Fixture = fixture_with(
        "printedonce",
        &[
            ("a.md", shared.as_str()),
            ("b.md", shared.as_str()),
            ("c.md", shared.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    // The report cuts a long text,
    // so the words it surely starts with are looked for.
    let start: &str = shared
        .split_once(" sharednote3")
        .expect("the text holds a fourth word")
        .0;
    assert_eq!(text.matches(start).count(), 1, "printed again:\n{text}");
    assert!(
        text.contains("  b.md:1: (top)\n    the same text as a.md:1\n"),
        "{text}"
    );
    assert!(
        text.contains("  c.md:1: (top)\n    the same text as a.md:1\n"),
        "{text}"
    );
}

/// What:
///     Checks a chain whose neighbours all match shows its last pair in a group of its own.
/// Why:
///     The last passage pairs with one of three and does not join them,
///     yet its pair is over the cut-off,
///     and a reported pair must not get lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair that joins no larger group is still shown', () => { ... });
/// ```
#[test]
fn a_pair_that_joins_no_larger_group_is_still_shown() {
    let text_a: String = passage_text("linkone");
    let text_b: String = passage_text("linktwo");
    let text_c: String = passage_text("linkthree");
    let text_d: String = passage_text("linkfour");
    let fixture: Fixture = fixture_with(
        "chainpair",
        &[
            ("a.md", text_a.as_str()),
            ("b.md", text_b.as_str()),
            ("c.md", text_c.as_str()),
            ("d.md", text_d.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.90);
    fixture.insert_scored_pair(text_b.as_str(), text_c.as_str(), 0.85);
    fixture.insert_scored_pair(text_c.as_str(), text_d.as_str(), 0.80);
    let output: Output = fixture.run_report(&["--json"]);
    expect_success(&output);
    let lines: Vec<Value> = json_lines(&output);
    assert_eq!(lines[0]["groups"], 2);
    // The third place stands in both groups and is counted once.
    assert_eq!(lines[0]["places"], 4);
    let paths_of = |group: &Value| -> Vec<String> {
        return group["places"]
            .as_array()
            .expect("a group lists its places")
            .iter()
            .map(|place| return place["path"].as_str().unwrap_or_default().to_string())
            .collect();
    };
    assert_eq!(paths_of(&lines[1]), ["a.md", "b.md", "c.md"]);
    assert_eq!(paths_of(&lines[2]), ["c.md", "d.md"]);
}

/// What:
///     Checks plain text cuts long non-ASCII text without breaking a character,
///     equal texts in different files are reported,
///     and JSON lines keep the whole texts.
#[test]
fn plain_text_cuts_non_ascii_safely_and_json_keeps_whole_texts() {
    let long_word: String = "é".repeat(30);
    let long_text: String = (0..MINIMUM_PASSAGE_WORDS)
        .map(|_| return long_word.as_str())
        .collect::<Vec<&str>>()
        .join(" ");
    let fixture: Fixture = fixture_with(
        "equaltext",
        &[
            ("alpha.md", long_text.as_str()),
            ("beta/one.md", long_text.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_vector(long_text.as_str());
    let plain: Output = fixture.run_report(&[]);
    expect_success(&plain);
    let plain_text: String = stdout_text(&plain);
    assert!(
        plain_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"),
        "equal texts make one group:\n{plain_text}"
    );
    let expected_prefix: String = long_text
        .chars()
        .take(REPORT_PASSAGE_TEXT_CHARS)
        .collect::<String>()
        + "...";
    let place_lines: Vec<&str> = plain_text
        .lines()
        .filter(|line| return line.starts_with("  ") && !line.starts_with("    "))
        .collect();
    assert_eq!(place_lines.len(), 2, "both places appear:\n{plain_text}");
    // The first place shows its statement; the second names the first place because both texts are equal.
    let statement_lines: Vec<&str> = plain_text
        .lines()
        .filter(|line| return line.starts_with("    \""))
        .collect();
    assert_eq!(
        statement_lines.len(),
        1,
        "only the first place shows its statement:\n{plain_text}"
    );
    let displayed: &str = statement_lines[0].trim().trim_matches('"');
    assert_eq!(displayed, expected_prefix, "cut keeps whole characters");
    assert!(
        !displayed.contains('\u{fffd}'),
        "no broken character marker"
    );
    let json: Output = fixture.run_report(&["--json"]);
    expect_success(&json);
    let lines: Vec<Value> = json_lines(&json);
    assert_eq!(lines.len(), 2, "summary line and one group line");
    assert_eq!(lines[0]["groups"], 1);
    assert_eq!(lines[0]["places"], 2);
    assert_eq!(lines[0]["files"], 2);
    assert_eq!(lines[0]["dismissed"], 0);
    assert_eq!(lines[1]["score"], 1.0);
    assert_group_id(lines[1]["id"].as_str().expect("group id is text"));
    let places: &Vec<Value> = lines[1]["places"]
        .as_array()
        .expect("group places is an array");
    assert_eq!(places.len(), 2);
    for place in places {
        assert_eq!(
            place["text"].as_str().expect("place text is text"),
            long_text,
            "JSON keeps the whole text"
        );
        assert_eq!(
            place["statement"]
                .as_str()
                .expect("place statement is text"),
            long_text,
            "JSON keeps the whole chosen statement"
        );
        assert_eq!(place["titles"], "(top)");
        assert_eq!(place["line"], 1);
    }
}

/// What:
///     Checks the default 0.720 cut-off and `--from` changing it for one run.
#[test]
fn the_default_cut_off_reports_at_or_above_and_from_changes_it() {
    let high_a: String = passage_text("highalpha");
    let high_b: String = passage_text("highbeta");
    let low_a: String = passage_text("lowalpha");
    let low_b: String = passage_text("lowbeta");
    let fixture: Fixture = fixture_with(
        "cutoff",
        &[
            ("g1/a.md", high_a.as_str()),
            ("g1/b.md", high_b.as_str()),
            ("g2/a.md", low_a.as_str()),
            ("g2/b.md", low_b.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    for text in [&high_a, &high_b, &low_a, &low_b] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_scored_pair(high_a.as_str(), high_b.as_str(), 0.80);
    fixture.insert_scored_pair_with_statement_score(low_a.as_str(), low_b.as_str(), 0.80, 0.10);
    for (left, right) in [
        (&high_a, &low_a),
        (&high_a, &low_b),
        (&high_b, &low_a),
        (&high_b, &low_b),
    ] {
        fixture.insert_lite_pair(left.as_str(), right.as_str(), 0.10);
    }
    assert_eq!(DEFAULT_REPORT_FROM, PLACE_RULE_SHOW_CUTOFF.people_score);
    let default_run: Output = fixture.run_report(&[]);
    expect_success(&default_run);
    let default_text: String = stdout_text(&default_run);
    assert!(
        default_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"),
        "default cut-off reports only the high group:\n{default_text}"
    );
    let from_lower: Output = fixture.run_report(&["--from", "0.01"]);
    expect_success(&from_lower);
    let from_lower_text: String = stdout_text(&from_lower);
    assert!(
        from_lower_text.starts_with("groups: 2, places: 4, files: 4, dismissed: 0\n"),
        "--from 0.01 reports both groups:\n{from_lower_text}"
    );
    let invalid: Output = fixture.run_report(&["--from", "1.2"]);
    assert!(!invalid.status.success(), "--from above 1 must fail");
    assert!(stderr_text(&invalid).contains("--from"));
}

/// What:
///     Checks a chain of neighbouring pairs does not become one group of four.
#[test]
fn a_chain_of_neighbours_does_not_become_one_group_of_four() {
    let text_a: String = passage_text("chainalpha");
    let text_b: String = passage_text("chainbeta");
    let text_c: String = passage_text("chaingamma");
    let text_d: String = passage_text("chaindelta");
    let fixture: Fixture = fixture_with(
        "chain",
        &[
            ("a.md", text_a.as_str()),
            ("b.md", text_b.as_str()),
            ("c.md", text_c.as_str()),
            ("d.md", text_d.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    for text in [&text_a, &text_b, &text_c, &text_d] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.90);
    fixture.insert_scored_pair(text_b.as_str(), text_c.as_str(), 0.80);
    fixture.insert_scored_pair_with_statement_score(text_c.as_str(), text_d.as_str(), 0.70, 0.10);
    for (left, right) in [(&text_a, &text_c), (&text_a, &text_d), (&text_b, &text_d)] {
        fixture.insert_lite_pair(left.as_str(), right.as_str(), 0.10);
    }
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(
        text.starts_with("groups: 1, places: 3, files: 3, dismissed: 0\n"),
        "the chain must stop at three passages:\n{text}"
    );
    assert!(
        !text.contains("  d.md:"),
        "the fourth passage must not join the three:\n{text}"
    );
}

/// What:
///     Checks optional file and folder paths limit the report to groups touching them.
#[test]
fn paths_limit_the_report_to_groups_with_a_passage_in_them() {
    let alpha_one: String = passage_text("alphaone");
    let alpha_two: String = passage_text("alphatwo");
    let beta_one: String = passage_text("betaone");
    let beta_two: String = passage_text("betatwo");
    let fixture: Fixture = fixture_with(
        "paths",
        &[
            ("package/alpha/one.md", alpha_one.as_str()),
            ("package/alpha/two.md", alpha_two.as_str()),
            ("package/beta/one.md", beta_one.as_str()),
            ("package/beta/two.md", beta_two.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    for text in [&alpha_one, &alpha_two, &beta_one, &beta_two] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_scored_pair(alpha_one.as_str(), alpha_two.as_str(), 0.90);
    fixture.insert_scored_pair(beta_one.as_str(), beta_two.as_str(), 0.80);
    for (left, right) in [
        (&alpha_one, &beta_one),
        (&alpha_one, &beta_two),
        (&alpha_two, &beta_one),
        (&alpha_two, &beta_two),
    ] {
        fixture.insert_lite_pair(left.as_str(), right.as_str(), 0.10);
    }
    let all: Output = fixture.run_report(&[]);
    expect_success(&all);
    assert!(stdout_text(&all).starts_with("groups: 2, places: 4, files: 4, dismissed: 0\n"));
    let folder: Output = fixture.run_report(&["package/alpha"]);
    expect_success(&folder);
    let folder_text: String = stdout_text(&folder);
    assert!(folder_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"));
    assert!(folder_text.contains("package/alpha/one.md:1"));
    assert!(!folder_text.contains("package/beta/"));
    let file: Output = fixture.run_report(&["package/beta/two.md"]);
    expect_success(&file);
    let file_text: String = stdout_text(&file);
    assert!(file_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"));
    assert!(
        file_text
            .lines()
            .any(|line| return line.starts_with("group ") && line.contains(" score "))
    );
    let both: Output = fixture.run_report(&["package/alpha", "package/beta/two.md"]);
    expect_success(&both);
    assert!(stdout_text(&both).starts_with("groups: 2, places: 4, files: 4, dismissed: 0\n"));
    let missing: Output = fixture.run_report(&["package/missing.md"]);
    assert!(!missing.status.success(), "missing path must fail");
    assert!(stderr_text(&missing).contains("package/missing.md"));
}

/// What:
///     Checks the default twenty-group limit and the more line,
///     plus `--all` and `--limit`.
#[test]
fn the_default_report_prints_twenty_groups_and_says_how_many_more() {
    let group_count: usize = 21;
    let mut paths: Vec<String> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    for index in 0..group_count {
        paths.push(format!("g{index:02}/left.md"));
        texts.push(passage_text(&format!("limit{index}left")));
        paths.push(format!("g{index:02}/right.md"));
        texts.push(passage_text(&format!("limit{index}right")));
    }
    let files: Vec<(&str, &str)> = paths
        .iter()
        .zip(texts.iter())
        .map(|(path, text)| return (path.as_str(), text.as_str()))
        .collect();
    let fixture: Fixture = fixture_with(
        "limit",
        files.as_slice(),
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    for index in 0..group_count {
        fixture.insert_vector_at(texts[index * 2].as_str(), index);
        fixture.insert_vector_at(texts[index * 2 + 1].as_str(), index);
    }
    for index in 0..group_count {
        let left: &String = &texts[index * 2];
        let right: &String = &texts[index * 2 + 1];
        fixture.insert_scored_pair(
            left.as_str(),
            right.as_str(),
            0.900 - (index as f64) * 0.005,
        );
    }
    let mut cross_pairs: Vec<(&str, &str, f64)> = Vec::new();
    for first in 0..group_count {
        for second in (first + 1)..group_count {
            for left in [&texts[first * 2], &texts[first * 2 + 1]] {
                for right in [&texts[second * 2], &texts[second * 2 + 1]] {
                    cross_pairs.push((left.as_str(), right.as_str(), 0.10));
                }
            }
        }
    }
    fixture.insert_lite_pairs(cross_pairs.as_slice());
    let default_run: Output = fixture.run_report(&[]);
    expect_success(&default_run);
    let default_text: String = stdout_text(&default_run);
    assert!(
        default_text.starts_with("groups: 21, places: 42, files: 42, dismissed: 0\n"),
        "default summary differs:\n{default_text}"
    );
    let default_group_lines: usize = default_text
        .lines()
        .filter(|line| return line.starts_with("group "))
        .count();
    assert_eq!(default_group_lines, 20, "default prints twenty groups");
    assert!(
        default_text.contains("more groups: 1;")
            && default_text.contains("--all")
            && default_text.contains("--limit <n>"),
        "more line names the count and options:\n{default_text}"
    );
    let all: Output = fixture.run_report(&["--all"]);
    expect_success(&all);
    let all_text: String = stdout_text(&all);
    let all_group_lines: usize = all_text
        .lines()
        .filter(|line| return line.starts_with("group "))
        .count();
    assert_eq!(all_group_lines, 21);
    assert!(!all_text.contains("more groups:"));
    let limited: Output = fixture.run_report(&["--limit", "2"]);
    expect_success(&limited);
    let limited_text: String = stdout_text(&limited);
    let limited_group_lines: usize = limited_text
        .lines()
        .filter(|line| return line.starts_with("group "))
        .count();
    assert_eq!(limited_group_lines, 2);
    assert!(limited_text.contains("more groups: 19;"));
}

/// What:
///     Checks the text and JSON reports show each place's innermost heading,
///     chosen statement,
///     statement paragraph line and whole text,
///     and keep the identifier when only the chosen statement changes.
/// Why:
///     The project decided a report hit shows the statement of each place that another place repeats
///     and names the paragraph the statement stands in.
#[test]
fn a_report_shows_the_heading_statement_and_statement_line() {
    let a_first: String = words_text("a", 20);
    let a_second: String = words_text("c", 20);
    let b_text: String = words_text("b", 40);
    let a_source: String = format!("# Outer\n\n## Inner\n\n{a_first}\n\n{a_second}");
    let b_source: String = format!("# Other\n\n{b_text}");
    let a_place_text: String = format!("{a_first}\n{a_second}");
    let fixture: Fixture = fixture_with(
        "statement",
        &[("a.md", a_source.as_str()), ("b.md", b_source.as_str())],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_scored_pair_with_statement_score(
        a_place_text.as_str(),
        b_text.as_str(),
        0.80,
        0.80,
    );
    fixture.insert_says_score(a_second.as_str(), b_text.as_str(), 0.95);
    fixture.insert_says_score(a_first.as_str(), b_text.as_str(), 0.60);
    fixture.insert_says_score(b_text.as_str(), a_place_text.as_str(), 0.75);
    let plain: Output = fixture.run_report(&[]);
    expect_success(&plain);
    let plain_text: String = stdout_text(&plain);
    assert!(
        plain_text.starts_with("groups: 1, places: 2, files: 2, dismissed: 0\n"),
        "summary differs:\n{plain_text}"
    );
    assert!(
        plain_text.contains(format!("  a.md:7: Inner\n    \"{a_second}\"\n").as_str()),
        "the first place shows its inner heading and best statement on its paragraph line:\n{plain_text}"
    );
    assert!(
        plain_text.contains(format!("  b.md:3: Other\n    \"{b_text}\"\n").as_str()),
        "the second place shows its heading and statement on its paragraph line:\n{plain_text}"
    );
    let first_identifier: String = first_group_id(&plain);
    let as_json: Output = fixture.run_report(&["--json"]);
    expect_success(&as_json);
    let lines: Vec<Value> = json_lines(&as_json);
    assert_eq!(lines[0]["places"], 2);
    assert!(lines[0].get("passages").is_none());
    let places: &Vec<Value> = lines[1]["places"]
        .as_array()
        .expect("group places is an array");
    assert_eq!(places.len(), 2);
    assert_eq!(places[0]["path"], "a.md");
    assert_eq!(places[0]["line"], 7);
    assert_eq!(places[0]["titles"], "Outer > Inner");
    assert_eq!(places[0]["statement"], a_second.as_str());
    assert_eq!(places[0]["text"], a_place_text.as_str());
    assert_eq!(places[1]["path"], "b.md");
    assert_eq!(places[1]["line"], 3);
    assert_eq!(places[1]["titles"], "Other");
    assert_eq!(places[1]["statement"], b_text.as_str());
    assert_eq!(places[1]["text"], b_text.as_str());
    fixture.insert_says_score(a_first.as_str(), b_text.as_str(), 0.99);
    fixture.insert_says_score(a_second.as_str(), b_text.as_str(), 0.10);
    let changed: Output = fixture.run_report(&[]);
    expect_success(&changed);
    let changed_text: String = stdout_text(&changed);
    assert!(
        changed_text.contains(format!("  a.md:5: Inner\n    \"{a_first}\"\n").as_str()),
        "the newly best statement shows its own paragraph line:\n{changed_text}"
    );
    assert_eq!(
        first_group_id(&changed),
        first_identifier,
        "changing only the shown statement must keep the group identifier"
    );
}

/// What:
///     Checks a pair with a missing statement score counts as not compared yet.
/// Why:
///     The method for places has three scoring steps,
///     and a missing answer of any step is missing rather than ruled out.
#[test]
fn a_missing_statement_step_counts_the_pair_not_compared_yet() {
    let text_a: String = passage_text("stepsonlyleft");
    let text_b: String = passage_text("stepsonlyright");
    let text_c: String = passage_text("stepsonlywaiting");
    let fixture: Fixture = fixture_with(
        "missingstatement",
        &[
            ("a.md", text_a.as_str()),
            ("b.md", text_b.as_str()),
            ("c.md", text_c.as_str()),
        ],
        "{\"excludedPatterns\": [], \"neverComparedPairs\": []}\n",
    );
    fixture.create_database();
    fixture.insert_scored_pair(text_a.as_str(), text_b.as_str(), 0.80);
    fixture.insert_lite_pair(text_a.as_str(), text_c.as_str(), 0.80);
    fixture.insert_instructed_pair(text_a.as_str(), text_c.as_str(), 0.80);
    let output: Output = fixture.run_report(&[]);
    expect_success(&output);
    let text: String = stdout_text(&output);
    assert!(
        text.starts_with(
            "groups: 1, places: 2, files: 2, dismissed: 0\nnot compared yet: places: 0, pairs: 1; run duplicate-prose score"
        ),
        "the missing statement step waits:\n{text}"
    );
}
