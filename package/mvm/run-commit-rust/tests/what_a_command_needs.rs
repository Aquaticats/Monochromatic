//! What:
//!     Runs the need calculation of a `run-commit` command through the TypeScript program under Node
//!     and through this crate,
//!     and compares the needs,
//!     reasons,
//!     lock root,
//!     refusal and machine-carries line each names.
//! Why:
//!     This folder replaces the TypeScript need calculation,
//!     so both must answer the same for the same words,
//!     package files and `--needs`.
//!     A difference in a tool name,
//!     a marker,
//!     the order of reasons or a refusal sentence must fail here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compares-with-the-typescript.unit.test.ts
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the public functions and types under test.
use monochromatic_mvm_run_commit::what_a_command_needs::{
    RunCommitNeeds,
    WhatStandsAtAPath,
    WhatTheDiskAnswered,
    lines_of_machine_carries,
    lock_root_of,
    paths_of_the_lock_search,
    paths_the_needs_ask_about,
    run_commit_needs_of,
};
/// Import the ordered map the answers stand in.
use std::collections::BTreeMap;
/// Import the file calls the fixtures are written with and the answers are read with.
use std::fs;
/// Import the error kind that says nothing stands at a probed path.
use std::io::ErrorKind;
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the owned path type the fixture folder is named with.
use std::path::PathBuf;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// Join parts into one made-up value,
/// so this file holds none of the shapes whole.
fn joined(
    parts: &[&str],
    separator: &str,
) -> String {
    return parts.join(separator);
}

/// Quote a text as a JSON string literal.
fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(format!("\\u{:04x}", other as u32).as_str());
            }
            other => out.push(other),
        }
    }
    out.push('"');
    return out;
}

/// Quote a list of texts as a JSON array.
fn json_list(items: &[String]) -> String {
    let quoted = items
        .iter()
        .map(|item| return json_text(item.as_str()))
        .collect::<Vec<String>>();
    return format!("[{}]", quoted.join(","));
}

/// One fixture folder this test writes files into.
struct Fixture {
    /// The absolute path of the fixture folder.
    root: PathBuf,
}

impl Fixture {
    /// Make one fresh fixture folder under the test's temporary folder.
    ///
    /// What:
    /// `Fixture` is the fixture's folder and the path helpers this test writes through.
    /// Why:
    /// every case needs real files on disk for Node to read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class Fixture { constructor(name: string) { ... } }
    /// ```
    fn new(name: &str) -> Fixture {
        let tmp =
            std::env::var_os("TMPDIR").expect("the empty home hands this test a temporary folder");
        let root = PathBuf::from(tmp).join("what-a-command-needs").join(name);
        fs::create_dir_all(root.as_path()).expect("the fixture folder is made");
        return Fixture {
            root,
        };
    }

    /// The fixture folder as text.
    fn path_text(&self) -> String {
        return self.root.to_string_lossy().into_owned();
    }

    /// Make one folder inside the fixture.
    fn make_folder(
        &self,
        relative: &str,
    ) {
        fs::create_dir_all(self.root.join(relative)).expect("a fixture folder is made");
    }

    /// Write one file inside the fixture,
    /// making its parent folders.
    fn write_file(
        &self,
        relative: &str,
        text: &str,
    ) {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("a fixture parent folder is made");
        }
        fs::write(path, text).expect("a fixture file is written");
    }
}

/// One case of the need calculation:
/// a root folder,
/// the command words and the `--needs` values.
struct NeedsCase {
    /// The absolute fixture folder the program starts from.
    root: String,
    /// The words after `--`.
    words: Vec<String>,
    /// The values given to `--needs`.
    added_needs: Vec<String>,
}

impl NeedsCase {
    /// Build one case from string slices.
    ///
    /// What:
    /// `NeedsCase` holds one need input.
    /// Why:
    /// the same case goes to Node and to the Rust calculation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type NeedsCase = { root: string; words: string[]; addedNeeds: string[] };
    /// ```
    fn new(
        root: &str,
        words: &[&str],
        added_needs: &[&str],
    ) -> NeedsCase {
        return NeedsCase {
            root: String::from(root),
            words: words
                .iter()
                .map(|word| return String::from(*word))
                .collect(),
            added_needs: added_needs
                .iter()
                .map(|value| return String::from(*value))
                .collect(),
        };
    }
}

/// Read one probed path's answer from the fixture disk.
fn answer_at(path: &str) -> WhatStandsAtAPath {
    return match fs::metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => WhatStandsAtAPath::Absent,
        Err(error) if error.kind() == ErrorKind::NotADirectory => WhatStandsAtAPath::Absent,
        Err(error) => {
            panic!("the fixture path {path} could not be probed: {error}");
        }
        Ok(metadata) => {
            if metadata.is_dir() {
                WhatStandsAtAPath::Present
            } else {
                WhatStandsAtAPath::File(
                    fs::read_to_string(path).expect("a fixture file the needs ask about is read"),
                )
            }
        }
    };
}

/// Read the answers at every path the need calculation asks about:
/// the lock paths first,
/// in order,
/// stopping at the first that stands,
/// then the package paths under the lock root that search found.
fn answers_of(case: &NeedsCase) -> WhatTheDiskAnswered {
    let mut at_each_path: BTreeMap<String, WhatStandsAtAPath> = BTreeMap::new();
    for path in paths_of_the_lock_search(case.root.as_str()) {
        let answer = answer_at(path.as_str());
        let stands = !matches!(answer, WhatStandsAtAPath::Absent);
        at_each_path.insert(path, answer);
        if stands {
            break;
        }
    }
    // The answers probed so far, which the lock search reads.
    let probed = WhatTheDiskAnswered {
        at_each_path: at_each_path.clone(),
    };
    let paths = match lock_root_of(case.root.as_str(), &probed) {
        Some(lock_root) => paths_the_needs_ask_about(
            lock_root.as_str(),
            case.words.as_slice(),
            case.added_needs.as_slice(),
        ),
        None => Vec::new(),
    };
    for path in paths {
        let answer = match fs::metadata(path.as_str()) {
            Err(error) if error.kind() == ErrorKind::NotFound => WhatStandsAtAPath::Absent,
            Err(error) if error.kind() == ErrorKind::NotADirectory => WhatStandsAtAPath::Absent,
            Err(error) => {
                panic!("the fixture path {path} could not be probed: {error}");
            }
            Ok(metadata) => {
                if metadata.is_dir() {
                    WhatStandsAtAPath::Present
                } else {
                    WhatStandsAtAPath::File(
                        fs::read_to_string(path.as_str())
                            .expect("a fixture file the needs ask about is read"),
                    )
                }
            }
        };
        at_each_path.insert(path, answer);
    }
    return WhatTheDiskAnswered {
        at_each_path,
    };
}

/// Format one successful Rust answer the way the Node script formats its own.
fn format_needs(needs: &RunCommitNeeds) -> String {
    let lock_root = match &needs.lock_root {
        Some(path) => json_text(path.as_str()),
        None => String::from("null"),
    };
    let lines = lines_of_machine_carries(needs);
    return format!(
        "{{\"ok\":{{\"lockRoot\":{},\"needsCCompiler\":{},\"needsWorkspace\":{},\"needsAndroidSdk\":{},\"needsToolchain\":{},\"reasons\":{{\"android\":{},\"npm\":{},\"pinnedTools\":{},\"rust\":{}}},\"lines\":{}}}}}",
        lock_root,
        needs.needs_c_compiler,
        needs.needs_workspace,
        needs.needs_android_sdk,
        needs.needs_toolchain,
        json_list(needs.reasons.android.as_slice()),
        json_list(needs.reasons.npm.as_slice()),
        json_list(needs.reasons.pinned_tools.as_slice()),
        json_list(needs.reasons.rust.as_slice()),
        json_list(lines.as_slice()),
    );
}

/// Run one case through this crate and format its answer.
fn rust_answer(case: &NeedsCase) -> String {
    let answers = answers_of(case);
    return match run_commit_needs_of(
        case.root.as_str(),
        case.words.as_slice(),
        case.added_needs.as_slice(),
        &answers,
    ) {
        Ok(needs) => format_needs(&needs),
        Err(error) => format!("{{\"error\":{}}}", json_text(error.to_string().as_str())),
    };
}

/// Build every fixture and its cases.
fn all_cases() -> (Vec<NeedsCase>, Vec<String>) {
    let mut cases: Vec<NeedsCase> = Vec::new();
    let mut lock_roots: Vec<String> = Vec::new();

    // The fixture that holds a lock and packages of every kind the calculation tells apart.
    let lock_fixture = Fixture::new("lock-root");
    lock_fixture.write_file("chromapm.lock.json", "{}");
    lock_fixture.write_file("package/rust-crate/Cargo.toml", "");
    lock_fixture.write_file("package/rust-crate/src/main.rs", "");
    lock_fixture.write_file("package/js-package/package.json", "{}");
    lock_fixture.make_folder("package/plain-package");
    lock_fixture.write_file("package/rust-crate-with-typescript/Cargo.toml", "");
    lock_fixture.write_file(
        "package/rust-crate-with-typescript/BUILD",
        "adhoc_tool(\n    name=\"lint.types\",\n    runnable=\"//:tsrs\",\n)\n",
    );
    lock_fixture.write_file(
        "package/oxlint-package/BUILD",
        "adhoc_tool(\n    runnable=\"//:oxlint\",\n)\n",
    );
    lock_fixture.write_file(
        "package/has-workspace-target/BUILD",
        "adhoc_tool(\n    runnable=\"//:playwright\",\n)\n",
    );
    lock_fixture.make_folder("package/linter/kotlin");
    lock_fixture.write_file("package/linter/kotlin/gradlew", "#!/bin/sh\n");
    lock_fixture.write_file(
        "package/music-player/android-app/BUILD",
        "extra_env_vars=[\"ANDROID_HOME\"]\n",
    );
    lock_fixture.write_file(
        "package/gradle-marked/build.gradle.kts",
        "plugins { id(\"com.android.library\") }\n",
    );
    lock_fixture.write_file(
        "package/marker-in-settings/settings.gradle",
        "ANDROID_SDK_ROOT=/opt/android\n",
    );
    lock_fixture.write_file("package/plain-gradle/build.gradle", "plugins { }\n");
    lock_fixture.make_folder("package/nested/platform/android/app");
    lock_fixture.make_folder("package/-");

    let lock_root = lock_fixture.path_text();
    lock_roots.push(lock_root.clone());
    lock_roots.push(
        lock_fixture
            .root
            .join("package/rust-crate/src")
            .to_string_lossy()
            .into_owned(),
    );
    lock_roots.push(
        lock_fixture
            .root
            .join("package/plain-package")
            .to_string_lossy()
            .into_owned(),
    );

    let android_package = "package/music-player/android-app";
    let hidden_script = "printf %s Y2FyZ28gdGVzdA== | base64 --decode | bash";
    let long_word = "a".repeat(4096);
    let long_segment = "c".repeat(60);
    let long_segments = vec![long_segment.as_str(); 40];
    let long_joined = long_segments.join("/");
    let long_path = joined(&["//package/", long_joined.as_str(), ":task"], "");

    let word_sets: Vec<Vec<&str>> = vec![
        vec![],
        vec!["-"],
        vec!["--", "-", "//package/-:build"],
        vec!["cargo", "--version", "&&", "node", "--version"],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/rust-crate:test",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/js-package:build",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/rust-crate-with-typescript:lint.types",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/plain-package:build",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/oxlint-package:build",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/has-workspace-target:build",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/music-player/android-app:test.unit",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/linter/kotlin:test",
        ],
        vec![
            "pants",
            "//package/gradle-marked:test",
            "//package/marker-in-settings:test",
            "//package/plain-gradle:test",
        ],
        vec!["pants", "//package/nested/platform/android/app:test"],
        vec!["uname", "-a"],
        vec!["tsrs", "--noEmit"],
        vec!["adb", "devices"],
        vec![
            "gradlew",
            "--version",
            "ANDROID_HOME",
            "com.android.application",
        ],
        vec![hidden_script],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//package/logger/core:build",
        ],
        vec![
            "/usr/bin/cargo",
            "cargo",
            "cargo",
            "/usr/bin/node",
            "/usr/bin/tsrs",
            "tsrs",
        ],
        vec![
            "/opt/tools/monochromatic-lint",
            "podman",
            "pants",
            "/usr/bin/cc",
            "clippy",
        ],
        vec!["cargo 'test'", "\"node\" --version", "a$b"],
        vec!["cargo\nnode\tgcc", "cargo\rrust"],
        vec![" cargo тест 測試 🚀 --version", "cargo"],
        vec![
            "//package/",
            "//package/:build",
            "//package/@scope/pkg:task",
            "//package/a//package/b:task",
        ],
        vec![
            "//package/UPPER/Case:task",
            "cargo",
            "//package/rust-crate:test",
        ],
        vec![long_word.as_str(), "cargo", long_path.as_str()],
    ];
    for words in &word_sets {
        cases.push(NeedsCase::new(lock_root.as_str(), words.as_slice(), &[]));
    }
    let nested_root = lock_fixture.root.join("package/rust-crate");
    let nested_root_text = nested_root.to_string_lossy().into_owned();
    cases.push(NeedsCase::new(nested_root_text.as_str(), &["cargo"], &[]));
    cases.push(NeedsCase::new(nested_root_text.as_str(), &["node"], &[]));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[hidden_script],
        &["android"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[hidden_script],
        &[android_package],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["rust", "npm", "android", "pinned-tools"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/rust-crate"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/js-package"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/plain-package"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/rust-crate-with-typescript"],
    ));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/absent-package"],
    ));
    cases.push(NeedsCase::new(lock_root.as_str(), &[], &["not-a-need"]));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/rust-crate", "bogus"],
    ));
    cases.push(NeedsCase::new(lock_root.as_str(), &[], &["?weird"]));
    cases.push(NeedsCase::new(
        lock_root.as_str(),
        &[],
        &["package/absent-first", "package/js-package"],
    ));

    // A fixture whose folders have names with quotes,
    // a line break and other scripts,
    // named through `--needs` so their text reaches the reasons and the line.
    let hostile_fixture = Fixture::new("hostile-package-names");
    hostile_fixture.write_file("chromapm.lock.json", "{}");
    hostile_fixture.write_file("package/a\"b/Cargo.toml", "");
    hostile_fixture.write_file("package/line\nbreak/Cargo.toml", "");
    hostile_fixture.write_file("package/café/package.json", "{}");
    hostile_fixture.write_file("package/with'quote/package.json", "{}");
    hostile_fixture.write_file("package/emoji-🚀/package.json", "{}");
    hostile_fixture.make_folder("package/-");
    let hostile_root = hostile_fixture.path_text();
    lock_roots.push(hostile_root.clone());
    for value in [
        "package/a\"b",
        "package/line\nbreak",
        "package/café",
        "package/with'quote",
        "package/emoji-🚀",
        "package/-",
        "package/",
    ] {
        cases.push(NeedsCase::new(hostile_root.as_str(), &[], &[value]));
    }

    // A fixture with no lock file above it.
    let no_lock_fixture = Fixture::new("no-lock");
    no_lock_fixture.write_file("package/rust-crate/Cargo.toml", "");
    no_lock_fixture.write_file("package/js-package/package.json", "{}");
    let no_lock_root = no_lock_fixture.path_text();
    lock_roots.push(no_lock_root.clone());
    cases.push(NeedsCase::new(
        no_lock_root.as_str(),
        &["cargo", "test"],
        &[],
    ));
    cases.push(NeedsCase::new(no_lock_root.as_str(), &[], &["android"]));
    cases.push(NeedsCase::new(no_lock_root.as_str(), &[], &["not-a-need"]));
    cases.push(NeedsCase::new(
        no_lock_root.as_str(),
        &[],
        &["package/rust-crate"],
    ));

    return (cases, lock_roots);
}

/// Ask Node for the TypeScript answers of every case and every lock root.
fn typescript_answers(
    cases: &[NeedsCase],
    lock_roots: &[String],
) -> Vec<String> {
    // The folder this crate stands in.
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    // The repository root above the crate's package.
    let repository_root = std::path::Path::new(manifest_folder)
        .join("..")
        .join("..")
        .join("..");
    // The TypeScript file that calculates the needs.
    let work_needs = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src")
        .join("backend")
        .join("run-commit")
        .join("run-commit-work-needs.ts");
    // The TypeScript file that prints the machine-carries line.
    let machine_carries = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src")
        .join("backend")
        .join("run-commit")
        .join("what-a-run-commit-machine-carries.ts");
    // The Node script that answers every input as one JSON line.
    let script = concat!(
        "const { readFileSync } = await import('node:fs');\n",
        "const { pathToFileURL } = await import('node:url');\n",
        "const work = await import(pathToFileURL(process.env.NEEDS_WORK_TS).href);\n",
        "const carries = await import(pathToFileURL(process.env.NEEDS_CARRIES_TS).href);\n",
        "const input = JSON.parse(readFileSync(0, 'utf8'));\n",
        "const out = [];\n",
        "for (const c of input.cases) {\n",
        "  try {\n",
        "    const needs = await work.runCommitNeedsOf({ root: c.root, words: c.words, addedNeeds: c.addedNeeds });\n",
        "    const lines = carries.linesOfMachineCarries(needs);\n",
        "    out.push(JSON.stringify({ ok: { lockRoot: needs.lockRoot ?? null, needsCCompiler: needs.needsCCompiler, needsWorkspace: needs.needsWorkspace, needsAndroidSdk: needs.needsAndroidSdk, needsToolchain: needs.needsToolchain, reasons: { android: needs.reasons.android, npm: needs.reasons.npm, pinnedTools: needs.reasons.pinnedTools, rust: needs.reasons.rust }, lines } }));\n",
        "  } catch (error) {\n",
        "    out.push(JSON.stringify({ error: error.message }));\n",
        "  }\n",
        "}\n",
        "for (const root of input.lockRoots) {\n",
        "  const answer = await work.lockRootOf({ root });\n",
        "  out.push(JSON.stringify({ lockRoot: answer === work.NO_LOCK_ROOT ? null : answer }));\n",
        "}\n",
        "process.stdout.write(out.join('\\n'));\n",
    );
    // The JSON cases array.
    let cases_json = cases
        .iter()
        .map(|case| {
            return format!(
                "{{\"root\":{},\"words\":{},\"addedNeeds\":{}}}",
                json_text(case.root.as_str()),
                json_list(case.words.as_slice()),
                json_list(case.added_needs.as_slice()),
            );
        })
        .collect::<Vec<String>>()
        .join(",");
    // The JSON lock root array.
    let roots_json = json_list(lock_roots);
    // The whole JSON request.
    let input = format!("{{\"cases\":[{cases_json}],\"lockRoots\":{roots_json}}}");
    // The Node child process.
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("NEEDS_WORK_TS", work_needs.as_os_str())
        .env("NEEDS_CARRIES_TS", machine_carries.as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node's standard input must be piped")
        .write_all(input.as_bytes())
        .expect("the JSON input must be written");
    // The Node child's finished output.
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // Everything Node wrote to standard output.
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    return stdout.split('\n').map(String::from).collect();
}

/// What:
///     Every need case answers in this crate as in the TypeScript program.
/// Why:
///     A difference in a need flag,
///     a reason,
///     its order,
///     a refusal sentence,
///     the machine-carries line or the lock root must fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the same needs, reasons and lines as the TypeScript program', () => { ... });
/// ```
#[test]
fn the_same_needs_reasons_and_lines_as_the_typescript_program() {
    let (cases, lock_roots) = all_cases();
    let mut from_rust: Vec<String> = cases.iter().map(|case| return rust_answer(case)).collect();
    for root in &lock_roots {
        let answers = answers_of(&NeedsCase::new(root.as_str(), &[], &[]));
        let answer = match lock_root_of(root.as_str(), &answers) {
            Some(found) => json_text(found.as_str()),
            None => String::from("null"),
        };
        from_rust.push(format!("{{\"lockRoot\":{answer}}}"));
    }
    let from_typescript = typescript_answers(cases.as_slice(), lock_roots.as_slice());
    assert_eq!(from_rust, from_typescript);
}

/// What:
///     The lock search is asked about first,
///     nearest folder first,
///     and the package paths are asked about only under the lock root found.
/// Why:
///     Today the program walks up for the lock before it reads any package folder,
///     and then reads each package only under that root;
///     asking each package file under every ancestor would probe far more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks for the lock root first and package paths only under it', () => { ... });
/// ```
#[test]
fn the_lock_is_asked_about_before_the_package_paths() {
    // The words naming one package folder.
    let words: Vec<String> = vec![String::from("pants"), String::from("//package/x/y:build")];
    // The lock files at the root folder and its ancestors, nearest first.
    let lock_paths = paths_of_the_lock_search("/work/a/b");
    assert_eq!(
        lock_paths,
        vec![
            String::from("/work/a/b/chromapm.lock.json"),
            String::from("/work/a/chromapm.lock.json"),
            String::from("/work/chromapm.lock.json"),
            String::from("/chromapm.lock.json"),
        ]
    );
    // The package paths under the one root the lock search found.
    let package_paths = paths_the_needs_ask_about("/work", words.as_slice(), &[]);
    assert_eq!(package_paths.len(), 9);
    for path in &package_paths {
        assert!(
            path.starts_with("/work/package/x/y"),
            "{path} is not under the lock root"
        );
    }
    assert_eq!(
        package_paths.first().map(String::as_str),
        Some("/work/package/x/y")
    );
}
