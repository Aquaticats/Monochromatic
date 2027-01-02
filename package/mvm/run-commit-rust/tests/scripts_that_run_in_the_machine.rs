//! Controls for the shell scripts one run-commit sends to its machine,
//! compared byte for byte with today's TypeScript program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare-the-guest-scripts-with-the-typescript.unit.test.ts
//! ```

// A test writes throwaway folders and starts `sh`, `git` and `node`, which this test file does through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the shell word line,
/// the script builders and the status parser under test.
use monochromatic_mvm_run_commit::scripts_that_run_in_the_machine::{
    CheckoutScriptOf,
    ClaimedPhaseScriptsOf,
    CommandScriptOf,
    CommitSource,
    FreshTemporaryFolder,
    NormalUserOffer,
    RunCommitGuestScriptOf,
    RunCommitTwoPhaseGuestScriptsOf,
    SetupScriptOf,
    attempts_that_can_run_as_normal_user,
    claimed_phase_scripts_of,
    command_phase_with_claim_token,
    command_status_from_text,
    normal_user_refusal_sentence,
    run_commit_command_script_of,
    run_commit_guest_script,
    run_commit_script_of,
    run_commit_setup_script_of,
    run_commit_two_phase_guest_scripts,
    run_one_shot_guest_script,
    shell_line_from_words,
};
/// Import the fixed guest paths and limits the scripts write.
use monochromatic_mvm_run_commit::scripts_that_run_in_the_machine::{
    GUEST_EARLY_WRITEBACK_BYTES,
    RUN_COMMIT_FETCH_ATTEMPTS,
    RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS,
    RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
    RUN_COMMIT_FRESH_TEMPORARY_FOLDER,
    RUN_COMMIT_GIT_CONFIG_PATH,
    RUN_COMMIT_NORMAL_ACCOUNT,
    RUN_COMMIT_NORMAL_HOME,
    RUN_COMMIT_REPOSITORY_DIR,
    RUN_COMMIT_SETUP_MARKER,
};
/// Import the pipe writer that sends the JSON cases to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds that start Node and the shell scripts.
use std::process::{
    Command,
    Stdio,
};

/// Quote one text as a JSON string literal.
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

/// Read lowercase hexadecimal text back into bytes.
fn bytes_of_hex(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let pair = std::str::from_utf8(&bytes[index..index + 2]).expect("hex is ASCII");
        out.push(u8::from_str_radix(pair, 16).expect("hex digits decode"));
        index += 2;
    }
    return out;
}

/// One input whose TypeScript answer and Rust answer must match.
struct Case {
    // What calls the TypeScript function in the Node script.
    call: String,
    // The Rust answer, with errors kept apart from outputs.
    rust: Result<String, String>,
    // What test this case belongs to, for a readable failure.
    name: &'static str,
}

impl Case {
    // The JSON object the Node script reads.
    fn json(&self) -> String {
        return format!(
            "{{\"name\":{},\"call\":{}}}",
            json_text(self.name),
            self.call
        );
    }
}

/// A commit source with the usual 40-character commit and anonymous URL.
fn usual_source() -> CommitSource<'static> {
    return CommitSource {
        commit: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        remote_url: "https://example.invalid/owner/repo.git",
    };
}

/// Build the JSON call of the TypeScript setup script builder.
fn setup_call(
    setup: &SetupScriptOf,
    name: &str,
) -> String {
    let mut fields = vec![
        format!("\"asNormalUser\":{}", setup.as_normal_user),
        format!("\"earlyWriteback\":{}", setup.early_writeback),
        format!(
            "\"preparation\":[{}]",
            setup
                .preparation
                .iter()
                .map(|line| return json_text(line.as_str()))
                .collect::<Vec<String>>()
                .join(",")
        ),
        format!(
            "\"source\":{{\"commit\":{},\"remoteUrl\":{}}}",
            json_text(setup.source.commit),
            json_text(setup.source.remote_url)
        ),
        format!("\"repositoryDir\":{}", json_text(setup.repository_dir)),
        format!("\"gitConfigPath\":{}", json_text(setup.git_config_path)),
        format!("\"home\":{}", json_text(setup.home)),
    ];
    if let Some(limit) = setup.fetch_low_speed_limit_bytes_per_second {
        fields.push(format!("\"fetchLowSpeedLimitBytesPerSecond\":{limit}"));
    }
    if let Some(fresh) = setup.fresh_temporary {
        fields.push(format!(
            "\"freshTemporary\":{{\"directory\":{},\"mountPoint\":{}}}",
            json_text(fresh.directory),
            json_text(fresh.mount_point)
        ));
    }
    return format!(
        "{{\"fn\":\"runCommitSetupScriptOf\",\"name\":{},\"input\":{{{}}}}}",
        json_text(name),
        fields.join(",")
    );
}

/// Add one setup script case.
fn push_setup_case(
    cases: &mut Vec<Case>,
    name: &'static str,
    setup: SetupScriptOf,
) {
    let rust = Ok(run_commit_setup_script_of(setup));
    let call = setup_call(&setup, name);
    cases.push(Case {
        call,
        rust,
        name,
    });
}

/// Build the JSON call of the TypeScript command script builder.
fn command_call(
    command: &CommandScriptOf,
    name: &str,
) -> String {
    return format!(
        "{{\"fn\":\"runCommitCommandScriptOf\",\"name\":{},\"input\":{{\"asNormalUser\":{},\"flush\":{},\"words\":[{}],\"repositoryDir\":{},\"gitConfigPath\":{},\"home\":{}}}}}",
        json_text(name),
        command.as_normal_user,
        command.flush,
        command
            .words
            .iter()
            .map(|word| return json_text(word.as_str()))
            .collect::<Vec<String>>()
            .join(","),
        json_text(command.repository_dir),
        json_text(command.git_config_path),
        json_text(command.home)
    );
}

/// Add one command script case.
fn push_command_case(
    cases: &mut Vec<Case>,
    name: &'static str,
    command: CommandScriptOf,
) {
    let rust = run_commit_command_script_of(command);
    let call = command_call(&command, name);
    cases.push(Case {
        call,
        rust,
        name,
    });
}

/// Build the JSON call of the TypeScript one-script builder.
fn checkout_call(
    checkout: &CheckoutScriptOf,
    name: &str,
) -> String {
    let mut fields = vec![
        format!("\"asNormalUser\":{}", checkout.as_normal_user),
        format!(
            "\"preparation\":[{}]",
            checkout
                .preparation
                .iter()
                .map(|line| return json_text(line.as_str()))
                .collect::<Vec<String>>()
                .join(",")
        ),
        format!(
            "\"source\":{{\"commit\":{},\"remoteUrl\":{}}}",
            json_text(checkout.source.commit),
            json_text(checkout.source.remote_url)
        ),
        format!(
            "\"words\":[{}]",
            checkout
                .words
                .iter()
                .map(|word| return json_text(word.as_str()))
                .collect::<Vec<String>>()
                .join(",")
        ),
        format!("\"repositoryDir\":{}", json_text(checkout.repository_dir)),
        format!("\"home\":{}", json_text(checkout.home)),
    ];
    if let Some(limit) = checkout.fetch_low_speed_limit_bytes_per_second {
        fields.push(format!("\"fetchLowSpeedLimitBytesPerSecond\":{limit}"));
    }
    return format!(
        "{{\"fn\":\"runCommitScriptOf\",\"name\":{},\"input\":{{{}}}}}",
        json_text(name),
        fields.join(",")
    );
}

/// Add one checkout one-script case.
fn push_checkout_case(
    cases: &mut Vec<Case>,
    name: &'static str,
    checkout: CheckoutScriptOf,
) {
    let rust = run_commit_script_of(checkout);
    let call = checkout_call(&checkout, name);
    cases.push(Case {
        call,
        rust,
        name,
    });
}

/// Add one shell-word line case.
fn push_shell_line_case(
    cases: &mut Vec<Case>,
    name: &'static str,
    words: &[String],
) {
    let rust = shell_line_from_words(words);
    let call = format!(
        "{{\"fn\":\"shellLineFromWords\",\"name\":{},\"input\":{{\"osFamily\":\"linux\",\"words\":[{}]}}}}",
        json_text(name),
        words
            .iter()
            .map(|word| return json_text(word.as_str()))
            .collect::<Vec<String>>()
            .join(",")
    );
    cases.push(Case {
        call,
        rust,
        name,
    });
}

/// Add one command status text case.
fn push_status_case(
    cases: &mut Vec<Case>,
    name: &'static str,
    text: &str,
) {
    let rust = Ok(match command_status_from_text(text) {
        Some(status) => format!("number:{status}"),
        None => String::from("none"),
    });
    let call = format!(
        "{{\"fn\":\"commandStatusFromText\",\"name\":{},\"input\":{{\"text\":{}}}}}",
        json_text(name),
        json_text(text)
    );
    cases.push(Case {
        call,
        rust,
        name,
    });
}

/// Default setup inputs,
/// with every field given explicitly.
fn plain_setup<'a>(source: CommitSource<'a>) -> SetupScriptOf<'a> {
    return SetupScriptOf {
        as_normal_user: false,
        early_writeback: false,
        fetch_low_speed_limit_bytes_per_second: None,
        fresh_temporary: None,
        preparation: &[],
        source,
        repository_dir: RUN_COMMIT_REPOSITORY_DIR,
        git_config_path: RUN_COMMIT_GIT_CONFIG_PATH,
        home: "/root",
    };
}

/// Default command inputs,
/// with every field given explicitly.
fn plain_command<'a>(words: &'a [String]) -> CommandScriptOf<'a> {
    return CommandScriptOf {
        as_normal_user: false,
        flush: false,
        words,
        repository_dir: RUN_COMMIT_REPOSITORY_DIR,
        git_config_path: RUN_COMMIT_GIT_CONFIG_PATH,
        home: "/root",
    };
}

/// Default one-script inputs,
/// with every field given explicitly.
fn plain_checkout<'a>(
    source: CommitSource<'a>,
    words: &'a [String],
) -> CheckoutScriptOf<'a> {
    return CheckoutScriptOf {
        as_normal_user: false,
        fetch_low_speed_limit_bytes_per_second: None,
        preparation: &[],
        source,
        words,
        repository_dir: RUN_COMMIT_REPOSITORY_DIR,
        home: "/root",
    };
}

/// Build the whole list of comparison cases.
fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let source = usual_source();
    let long_word = "x".repeat(12_000);
    let hostile_word = String::from(
        "it's \"two  words\"; $(exit 3) \\back\\ *\nprintf '下一行'\ncat <<'END'\nbody\nEND",
    );
    let android_preparation = vec![
        String::from("export ANDROID_HOME=/opt/android-sdk"),
        String::from("export ANDROID_SDK_ROOT=/opt/android-sdk"),
        String::from("export JAVA_HOME=\"/opt/jdk\""),
        String::from("export PATH=\"/first-of-the-setup:$PATH\""),
        String::from("sh <<'END_OF_IT'"),
        String::from("export IN_ANOTHER_SHELL=1"),
        String::from("END_OF_IT"),
    ];

    let mut plain = plain_setup(source);
    push_setup_case(&mut cases, "setup-plain", {
        plain.preparation = &[];
        plain
    });
    push_setup_case(
        &mut cases,
        "setup-android",
        SetupScriptOf {
            preparation: &android_preparation,
            ..plain_setup(source)
        },
    );
    push_setup_case(
        &mut cases,
        "setup-normal-user",
        SetupScriptOf {
            as_normal_user: true,
            ..plain_setup(source)
        },
    );
    push_setup_case(
        &mut cases,
        "setup-fresh-temporary",
        SetupScriptOf {
            early_writeback: true,
            fresh_temporary: Some(FreshTemporaryFolder {
                directory: "/root/mvm-run-commit/tmp",
                mount_point: "/tmp",
            }),
            ..plain_setup(source)
        },
    );
    push_setup_case(
        &mut cases,
        "setup-normal-user-fresh-temporary",
        SetupScriptOf {
            as_normal_user: true,
            fresh_temporary: Some(FreshTemporaryFolder {
                directory: "/root/mvm-run-commit/tmp",
                mount_point: "/tmp",
            }),
            ..plain_setup(source)
        },
    );
    push_setup_case(
        &mut cases,
        "setup-local-low-speed",
        SetupScriptOf {
            fetch_low_speed_limit_bytes_per_second: Some(100_000),
            ..plain_setup(source)
        },
    );
    let custom_preparation = vec![
        String::from("export HOSTILE_NAME=1"),
        String::from("export 'ODD=\nNAME'=2"),
        String::from("  export INDENTED=3"),
    ];
    push_setup_case(
        &mut cases,
        "setup-custom-paths",
        SetupScriptOf {
            preparation: &custom_preparation,
            repository_dir: "/work/it's \"here\"/repository",
            git_config_path: "/work/it's \"here\"/.mvm/gitconfig",
            home: "/home/normal",
            ..plain_setup(source)
        },
    );
    push_setup_case(
        &mut cases,
        "setup-hostile-source",
        SetupScriptOf {
            source: CommitSource {
                commit: "b's\nc",
                remote_url: "https://example.invalid/o/r.git?x='y'\nz",
            },
            ..plain_setup(source)
        },
    );

    let words_one = vec![String::from("uname -a")];
    let words_many = vec![
        String::from("sh"),
        String::from("-c"),
        String::from("printf '%s\\n' 'a; b' | tr a-z A-Z"),
    ];
    let words_hostile = vec![hostile_word.clone()];
    let words_non_latin = vec![String::from("printf '%s\\n' 'こんにちは café 😀'")];
    let words_lone_dash = vec![String::from("-")];
    let words_empty_word = vec![String::from("")];
    let words_long = vec![long_word.clone()];
    let words_empty = Vec::<String>::new();
    let words_many_hostile = vec![
        String::from("printf"),
        String::from("%s\\n"),
        String::from("it's \"quoted\"\nnext line"),
        String::from("-"),
        String::from("日本語"),
    ];

    push_command_case(&mut cases, "command-plain", plain_command(&words_one));
    push_command_case(&mut cases, "command-many-words", plain_command(&words_many));
    push_command_case(&mut cases, "command-hostile", plain_command(&words_hostile));
    push_command_case(
        &mut cases,
        "command-non-latin",
        plain_command(&words_non_latin),
    );
    push_command_case(
        &mut cases,
        "command-lone-dash",
        plain_command(&words_lone_dash),
    );
    push_command_case(
        &mut cases,
        "command-empty-word",
        plain_command(&words_empty_word),
    );
    push_command_case(&mut cases, "command-long", plain_command(&words_long));
    push_command_case(
        &mut cases,
        "command-empty-words",
        plain_command(&words_empty),
    );
    push_command_case(
        &mut cases,
        "command-many-hostile",
        plain_command(&words_many_hostile),
    );
    push_command_case(
        &mut cases,
        "command-normal-user",
        CommandScriptOf {
            as_normal_user: true,
            ..plain_command(&words_one)
        },
    );
    push_command_case(
        &mut cases,
        "command-flush",
        CommandScriptOf {
            flush: true,
            ..plain_command(&words_one)
        },
    );
    push_command_case(
        &mut cases,
        "command-custom-paths",
        CommandScriptOf {
            words: &words_one,
            repository_dir: "/work/it's \"here\"/repository",
            git_config_path: "/work/it's \"here\"/.mvm/gitconfig",
            home: "/home/normal",
            ..plain_command(&words_one)
        },
    );

    push_checkout_case(
        &mut cases,
        "checkout-plain",
        plain_checkout(source, &words_one),
    );
    push_checkout_case(
        &mut cases,
        "checkout-android-normal-user",
        CheckoutScriptOf {
            as_normal_user: true,
            preparation: &android_preparation,
            ..plain_checkout(source, &words_many)
        },
    );
    push_checkout_case(
        &mut cases,
        "checkout-local-low-speed",
        CheckoutScriptOf {
            fetch_low_speed_limit_bytes_per_second: Some(100_000),
            ..plain_checkout(source, &words_hostile)
        },
    );
    push_checkout_case(
        &mut cases,
        "checkout-custom-paths",
        CheckoutScriptOf {
            repository_dir: "/work/it's \"here\"/repository",
            home: "/home/normal",
            words: &words_non_latin,
            ..plain_checkout(source, &words_non_latin)
        },
    );
    push_checkout_case(
        &mut cases,
        "checkout-empty-words",
        plain_checkout(source, &words_empty),
    );
    push_checkout_case(
        &mut cases,
        "checkout-lone-dash",
        plain_checkout(source, &words_lone_dash),
    );

    push_shell_line_case(&mut cases, "shell-one-word", &words_one);
    push_shell_line_case(&mut cases, "shell-many-words", &words_many);
    push_shell_line_case(&mut cases, "shell-hostile", &words_hostile);
    push_shell_line_case(&mut cases, "shell-non-latin", &words_non_latin);
    push_shell_line_case(&mut cases, "shell-lone-dash", &words_lone_dash);
    push_shell_line_case(&mut cases, "shell-empty-word", &words_empty_word);
    push_shell_line_case(&mut cases, "shell-empty", &words_empty);
    push_shell_line_case(&mut cases, "shell-many-hostile", &words_many_hostile);

    for text in [
        "",
        "0",
        "7",
        "125",
        "255",
        "256",
        "-1",
        "+1",
        "01",
        "1.0",
        " 1",
        "1 ",
        "abc",
        "1e2",
        "999999999999999999999",
        "١",
    ] {
        push_status_case(&mut cases, "status", text);
    }

    for (name, provider, reason) in [
        (
            "refusal-with-reason",
            "podman",
            Some("a container has no normal user account"),
        ),
        ("refusal-default-reason", "libvirt", None),
        (
            "refusal-hostile",
            "provider's \"name\"",
            Some("because it said\nno"),
        ),
    ] {
        let rust = Ok(normal_user_refusal_sentence(provider, reason));
        let reason_json = match reason {
            Some(value) => json_text(value),
            None => String::from("null"),
        };
        let call = format!(
            "{{\"fn\":\"normalUserRefusalSentence\",\"name\":{},\"input\":{{\"provider\":{},\"reason\":{}}}}}",
            json_text(name),
            json_text(provider),
            reason_json
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    let offer_sets: Vec<(
        &'static str,
        bool,
        Vec<(&'static str, bool, Option<&'static str>)>,
    )> = vec![
        (
            "normal-off-switch-keeps-all",
            false,
            vec![("podman", false, Some("no account")), ("beam", true, None)],
        ),
        (
            "normal-only-unsupported-refuses",
            true,
            vec![("podman", false, Some("no account"))],
        ),
        (
            "normal-mixed-keeps-root-command",
            true,
            vec![("podman", false, Some("no account")), ("beam", true, None)],
        ),
        (
            "normal-two-unsupported-refuses-first",
            true,
            vec![
                ("podman", false, None),
                ("beam", false, Some("second reason")),
            ],
        ),
        (
            "normal-all-supported",
            true,
            vec![("beam", true, None), ("gcloud", true, Some("ignored"))],
        ),
    ];
    for (name, as_normal_user, offers) in offer_sets {
        let rust_offers: Vec<NormalUserOffer> = offers
            .iter()
            .map(|(provider, runs_commands_as_root, normal_user_refusal)| {
                return NormalUserOffer {
                    provider,
                    runs_commands_as_root: *runs_commands_as_root,
                    normal_user_refusal: *normal_user_refusal,
                };
            })
            .collect();
        let rust =
            match attempts_that_can_run_as_normal_user(as_normal_user, rust_offers.as_slice()) {
                Ok(verdict) => Ok(format!(
                    "kept={};logged={};passovers={}",
                    verdict
                        .kept
                        .iter()
                        .map(|index| return rust_offers[*index].provider)
                        .collect::<Vec<&str>>()
                        .join("\u{1f}"),
                    verdict.logged.join("\u{1f}"),
                    verdict.passovers.join("\u{1f}")
                )),
                Err(message) => Err(message),
            };
        let attempts_json = offers
            .iter()
            .map(|(provider, runs_commands_as_root, normal_user_refusal)| {
                let refusal_json = match normal_user_refusal {
                    Some(value) => json_text(value),
                    None => String::from("null"),
                };
                return format!(
                    "{{\"provider\":{},\"runsCommandsAsRoot\":{},\"normalUserRefusal\":{}}}",
                    json_text(provider),
                    runs_commands_as_root,
                    refusal_json
                );
            })
            .collect::<Vec<String>>()
            .join(",");
        let call = format!(
            "{{\"fn\":\"attemptsThatCanRunAsNormalUser\",\"name\":{},\"input\":{{\"asNormalUser\":{},\"attempts\":[{}]}}}}",
            json_text(name),
            as_normal_user,
            attempts_json
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    let run_token = "11111111-2222-3333-4444-555555555555";
    let guest_calls: Vec<(&'static str, RunCommitGuestScriptOf)> = vec![
        (
            "guest-plain",
            RunCommitGuestScriptOf {
                checkout_mark_path: "/root/.mvm-run-checkout",
                mark_path: "/root/.mvm-run-command-start",
                metrics_path: "/root/.mvm-run-metrics",
                script: "true\nexit 3\n",
                run_token,
            },
        ),
        (
            "guest-hostile-paths",
            RunCommitGuestScriptOf {
                checkout_mark_path: "/root/it's \"here\"/checkout",
                mark_path: "/root/it's \"here\"/mark",
                metrics_path: "/root/it's \"here\"/metrics",
                script: "printf '%s\\n' 'a b'; exit 1\n",
                run_token: "run-token-1",
            },
        ),
    ];
    for (name, guest) in guest_calls {
        let rust = Ok(run_commit_guest_script(guest));
        let call = format!(
            "{{\"fn\":\"runCommitGuestScript\",\"name\":{},\"input\":{{\"checkoutMarkPath\":{},\"markPath\":{},\"metricsPath\":{},\"script\":{},\"runToken\":{}}}}}",
            json_text(name),
            json_text(guest.checkout_mark_path),
            json_text(guest.mark_path),
            json_text(guest.metrics_path),
            json_text(guest.script),
            json_text(guest.run_token)
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    for (name, command_line) in [
        ("one-shot-plain", "uname -a"),
        ("one-shot-hostile", "printf '%s\\n' 'it'\\''s'; exit 5"),
        ("one-shot-non-latin", "printf '%s\\n' 'こんにちは café'"),
    ] {
        let rust = Ok(run_one_shot_guest_script(command_line, run_token));
        let call = format!(
            "{{\"fn\":\"runOneShotGuestScript\",\"name\":{},\"input\":{{\"commandLine\":{},\"runToken\":{}}}}}",
            json_text(name),
            json_text(command_line),
            json_text(run_token)
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    for (name, script, token) in [
        ("claim-token-plain", "true", "sending-0"),
        ("claim-token-hostile", "echo hi", "it's \"token\"\nnext"),
    ] {
        let rust = Ok(command_phase_with_claim_token(script, token));
        let call = format!(
            "{{\"fn\":\"commandPhaseWithClaimToken\",\"name\":{},\"input\":{{\"script\":{},\"token\":{}}}}}",
            json_text(name),
            json_text(script),
            json_text(token)
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    for (
        name,
        measured,
        checkout_mark_path,
        command_claim_path,
        mark_path,
        metrics_path,
        setup_claim_path,
        setup_script,
        command_script,
    ) in [
        (
            "two-phase-plain",
            false,
            "/root/.mvm-run-checkout",
            None,
            "/root/.mvm-run-command-start",
            "/root/.mvm-run-metrics",
            None,
            "setup body",
            "command body",
        ),
        (
            "two-phase-claims",
            false,
            "/root/.mvm-run-checkout",
            Some("/root/.mvm-run-command-start.command-claim.1"),
            "/root/.mvm-run-command-start",
            "/root/.mvm-run-metrics",
            Some("/root/.mvm-run-command-start.setup-claim.1"),
            "setup body it's",
            "command body \"quoted\"\nnext",
        ),
    ] {
        let rust_scripts = run_commit_two_phase_guest_scripts(RunCommitTwoPhaseGuestScriptsOf {
            checkout_mark_path,
            command_claim_path,
            mark_path,
            metrics_path,
            setup_claim_path,
            setup_script,
            command_script,
            run_token,
        });
        let rust = match measured {
            _ => Ok(format!(
                "setup={}\u{1f}command={}",
                rust_scripts.setup_script, rust_scripts.command_script
            )),
        };
        let optional = |value: Option<&str>| {
            return match value {
                Some(text) => json_text(text),
                None => String::from("null"),
            };
        };
        let call = format!(
            "{{\"fn\":\"runCommitTwoPhaseGuestScripts\",\"name\":{},\"input\":{{\"checkoutMarkPath\":{},\"commandClaimPath\":{},\"markPath\":{},\"metricsPath\":{},\"setupClaimPath\":{},\"setupScript\":{},\"commandScript\":{},\"runToken\":{}}}}}",
            json_text(name),
            json_text(checkout_mark_path),
            optional(command_claim_path),
            json_text(mark_path),
            json_text(metrics_path),
            optional(setup_claim_path),
            json_text(setup_script),
            json_text(command_script),
            json_text(run_token)
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    for (name, claims, measured) in [
        ("claimed-plain", false, false),
        ("claimed-measured", false, true),
        ("claims-plain", true, false),
        ("claims-measured", true, true),
    ] {
        let built = claimed_phase_scripts_of(ClaimedPhaseScriptsOf {
            claims_guest_phase_start: claims,
            command_script: "command body",
            measured,
            setup_script: "setup body",
            command_claim_token: "c1",
            setup_claim_token: "s1",
            run_token,
        });
        let optional = |value: &Option<String>| {
            return match value {
                Some(text) => json_text(text),
                None => String::from("null"),
            };
        };
        let rust = Ok(format!(
            "commandClaimPath={};commandScript={}\u{1f}setupClaimPath={};setupScript={}",
            optional(&built.command_claim_path),
            built.command_script,
            optional(&built.setup_claim_path),
            built.setup_script
        ));
        let call = format!(
            "{{\"fn\":\"claimedPhaseScriptsOf\",\"name\":{},\"input\":{{\"claimsGuestPhaseStart\":{},\"commandScript\":\"command body\",\"measured\":{},\"setupScript\":\"setup body\",\"commandClaimToken\":\"c1\",\"setupClaimToken\":\"s1\",\"runToken\":{}}}}}",
            json_text(name),
            claims,
            measured,
            json_text(run_token)
        );
        cases.push(Case {
            call,
            rust,
            name,
        });
    }

    return cases;
}

/// Run every case through the TypeScript program in one Node start and answer its results in order.
fn typescript_results(cases: &[Case]) -> Vec<String> {
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    let crate_folder = std::path::Path::new(manifest_folder);
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    let cli_source = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src");
    let script = r####"
const { readFileSync } = await import('node:fs');
const { pathToFileURL } = await import('node:url');
const base = process.env.CLI_SOURCE;
async function load(relative) {
  return await import(pathToFileURL(base + '/' + relative).href);
}
const phase = await load('backend/run-commit/run-commit-phase-scripts.ts');
const checkout = await load('backend/run-commit/commit-checkout.ts');
const shell = await load('exec-shell.ts');
const status = await load('backend/run-commit/run-commit-command-status.ts');
const normal = await load('backend/run-commit/normal-user.ts');
const guestMetrics = await load('backend/run-report/guest-metrics.ts');
const claims = await load('backend/run-commit/claim-phase-scripts.ts');
const claimLines = await load('backend/run-commit/command-start-claim.ts');
const twoPhase = await load('backend/run-report/run-commit-two-phase-metrics.ts');
const metricsShell = await load('backend/run-report/guest-metrics-shell.ts');
const memoryKill = await load('backend/run-report/guest-metrics-memory-kill-count-shell.ts');
const textOf = (value) => Buffer.from(String(value), 'utf8').toString('hex');
const withToken = (text, token) => String(text).replaceAll('11111111-2222-3333-4444-555555555555', token);
const input = JSON.parse(readFileSync(0, 'utf8'));
const out = [];
for (const item of input.cases) {
  const call = item.call;
  try {
    let value;
    if (call.fn === 'runCommitSetupScriptOf') {
      value = phase.runCommitSetupScriptOf(call.input);
    } else if (call.fn === 'runCommitCommandScriptOf') {
      value = phase.runCommitCommandScriptOf(call.input);
    } else if (call.fn === 'runCommitScriptOf') {
      value = checkout.runCommitScriptOf(call.input);
    } else if (call.fn === 'shellLineFromWords') {
      value = shell.shellLineFromWords(call.input);
    } else if (call.fn === 'commandStatusFromText') {
      const parsed = status.commandStatusFromText(call.input.text);
      value = typeof parsed === 'number' ? `number:${parsed}` : 'none';
    } else if (call.fn === 'runCommitGuestScript') {
      const written = guestMetrics.runCommitGuestScript({
        checkoutMarkPath: call.input.checkoutMarkPath,
        markPath: call.input.markPath,
        metricsPath: call.input.metricsPath,
        script: call.input.script,
      });
      const marker = /\.[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g;
      value = written.replace(marker, (found) => '.' + call.input.runToken);
    } else if (call.fn === 'runOneShotGuestScript') {
      const written = guestMetrics.runOneShotGuestScript(call.input.commandLine);
      const marker = /\.[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g;
      value = written.replace(marker, (found) => '.' + call.input.runToken);
    } else if (call.fn === 'commandPhaseWithClaimToken') {
      value = claimLines.commandPhaseWithClaimToken({ script: call.input.script, token: call.input.token });
    } else if (call.fn === 'runCommitTwoPhaseGuestScripts') {
      const input = call.input;
      const written = twoPhase.runCommitTwoPhaseGuestScripts({
        ...(input.checkoutMarkPath !== null ? { checkoutMarkPath: input.checkoutMarkPath } : {}),
        ...(input.commandClaimPath !== null ? { commandClaimPath: input.commandClaimPath } : {}),
        ...(input.markPath !== null ? { markPath: input.markPath } : {}),
        ...(input.metricsPath !== null ? { metricsPath: input.metricsPath } : {}),
        ...(input.setupClaimPath !== null ? { setupClaimPath: input.setupClaimPath } : {}),
        setupScript: input.setupScript,
        commandScript: input.commandScript,
      });
      const marker = /\.[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g;
      value = ('setup=' + written.setupScript.replace(marker, (found) => '.' + input.runToken)
        + '\u001fcommand=' + written.commandScript.replace(marker, (found) => '.' + input.runToken));
    } else if (call.fn === 'claimedPhaseScriptsOf') {
      const input = call.input;
      const build = () => claims.claimedPhaseScriptsOf({
        claimsGuestPhaseStart: input.claimsGuestPhaseStart,
        commandScript: input.commandScript,
        measured: input.measured,
        setupScript: input.setupScript,
      });
      const made = build();
      const marker = /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g;
      let replacement = 0;
      const tokenFor = (found) => {
        replacement += 1;
        if (found.startsWith('command-claim') || found.includes('command-claim')) return found;
        return found;
      };
      const replaceClaims = (text) => String(text)
        .replaceAll(/command-claim\.[0-9a-f-]{36}/g, 'command-claim.' + input.commandClaimToken)
        .replaceAll(/setup-claim\.[0-9a-f-]{36}/g, 'setup-claim.' + input.setupClaimToken)
        .replace(marker, (found) => input.runToken);
      value = 'commandClaimPath=' + (made.commandClaimPath === undefined ? 'null' : JSON.stringify(replaceClaims(made.commandClaimPath)))
        + ';commandScript=' + replaceClaims(made.commandScript)
        + '\u001fsetupClaimPath=' + (made.setupClaimPath === undefined ? 'null' : JSON.stringify(replaceClaims(made.setupClaimPath)))
        + ';setupScript=' + replaceClaims(made.setupScript);
    } else if (call.fn === 'normalUserRefusalSentence') {
      value = normal.normalUserRefusalSentence(call.input);
    } else if (call.fn === 'attemptsThatCanRunAsNormalUser') {
      const attempts = call.input.attempts.map((offer) => ({
        provider: offer.provider,
        port: {
          ...(offer.runsCommandsAsRoot ? { runsCommandsAsRoot: true } : {}),
          ...(offer.normalUserRefusal !== null ? { normalUserRefusal: offer.normalUserRefusal } : {}),
        },
      }));
      const logged = [];
      const passovers = [];
      const kept = normal.attemptsThatCanRunAsNormalUser({
        asNormalUser: call.input.asNormalUser,
        attempts,
        notePassover: (reason) => passovers.push(reason),
        rl: { info: (line) => logged.push(line) },
      });
      value = 'kept=' + kept.map((attempt) => attempt.provider).join('\u001f')
        + ';logged=' + logged.join('\u001f')
        + ';passovers=' + passovers.join('\u001f');
    } else {
      throw new Error('unknown case ' + call.fn);
    }
    out.push('ok:' + Buffer.from(String(value), 'utf8').toString('hex'));
  } catch (error) {
    out.push('err:' + Buffer.from(String(error.message), 'utf8').toString('hex'));
  }
}
process.stdout.write(JSON.stringify(out));
"####;
    let cases_json = cases
        .iter()
        .map(Case::json)
        .collect::<Vec<String>>()
        .join(",");
    let request = format!("{{\"cases\":[{cases_json}]}}");
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("CLI_SOURCE", cli_source.as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node's standard input must be piped")
        .write_all(request.as_bytes())
        .expect("the JSON cases must be written");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    let trimmed = stdout.trim();
    assert!(trimmed.starts_with('[') && trimmed.ends_with(']'));
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.is_empty() {
        return Vec::new();
    }
    return inner
        .split("\",\"")
        .map(|piece| {
            let unquoted = piece.trim_start_matches('"').trim_end_matches('"');
            let (kind, hex) = unquoted.split_once(':').expect("result has a kind");
            let decoded = String::from_utf8(bytes_of_hex(hex)).expect("Node writes UTF-8");
            match kind {
                "ok" => format!("ok:{decoded}"),
                "err" => format!("err:{decoded}"),
                other => panic!("unknown result kind {other}"),
            }
        })
        .collect();
}

/// Answer one result as the comparison spells it.
fn rust_result_spelling(result: &Result<String, String>) -> String {
    return match result {
        Ok(text) => format!("ok:{text}"),
        Err(message) => format!("err:{message}"),
    };
}

/// Controls that the Rust script builders answer the same bytes as today's TypeScript program.
#[test]
fn every_script_matches_the_typescript_program() {
    let cases = cases();
    let from_node = typescript_results(cases.as_slice());
    assert_eq!(from_node.len(), cases.len());
    for (case, expected) in cases.iter().zip(from_node.iter()) {
        let actual = rust_result_spelling(&case.rust);
        assert_eq!(
            actual, *expected,
            "case {} differs from the TypeScript program",
            case.name
        );
    }
}

/// Controls the fixed constants the scripts write.
#[test]
fn the_fixed_guest_values_are_the_ones_today_uses() {
    assert_eq!(RUN_COMMIT_REPOSITORY_DIR, "/root/mvm-run-commit/repository");
    assert_eq!(RUN_COMMIT_GIT_CONFIG_PATH, "/root/.mvm/gitconfig");
    assert_eq!(RUN_COMMIT_SETUP_MARKER, "mvm-run-commit-setup-phase");
    assert_eq!(GUEST_EARLY_WRITEBACK_BYTES, 16_777_216);
    assert_eq!(RUN_COMMIT_NORMAL_ACCOUNT, "ubuntu");
    assert_eq!(RUN_COMMIT_NORMAL_HOME, "/home/ubuntu");
    assert_eq!(RUN_COMMIT_FETCH_ATTEMPTS, 3);
    assert_eq!(
        RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
        1_000_000
    );
    assert_eq!(RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS, 60);
    assert_eq!(
        RUN_COMMIT_FRESH_TEMPORARY_FOLDER.directory,
        "/root/mvm-run-commit/tmp"
    );
    assert_eq!(RUN_COMMIT_FRESH_TEMPORARY_FOLDER.mount_point, "/tmp");
}

/// Run one command and answer its status,
/// standard output and standard error.
fn run_program(
    program: &str,
    arguments: &[&str],
    current_directory: Option<&std::path::Path>,
) -> std::process::Output {
    let mut command = Command::new(program);
    command.args(arguments);
    if let Some(directory) = current_directory {
        command.current_dir(directory);
    }
    return command.output().expect("the program must start");
}

/// Build a small pushed repository under a throwaway folder and answer its bare folder and commit.
fn local_pushed_repository(root: &std::path::Path) -> (String, String) {
    let bare = root.join("bare.git");
    let work = root.join("work");
    std::fs::create_dir_all(root).expect("the throwaway folder must be made");
    let root_text = root.to_str().expect("the throwaway path is UTF-8");
    let bare_text = bare.to_str().expect("the bare path is UTF-8");
    let work_text = work.to_str().expect("the work path is UTF-8");
    let init_bare = run_program("git", &["init", "--bare", "--quiet", bare_text], Some(root));
    assert!(
        init_bare.status.success(),
        "{}",
        String::from_utf8_lossy(&init_bare.stderr)
    );
    let init_work = run_program("git", &["init", "--quiet", work_text], Some(root));
    assert!(
        init_work.status.success(),
        "{}",
        String::from_utf8_lossy(&init_work.stderr)
    );
    for (key, value) in [
        ("user.email", "test@example.invalid"),
        ("user.name", "Test"),
    ] {
        let configured = run_program("git", &["-C", work_text, "config", key, value], Some(root));
        assert!(configured.status.success());
    }
    std::fs::write(work.join("file.txt"), "one\n").expect("the fixture file must be written");
    let added = run_program("git", &["-C", work_text, "add", "file.txt"], Some(root));
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let committed = run_program(
        "git",
        &[
            "-C",
            work_text,
            "commit",
            "--quiet",
            "--message",
            "first",
            "--",
            "file.txt",
        ],
        Some(root),
    );
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    let pushed = run_program(
        "git",
        &[
            "-C",
            work_text,
            "push",
            "--quiet",
            bare_text,
            "HEAD:refs/heads/main",
        ],
        Some(root),
    );
    assert!(
        pushed.status.success(),
        "{}",
        String::from_utf8_lossy(&pushed.stderr)
    );
    let rev = run_program("git", &["-C", work_text, "rev-parse", "HEAD"], Some(root));
    assert!(rev.status.success());
    let commit = String::from_utf8(rev.stdout)
        .expect("git writes UTF-8")
        .trim()
        .to_string();
    let _ = root_text;
    return (String::from(bare_text), commit);
}

/// Controls that one built setup and command script run in a throwaway folder against a small local repository.
#[test]
fn the_built_scripts_check_out_and_run_in_a_shell() {
    let root =
        std::env::temp_dir().join(format!("mvm-guest-script-sh-test-{}", std::process::id()));
    std::fs::create_dir_all(root.as_path()).expect("the throwaway root must be made");
    let (bare, commit) = local_pushed_repository(root.as_path());
    let home = root.join("home");
    let repository = root.join("machine").join("repository");
    let git_config = root.join("machine").join("gitconfig");
    std::fs::create_dir_all(home.as_path()).expect("the fixture home must be made");
    let source = CommitSource {
        commit: commit.as_str(),
        remote_url: bare.as_str(),
    };
    let setup = run_commit_setup_script_of(SetupScriptOf {
        as_normal_user: false,
        early_writeback: false,
        fetch_low_speed_limit_bytes_per_second: None,
        fresh_temporary: None,
        preparation: &[],
        source,
        repository_dir: repository.to_str().expect("path is UTF-8"),
        git_config_path: git_config.to_str().expect("path is UTF-8"),
        home: home.to_str().expect("path is UTF-8"),
    });
    let words = vec![String::from(
        "printf '%s\\n' \"$PWD\" > ran-here.txt; printf '%s\\n' \"${ANDROID_HOME:-}\" > exported-seen.txt; exit 7",
    )];
    let command = run_commit_command_script_of(CommandScriptOf {
        as_normal_user: false,
        flush: false,
        words: &words,
        repository_dir: repository.to_str().expect("path is UTF-8"),
        git_config_path: git_config.to_str().expect("path is UTF-8"),
        home: home.to_str().expect("path is UTF-8"),
    })
    .expect("the command script must be built");
    let setup_ran = Command::new("sh")
        .arg("-c")
        .arg(setup.as_str())
        .output()
        .expect("the setup script must start");
    assert!(
        setup_ran.status.success(),
        "setup failed: {}",
        String::from_utf8_lossy(&setup_ran.stderr)
    );
    let command_ran = Command::new("sh")
        .arg("-c")
        .arg(command.as_str())
        .output()
        .expect("the command script must start");
    assert_eq!(command_ran.status.code(), Some(7));
    assert_eq!(
        std::fs::read_to_string(repository.join("ran-here.txt"))
            .expect("the command wrote its folder"),
        format!("{}\n", repository.display())
    );
    let status_text = std::fs::read_to_string(root.join("machine").join("command-status"))
        .expect("the command status file must exist");
    assert_eq!(status_text, "7\n");
    assert_eq!(command_status_from_text(status_text.trim()), Some(7));
}
