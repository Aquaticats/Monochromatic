//! What:
//!     Runs a whole list of name inputs through today's TypeScript functions
//!     under one Node start and through this crate,
//!     and compares every answer.
//! Why:
//!     The crate replaces those TypeScript files,
//!     so folded words,
//!     machine and template names,
//!     the old name,
//!     the digest and every refusal sentence must stay the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compares-with-typescript.unit.test.ts
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the crate functions under test.
use monochromatic_mvm_run_commit::names_of_a_run::{
    PlaceNameLimits,
    WorktreeWordsInput,
    legacy_worktree_machine_name_of,
    machine_name_for,
    machine_name_head_for,
    name_limit_sentence,
    named_template_name_for,
    normalise_run_commit_prefix,
    run_commit_words_of,
    template_name_for,
    validate_lowercase_machine_name,
    validate_rfc1123_machine_name,
    validate_rfc1123_template_name,
    words_of,
    worktree_digest_of,
};
/// Import the JSON value type the Node answers carry.
use serde_json::Value;
/// Import the pipe writer that sends the JSON request to Node.
use std::io::Write as _;
/// Import the path types for fixture folders.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// One comparison case,
/// written to Node as JSON and read back here as fields.
#[derive(Clone, Default, serde::Serialize)]
struct Case {
    kind: String,
    text: Option<String>,
    key: Option<String>,
    root: Option<String>,
    prefix: Option<String>,
    digest: Option<String>,
    budget: Option<u64>,
}

/// One text case,
/// naming a place and a digest when it has them.
fn make_case(
    kind: &str,
    text: Option<&str>,
    key: Option<&str>,
    digest: Option<&str>,
) -> Case {
    return Case {
        kind: kind.into(),
        text: text.map(String::from),
        key: key.map(String::from),
        digest: digest.map(String::from),
        ..Default::default()
    };
}

/// One case reading a fixture root,
/// and its prefix when it names one.
fn root_case(
    kind: &str,
    root: &str,
    prefix: Option<&str>,
) -> Case {
    let mut case = Case {
        kind: kind.into(),
        root: Some(root.into()),
        ..Default::default()
    };
    case.prefix = prefix.map(String::from);
    return case;
}

/// One answer,
/// in the shape the Node script writes.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
struct Answer {
    ok: bool,
    #[serde(default)]
    value: Value,
    error: Option<String>,
}

/// The limits one case names,
/// copied from today's provider sides.
fn limits_for(key: &str) -> PlaceNameLimits {
    return match key {
        "beam" => PlaceNameLimits {
            machine_name_max_chars: 20,
            template_name_max_chars: 24,
            machine_random_hex_digits: 4,
            template_hash_hex_digits: 8,
        },
        "gcloud" => PlaceNameLimits {
            machine_name_max_chars: 59,
            template_name_max_chars: 59,
            machine_random_hex_digits: 8,
            template_hash_hex_digits: 8,
        },
        "aws" => PlaceNameLimits {
            machine_name_max_chars: 51,
            template_name_max_chars: 51,
            machine_random_hex_digits: 8,
            template_hash_hex_digits: 8,
        },
        "libvirt" => PlaceNameLimits {
            machine_name_max_chars: 63,
            template_name_max_chars: 63,
            machine_random_hex_digits: 8,
            template_hash_hex_digits: 8,
        },
        _ => PlaceNameLimits {
            machine_name_max_chars: 10,
            template_name_max_chars: 9,
            machine_random_hex_digits: 6,
            template_hash_hex_digits: 4,
        },
    };
}

/// One fixture worktree and what Git and the folder answered for it.
struct Prepared {
    root: String,
    top_stdout: Option<String>,
    branch_stdout: Option<String>,
    canonical: Option<String>,
    package_folders: Vec<String>,
}

/// Run Git in one folder with disposable identity and answer its stdout.
fn git_in(
    folder: &Path,
    args: &[&str],
) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args.iter())
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .expect("Git must start");
    assert!(
        output.status.success(),
        "Git {:?} in {} failed: {}",
        args,
        folder.to_string_lossy(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8(output.stdout).expect("Git answers UTF-8");
}

/// List every folder below `package/` as a path with slashes.
fn package_folders_of(top: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut stack: Vec<(PathBuf, String)> = vec![(Path::new(top).join("package"), String::new())];
    while let Some((folder, relative)) = stack.pop() {
        let entries = match std::fs::read_dir(folder.as_path()) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let child = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            found.push(child.clone());
            stack.push((entry.path(), child));
        }
    }
    return found;
}

/// Make one fixture repository with one commit and the named package folders.
fn prepare(
    scratch: &Path,
    folder_name: &str,
    branch: &str,
    detached: bool,
    package_folders: &[&str],
) -> Prepared {
    let work = scratch.join(folder_name);
    std::fs::create_dir_all(work.as_path()).expect("the fixture folder must be made");
    git_in(work.as_path(), &["init", "--quiet", "-b", branch]);
    git_in(
        work.as_path(),
        &["commit", "--allow-empty", "--quiet", "-m", "one"],
    );
    if detached {
        git_in(work.as_path(), &["checkout", "--quiet", "--detach", "HEAD"]);
    }
    for package_folder in package_folders {
        std::fs::create_dir_all(work.join("package").join(package_folder))
            .expect("the package folders must be made");
    }
    let top_stdout = git_in(work.as_path(), &["rev-parse", "--show-toplevel"]);
    let top = top_stdout.trim();
    let branch_output = Command::new("git")
        .arg("-C")
        .arg(work.as_path())
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("Git must start");
    let branch_stdout = if branch_output.status.success() {
        Some(String::from_utf8(branch_output.stdout).expect("Git answers UTF-8"))
    } else {
        None
    };
    let canonical = std::fs::canonicalize(top)
        .expect("the fixture top must resolve")
        .to_string_lossy()
        .into_owned();
    let found_folders = package_folders_of(top);
    return Prepared {
        root: work.to_string_lossy().into_owned(),
        top_stdout: Some(top_stdout),
        branch_stdout,
        canonical: Some(canonical),
        package_folders: found_folders,
    };
}

/// Build every fixture and the cases that read it.
fn fixture_inputs(scratch: &Path) -> (Vec<Prepared>, Vec<Case>) {
    let long_folder = "a".repeat(100);
    let long_branch = format!("fix/{}", "b".repeat(100));
    let fixtures = vec![
        prepare(
            scratch,
            "feat-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors",
            "feat/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors",
            false,
            &["mvm", "mvm/cli"],
        ),
        prepare(
            scratch,
            "fix-mvm-cli-something",
            "fix/mvm-cli-something",
            false,
            &["mvm", "mvm/cli"],
        ),
        prepare(scratch, "feature-fix-lint", "main", false, &[]),
        prepare(scratch, "日本語", "fix-tree", false, &[]),
        prepare(scratch, "日本語-main", "main", false, &[]),
        prepare(scratch, "a\"b'c", "main", false, &[]),
        prepare(scratch, "line\nbreak", "main", false, &[]),
        prepare(scratch, "-", "main", false, &[]),
        prepare(
            scratch,
            "chore-build-something",
            "chore/build-something",
            false,
            &[],
        ),
        prepare(scratch, "fix-the", "fix/the", false, &[]),
        prepare(
            scratch,
            "fix-mvm-cli",
            "fix/mvm-cli",
            false,
            &["mvm", "mvm/cli"],
        ),
        prepare(
            scratch,
            "fix-mvm-other-thing",
            "fix/mvm-other-thing",
            false,
            &["mvm-other"],
        ),
        prepare(
            scratch,
            long_folder.as_str(),
            long_branch.as_str(),
            false,
            &[],
        ),
        prepare(scratch, "detached-folder", "fix/detached-thing", true, &[]),
        prepare(scratch, "unicode-branch", "fix/日本語", false, &[]),
    ];
    let non_git_folder = scratch.join("not-a-repo");
    std::fs::create_dir_all(non_git_folder.as_path())
        .expect("the non-repository folder must be made");
    std::fs::write(non_git_folder.join(".git"), "gitdir: /nonexistent\n")
        .expect("the broken Git link must stop Git finding the repository above");
    let non_git = Prepared {
        root: non_git_folder.to_string_lossy().into_owned(),
        top_stdout: None,
        branch_stdout: None,
        canonical: None,
        package_folders: Vec::new(),
    };
    let mut cases: Vec<Case> = Vec::new();
    for fixture in &fixtures {
        cases.push(root_case("runWords", fixture.root.as_str(), None));
    }
    cases.push(root_case(
        "runWords",
        fixtures[0].root.as_str(),
        Some("the-check-lint"),
    ));
    cases.push(root_case("runWords", fixtures[0].root.as_str(), Some("!!")));
    cases.push(root_case("runWords", non_git.root.as_str(), None));
    for index in [0, 1, 13, 14] {
        cases.push(root_case("digest", fixtures[index].root.as_str(), None));
        cases.push(root_case("legacy", fixtures[index].root.as_str(), None));
        cases.push(root_case(
            "legacy",
            fixtures[index].root.as_str(),
            Some("qd"),
        ));
    }
    cases.push(root_case("legacy", fixtures[0].root.as_str(), Some("!!")));
    let mut prepared = fixtures;
    prepared.push(non_git);
    return (prepared, cases);
}

/// Build every pure comparison case.
fn pure_cases() -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    let long_a = "a".repeat(400);
    let texts = [
        "",
        "-",
        "--",
        "Fix: MVM CLI, long names!",
        "héllo-wörld",
        "日本語テスト",
        "e\u{301}clair",
        "a---b",
        "  build-box  ",
        "ÄÖÜ äöü ß İ ı",
        "naïve café résumé Łódź Ångström",
        "ﬀ",
        "e\u{300} a\u{36F} b\u{370}",
        "привет мир مرحبا بالعالم αβγ",
        "नमस्ते दुनिया",
        "\"quoted\" 'single'\nnew\tline",
        "123",
        "123abc-def",
        "hello 😀 world",
        "MiXeD123CaSe",
        "a.b.c_d",
        long_a.as_str(),
    ];
    for text in texts {
        cases.push(make_case("words", Some(text), None, None));
        cases.push(make_case("prefix", Some(text), None, None));
    }
    let place_words = [
        "",
        "a",
        "1abc",
        "1234567890-abcdefghij",
        "the-memory-of-a-rented-machine-follows-its-processors",
        "héllo-wörld-again-and-again",
    ];
    let long_word = "a".repeat(80);
    for key in ["beam", "gcloud", "aws", "libvirt", "custom"] {
        for words in place_words {
            cases.push(make_case("head", Some(words), Some(key), None));
            cases.push(make_case("machine", Some(words), Some(key), None));
            cases.push(make_case(
                "template",
                Some(words),
                Some(key),
                Some("0123456789abcdef0123"),
            ));
        }
        cases.push(make_case("head", Some(long_word.as_str()), Some(key), None));
        cases.push(make_case(
            "machine",
            Some(long_word.as_str()),
            Some(key),
            None,
        ));
        cases.push(make_case(
            "template",
            Some(long_word.as_str()),
            Some(key),
            Some("ab"),
        ));
        cases.push(make_case("template", Some("x"), Some(key), Some("")));
    }
    for key in ["beam", "gcloud", "custom"] {
        for name in [
            "my-box",
            "",
            "-",
            "git-wrapper-container-cleanup-suite",
            "git-wrapper-container-cleanup-other",
            "with space CAPS",
            "ééééééééééééééééééééab",
            "héllo-wörld-this-is-a-very-long-name indeed",
        ] {
            cases.push(make_case("named", Some(name), Some(key), None));
        }
    }
    for limit in [24, 10, 63] {
        cases.push(Case {
            kind: "limitSentence".into(),
            budget: Some(limit),
            ..Default::default()
        });
    }
    for name in [
        "",
        "dev-01",
        "a",
        "-dev",
        "dev-",
        "Dev-01",
        "1dev",
        "dev_01",
        "dev.01",
        "with space",
        "éclair",
    ] {
        cases.push(make_case("validateBeam", Some(name.as_str()), None, None));
        cases.push(make_case(
            "validateBeamTemplate",
            Some(name.as_str()),
            None,
            None,
        ));
        cases.push(make_case("validateGcloud", Some(name.as_str()), None, None));
    }
    for length in [20, 21, 24, 25, 59, 60] {
        let name = "a".repeat(length);
        cases.push(make_case("validateBeam", Some(name.as_str()), None, None));
        cases.push(make_case(
            "validateBeamTemplate",
            Some(name.as_str()),
            None,
            None,
        ));
        cases.push(make_case("validateGcloud", Some(name.as_str()), None, None));
    }
    return cases;
}

/// Start Node once,
/// send every case as JSON and parse its answers.
fn typescript_answers(
    cases: &[Case],
    scratch: &Path,
) -> Vec<Answer> {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    let source = |relative: &str| {
        let path = repository_root.join("package/mvm/cli/src").join(relative);
        return format!("file://{}", path.to_string_lossy());
    };
    let script = concat!(
        "import { readFileSync } from 'node:fs';\n",
        "const w = await import(process.env.NAMES_WORDS);\n",
        "const t = await import(process.env.NAMES_THINNING);\n",
        "const m = await import(process.env.NAMES_MACHINE);\n",
        "const pl = await import(process.env.NAMES_LIMITS);\n",
        "const r = await import(process.env.NAMES_RULES);\n",
        "const limitsOf = (key) => key === 'beam' ? pl.BEAM_PLACE_NAME_LIMITS :",
        " key === 'gcloud' ? pl.GCLOUD_PLACE_NAME_LIMITS :",
        " key === 'aws' ? pl.AWS_PLACE_NAME_LIMITS :",
        " key === 'libvirt' ? pl.LOCAL_PLACE_NAME_LIMITS :",
        " { machineNameMaxChars: 10, templateNameMaxChars: 9,",
        " machineRandomHexDigits: 6, templateHashHexDigits: 4 };\n",
        "const input = JSON.parse(readFileSync(0, 'utf8'));\n",
        "const out = [];\n",
        "for (const c of input.cases) {\n",
        "  try {\n",
        "    const withPrefix = { root: c.root, ...(c.prefix === null ? {} : { prefix: c.prefix }) };\n",
        "    let v;\n",
        "    if (c.kind === 'words') v = w.wordsOf(c.text);\n",
        "    else if (c.kind === 'prefix') v = w.normaliseRunCommitPrefix(c.text);\n",
        "    else if (c.kind === 'head') v = w.machineNameHeadFor({ limits: limitsOf(c.key), words: c.text });\n",
        "    else if (c.kind === 'machine') v = w.machineNameFor({ limits: limitsOf(c.key), words: c.text });\n",
        "    else if (c.kind === 'template') v = w.templateNameFor({ limits: limitsOf(c.key), words: c.text, digest: c.digest });\n",
        "    else if (c.kind === 'named') v = w.namedTemplateNameFor({ limits: limitsOf(c.key), name: c.text });\n",
        "    else if (c.kind === 'runWords') v = await t.runCommitWordsOf(withPrefix);\n",
        "    else if (c.kind === 'digest') v = await w.worktreeDigestOf({ root: c.root });\n",
        "    else if (c.kind === 'legacy') v = await m.legacyWorktreeMachineNameOf(withPrefix);\n",
        "    else if (c.kind === 'limitSentence') v = r.beamNameLimitSentence(c.budget);\n",
        "    else if (c.kind === 'validateBeam') { r.validateBeamName(c.text); v = null; }\n",
        "    else if (c.kind === 'validateBeamTemplate') { r.validateBeamTemplateName(c.text); v = null; }\n",
        "    else if (c.kind === 'validateGcloud') { r.validateGcloudName(c.text); v = null; }\n",
        "    out.push({ ok: true, value: v });\n",
        "  } catch (error) { out.push({ ok: false, error: error.message }); }\n",
        "}\n",
        "process.stdout.write(JSON.stringify(out));\n",
    );
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env(
            "NAMES_WORDS",
            source("backend/run-commit/run-commit-name-words.ts"),
        )
        .env(
            "NAMES_THINNING",
            source("backend/run-commit/run-commit-name-thinning.ts"),
        )
        .env(
            "NAMES_MACHINE",
            source("backend/run-commit/run-commit-machine-name.ts"),
        )
        .env(
            "NAMES_LIMITS",
            source("backend/run-commit/place-name-limits.ts"),
        )
        .env("NAMES_RULES", source("backend/machine-name-rules.ts"))
        .env("HOME", scratch.to_string_lossy().as_ref())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    let mut stdin = child
        .stdin
        .take()
        .expect("Node's standard input must be piped");
    let request_text = format!(
        "{{\"cases\":{}}}",
        serde_json::to_string(cases).expect("the cases serialize")
    );
    stdin
        .write_all(request_text.as_bytes())
        .expect("the JSON input must be written");
    drop(stdin);
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    let parsed: Vec<Answer> = serde_json::from_str(stdout.as_str()).expect("Node answers JSON");
    return parsed;
}

/// A successful answer carrying one text value.
fn ok_answer(value: String) -> Answer {
    return Answer {
        ok: true,
        value: Value::String(value),
        error: None,
    };
}

/// Answer one result with this crate,
/// in the Node script's result shape.
fn rust_result(value: Result<String, String>) -> Answer {
    return match value {
        Ok(text) => ok_answer(text),
        Err(error) => Answer {
            ok: false,
            value: Value::Null,
            error: Some(error),
        },
    };
}

/// Answer one unit check with this crate,
/// in the Node script's result shape.
fn rust_unit(value: Result<(), String>) -> Answer {
    return match value {
        Ok(()) => Answer {
            ok: true,
            value: Value::Null,
            error: None,
        },
        Err(error) => Answer {
            ok: false,
            value: Value::Null,
            error: Some(error),
        },
    };
}

/// Run every case this crate answers directly and keep the ones of one kind.
fn rust_answers(
    cases: &[Case],
    fixtures: &[Prepared],
) -> Vec<(String, Answer)> {
    let mut out: Vec<(String, Answer)> = Vec::new();
    for case in cases {
        let kind = case.kind.as_str();
        let text = case.text.as_deref().unwrap_or("");
        let answer = match kind {
            "words" => ok_answer(words_of(text)),
            "prefix" => rust_result(normalise_run_commit_prefix(text)),
            "head" => {
                let limits = limits_for(case.key.as_ref().expect("a place key"));
                ok_answer(machine_name_head_for(&limits, text))
            }
            "template" => {
                let limits = limits_for(case.key.as_ref().expect("a place key"));
                let digest = case.digest.as_ref().expect("a digest");
                ok_answer(template_name_for(&limits, text, digest))
            }
            "named" => {
                let limits = limits_for(case.key.as_ref().expect("a place key"));
                ok_answer(named_template_name_for(&limits, text))
            }
            "runWords" => {
                let root = case.root.as_deref().expect("a root");
                let fixture = fixtures
                    .iter()
                    .find(|fixture| return fixture.root == root)
                    .expect("every root is one fixture");
                let input = WorktreeWordsInput {
                    root,
                    top_stdout: fixture.top_stdout.as_deref(),
                    branch_stdout: fixture.branch_stdout.as_deref(),
                    package_folders: fixture.package_folders.as_slice(),
                    prefix: case.prefix.as_deref(),
                };
                rust_result(run_commit_words_of(&input))
            }
            "digest" => {
                let root = case.root.as_deref().expect("a root");
                let fixture = fixtures
                    .iter()
                    .find(|fixture| return fixture.root == root)
                    .expect("every root is one fixture");
                let canonical = fixture.canonical.as_deref().expect("a repository root");
                ok_answer(worktree_digest_of(canonical))
            }
            "legacy" => {
                let root = case.root.as_deref().expect("a root");
                let fixture = fixtures
                    .iter()
                    .find(|fixture| return fixture.root == root)
                    .expect("every root is one fixture");
                let canonical = fixture.canonical.as_deref().expect("a repository root");
                rust_result(legacy_worktree_machine_name_of(
                    canonical,
                    case.prefix.as_deref(),
                ))
            }
            "limitSentence" => {
                let limit = case.budget.expect("a limit") as usize;
                ok_answer(name_limit_sentence(limit, "Beam", "mvm-"))
            }
            "validateBeam" => rust_unit(validate_rfc1123_machine_name(text, 24, "Beam", "mvm-")),
            "validateBeamTemplate" => rust_unit(validate_rfc1123_template_name(text, 24, "Beam")),
            "validateGcloud" => rust_unit(validate_lowercase_machine_name(
                text,
                63,
                "Google Compute Engine",
                "mvm-",
            )),
            "machine" => Answer {
                ok: true,
                value: Value::Null,
                error: None,
            },
            _ => panic!("unknown case kind {kind}"),
        };
        out.push((String::from(kind), answer));
    }
    return out;
}

/// Decode an even-length hexadecimal suffix into its bytes.
fn bytes_of_hex(hex: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let chars: Vec<char> = hex.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let pair: String = chars[index..index + 2].iter().collect();
        bytes.push(u8::from_str_radix(pair.as_str(), 16).expect("hex digits"));
        index += 2;
    }
    return bytes;
}

#[test]
fn names_match_typescript() {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/names-of-a-run-test-scratch")
        .join(format!("{}", std::process::id()));
    std::fs::create_dir_all(scratch.as_path()).expect("the scratch folder must be made");
    let (fixtures, fixture_cases) = fixture_inputs(scratch.as_path());
    let mut cases = pure_cases();
    cases.extend(fixture_cases);
    let from_typescript = typescript_answers(cases.as_slice(), scratch.as_path());
    let from_rust = rust_answers(cases.as_slice(), fixtures.as_slice());
    let pick = |kind: &str| -> (Vec<Case>, Vec<Answer>) {
        let mut wanted_cases: Vec<Case> = Vec::new();
        let mut wanted_answers: Vec<Answer> = Vec::new();
        for (index, case) in cases.iter().enumerate() {
            if case.kind == kind {
                wanted_cases.push(case.clone());
                wanted_answers.push(from_typescript[index].clone());
            }
        }
        return (wanted_cases, wanted_answers);
    };
    let rust_for = |kind: &str| -> Vec<Answer> {
        return from_rust
            .iter()
            .filter(|(tag, _)| return tag == kind)
            .map(|(_, answer)| return answer.clone())
            .collect();
    };
    let (_, words_ts) = pick("words");
    assert_eq!(rust_for("words"), words_ts, "words_of differs");
    let (_, prefix_ts) = pick("prefix");
    assert_eq!(
        rust_for("prefix"),
        prefix_ts,
        "normalise_run_commit_prefix differs"
    );
    let (_, head_ts) = pick("head");
    assert_eq!(rust_for("head"), head_ts, "machine_name_head_for differs");
    let (_, template_ts) = pick("template");
    assert_eq!(
        rust_for("template"),
        template_ts,
        "template_name_for differs"
    );
    let (_, named_ts) = pick("named");
    assert_eq!(
        rust_for("named"),
        named_ts,
        "named_template_name_for differs"
    );
    let (_, run_ts) = pick("runWords");
    assert_eq!(
        rust_for("runWords"),
        run_ts,
        "run_commit_words_of or worktree_top_of differs"
    );
    let (_, digest_ts) = pick("digest");
    assert_eq!(rust_for("digest"), digest_ts, "worktree_digest_of differs");
    let (_, legacy_ts) = pick("legacy");
    assert_eq!(
        rust_for("legacy"),
        legacy_ts,
        "legacy_worktree_machine_name_of differs"
    );
    let (_, sentence_ts) = pick("limitSentence");
    assert_eq!(
        rust_for("limitSentence"),
        sentence_ts,
        "name_limit_sentence differs"
    );
    let (_, beam_ts) = pick("validateBeam");
    assert_eq!(
        rust_for("validateBeam"),
        beam_ts,
        "validate_rfc1123_machine_name differs"
    );
    let (_, beam_template_ts) = pick("validateBeamTemplate");
    assert_eq!(
        rust_for("validateBeamTemplate"),
        beam_template_ts,
        "validate_rfc1123_template_name differs"
    );
    let (_, gcloud_ts) = pick("validateGcloud");
    assert_eq!(
        rust_for("validateGcloud"),
        gcloud_ts,
        "validate_lowercase_machine_name differs"
    );
    let (machine_cases, machine_ts) = pick("machine");
    let machine_rust: Vec<Answer> = machine_cases
        .iter()
        .zip(machine_ts.iter())
        .map(|(case, answer)| {
            let limits = limits_for(case.key.as_ref().expect("a place key"));
            let name = answer.value.as_str().expect("a machine name");
            let digits = limits.machine_random_hex_digits;
            let at = name.len() - digits - 2;
            assert_eq!(&name[at..at + 2], "-e", "a machine name carries the marker");
            let bytes = bytes_of_hex(&name[at + 2..]);
            let text = case.text.as_ref().expect("words");
            return ok_answer(machine_name_for(&limits, text, bytes.as_slice()));
        })
        .collect();
    assert_eq!(machine_rust, machine_ts, "machine_name_for differs");
    // The refusal sentence itself, not just the thrown value.
    let refused = run_commit_words_of(&WorktreeWordsInput {
        root: "no-such-folder",
        top_stdout: None,
        branch_stdout: None,
        package_folders: &[],
        prefix: None,
    });
    assert_eq!(
        refused,
        Err(String::from(
            "the directory 'no-such-folder' is not inside a Git worktree, so run-commit cannot derive a machine name"
        )),
    );
    let _ = std::fs::remove_dir_all(scratch.as_path());
}
