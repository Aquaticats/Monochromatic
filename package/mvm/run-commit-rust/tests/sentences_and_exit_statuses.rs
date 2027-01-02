//! What:
//!     Runs made-up inputs through today's TypeScript functions under Node
//!     and through this crate,
//!     and compares every status and sentence.
//! Why:
//!     The crate replaces those functions,
//!     so both must give the same status and the same sentence
//!     for every way a run can end,
//!     and decide the same about starting again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sentences-and-exit-statuses.unit.test.ts
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the crate's statuses,
/// sentences and decisions under test.
use monochromatic_mvm_run_commit::sentences_and_exit_statuses::{
    CONNECTION_LOST_EXIT_STATUS,
    GuestCommandOutcome,
    KeepMachineAsk,
    KeepMachineAskDefaults,
    KeepMachineCall,
    KeptTemplateWords,
    LOSSES_BEFORE_NO_SPOT,
    LostMachine,
    MACHINE_MAY_STILL_STAND_EXIT_STATUS,
    NEEDS_VM_HINT,
    NeedReasons,
    RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
    RUN_COMMIT_NO_RECORD_EXIT_STATUS,
    RunCommitMachineGoneReason,
    RunCommitNoMachineError,
    RunCommitTemplateState,
    connection_broke_unanswered_sentence,
    connection_broke_while_running_sentence,
    connection_lost_sentence,
    guest_command_outcome_of,
    keep_machine_ask_difference_of,
    keep_machine_ask_of,
    machine_may_still_stand_sentence,
    no_record_sentence,
    provider_took_the_machine,
    run_commit_command_was_lost,
    run_commit_end_line,
    run_commit_exhausted_message,
    run_commit_machine_gone_sentence,
    run_commit_no_offer_message,
    run_commit_start_line,
    starts_again_after_a_loss,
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
/// The word the machine prefix carries,
/// from `VM_PREFIX` in
/// `package/mvm/cli/src/config.ts:14`.
const MACHINE_NAME_PREFIX: &str = "mvm-";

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

/// The defaults a provider side hands in,
/// standing in for `DEFAULT_IMAGE` (`registry.ts:548`),
/// `DEFAULT_FLOOR_VCPUS` (`backend/size-request.ts:203`),
/// the memory ratio (`backend/memory-for-a-rented-machine.ts:27`)
/// and `RUN_COMMIT_NORMAL_ACCOUNT` (`backend/run-commit/normal-user.ts:17`).
fn ask_defaults() -> KeepMachineAskDefaults {
    return KeepMachineAskDefaults {
        default_image: String::from("ubuntu"),
        default_vcpus: 4.0,
        gib_per_vcpu: 2.0,
        normal_account: String::from("ubuntu"),
    };
}

/// One made-up input.
/// Which field holds what depends on `kind`:
/// `gone` and `provider-took` read the reason from bits 1,
/// 2,
/// 4,
/// 8 and 16
/// of `p` (present,
/// because,
/// spot-taken-back,
/// unknown,
/// by-provider)
/// and its words from `c`;
/// `outcome` reads its code from `n1` and its detail from `a` when bit 1 of
/// `p` is set;
/// `no-record` and `connection-lost-sentence` read `a`,
/// `n1` and `b`;
/// `broke-running` reads `a`;
/// `broke-unanswered` reads `a` and the provider word `b`;
/// `may-still-stand` reads `a` and `b`;
/// `no-offer` reads `a` and `la`;
/// `exhausted` reads `a`,
/// `la` and `lb`;
/// `starts-again` reads `b`,
/// bit 1 of `p` and the earlier providers in `la`;
/// `no-machine-error` reads `a` and bit 1 of `p`;
/// `ask-of` reads bit 1 (tell the normal-user flag,
/// `b1`),
/// bit 2 (image `c`),
/// bit 4 (memory `n3`),
/// bit 8 (processors `n1`)
/// and the present need names in `la`;
/// `ask-difference` reads the kept ask from `a`,
/// `b`,
/// `n1`,
/// `n2`,
/// `la`,
/// the asked one from `c`,
/// `d`,
/// `n3`,
/// `n4`,
/// `lb`,
/// and the name from `e`;
/// `kept-start` reads `a`,
/// `b`,
/// `b1` and bits 1 (`c`) and 2 (`d`) of `p`;
/// `kept-end` reads `a`,
/// `b`,
/// `b1` and bits 1 (`c`),
/// 2 (`d`) and 4 (`e`).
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
    // Fourth text field.
    d: String,
    // Fifth text field.
    e: String,
    // First number field.
    n1: f64,
    // Second number field.
    n2: f64,
    // Third number field.
    n3: f64,
    // Fourth number field.
    n4: f64,
    // Whether the case tells a flag.
    b1: bool,
    // Which optional fields stand.
    p: u8,
    // First list field.
    la: Vec<String>,
    // Second list field.
    lb: Vec<String>,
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
        let list = |items: &Vec<String>| {
            return items
                .iter()
                .map(|item| return json_text(item.as_str()))
                .collect::<Vec<String>>()
                .join(",");
        };
        return format!(
            "{{\"kind\":{},\"a\":{},\"b\":{},\"c\":{},\"d\":{},\"e\":{},\"n1\":{},\"n2\":{},\"n3\":{},\"n4\":{},\"b1\":{},\"p\":{},\"la\":[{}],\"lb\":[{}]}}",
            json_text(self.kind),
            json_text(self.a.as_str()),
            json_text(self.b.as_str()),
            json_text(self.c.as_str()),
            json_text(self.d.as_str()),
            json_text(self.e.as_str()),
            json_number(self.n1),
            json_number(self.n2),
            json_number(self.n3),
            json_number(self.n4),
            self.b1,
            self.p,
            list(&self.la),
            list(&self.lb),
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
            by_provider: self.p & 16 != 0,
            words: self.c.clone(),
        });
    }

    // The needs reasons a case names: one reason for each present name.
    fn reasons(&self) -> NeedReasons {
        let one = |name: &str| {
            return if self.la.iter().any(|held| return held.as_str() == name) {
                vec![String::from("a reason")]
            } else {
                Vec::new()
            };
        };
        return NeedReasons {
            android: one("android"),
            java: one("java"),
            npm: one("npm"),
            pinned_tools: one("pinned-tools"),
            qml: one("qml"),
            rust: one("rust"),
            windows_target: one("windows-target"),
        };
    }

    // One ask built from the fields at one side of an `ask-difference` case.
    fn ask(
        user: &str,
        image: &str,
        memory_gib: f64,
        vcpus: f64,
        needs: &[String],
    ) -> KeepMachineAsk {
        return KeepMachineAsk {
            command_user: String::from(user),
            image: String::from(image),
            memory_gib,
            needs: needs.to_vec(),
            vcpus,
        };
    }

    // The words a kept-line case tells its port side.
    fn words(&self) -> KeptTemplateWords<'_> {
        return KeptTemplateWords {
            provider_kind: self.a.as_str(),
            kept_template_lifetime: if self.p & 1 != 0 {
                Some(self.c.as_str())
            } else {
                None
            },
            no_kept_template_reason: if self.p & 2 != 0 {
                Some(self.d.as_str())
            } else {
                None
            },
        };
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
            "may-still-stand" => one(machine_may_still_stand_sentence(
                self.a.as_str(),
                self.b.as_str(),
                MACHINE_NAME_PREFIX,
            )),
            "no-offer" => one(run_commit_no_offer_message(
                self.a.as_str(),
                self.la.as_slice(),
            )),
            "exhausted" => one(run_commit_exhausted_message(
                self.a.as_str(),
                self.lb.as_slice(),
                self.la.as_slice(),
            )),
            "provider-took" => one(provider_took_the_machine(self.reason().as_ref()).to_string()),
            "starts-again" => {
                let earlier: Vec<LostMachine> = self
                    .la
                    .iter()
                    .map(|provider| {
                        return LostMachine {
                            duration_seconds: String::from("1.0"),
                            full_name: String::from("mvm-x"),
                            place: None,
                            provider: provider.clone(),
                        };
                    })
                    .collect();
                one(
                    starts_again_after_a_loss(earlier.as_slice(), self.p & 1 != 0, self.b.as_str())
                        .to_string(),
                )
            }
            "no-machine-error" => {
                let error = if self.p & 1 != 0 {
                    RunCommitNoMachineError::with_cause(
                        self.a.clone(),
                        Box::new(std::io::Error::other("a cause")),
                    )
                } else {
                    RunCommitNoMachineError::new(self.a.clone())
                };
                assert_eq!(error.message, self.a);
                assert_eq!(error.to_string(), self.a);
                vec![
                    String::from("RunCommitNoMachineError"),
                    error.message.clone(),
                    error.cause.is_some().to_string(),
                ]
            }
            "ask-of" => {
                let call = KeepMachineCall {
                    as_normal_user: if self.p & 1 != 0 { Some(self.b1) } else { None },
                    image: if self.p & 2 != 0 {
                        Some(self.c.clone())
                    } else {
                        None
                    },
                    memory_gib: if self.p & 4 != 0 { Some(self.n3) } else { None },
                    needs: self.reasons(),
                    vcpus: if self.p & 8 != 0 { Some(self.n1) } else { None },
                };
                let ask = keep_machine_ask_of(&call, &ask_defaults());
                vec![
                    ask.command_user.clone(),
                    ask.image.clone(),
                    format!("{}", ask.memory_gib),
                    format!("{}", ask.vcpus),
                    ask.needs.join(","),
                ]
            }
            "ask-difference" => one(keep_machine_ask_difference_of(
                &Case::ask(self.c.as_str(), self.d.as_str(), self.n3, self.n4, &self.lb),
                &Case::ask(self.a.as_str(), self.b.as_str(), self.n1, self.n2, &self.la),
                self.e.as_str(),
            )),
            "kept-start" => one(run_commit_start_line(
                &self.words(),
                self.b.as_str(),
                self.b1,
            )),
            "kept-end" => one(run_commit_end_line(
                &self.words(),
                self.b.as_str(),
                &RunCommitTemplateState {
                    saved: self.b1,
                    no_keep_reason: if self.p & 4 != 0 {
                        Some(self.e.clone())
                    } else {
                        None
                    },
                },
            )),
            "constants" => vec![
                format!("{RUN_COMMIT_MACHINE_GONE_EXIT_STATUS}"),
                format!("{RUN_COMMIT_NO_MACHINE_EXIT_STATUS}"),
                format!("{RUN_COMMIT_NO_RECORD_EXIT_STATUS}"),
                format!("{RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS}"),
                format!("{RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS}"),
                format!("{MACHINE_MAY_STILL_STAND_EXIT_STATUS}"),
                format!("{CONNECTION_LOST_EXIT_STATUS}"),
                format!("{LOSSES_BEFORE_NO_SPOT}"),
                String::from(NEEDS_VM_HINT),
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
const notM = await import(base + 'backend/run-commit/command-not-started.ts');
const errM = await import(base + 'backend/run-commit/no-machine-error.ts');
const refM = await import(base + 'backend/run-commit/run-commit-refusal-message.ts');
const againM = await import(base + 'backend/run-commit/starting-again-after-a-machine-was-lost.ts');
const standM = await import(base + 'machine-may-still-stand.ts');
const askM = await import(base + 'backend/run-commit/keep-machine-ask.ts');
const keptM = await import(base + 'backend/run-commit/run-commit-kept-template-line.ts');
const { readFileSync } = await import('node:fs');
const input = JSON.parse(readFileSync(0, 'utf8'));
const sep = '\u001f';
const reasonOf = (c) => {
  if (!(c.p & 1)) return undefined;
  if (c.p & 4) return { kind: 'spot-taken-back' };
  if (c.p & 8) return { kind: 'unknown' };
  return { kind: 'because', words: c.c, ...((c.p & 16) ? { byProvider: true } : {}) };
};
const needsOf = (c) => {
  const has = (n) => c.la.includes(n);
  return { lockRoot: '/work', needsAndroidSdk: has('android'), needsCCompiler: has('rust'), needsJava: has('java'), needsQmlRuntime: has('qml'), needsToolchain: true, needsWindowsTarget: has('windows-target'), needsWorkspace: has('npm'), reasons: { android: has('android') ? ['x'] : [], java: has('java') ? ['x'] : [], npm: has('npm') ? ['x'] : [], pinnedTools: has('pinned-tools') ? ['x'] : [], qml: has('qml') ? ['x'] : [], rust: has('rust') ? ['x'] : [], windowsTarget: has('windows-target') ? ['x'] : [] } };
};
const portOf = (c) => ({ kind: c.a, keptTemplateLifetimeOf: (c.p & 1) ? () => c.c : undefined, noKeptTemplateReason: (c.p & 2) ? c.d : undefined });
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
    case 'may-still-stand': fields = [standM.machineMayStillStandSentence({ kind: c.a, name: c.b })]; break;
    case 'no-offer': fields = [refM.runCommitNoOfferMessage({ machineName: c.a, passovers: c.la })]; break;
    case 'exhausted': fields = [refM.runCommitExhaustedMessage({ fullName: c.a, passovers: c.lb, refusals: c.la })]; break;
    case 'provider-took': fields = [String(againM.providerTookTheMachine(reasonOf(c)))]; break;
    case 'starts-again': fields = [String(againM.startsAgainAfterALoss({ earlierLosses: c.la.map((provider) => ({ durationSeconds: '1.0', fullName: 'mvm-x', provider })), onlySpot: (c.p & 1) !== 0, provider: c.b }))]; break;
    case 'no-machine-error': { const err = (c.p & 1) ? new errM.RunCommitNoMachineError({ message: c.a, cause: new Error('a cause') }) : new errM.RunCommitNoMachineError({ message: c.a }); fields = [err.name, err.message, String(err.cause !== undefined)]; break; }
    case 'ask-of': { const ask = askM.keepMachineAskOf({ needs: needsOf(c), ...((c.p & 1) ? { asNormalUser: c.b1 } : {}), ...((c.p & 2) ? { image: c.c } : {}), ...((c.p & 4) ? { memoryGiB: c.n3 } : {}), ...((c.p & 8) ? { vcpus: c.n1 } : {}) }); fields = [ask.commandUser, ask.image, String(ask.memoryGiB), String(ask.vcpus), ask.needs.join(',')]; break; }
    case 'ask-difference': fields = [askM.keepMachineAskDifferenceOf({ asked: { commandUser: c.c, image: c.d, memoryGiB: c.n3, vcpus: c.n4, needs: c.lb }, kept: { commandUser: c.a, image: c.b, memoryGiB: c.n1, vcpus: c.n2, needs: c.la }, name: c.e })]; break;
    case 'kept-start': fields = [keptM.runCommitStartLine({ port: portOf(c), templateName: c.b, templatePresent: c.b1 })]; break;
    case 'kept-end': fields = [keptM.runCommitEndLine({ port: portOf(c), templateName: c.b, templateState: { saved: c.b1, ...((c.p & 4) ? { noKeepReason: c.e } : {}) } })]; break;
    case 'constants': fields = [String(goneM.RUN_COMMIT_MACHINE_GONE_EXIT_STATUS), String(goneM.RUN_COMMIT_NO_MACHINE_EXIT_STATUS), String(gaveM.RUN_COMMIT_NO_RECORD_EXIT_STATUS), String(gaveM.RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS), String(notM.RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS), String(standM.MACHINE_MAY_STILL_STAND_EXIT_STATUS), String(lostM.CONNECTION_LOST_EXIT_STATUS), String(againM.LOSSES_BEFORE_NO_SPOT), refM.NEEDS_VM_HINT]; break;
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
///     The status numbers,
///     the hint and the no-machine error stay as they are.
/// Why:
///     A caller that reads a run's status must tell these apart from every
///     command's own status,
///     exactly as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps every exit status number', () => { ... });
/// ```
#[test]
fn statuses_and_the_no_machine_error_are_kept() {
    let mut cases = vec![Case::of("constants")];
    for (message, cause) in [("no machine", false), ("no machine", true)] {
        let mut case = Case::of("no-machine-error");
        case.a = String::from(message);
        case.p = if cause { 1 } else { 0 };
        cases.push(case);
    }
    let mut hostile = Case::of("no-machine-error");
    hostile.a = hostile_texts().pop().expect("one hostile text");
    cases.push(hostile);
    assert_same(cases);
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
///     The gave-up sentences,
///     the broke-off sentences and the
///     may-still-stand sentence match for every hostile name.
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
    for kind_word in ["ovh", "gcloud", ""] {
        for name in [String::from("ephemeral-example"), String::new()] {
            let mut case = Case::of("may-still-stand");
            case.a = String::from(kind_word);
            case.b = name;
            cases.push(case);
        }
    }
    for kind_word in hostile_texts() {
        let mut case = Case::of("may-still-stand");
        case.a = kind_word.clone();
        case.b = kind_word;
        cases.push(case);
    }
    assert_same(cases);
}

/// What:
///     The no-offer and exhausted messages match with no clause,
///     one clause and many clauses.
/// Why:
///     They name every refusal a person must read to rent again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the same refusals', () => { ... });
/// ```
#[test]
fn the_refusal_messages_match() {
    let mut cases: Vec<Case> = Vec::new();
    for passovers in [
        Vec::new(),
        vec![String::from(
            "the gcloud-run provider: no standing filesystem",
        )],
        vec![
            String::from("one"),
            String::from("two; with a semicolon\nand a newline"),
        ],
    ] {
        let mut case = Case::of("no-offer");
        case.a = String::from("wt-e1a2b3c4");
        case.la = passovers;
        cases.push(case);
    }
    for name in [
        String::from("wt-e1a2b3c4"),
        String::new(),
        String::from("-\n\""),
    ] {
        let mut case = Case::of("no-offer");
        case.a = name;
        case.la = hostile_texts();
        cases.push(case);
    }
    for (refusals, passovers) in [
        (Vec::new(), Vec::new()),
        (
            vec![String::from("beam-container: capacity refusal")],
            Vec::new(),
        ),
        (
            vec![String::from("one refusal")],
            vec![String::from("one passover")],
        ),
        (hostile_texts(), hostile_texts()),
    ] {
        for name in [String::from("mvm-wt-e1a2b3c4"), String::from("-")] {
            let mut case = Case::of("exhausted");
            case.a = name;
            case.la = refusals.clone();
            case.lb = passovers.clone();
            cases.push(case);
        }
    }
    assert_same(cases);
}

/// What:
///     Starting again after a loss matches for every count of earlier
///     losses and every spot rule.
/// Why:
///     A run that starts again on a machine nobody deleted must not
///     rent without bound,
///     and a deleted machine must never make a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('decides the same about starting again', () => { ... });
/// ```
#[test]
fn starting_again_decisions_match() {
    let mut cases: Vec<Case> = Vec::new();
    for bits in [0u8, 1, 5, 17, 21] {
        let mut case = Case::of("provider-took");
        case.c = String::from("it shut itself down");
        case.p = bits;
        cases.push(case);
    }
    for earlier_count in [0usize, 1, 2, 3] {
        for only_spot in [false, true] {
            let mut case = Case::of("starts-again");
            case.b = String::from("beam");
            case.p = if only_spot { 1 } else { 0 };
            case.la = vec![String::from("beam"); earlier_count];
            cases.push(case);
            let mut other = Case::of("starts-again");
            other.b = String::from("gcloud");
            other.p = if only_spot { 1 } else { 0 };
            other.la = vec![String::from("beam"); earlier_count];
            cases.push(other);
        }
    }
    assert_same(cases);
}

/// What:
///     The kept-machine ask and its first-difference line match,
///     including the defaults each call fills in.
/// Why:
///     A kept machine is taken only for the same ask,
///     so the comparison must not drift from today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('compares the asks of one kept machine', () => { ... });
/// ```
#[test]
fn the_kept_machine_ask_matches() {
    let mut cases: Vec<Case> = Vec::new();
    let base = || {
        let mut case = Case::of("ask-difference");
        case.a = String::from("root");
        case.b = String::from("ubuntu");
        case.c = String::from("root");
        case.d = String::from("ubuntu");
        case.n1 = 8.0;
        case.n2 = 4.0;
        case.n3 = 8.0;
        case.n4 = 4.0;
        case.e = String::from("one-task");
        return case;
    };
    let mut plain = Case::of("ask-of");
    plain.la = Vec::new();
    cases.push(plain);
    let mut full = Case::of("ask-of");
    full.b1 = true;
    full.p = 1 | 2 | 8;
    full.c = String::from("windows");
    full.n1 = 2.0;
    full.la = vec![
        String::from("android"),
        String::from("npm"),
        String::from("pinned-tools"),
        String::from("rust"),
    ];
    cases.push(full);
    let mut memory_only = Case::of("ask-of");
    memory_only.p = 4;
    memory_only.n3 = 8.0;
    cases.push(memory_only);
    let mut user_false = Case::of("ask-of");
    user_false.p = 1;
    user_false.b1 = false;
    cases.push(user_false);
    let mut zero_processors = Case::of("ask-of");
    zero_processors.p = 8;
    zero_processors.n1 = 0.0;
    cases.push(zero_processors);
    let mut hostile_call = Case::of("ask-of");
    hostile_call.p = 1 | 2;
    hostile_call.b1 = true;
    hostile_call.c = String::from("-\n\"é🚀");
    hostile_call.la = vec![String::from("rust")];
    cases.push(hostile_call);
    let mut same = base();
    same.la = vec![String::from("npm"), String::from("rust")];
    same.lb = vec![
        String::from("rust"),
        String::from("npm"),
        String::from("rust"),
    ];
    cases.push(same);
    let mut processors = base();
    processors.n4 = 2.0;
    cases.push(processors);
    let mut memory = base();
    memory.n3 = 16.0;
    cases.push(memory);
    let mut image = base();
    image.d = String::from("windows");
    cases.push(image);
    let mut user = base();
    user.c = String::from("ubuntu");
    cases.push(user);
    let mut needs = base();
    needs.la = vec![String::from("rust")];
    needs.lb = vec![String::from("npm"), String::from("rust")];
    cases.push(needs);
    let mut no_needs = base();
    no_needs.lb = vec![String::from("rust")];
    cases.push(no_needs);
    let mut first_only = base();
    first_only.c = String::from("ubuntu");
    first_only.d = String::from("windows");
    first_only.n3 = 16.0;
    first_only.n4 = 2.0;
    cases.push(first_only);
    let mut hostile_name = base();
    hostile_name.e = String::from("task -\n\"é🚀");
    cases.push(hostile_name);
    let mut other_scripts = base();
    other_scripts.la = vec![String::from("é"), String::from("🚀"), String::from("-")];
    other_scripts.lb = vec![String::from("🚀"), String::from("é")];
    cases.push(other_scripts);
    let mut hostile_needs = base();
    hostile_needs.la = vec![String::from("rust"), String::from("-")];
    hostile_needs.lb = vec![String::from("rust")];
    cases.push(hostile_needs);
    let mut hostile_fields = base();
    hostile_fields.b = String::from("\"quoted\"\nimage");
    hostile_fields.d = String::from("");
    cases.push(hostile_fields);
    assert_same(cases);
}

/// What:
///     The start and end lines about what a run kept match for every
///     lifetime and reason combination.
/// Why:
///     They are the lines a person reads to know what the next run
///     starts from and why it starts from nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('says what was kept for the next run', () => { ... });
/// ```
#[test]
fn the_kept_template_lines_match() {
    let mut cases: Vec<Case> = Vec::new();
    for present in [true, false] {
        for bits in [0u8, 1, 2, 3] {
            let mut case = Case::of("kept-start");
            case.a = String::from("gcloud");
            case.b = String::from("wt-a");
            case.b1 = present;
            case.c = String::from("the disk expires 24 hours after it was made");
            case.d = String::from("--keep-no-disk was asked for");
            case.p = bits;
            cases.push(case);
        }
    }
    for saved in [true, false] {
        for bits in [0u8, 1, 2, 3, 4, 5, 6, 7] {
            let mut case = Case::of("kept-end");
            case.a = String::from("beam");
            case.b = String::from("wt-a");
            case.b1 = saved;
            case.c = String::from("it stays until you remove it");
            case.d = String::from("it keeps no template between runs");
            case.e = String::from("setup failed before the command started");
            case.p = bits;
            cases.push(case);
        }
    }
    for text in hostile_texts() {
        for kind in ["kept-start", "kept-end"] {
            let mut case = Case::of(kind);
            case.a = text.clone();
            case.b = text.clone();
            case.b1 = true;
            case.c = text.clone();
            case.d = text.clone();
            case.e = text.clone();
            case.p = 7;
            cases.push(case);
        }
    }
    assert_same(cases);
}
