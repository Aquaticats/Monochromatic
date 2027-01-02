//! The pushed-commit folder against today's program.
//!
//! One Node start answers a whole list of inputs as JSON through the
//! TypeScript functions in `../../mvm/cli/src/…`,
//! and the Rust functions must give the same answers.
//! The commit-source cases run the TypeScript side against a stand-in
//! `git` that answers recorded questions and logs every call,
//! while the Rust side gets the same recorded answers through `ask_git`.
//! One test hands in real Git in a throwaway folder with its own empty home.

#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Imports the functions under test.
use monochromatic_run_commit::the_pushed_commit::{
    AnonymousRemoteUrl,
    CommitSourceOutcome,
    GitAnswer,
    PublishedAtRemote,
    RemoteRefs,
    anonymous_remote_url_of,
    branch_holding_of,
    commit_source_of,
    folder_git_reads_run_in,
    full_machine_name_of,
    git_failure_words_of,
    is_full_commit_hash_of,
    is_published_at_remote_of,
    push_command_of,
    remote_refs_of,
    remote_url_of,
};
/// Imports JSON for the Node exchange and process and file handling for fixtures.
use serde_json::Value;
use std::cell::RefCell;
use std::ffi::OsString;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// Builds one JSON object from names and values.
/// What:
///     `object!({"kind": "hash", "text": text})` turns each value into JSON and answers the object.
/// Why:
///     `serde_json::json!` unwraps inside,
///     and the repository's Clippy settings refuse an unwrap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = { kind: 'hash', text };
/// ```
macro_rules! object {
    ({ $($name:literal: $value:expr),* $(,)? }) => {
        Value::Object(
            [$((
                $name.to_owned(),
                serde_json::to_value(&$value).expect("the value is one JSON can hold"),
            )),*]
            .into_iter()
            .collect(),
        )
    };
}

/// The TypeScript source folder of the program being replaced.
fn cli_src() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mvm/cli/src");
}

/// Runs one Node script with a JSON input on standard input and answers its JSON output.
fn run_node(
    script: &str,
    input: &Value,
    envs: &[(OsString, OsString)],
) -> Value {
    let mut command = Command::new("node");
    command
        .args(["--input-type=module-typescript", "--eval", script])
        .env("CLI_SRC", cli_src().as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in envs {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node stdin")
        .write_all(input.to_string().as_bytes())
        .expect("write Node input");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return serde_json::from_slice(output.stdout.as_slice()).expect("Node writes JSON");
}

/// One recorded Git answer with the exact words that ask for it.
struct Rule {
    args: Vec<String>,
    status: i32,
    stdout: String,
    stderr: String,
    ended: Option<u64>,
}

/// Builds one rule from borrowed words and texts.
fn rule(
    args: &[&str],
    status: i32,
    stdout: &str,
    stderr: &str,
) -> Rule {
    return Rule {
        args: args.iter().map(|word| return word.to_string()).collect(),
        status,
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
        ended: None,
    };
}

/// Builds one successful rule.
fn ok(
    args: &[&str],
    stdout: &str,
) -> Rule {
    return rule(args, 0, stdout, "");
}

/// One recorded call,
/// with input and limit kept for checking.
struct Call {
    root: String,
    args: Vec<String>,
    input: Option<String>,
    longest_ms: u64,
}

/// A recorded `ask_git` that answers rules and logs calls.
struct Fake {
    rules: Vec<Rule>,
    calls: RefCell<Vec<Call>>,
}

impl Fake {
    /// Answers one recorded question and logs it.
    fn ask(
        &self,
        root: &str,
        args: &[String],
        input: Option<&str>,
        longest_ms: u64,
    ) -> Result<GitAnswer, String> {
        self.calls.borrow_mut().push(Call {
            root: root.to_string(),
            args: args.to_vec(),
            input: input.map(|text| return text.to_string()),
            longest_ms,
        });
        for entry in self.rules.iter() {
            if entry.args.as_slice() == args {
                return Ok(GitAnswer {
                    status: entry.status,
                    stdout: entry.stdout.clone(),
                    stderr: entry.stderr.clone(),
                    ended_after_ms: entry.ended,
                });
            }
        }
        return Ok(GitAnswer {
            status: 99,
            stdout: String::new(),
            stderr: format!("no rule for {args:?}\n"),
            ended_after_ms: None,
        });
    }

    /// The logged calls with the start folder named `work` and any other root `temp`.
    fn logged(
        &self,
        work: &str,
    ) -> Vec<(String, Vec<String>)> {
        return self
            .calls
            .borrow()
            .iter()
            .map(|call| {
                return (
                    if call.root == work {
                        "work".to_string()
                    } else {
                        "temp".to_string()
                    },
                    call.args.clone(),
                );
            })
            .collect();
    }
}

/// The timeout today's program gives one question with these words.
fn expected_longest(args: &[String]) -> u64 {
    if args.first().map(|word| return word.as_str()) == Some("status")
        || args.first().map(|word| return word.as_str()) == Some("--no-literal-pathspecs")
    {
        return 1_800_000;
    }
    return 60_000;
}

/// One commit-source scenario && its expected refusal or success marker.
struct Scenario {
    name: &'static str,
    root: String,
    revision: Option<String>,
    rules: Vec<Rule>,
    expect: &'static str,
}

/// The commit both sides take in the happy scenarios and a second commit hash.
fn hashes() -> (String, String) {
    return ("a".repeat(40), "b".repeat(40));
}

/// The rules of a clean worktree whose remote `origin` is at `url`.
fn happy_rules(
    commit: &str,
    url: &str,
    branch: &str,
    tip_stdout: &str,
) -> Vec<Rule> {
    let mut rules = vec![
        ok(&["status", "--porcelain", "--untracked-files=normal"], ""),
        ok(
            &["rev-parse", "--verify", "HEAD^{commit}"],
            &format!("{commit}\n"),
        ),
    ];
    if branch.is_empty() {
        rules.push(rule(
            &["symbolic-ref", "--quiet", "--short", "HEAD"],
            1,
            "",
            "",
        ));
        rules.push(ok(&["config", "--get", "remote.pushDefault"], "origin\n"));
    } else {
        rules.push(ok(
            &["symbolic-ref", "--quiet", "--short", "HEAD"],
            &format!("{branch}\n"),
        ));
        rules.push(rule(
            &["config", "--get", &format!("branch.{branch}.pushRemote")],
            1,
            "",
            "",
        ));
        rules.push(ok(&["config", "--get", "remote.pushDefault"], "origin\n"));
        rules.push(ok(
            &["config", "--get", &format!("branch.{branch}.remote")],
            "origin\n",
        ));
    }
    rules.push(ok(
        &["config", "--get", "remote.origin.url"],
        &format!("{url}\n"),
    ));
    rules.push(ok(
        &[
            "ls-remote",
            "--refs",
            "origin",
            "refs/heads/*",
            "refs/tags/*",
        ],
        tip_stdout,
    ));
    return rules;
}

/// The unpublished tail after the remote's tips are known:
/// ancestry,
/// bare repo,
/// fetch,
/// refs,
/// holding branch.
fn unpublished_tail(
    commit: &str,
    other: &str,
    mode: &str,
    holding_stdout: &str,
) -> Vec<Rule> {
    let rules = vec![
        ok(
            &[
                "rev-list",
                "--max-count=1",
                "--ancestry-path",
                &format!("{commit}..{other}"),
            ],
            "",
        ),
        if mode == "init-fail" {
            rule(
                &["init", "--bare", "--quiet"],
                128,
                "",
                "fatal: init nope\n",
            )
        } else {
            ok(&["init", "--bare", "--quiet"], "")
        },
        if mode == "fetch-ok" {
            ok(
                &[
                    "fetch",
                    "--quiet",
                    "--depth=1",
                    "--filter=tree:0",
                    "--no-tags",
                    "https://example.invalid/o/r.git",
                    commit,
                ],
                "",
            )
        } else {
            rule(
                &[
                    "fetch",
                    "--quiet",
                    "--depth=1",
                    "--filter=tree:0",
                    "--no-tags",
                    "https://example.invalid/o/r.git",
                    commit,
                ],
                128,
                "",
                "fatal: no such commit\n",
            )
        },
        if mode == "temp-unanswered" {
            rule(
                &[
                    "ls-remote",
                    "--refs",
                    "https://example.invalid/o/r.git",
                    "refs/heads/*",
                    "refs/tags/*",
                ],
                128,
                "",
                "fatal: gone\n",
            )
        } else {
            ok(
                &[
                    "ls-remote",
                    "--refs",
                    "https://example.invalid/o/r.git",
                    "refs/heads/*",
                    "refs/tags/*",
                ],
                &format!("{other} refs/heads/main\n"),
            )
        },
        ok(
            &[
                "for-each-ref",
                "--contains",
                commit,
                "--format=%(refname:short)",
                "refs/heads",
            ],
            holding_stdout,
        ),
    ];
    return rules;
}

/// Every recorded commit-source scenario for both programs.
fn scenarios() -> Vec<Scenario> {
    let (commit, other) = hashes();
    let tip = format!("{commit} refs/heads/main\n{other} refs/tags/v1\n");
    let other_tip = format!("{other} refs/heads/main\n");
    let url = "ssh://git@example.invalid/o/r.git";
    fn add_scenario(
        list2: &mut Vec<Scenario>,
        name: &'static str,
        rules2: Vec<Rule>,
        expect2: &'static str,
    ) {
        list2.push(Scenario {
            name,
            root: "/work".to_string(),
            revision: None,
            rules: rules2,
            expect: expect2,
        });
    }
    let mut list: Vec<Scenario> = Vec::new();
    add_scenario(
        &mut list,
        "clean published tip",
        happy_rules(&commit, url, "main", &tip),
        "published-tip",
    );
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[0] = ok(
            &["status", "--porcelain", "--untracked-files=normal"],
            " M file.txt\n?? new.txt\n",
        );
        add_scenario(
            &mut list,
            "dirty worktree",
            rules,
            "has changes that are not committed",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[0] = ok(
            &["status", "--porcelain", "--untracked-files=normal"],
            "?? pkg/\n",
        );
        rules.insert(
            1,
            ok(
                &[
                    "--no-literal-pathspecs",
                    "ls-files",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                    ":(top,literal)pkg",
                ],
                "\0",
            ),
        );
        add_scenario(&mut list, "stale folder gone", rules, "published-tip");
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[0] = ok(
            &["status", "--porcelain", "--untracked-files=normal"],
            "?? pkg/\n",
        );
        rules.insert(
            1,
            ok(
                &[
                    "--no-literal-pathspecs",
                    "ls-files",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                    ":(top,literal)pkg",
                ],
                "pkg/new.txt\0",
            ),
        );
        add_scenario(
            &mut list,
            "stale folder alive",
            rules,
            "has changes that are not committed",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[0] = ok(
            &["status", "--porcelain", "--untracked-files=normal"],
            "?? pkg/\n",
        );
        rules.insert(
            1,
            rule(
                &[
                    "--no-literal-pathspecs",
                    "ls-files",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                    ":(top,literal)pkg",
                ],
                128,
                "",
                "fatal: ls\n",
            ),
        );
        add_scenario(
            &mut list,
            "stale folder question fails",
            rules,
            "has changes that are not committed",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[0] = rule(
            &["status", "--porcelain", "--untracked-files=normal"],
            128,
            "",
            &format!("{}\nfatal: nope\n", "x".repeat(3000)),
        );
        add_scenario(&mut list, "status fails long", rules, "Git exited 128");
    }
    {
        let mut rules = vec![
            ok(
                &[
                    "rev-parse",
                    "--verify",
                    "--end-of-options",
                    "-evil^{commit}",
                ],
                &format!("{commit}\n"),
            ),
            ok(&["symbolic-ref", "--quiet", "--short", "HEAD"], "main\n"),
            rule(&["config", "--get", "branch.main.pushRemote"], 1, "", ""),
            ok(&["config", "--get", "remote.pushDefault"], "origin\n"),
            ok(&["config", "--get", "branch.main.remote"], "origin\n"),
            ok(
                &["config", "--get", "remote.origin.url"],
                &format!("{url}\n"),
            ),
            ok(
                &[
                    "ls-remote",
                    "--refs",
                    "origin",
                    "refs/heads/*",
                    "refs/tags/*",
                ],
                &tip,
            ),
        ];
        list.push(Scenario {
            name: "named revision skips status",
            root: "/work".to_string(),
            revision: Some("-evil".to_string()),
            rules: std::mem::take(&mut rules),
            expect: "published-tip",
        });
    }
    {
        let mut rules = vec![rule(
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                "-evil \"x\"\nnext^{commit}",
            ],
            128,
            "",
            "fatal: bad revision\n",
        )];
        list.push(Scenario {
            name: "named revision fails",
            root: "/work".to_string(),
            revision: Some("-evil \"x\"\nnext".to_string()),
            rules: std::mem::take(&mut rules),
            expect: "names no full commit in the worktree",
        });
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[1] = ok(&["rev-parse", "--verify", "HEAD^{commit}"], "abc123\n");
        rules.truncate(2);
        add_scenario(
            &mut list,
            "short HEAD hash",
            rules,
            "names no full commit at HEAD",
        );
    }
    {
        let rules = happy_rules(&commit, url, "", &tip);
        add_scenario(
            &mut list,
            "detached origin fallback",
            rules,
            "published-tip",
        );
    }
    {
        let mut rules: Vec<Rule> = vec![
            ok(&["status", "--porcelain", "--untracked-files=normal"], ""),
            ok(
                &["rev-parse", "--verify", "HEAD^{commit}"],
                &format!("{commit}\n"),
            ),
            ok(&["symbolic-ref", "--quiet", "--short", "HEAD"], "main\n"),
            rule(&["config", "--get", "branch.main.pushRemote"], 1, "", ""),
            rule(&["config", "--get", "remote.pushDefault"], 1, "", ""),
            rule(&["config", "--get", "branch.main.remote"], 1, "", ""),
            ok(&["remote"], ""),
        ];
        add_scenario(
            &mut list,
            "no remote",
            std::mem::take(&mut rules),
            "names no remote",
        );
    }
    {
        let mut rules = happy_rules(&commit, "https://example.invalid/", "main", &tip);
        rules.truncate(7);
        add_scenario(
            &mut list,
            "root path refused",
            rules,
            "has no URL that a machine can fetch anonymously",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &tip);
        rules[7] = rule(
            &[
                "ls-remote",
                "--refs",
                "origin",
                "refs/heads/*",
                "refs/tags/*",
            ],
            128,
            "",
            "fatal: cannot reach\n",
        );
        add_scenario(&mut list, "ls-remote unanswered", rules, "did not answer");
    }
    {
        let mut rules = happy_rules(
            &commit,
            "https://example.invalid/cafe.git",
            "main",
            &other_tip,
        );
        rules.push(ok(
            &[
                "rev-list",
                "--max-count=1",
                "--ancestry-path",
                &format!("{commit}..{other}"),
            ],
            &format!("{commit}\n"),
        ));
        add_scenario(&mut list, "ancestor published", rules, "published-tip");
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &other_tip);
        rules.extend(unpublished_tail(&commit, &other, "fetch-ok", ""));
        add_scenario(&mut list, "fetch published", rules, "published-tip");
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &other_tip);
        rules.extend(unpublished_tail(&commit, &other, "answered", "café-日本\n"));
        add_scenario(
            &mut list,
            "unpublished holding branch",
            rules,
            "git push origin café-日本",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &other_tip);
        rules.extend(unpublished_tail(&commit, &other, "temp-unanswered", ""));
        rules.truncate(rules.len() - 1);
        add_scenario(&mut list, "fetch then unanswered", rules, "did not answer");
    }
    {
        let mut rules = happy_rules(&commit, url, "main", &other_tip);
        rules.extend(unpublished_tail(&commit, &other, "init-fail", ""));
        rules.truncate(rules.len() - 1);
        add_scenario(
            &mut list,
            "init fails",
            rules,
            "an empty repository to ask the remote for commit",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "", &other_tip);
        rules.extend(unpublished_tail(&commit, &other, "answered", ""));
        if let Some(last) = rules.last_mut() {
            last.status = 1;
            last.stdout = String::new();
        }
        add_scenario(
            &mut list,
            "unpublished detached refspec",
            rules,
            "refs/heads/run-commit-",
        );
    }
    {
        let mut rules = happy_rules(&commit, url, "main", "");
        rules.push(ok(
            &[
                "for-each-ref",
                "--contains",
                &commit,
                "--format=%(refname:short)",
                "refs/heads",
            ],
            "",
        ));
        add_scenario(&mut list, "empty refs unpublished", rules, "is not pushed");
    }
    return list;
}

/// The pure answers of both programs on one input list.
#[test]
fn pure_answers_match_typescript() {
    let mut urls: Vec<(String, &str)> = [
        ("", "match"),
        ("   ", "match"),
        ("-", "skip"),
        ("not a remote", "skip"),
        ("/work/repo", "skip"),
        ("file:///work/repo", "skip"),
        ("ftp://example.invalid/r", "skip"),
        ("a:b", "match"),
        ("host:", "match"),
        (":", "skip"),
        ("host:/", "match"),
        ("host:.", "skip"),
        ("git@example.invalid:owner/repo.git", "match"),
        ("example.invalid:owner/repo.git", "match"),
        ("user@@example.invalid:o/r.git", "match"),
        ("git@example.invalid:/o/r.git", "match"),
        ("git@ho st:o/r.git", "skip"),
        ("host:pa th", "skip"),
        (
            "https://user:token@example.invalid/owner/repo.git?x=1#frag",
            "match",
        ),
        ("ssh://git@example.invalid:2222/owner/repo.git", "match"),
        ("git://example.invalid:9418/o/r.git", "match"),
        ("git://127.0.0.1:33149/origin.git", "match"),
        ("https://EXAMPLE.invalid/Owner/Repo.git", "match"),
        ("ssh://Example.Invalid/Owner/Repo.git", "match"),
        ("https://example.invalid:80/a", "match"),
        ("https://example.invalid:443/a", "match"),
        ("https://example.invalid:8443/a", "match"),
        ("http://example.invalid:443/a", "match"),
        ("http://example.invalid:80/a", "match"),
        ("http://example.invalid:080/a", "match"),
        ("https://example.invalid:0/a", "match"),
        ("https://example.invalid:/a", "match"),
        ("https://example.invalid:99999/a", "skip"),
        ("https://example.invalid:12x/a", "skip"),
        ("https://example.invalid:080/a", "match"),
        ("ssh://Example.Invalid/a/../b", "skip"),
        ("ssh://example.invalid", "match"),
        ("ssh://example.invalid/", "match"),
        ("ssh://example.invalid?x", "match"),
        ("https://example.invalid", "match"),
        ("https://example.invalid/", "match"),
        ("https://example.invalid?x", "match"),
        ("https://example.invalid/.", "skip"),
        ("https://example.invalid/a/..", "skip"),
        ("https://example.invalid/a/.", "skip"),
        ("https://example.invalid/%2e%2e/b", "skip"),
        ("https://example.invalid/a//b", "match"),
        ("https://example.invalid/a b", "skip"),
        ("https://example.invalid/café", "skip"),
        ("https://example.invalid/\u{1f600}", "skip"),
        ("https://münchen.invalid/repo", "skip"),
        ("https://faß.invalid/repo", "skip"),
        ("https://\u{1f600}.invalid/repo", "skip"),
        ("ssh://münchen.invalid/repo", "skip"),
        ("ssh://\u{1f600}.invalid/repo", "skip"),
        ("https://127.0.0.1/repo", "skip"),
        ("https://2130706433/repo", "skip"),
        ("https://0x7f.1/repo", "skip"),
        ("https://0177.0.0.01/repo", "skip"),
        ("https://999.1.1.1/repo", "skip"),
        ("https://1.2.3/repo", "skip"),
        ("https://1.2.65535/repo", "skip"),
        ("https://1.2.65536/repo", "skip"),
        ("https://example.123/repo", "skip"),
        ("https://example.invalid./repo", "match"),
        ("https://example..invalid/repo", "match"),
        ("https://exa mple.invalid/repo", "skip"),
        ("https://ex%zzample.invalid/repo", "skip"),
        ("https://%65xample.invalid/repo", "skip"),
        ("https://[::1]/repo", "skip"),
        ("https://[0:0:0:0:0:ffff:127.0.0.1]/repo", "skip"),
        ("https://[fe80::1%25en0]/repo", "skip"),
        ("https://[1:2:3:4:5:6:7:8:9]/repo", "skip"),
        ("https://example.invalid/a%2Fb", "match"),
        ("https://example.invalid/a%2fb", "match"),
        ("https://example.invalid/a%zz", "match"),
        ("https://example.invalid/a[b]", "match"),
        ("https://example.invalid/a|b", "match"),
        ("https://example.invalid/a:b@c", "match"),
        ("https://example.invalid/a\tb\nc", "skip"),
        ("https://example.invalid/a|b^c`d{e}f\"g", "skip"),
        ("https://example.invalid\\a\\b", "skip"),
        ("ssh://host/a\\b", "skip"),
        ("https:example.invalid/repo", "match"),
        ("https:////example.invalid/repo", "skip"),
        ("https:///path", "skip"),
        ("https://foo_bar.invalid/repo", "skip"),
        ("ssh://foo_bar.invalid/repo", "skip"),
        ("ssh://0177.0.0.01/repo", "match"),
        ("ssh://2130706433/repo", "match"),
        ("ssh://example.123/repo", "match"),
        ("https://[2001:DB8::1]/repo", "skip"),
        ("https://[1:0:0:2:0:0:3:4]/repo", "skip"),
        ("git@example.invalid:o/r.git?x#y", "skip"),
        ("git@2130706433:o/r.git", "match"),
        ("https://user:pa:ss@example.invalid/a", "match"),
        ("https://@example.invalid/a", "match"),
        ("https://example.invalid/a?b#c", "match"),
    ]
    .iter()
    .map(|(url, kind)| return (url.to_string(), *kind))
    .collect();
    urls.push((
        format!("https://example.invalid/{}", "a".repeat(5000)),
        "match",
    ));
    urls.push((format!("git@example.invalid:{}", "é".repeat(3000)), "skip"));
    urls.push(("https://example.invalid/\u{a0}".to_string(), "match"));
    let mut cases: Vec<Value> = Vec::new();
    let mut expected: Vec<String> = Vec::new();
    for (url, _kind) in urls.iter() {
        cases.push(object!({"kind": "anon", "url": url}));
        expected.push(match anonymous_remote_url_of(url) {
            AnonymousRemoteUrl::Anonymous {
                url: rewritten,
            } => format!("anonymous:{rewritten}"),
            AnonymousRemoteUrl::Refused => "refused".to_string(),
            AnonymousRemoteUrl::NotPlainAddress => "not-plain".to_string(),
        });
    }
    let hashes: Vec<String> = vec![
        "a".repeat(40),
        "0".repeat(64),
        "a".repeat(39),
        "a".repeat(41),
        "A".repeat(40),
        format!("{}g", "a".repeat(63)),
        String::new(),
        "é".repeat(40),
        "\u{1f600}".repeat(20),
        format!("{}é", "a".repeat(39)),
        "a".repeat(10_000),
    ];
    for text in hashes.iter() {
        cases.push(object!({"kind": "hash", "text": text}));
        expected.push(is_full_commit_hash_of(text).to_string());
    }
    for (remote, commit, branch) in [
        ("origin", "abc", "main"),
        ("origin", "abc", ""),
        ("up stream", "c\"x", "café-日本"),
    ] {
        cases.push(object!({"kind": "push", "remote": remote, "commit": commit, "branch": branch}));
        expected.push(push_command_of(remote, commit, branch));
    }
    for name in ["dev-01", "", "a b\"c"] {
        cases.push(object!({"kind": "full", "name": name}));
        expected.push(full_machine_name_of(name, "mvm-"));
    }
    for (status, stderr, ended) in [
        (128, "fatal: x\n".to_string(), None),
        (1, "  \n ".to_string(), None),
        (2, "x".repeat(3000), None),
        (3, "é".repeat(2500), None),
        (4, "\u{1f600}".repeat(1200), None),
        (1, "\u{0085}x\u{0085}".to_string(), None),
        (1, "\u{feff}x\u{feff}".to_string(), None),
        (128, "fatal: y".to_string(), Some(60_000u64)),
        (1, String::new(), Some(500)),
        (1, String::new(), Some(1500)),
        (1, String::new(), Some(1_800_000)),
        (1, String::new(), Some(0)),
    ] {
        cases.push(
            object!({"kind": "fail", "status": status, "stderr": stderr, "endedAfterMs": ended}),
        );
        expected.push(git_failure_words_of(&GitAnswer {
            status,
            stdout: String::new(),
            stderr,
            ended_after_ms: ended,
        }));
    }
    cases.push(object!({"kind": "consts"}));
    expected.push(format!(
        "{}/{}",
        monochromatic_run_commit::the_pushed_commit::GIT_QUERY_TIMEOUT_MS,
        monochromatic_run_commit::the_pushed_commit::GIT_STATUS_TIMEOUT_MS
    ));
    let script = "const { readFileSync } = await import('node:fs'); const { pathToFileURL } = await import('node:url'); const base = pathToFileURL(process.env.CLI_SRC).href; const remote = await import(base + '/backend/run-commit/commit-remote.ts'); const gq = await import(base + '/backend/run-commit/commit-git-query.ts'); const cs = await import(base + '/backend/run-commit/commit-source.ts'); const input = JSON.parse(readFileSync(0, 'utf8')); const out = input.cases.map((c) => { if (c.kind === 'anon') { const r = remote.anonymousRemoteUrlOf(c.url); return r.kind === 'anonymous' ? 'anonymous:' + r.url : 'refused'; } if (c.kind === 'hash') return String(remote.isFullCommitHashOf(c.text)); if (c.kind === 'push') return remote.pushCommandOf({ remote: c.remote, commit: c.commit, branch: c.branch }); if (c.kind === 'full') return cs.fullBeamNameOf(c.name); if (c.kind === 'consts') return gq.GIT_QUERY_TIMEOUT_MS + '/' + gq.GIT_STATUS_TIMEOUT_MS; return gq.gitFailureWordsOf({ status: c.status, stdout: '', stderr: c.stderr, ...(c.endedAfterMs === null ? {} : { endedAfterMs: c.endedAfterMs }) }); }); process.stdout.write(JSON.stringify(out));";
    let actual = run_node(script, &object!({"cases": cases}), &[]);
    let got: Vec<String> = actual
        .as_array()
        .expect("array")
        .iter()
        .map(|value| return value.as_str().expect("string").to_string())
        .collect();
    for (index, ((_url, kind), rust_answer)) in urls.iter().zip(expected.iter()).enumerate() {
        if *kind == "skip" {
            assert_eq!(rust_answer, "not-plain", "url case {index}");
        } else {
            assert_eq!(got[index], *rust_answer, "url case {index}");
        }
    }
    assert_eq!(got[urls.len()..], expected[urls.len()..]);
}

/// The one-question answers of both programs through a recorded `ask_git`.
#[test]
fn remote_questions_match_typescript() {
    let (commit, _other) = hashes();
    {
        let fake = Fake {
            rules: vec![ok(
                &["config", "--get", "remote.origin.url"],
                " ssh://git@example.invalid/o/r.git \n",
            )],
            calls: RefCell::new(Vec::new()),
        };
        let url = remote_url_of("/work", "origin", &|root, args, input, longest| {
            return fake.ask(root, args, input, longest);
        })
        .expect("url");
        assert_eq!(url, "ssh://git@example.invalid/o/r.git");
    }
    {
        let fake = Fake {
            rules: vec![rule(&["config", "--get", "remote.origin.url"], 1, "", "")],
            calls: RefCell::new(Vec::new()),
        };
        assert_eq!(
            remote_url_of("/work", "origin", &|root, args, input, longest| return fake
                .ask(root, args, input, longest))
            .expect("empty url"),
            ""
        );
    }
    {
        let fake = Fake {
            rules: vec![ok(
                &[
                    "ls-remote",
                    "--refs",
                    "origin",
                    "refs/heads/*",
                    "refs/tags/*",
                ],
                &format!("{commit} refs/heads/main\njunk line\n{commit} refs/tags/x\n"),
            )],
            calls: RefCell::new(Vec::new()),
        };
        match remote_refs_of("/work", "origin", &|root, args, input, longest| {
            return fake.ask(root, args, input, longest);
        })
        .expect("refs")
        {
            RemoteRefs::Answered(shas) => assert_eq!(shas, vec![commit.clone()]),
            RemoteRefs::Unanswered => panic!("answered expected"),
        }
    }
    {
        let fake = Fake {
            rules: vec![rule(
                &[
                    "ls-remote",
                    "--refs",
                    "origin",
                    "refs/heads/*",
                    "refs/tags/*",
                ],
                128,
                "",
                "fatal\n",
            )],
            calls: RefCell::new(Vec::new()),
        };
        assert!(matches!(
            remote_refs_of("/work", "origin", &|root, args, input, longest| return fake
                .ask(root, args, input, longest))
            .expect("refs"),
            RemoteRefs::Unanswered
        ));
    }
    {
        let fake = Fake {
            rules: vec![ok(
                &[
                    "for-each-ref",
                    "--contains",
                    &commit,
                    "--format=%(refname:short)",
                    "refs/heads",
                ],
                "\n  \nfeature/x\n",
            )],
            calls: RefCell::new(Vec::new()),
        };
        assert_eq!(
            branch_holding_of("/work", &commit, &|root, args, input, longest| return fake
                .ask(root, args, input, longest))
            .expect("branch"),
            Some("feature/x".to_string())
        );
    }
    {
        let fake = Fake {
            rules: vec![rule(
                &[
                    "for-each-ref",
                    "--contains",
                    &commit,
                    "--format=%(refname:short)",
                    "refs/heads",
                ],
                1,
                "",
                "",
            )],
            calls: RefCell::new(Vec::new()),
        };
        assert_eq!(
            branch_holding_of("/work", &commit, &|root, args, input, longest| return fake
                .ask(root, args, input, longest))
            .expect("none"),
            None
        );
    }
    {
        let fake = Fake {
            rules: vec![],
            calls: RefCell::new(Vec::new()),
        };
        assert_eq!(
            is_published_at_remote_of(
                "/work",
                &commit,
                "https://example.invalid/o/r.git",
                std::slice::from_ref(&commit),
                "/temp",
                &|root, args, input, longest| return fake.ask(root, args, input, longest)
            )
            .expect("pub"),
            PublishedAtRemote::Published
        );
        assert_eq!(
            is_published_at_remote_of(
                "/work",
                &commit,
                "https://example.invalid/o/r.git",
                &[],
                "/temp",
                &|root, args, input, longest| return fake.ask(root, args, input, longest)
            )
            .expect("not"),
            PublishedAtRemote::NotPublished
        );
        assert!(fake.calls.borrow().is_empty());
    }
    let mut fetch_rule = rule(
        &[
            "fetch",
            "--quiet",
            "--depth=1",
            "--filter=tree:0",
            "--no-tags",
            "https://example.invalid/o/r.git",
            &commit,
        ],
        128,
        "",
        "",
    );
    fetch_rule.ended = Some(60_000);
    let other = hashes().1;
    {
        let fake = Fake {
            rules: vec![
                ok(
                    &[
                        "rev-list",
                        "--max-count=1",
                        "--ancestry-path",
                        &format!("{commit}..{other}"),
                    ],
                    "",
                ),
                ok(&["init", "--bare", "--quiet"], ""),
                fetch_rule,
            ],
            calls: RefCell::new(Vec::new()),
        };
        assert_eq!(
            is_published_at_remote_of(
                "/work",
                &commit,
                "https://example.invalid/o/r.git",
                &[other],
                "/temp",
                &|root, args, input, longest| return fake.ask(root, args, input, longest)
            )
            .expect("unanswered"),
            PublishedAtRemote::Unanswered
        );
        assert_eq!(fake.calls.borrow().len(), 3);
    }
}

/// The recorded commit-source scenarios of both programs,
/// with calls compared.
#[test]
fn commit_source_matches_typescript_recorded_git() {
    let folder = temp_folder("recorded");
    let bin = folder.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin folder");
    let standin = bin.join("git");
    let standin_text = "#!/usr/bin/env node\nconst fs = require('node:fs');\nconst argv = process.argv.slice(2);\nconst root = argv[1];\nconst rest = argv.slice(2);\nfs.appendFileSync(process.env.CALLS_FILE, JSON.stringify({ root, args: rest }) + '\\n');\nconst rules = JSON.parse(fs.readFileSync(process.env.SCENARIO_FILE, 'utf8'));\nconst key = JSON.stringify(rest);\nconst found = rules.find((entry) => JSON.stringify(entry.args) === key);\nif (!found) { process.stderr.write('no rule for ' + key + '\\n'); process.exitCode = 99; } else { process.stdout.write(found.stdout); process.stderr.write(found.stderr); process.exitCode = found.status; }\n";
    std::fs::write(standin.as_path(), standin_text).expect("stand-in git");
    std::fs::set_permissions(standin.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("stand-in mode");
    let scenario_file = folder.join("scenario.json");
    let calls_file = folder.join("calls.jsonl");
    let scenarios = scenarios();
    let input_rules: Vec<Value> = scenarios.iter().map(|scenario| object!({"root": scenario.root, "revision": scenario.revision, "rules": scenario.rules.iter().map(|entry| object!({"args": entry.args, "status": entry.status, "stdout": entry.stdout, "stderr": entry.stderr})).collect::<Vec<Value>>()})).collect();
    let script = "const fs = await import('node:fs'); const { pathToFileURL } = await import('node:url'); const base = pathToFileURL(process.env.CLI_SRC).href; const cs = await import(base + '/backend/run-commit/commit-source.ts'); const input = JSON.parse(fs.readFileSync(0, 'utf8')); const out = []; for (const sc of input.scenarios) { fs.writeFileSync(process.env.SCENARIO_FILE, JSON.stringify(sc.rules)); fs.writeFileSync(process.env.CALLS_FILE, ''); let result; try { const found = await cs.commitSourceOf({ root: sc.root, ...(sc.revision === null ? {} : { commit: sc.revision }) }); result = { ok: { commit: found.commit, remoteUrl: found.remoteUrl } }; } catch (error) { result = { err: error.message }; } const calls = fs.readFileSync(process.env.CALLS_FILE, 'utf8').split('\\n').filter((line) => line !== '').map((line) => { const call = JSON.parse(line); return { root: call.root === sc.root ? 'work' : 'temp', args: call.args }; }); out.push({ result, calls }); } process.stdout.write(JSON.stringify(out));";
    let mut path_value = bin.as_os_str().to_owned();
    path_value.push(":");
    path_value.push(std::env::var_os("PATH").unwrap_or_default());
    let envs = vec![
        (OsString::from("PATH"), path_value),
        (
            OsString::from("SCENARIO_FILE"),
            scenario_file.as_os_str().to_owned(),
        ),
        (
            OsString::from("CALLS_FILE"),
            calls_file.as_os_str().to_owned(),
        ),
    ];
    let actual = run_node(
        script,
        &object!({"scenarios": input_rules}),
        envs.as_slice(),
    );
    let actual_list = actual.as_array().expect("scenario array");
    assert_eq!(actual_list.len(), scenarios.len());
    for (scenario, node_result) in scenarios.iter().zip(actual_list.iter()) {
        let fake = Fake {
            rules: scenario
                .rules
                .iter()
                .map(|entry| {
                    return Rule {
                        args: entry.args.clone(),
                        status: entry.status,
                        stdout: entry.stdout.clone(),
                        stderr: entry.stderr.clone(),
                        ended: entry.ended,
                    };
                })
                .collect(),
            calls: RefCell::new(Vec::new()),
        };
        let ask = |root: &str, args: &[String], input: Option<&str>, longest_ms: u64| {
            return fake.ask(root, args, input, longest_ms);
        };
        let rust_result = match commit_source_of(
            scenario.revision.as_deref(),
            scenario.root.as_str(),
            "/temp-bare",
            &ask,
        ) {
            Ok(CommitSourceOutcome::Taken(source)) => {
                object!({"ok": object!({"commit": source.commit, "remoteUrl": source.remote_url})})
            }
            Ok(CommitSourceOutcome::NotPlainAddress) => object!({"notPlain": true}),
            Err(words) => object!({"err": words}),
        };
        assert_eq!(
            rust_result, node_result["result"],
            "scenario {}",
            scenario.name
        );
        let result_text = rust_result.to_string();
        assert!(
            scenario.expect == "published-tip" && rust_result["ok"].is_object()
                || result_text.contains(scenario.expect),
            "scenario {} expect {} in {}",
            scenario.name,
            scenario.expect,
            result_text
        );
        let node_calls: Vec<(String, Vec<String>)> = node_result["calls"]
            .as_array()
            .expect("calls")
            .iter()
            .map(|call| {
                return (
                    call["root"].as_str().expect("root").to_string(),
                    call["args"]
                        .as_array()
                        .expect("args")
                        .iter()
                        .map(|word| return word.as_str().expect("word").to_string())
                        .collect(),
                );
            })
            .collect();
        // Today's program asks the push-remote settings side by side
        // (Promise.all in remoteNameOf), so their log order varies;
        // only that side-by-side group compares as a set, every other
        // call keeps its place in the order.
        assert_eq!(
            calls_with_side_by_side_groups_sorted(fake.logged(scenario.root.as_str())),
            calls_with_side_by_side_groups_sorted(node_calls),
            "calls of scenario {}",
            scenario.name
        );
        for call in fake.calls.borrow().iter() {
            assert!(call.input.is_none(), "input of scenario {}", scenario.name);
            assert_eq!(
                call.longest_ms,
                expected_longest(call.args.as_slice()),
                "limit of scenario {} at {:?}",
                scenario.name,
                call.args
            );
        }
    }
}

/// Whether one call is one of the config questions today's program
/// asks side by side through `Promise.all`.
fn is_side_by_side_config_call(args: &[String]) -> bool {
    if args.len() != 3 || args[0] != "config" || args[1] != "--get" {
        return false;
    }
    let key: &str = args[2].as_str();
    return key == "remote.pushDefault"
        || (key.starts_with("branch.")
            && (key.ends_with(".pushRemote") || key.ends_with(".remote")));
}

/// The calls with every run of side-by-side calls sorted inside its
/// run,
/// so the group compares as a set and all other order stands.
fn calls_with_side_by_side_groups_sorted(
    calls: Vec<(String, Vec<String>)>
) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut group: Vec<(String, Vec<String>)> = Vec::new();
    for call in calls {
        if is_side_by_side_config_call(call.1.as_slice()) {
            group.push(call);
            continue;
        }
        group.sort();
        out.append(&mut group);
        out.push(call);
    }
    group.sort();
    out.append(&mut group);
    return out;
}

/// One folder under the fresh temporary folder of this test process.
fn temp_folder(name: &str) -> PathBuf {
    let base = std::env::var_os("TMPDIR").expect("TMPDIR from the empty home");
    let folder = Path::new(base.as_os_str()).join(format!("the-pushed-commit-{name}"));
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("temp folder");
    return folder;
}

/// Whether a `.git` path exists for the folder probe,
/// with a refusal for other errors.
fn marker_exists(path: &str) -> Result<bool, String> {
    return match std::fs::metadata(path) {
        Ok(_about) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    };
}

/// The checkout-top folders of both programs over real fixture folders.
#[test]
fn folder_git_reads_run_in_matches_typescript() {
    let root = temp_folder("folders");
    let checkout = root.join("checkout");
    std::fs::create_dir_all(checkout.join(".git")).expect("checkout .git");
    std::fs::create_dir_all(checkout.join("package/mvm/cli")).expect("package folder");
    let worktree = root.join("linked");
    std::fs::create_dir_all(worktree.join("package/mvm/cli")).expect("worktree package");
    std::fs::write(worktree.join(".git"), "gitdir: elsewhere\n").expect("worktree marker file");
    let outer = root.join("outer");
    let nested = outer.join("worktrees/round");
    std::fs::create_dir_all(outer.join(".git")).expect("outer .git");
    std::fs::create_dir_all(nested.join("package/mvm/cli")).expect("nested package");
    std::fs::write(nested.join(".git"), "gitdir: outer\n").expect("nested marker file");
    let plain = root.join("plain/a/b");
    std::fs::create_dir_all(plain.as_path()).expect("plain folder");
    let text = |path: &PathBuf| return path.to_string_lossy().into_owned();
    let cases: Vec<String> = vec![
        text(&checkout.join("package/mvm/cli")),
        text(&checkout),
        text(&worktree.join("package/mvm/cli")),
        text(&nested.join("package/mvm/cli")),
        text(&plain),
        format!("{}/package/../package/.", text(&checkout)),
    ];
    let script = "const { readFileSync } = await import('node:fs'); const { pathToFileURL } = await import('node:url'); const base = pathToFileURL(process.env.CLI_SRC).href; const mod = await import(base + '/folder-git-reads-run-in.ts'); const input = JSON.parse(readFileSync(0, 'utf8')); const out = []; for (const folder of input.folders) { try { out.push(await mod.folderGitReadsRunIn({ folder })); } catch (error) { out.push('ERR:' + error.message); } } process.stdout.write(JSON.stringify(out));";
    let actual = run_node(script, &object!({"folders": cases}), &[]);
    let got: Vec<String> = actual
        .as_array()
        .expect("array")
        .iter()
        .map(|value| return value.as_str().expect("string").to_string())
        .collect();
    for (folder, node_answer) in cases.iter().zip(got.iter()) {
        let mut probe = |path: &str| return marker_exists(path);
        let rust_answer = folder_git_reads_run_in(folder.as_str(), "/", &mut probe);
        match rust_answer {
            Ok(answer) => assert_eq!(&answer, node_answer, "folder {folder}"),
            Err(words) => assert!(
                node_answer.starts_with("ERR:"),
                "folder {folder}: rust {words} node {node_answer}"
            ),
        }
    }
    let mut probe = |path: &str| return marker_exists(path);
    assert_eq!(
        folder_git_reads_run_in(
            "package/..",
            checkout.to_string_lossy().as_ref(),
            &mut probe
        )
        .expect("resolved"),
        checkout.to_string_lossy().into_owned()
    );
    let mut failing = |_path: &str| return Err("probe refused here".to_string());
    assert_eq!(
        folder_git_reads_run_in(checkout.to_string_lossy().as_ref(), "/", &mut failing),
        Err("probe refused here".to_string())
    );
}

/// Runs real Git with the query environment and a deadline,
/// through its reader threads.
fn run_real_git(
    home: &Path,
    root: &str,
    args: &[String],
    input: Option<&str>,
    longest_ms: u64,
) -> Result<GitAnswer, String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(args.iter());
    command
        .env("HOME", home)
        .env("GIT_ASKPASS", "")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0");
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|error| return error.to_string())?;
    if let Some(text) = input {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(text.as_bytes())
            .map_err(|error| return error.to_string())?;
    }
    let mut out_pipe = child.stdout.take().expect("stdout pipe");
    let mut err_pipe = child.stderr.take().expect("stderr pipe");
    let out_reader = std::thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _read: std::io::Result<usize> = std::io::Read::read_to_end(&mut out_pipe, &mut bytes);
        return bytes;
    });
    let err_reader = std::thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _read: std::io::Result<usize> = std::io::Read::read_to_end(&mut err_pipe, &mut bytes);
        return bytes;
    });
    let started = Instant::now();
    let mut ended: Option<u64> = None;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if started.elapsed() >= Duration::from_millis(longest_ms) {
                    let _killed: std::io::Result<()> = child.kill();
                    let waited: std::io::Result<std::process::ExitStatus> = child.wait();
                    ended = Some(longest_ms);
                    break waited.unwrap_or_else(|error| panic!("wait after kill: {error}"));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    let stdout =
        String::from_utf8_lossy(out_reader.join().unwrap_or_default().as_slice()).into_owned();
    let stderr =
        String::from_utf8_lossy(err_reader.join().unwrap_or_default().as_slice()).into_owned();
    return Ok(GitAnswer {
        status: status.code().unwrap_or(1),
        stdout,
        stderr,
        ended_after_ms: ended,
    });
}

/// Runs one fixture Git command and asserts it succeeded.
fn git_ok(
    home: &Path,
    root: &Path,
    args: &[String],
) -> String {
    let answer =
        run_real_git(home, root.to_string_lossy().as_ref(), args, None, 60_000).expect("git runs");
    assert_eq!(answer.status, 0, "git {args:?}: {}", answer.stderr);
    return answer.stdout.trim().to_string();
}

/// Builds a one-word argument list.
fn words(parts: &[&str]) -> Vec<String> {
    return parts.iter().map(|part| return part.to_string()).collect();
}

/// A remote that is not a plain address stops the call at its URL:
/// no ref list is asked,
/// and the caller hands the whole call onwards.
#[test]
fn commit_source_not_plain_address_stops_at_the_url() {
    let (commit, _other) = hashes();
    let mut rules = happy_rules(&commit, "file:///work/repo", "main", "");
    rules.truncate(7);
    let fake = Fake {
        rules,
        calls: RefCell::new(Vec::new()),
    };
    let ask = |root: &str, args: &[String], input: Option<&str>, longest_ms: u64| {
        return fake.ask(root, args, input, longest_ms);
    };
    let outcome = commit_source_of(None, "/work", "/temp-bare", &ask).expect("not plain outcome");
    assert!(matches!(outcome, CommitSourceOutcome::NotPlainAddress));
    assert_eq!(fake.calls.borrow().len(), 7);
}

/// The whole preflight against real Git and a local `git daemon`,
/// in a throwaway folder.
#[test]
fn commit_source_with_real_git() {
    let root = temp_folder("real-git");
    let home = root.join("home");
    let work = root.join("work");
    let bare = root.join("origin.git");
    let bare_ask = root.join("bare-ask");
    for folder in [
        home.as_path(),
        work.as_path(),
        bare.as_path(),
        bare_ask.as_path(),
    ] {
        std::fs::create_dir_all(folder).expect("fixture folder");
    }
    git_ok(
        home.as_path(),
        root.as_path(),
        &words(&[
            "init",
            "--quiet",
            "--initial-branch=main",
            work.to_string_lossy().as_ref(),
        ]),
    );
    for args in [
        words(&["config", "user.email", "test@example.invalid"]),
        words(&["config", "user.name", "Test"]),
    ] {
        git_ok(home.as_path(), work.as_path(), args.as_slice());
    }
    std::fs::write(work.join("file.txt"), "one\n").expect("fixture file");
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["add", "file.txt"]).as_slice(),
    );
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["commit", "--quiet", "--message", "first", "--", "file.txt"]).as_slice(),
    );
    let first = git_ok(
        home.as_path(),
        work.as_path(),
        words(&["rev-parse", "HEAD"]).as_slice(),
    );
    git_ok(
        home.as_path(),
        root.as_path(),
        &words(&[
            "init",
            "--bare",
            "--quiet",
            "--initial-branch=main",
            bare.to_string_lossy().as_ref(),
        ]),
    );
    for args in [
        words(&["config", "uploadpack.allowTipSHA1InWant", "true"]),
        words(&["config", "uploadpack.allowReachableSHA1InWant", "true"]),
        words(&["config", "uploadpack.allowFilter", "true"]),
    ] {
        git_ok(home.as_path(), bare.as_path(), args.as_slice());
    }
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&[
            "push",
            "--quiet",
            bare.to_string_lossy().as_ref(),
            "HEAD:refs/heads/main",
        ])
        .as_slice(),
    );
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("free port");
    let port = listener.local_addr().expect("port").port();
    drop(listener);
    let mut daemon: Child = Command::new("git")
        .args([
            "daemon",
            "--export-all",
            "--reuseaddr",
            &format!("--port={port}"),
            "--listen=127.0.0.1",
            &format!("--base-path={}", root.to_string_lossy()),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("git daemon starts");
    let ready_by = Instant::now() + Duration::from_secs(10);
    while Instant::now() < ready_by && std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
        std::thread::sleep(Duration::from_millis(50));
    }
    let url = format!("git://127.0.0.1:{port}/origin.git");
    let anonymous_url = String::from("https://127.0.0.1/origin.git");
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["remote", "add", "origin", &url]).as_slice(),
    );
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["config", "branch.main.remote", "origin"]).as_slice(),
    );
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["config", "branch.main.merge", "refs/heads/main"]).as_slice(),
    );
    let ask = |asked_folder: &str, args: &[String], input: Option<&str>, longest_ms: u64| {
        return run_real_git(home.as_path(), asked_folder, args, input, longest_ms);
    };
    let source = |revision: Option<&str>| {
        return commit_source_of(
            revision,
            work.to_string_lossy().as_ref(),
            bare_ask.to_string_lossy().as_ref(),
            &ask,
        )
        .map(|outcome| match outcome {
            CommitSourceOutcome::Taken(taken) => return taken,
            CommitSourceOutcome::NotPlainAddress => panic!("a plain address is expected here"),
        });
    };
    std::fs::write(work.join("file.txt"), "dirty\n").expect("dirty file");
    let dirty = source(None).expect_err("dirty refused");
    assert!(
        dirty.contains("has changes that are not committed"),
        "{dirty}"
    );
    std::fs::write(work.join("file.txt"), "one\n").expect("clean file");
    let taken = source(None).expect("published first commit");
    assert_eq!(taken.commit, first);
    assert_eq!(taken.remote_url.as_str(), anonymous_url.as_str());
    std::fs::write(work.join("file.txt"), "two\n").expect("second file");
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["add", "file.txt"]).as_slice(),
    );
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&["commit", "--quiet", "--message", "second", "--", "file.txt"]).as_slice(),
    );
    let second = git_ok(
        home.as_path(),
        work.as_path(),
        words(&["rev-parse", "HEAD"]).as_slice(),
    );
    let unpushed = source(None).expect_err("unpushed refused");
    // The anonymous URL drops the git port and scheme to https,
    // so the fetch of the commit and the ref list at that URL
    // reach https on loopback, where the git daemon does not listen.
    // Today's program takes the same path with this fixture
    // and answers that the remote did not answer.
    assert!(
        unpushed.contains("the remote 'origin' did not answer"),
        "{unpushed}"
    );
    git_ok(
        home.as_path(),
        work.as_path(),
        words(&[
            "push",
            "--quiet",
            bare.to_string_lossy().as_ref(),
            "HEAD:refs/heads/main",
        ])
        .as_slice(),
    );
    let taken_second = source(None).expect("published second commit");
    assert_eq!(taken_second.commit, second);
    assert_eq!(taken_second.remote_url.as_str(), anonymous_url.as_str());
    let _killed: std::io::Result<()> = daemon.kill();
    let _waited: std::io::Result<std::process::ExitStatus> = daemon.wait();
}
