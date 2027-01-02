//! What:
//!     Runs made-up inputs through today's TypeScript functions under Node
//!     and through this crate,
//!     and compares every fate status and sentence.
//! Why:
//!     This crate holds the statuses and sentences shared by `mvm/cli-rust`
//!     and `package/run-commit/core-rust`,
//!     so both must give the same status and the same sentence as today's program
//!     for every way a command or its machine can end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sentences-and-exit-statuses.unit.test.ts
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the statuses,
/// sentences and outcome under test.
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::{
    CONNECTION_LOST_EXIT_STATUS,
    GuestCommandOutcome,
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RUN_COMMIT_NO_RECORD_EXIT_STATUS,
    RunCommitMachineGoneReason,
    connection_broke_unanswered_sentence,
    connection_broke_while_running_sentence,
    connection_lost_sentence,
    guest_command_outcome_of,
    no_record_sentence,
    run_commit_command_was_lost,
    run_commit_machine_gone_sentence,
};
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// How many times a very long input repeats one character.
const LONG_REPETITIONS: usize = 5_000;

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

/// Read one JSON string literal back into its text.
fn json_text_back(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    let _open = chars.next();
    while let Some(character) = chars.next() {
        if character == '"' {
            break;
        }
        if character != '\\' {
            out.push(character);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                let code = u32::from_str_radix(hex.as_str(), 16).unwrap_or(0);
                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    return out;
}

/// Write one made-up number as JSON reads it.
fn json_number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1_000_000_000_000_000.0 {
        return format!("{}", value as i64);
    }
    return format!("{value}");
}

/// Texts nobody chose for their meaning:
/// empty,
/// a lone hyphen,
/// other scripts,
/// quotes and a very long run.
fn hostile_texts() -> Vec<String> {
    return vec![
        String::new(),
        String::from("-"),
        String::from("é🚀"),
        String::from("a \"quoted\" \\ word"),
        String::from("one\ntwo"),
        "x".repeat(LONG_REPETITIONS),
    ];
}

/// The word a provider side hands in for a spot machine it took back,
/// standing in for `SPOT_PROVIDER_NAMES` in
/// `package/mvm/cli/src/backend/run-commit/machine-gone.ts`.
fn spot_taken_back_by(provider: &str) -> String {
    return match provider {
        "aws" => String::from("Amazon"),
        "beam" => String::from("Beam"),
        "gcloud" => String::from("Google"),
        other => String::from(other),
    };
}

/// One made-up input.
/// Which field holds what depends on `kind`:
/// `gone` reads the reason from bits 1,
/// 4 and 8 of `p` (present,
/// spot-taken-back,
/// unknown)
/// and its words from `c`;
/// `outcome` reads its code from `n1` and its detail from `a` when bit 1 of `p` is set;
/// `no-record` and `connection-lost-sentence` read `a`,
/// `n1` and `b`;
/// `broke-running` reads `a`;
/// `broke-unanswered` reads `a` and the provider word `b`.
#[derive(Default)]
struct Case {
    // Which TypeScript function the case calls.
    kind: &'static str,
    // First text field.
    a: String,
    // Second text field.
    b: String,
    // Third text field.
    c: String,
    // First number field.
    n1: f64,
    // Which optional fields stand.
    p: u8,
}

impl Case {
    // A case of one kind, with every field empty.
    fn of(kind: &'static str) -> Case {
        return Case {
            kind,
            ..Case::default()
        };
    }

    // The JSON object the Node script reads.
    fn json(&self) -> String {
        return format!(
            "{{\"kind\":{},\"a\":{},\"b\":{},\"c\":{},\"n1\":{},\"p\":{}}}",
            json_text(self.kind),
            json_text(self.a.as_str()),
            json_text(self.b.as_str()),
            json_text(self.c.as_str()),
            json_number(self.n1),
            self.p,
        );
    }

    // The reason this case names, picked by the bits of `p`.
    fn reason(&self) -> Option<RunCommitMachineGoneReason> {
        if self.p & 1 == 0 {
            return None;
        }
        if self.p & 4 != 0 {
            return Some(RunCommitMachineGoneReason::SpotTakenBack);
        }
        if self.p & 8 != 0 {
            return Some(RunCommitMachineGoneReason::Unknown);
        }
        return Some(RunCommitMachineGoneReason::Because {
            by_provider: false,
            words: self.c.clone(),
        });
    }

    // What this crate answers for this case,
    // as the fields the Node script prints.
    fn rust_answer(&self) -> Vec<String> {
        let one = |text: String| return vec![text];
        return match self.kind {
            "gone" => one(run_commit_machine_gone_sentence(
                self.a.as_str(),
                self.b.as_str(),
                spot_taken_back_by(self.b.as_str()).as_str(),
                self.reason().as_ref(),
            )),
            "outcome" => match guest_command_outcome_of(
                self.n1 as i32,
                if self.p & 1 != 0 {
                    Some(self.a.as_str())
                } else {
                    None
                },
            ) {
                GuestCommandOutcome::Exited {
                    code,
                } => {
                    vec![
                        String::from("exited"),
                        format!("{code}"),
                        String::new(),
                        String::new(),
                    ]
                }
                GuestCommandOutcome::ConnectionLost {
                    code,
                    gone_reason,
                    detail,
                } => vec![
                    String::from("connection-lost"),
                    code.map(|held| return format!("{held}"))
                        .unwrap_or_default(),
                    gone_reason
                        .map(|_| return String::from("gone"))
                        .unwrap_or_default(),
                    detail,
                ],
                GuestCommandOutcome::Unanswered {
                    detail,
                } => vec![
                    String::from("unanswered"),
                    String::new(),
                    String::new(),
                    detail,
                ],
            },
            "was-lost" => one(run_commit_command_was_lost(self.n1 as i32).to_string()),
            "no-record" => one(no_record_sentence(
                self.a.as_str(),
                self.n1,
                self.b.as_str(),
            )),
            "connection-lost-sentence" => one(connection_lost_sentence(
                self.a.as_str(),
                self.n1,
                self.b.as_str(),
            )),
            "broke-running" => one(connection_broke_while_running_sentence(self.a.as_str())),
            "broke-unanswered" => one(connection_broke_unanswered_sentence(
                self.a.as_str(),
                self.b.as_str(),
            )),
            "constants" => vec![
                format!("{RUN_COMMIT_MACHINE_GONE_EXIT_STATUS}"),
                format!("{RUN_COMMIT_NO_RECORD_EXIT_STATUS}"),
                format!("{RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS}"),
                format!("{CONNECTION_LOST_EXIT_STATUS}"),
            ],
            other => panic!("unknown case kind {other}"),
        };
    }
}

/// Run the TypeScript functions under Node and answer the printed fields.
fn typescript_records(cases: &[Case]) -> Vec<Vec<String>> {
    // The folder holding the TypeScript sources under test.
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    // The TypeScript `src` folder beside this crate.
    let ts_src = std::path::Path::new(manifest_folder)
        .join("..")
        .join("cli")
        .join("src")
        .canonicalize()
        .expect("the TypeScript sources must resolve");
    // The Node script that answers every case as JSON fields.
    let script = r#"
const base = process.env.TS_SRC + '/';
const goneM = await import(base + 'backend/run-commit/machine-gone.ts');
const lostM = await import(base + 'backend/run-commit/connection-lost.ts');
const gaveM = await import(base + 'backend/run-commit/connection-gave-up.ts');
const wasM = await import(base + 'backend/run-commit/command-was-lost.ts');
const { readFileSync } = await import('node:fs');
const input = JSON.parse(readFileSync(0, 'utf8'));
const sep = '\u001f';
const reasonOf = (c) => {
  if (!(c.p & 1)) return undefined;
  if (c.p & 4) return { kind: 'spot-taken-back' };
  if (c.p & 8) return { kind: 'unknown' };
  return { kind: 'because', words: c.c };
};
const lines = [];
for (const c of input.cases) {
  let fields;
  switch (c.kind) {
    case 'gone': fields = [goneM.runCommitMachineGoneSentence({ fullName: c.a, provider: c.b, reason: reasonOf(c) })]; break;
    case 'outcome': { const o = lostM.guestCommandOutcomeOf({ code: c.n1, ...((c.p & 1) ? { detail: c.a } : {}) }); fields = o.kind === 'exited' ? ['exited', String(o.code), '', ''] : ['connection-lost', o.code === undefined ? '' : String(o.code), o.goneReason === undefined ? '' : 'gone', o.detail]; break; }
    case 'was-lost': fields = [String(wasM.runCommitCommandWasLost(c.n1))]; break;
    case 'no-record': fields = [gaveM.noRecordSentence({ fullName: c.a, giveUpMs: c.n1, sshWords: c.b })]; break;
    case 'connection-lost-sentence': fields = [gaveM.connectionLostSentence({ fullName: c.a, giveUpMs: c.n1, sshWords: c.b })]; break;
    case 'broke-running': fields = [gaveM.connectionBrokeWhileRunningSentence({ fullName: c.a })]; break;
    case 'broke-unanswered': fields = [(c.b === 'Amazon' ? gaveM.connectionBrokeAmazonUnansweredSentence({ fullName: c.a }) : gaveM.connectionBrokeBeamUnansweredSentence({ fullName: c.a }))]; break;
    case 'constants': fields = [String(goneM.RUN_COMMIT_MACHINE_GONE_EXIT_STATUS), String(gaveM.RUN_COMMIT_NO_RECORD_EXIT_STATUS), String(gaveM.RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS), String(lostM.CONNECTION_LOST_EXIT_STATUS)]; break;
    default: throw new Error('unknown kind ' + c.kind);
  }
  lines.push(fields.map((field) => JSON.stringify(String(field))).join(sep));
}
process.stdout.write(lines.join('\n'));
"#;
    // The JSON request holding every case.
    let input = format!(
        "{{\"cases\":[{}]}}",
        cases
            .iter()
            .map(Case::json)
            .collect::<Vec<String>>()
            .join(",")
    );
    // The Node child process.
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("TS_SRC", ts_src.as_os_str())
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
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    if stdout.is_empty() {
        return Vec::new();
    }
    return stdout
        .split('\n')
        .map(|line| {
            return line
                .split('\u{1f}')
                .map(json_text_back)
                .collect::<Vec<String>>();
        })
        .collect();
}

/// Compare this crate with today's TypeScript for one list of cases.
fn assert_same(cases: Vec<Case>) {
    let from_typescript = typescript_records(cases.as_slice());
    assert_eq!(from_typescript.len(), cases.len());
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(
            case.rust_answer(),
            from_typescript[index],
            "case {index} of kind {}",
            case.kind
        );
    }
}

/// What:
///     The fate status numbers stay as they are.
/// Why:
///     A caller that reads a run's status must tell these apart from every
///     command's own status,
///     exactly as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps every fate exit status number', () => { ... });
/// ```
#[test]
fn the_fate_statuses_are_kept() {
    assert_same(vec![Case::of("constants")]);
}

/// What:
///     The gone sentence and the lost-connection outcome match for every
///     reason,
///     provider and hostile name.
/// Why:
///     A run that lost its machine must say the same words as today,
///     whatever the name or reason holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the same gone sentence', () => { ... });
/// ```
#[test]
fn the_gone_sentence_and_the_lost_outcome_match() {
    let mut cases: Vec<Case> = Vec::new();
    for provider in ["aws", "beam", "gcloud", "ovh", ""] {
        for bits in [0u8, 1, 5, 9, 17, 21] {
            let mut case = Case::of("gone");
            case.a = String::from("mvm-wt-e1a2b3c4");
            case.b = String::from(provider);
            case.c = String::from("the provider reported it");
            case.p = bits;
            cases.push(case);
        }
    }
    for name in hostile_texts() {
        for provider in [String::from("beam"), name.clone()] {
            let mut gone_case = Case::of("gone");
            gone_case.a = name.clone();
            gone_case.b = provider;
            gone_case.c = name.clone();
            gone_case.p = 17;
            cases.push(gone_case);
        }
        let mut spot_case = Case::of("gone");
        spot_case.a = name.clone();
        spot_case.b = String::from("gcloud");
        spot_case.p = 5;
        cases.push(spot_case);
        let mut outcome = Case::of("outcome");
        outcome.n1 = 255.0;
        outcome.p = 1;
        outcome.a = name.clone();
        cases.push(outcome);
    }
    for code in [255.0, 0.0, 1.0, 254.0, 256.0, -1.0, 121.0] {
        let mut case = Case::of("outcome");
        case.n1 = code;
        cases.push(case);
        let mut detailed = Case::of("outcome");
        detailed.n1 = code;
        detailed.p = 1;
        detailed.a = String::from("ssh: connect to host closed");
        cases.push(detailed);
        let mut lost = Case::of("was-lost");
        lost.n1 = code;
        cases.push(lost);
    }
    assert_same(cases);
}

/// What:
///     The gave-up sentences and the broke-off sentences match for every
///     hostile name.
/// Why:
///     These lines go to standard error where a person acts on them,
///     so their words must not drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the same gave-up sentences', () => { ... });
/// ```
#[test]
fn the_connection_sentences_match() {
    let mut cases: Vec<Case> = Vec::new();
    for words in ["", "Permission denied", "one\ntwo \"quoted\""] {
        for give_up_ms in [0.0, 30_000.0, 1.5] {
            for kind in ["no-record", "connection-lost-sentence"] {
                let mut case = Case::of(kind);
                case.a = String::from("mvm-wt-e1a2b3c4");
                case.b = String::from(words);
                case.n1 = give_up_ms;
                cases.push(case);
            }
        }
    }
    for name in hostile_texts() {
        for kind in ["no-record", "connection-lost-sentence"] {
            let mut gave_up = Case::of(kind);
            gave_up.a = name.clone();
            gave_up.b = name.clone();
            gave_up.n1 = 30_000.0;
            cases.push(gave_up);
        }
        let mut broke = Case::of("broke-running");
        broke.a = name.clone();
        cases.push(broke);
        for provider_word in [String::from("Beam"), String::from("Amazon")] {
            let mut unanswered = Case::of("broke-unanswered");
            unanswered.a = name.clone();
            unanswered.b = provider_word;
            cases.push(unanswered);
        }
    }
    assert_same(cases);
}
