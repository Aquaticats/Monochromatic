//! What:
//!  Rejection controls for invalid values inside known configuration keys.
//! Why:
//!  A wrong type,
//!  an out-of-range number,
//!  an unknown policy ID or an unknown option must fail with a message naming the key,
//!  and must reject the whole document.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(() => parseConfig('{"landing":{"reserveAfterLostRaces":-1}}')).toThrow(/landing/);
//! ```

/// Import the parser under test and the rejection helpers shared with the structural controls.
use super::parse_config;
use super::tests::{
    assert_rejections,
    rejection,
};
/// The policy registry whose option-bearing rows the configuration reader validates.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::POLICY_REGISTRY;

/// The fuzz configuration generator this control holds to the wrapper's policy option keys.
const THE_FUZZ_CONFIGURATION_GENERATOR: &str = "package/git-policy/cli.fuzz/src/configuration.rs";

/// The option list the fuzz configuration generator reads from the wrapper's own sources.
const THE_FUZZ_CONFIGURATION_GENERATOR_OPTIONS: &str =
    include_str!("../../source_guard/fuzz_generator_policy_options.txt");

/// Concurrency sections reject wrong shapes,
///  unknown nested keys and out-of-range numbers.
#[test]
fn invalid_concurrency_values_are_rejected_by_key() {
    assert_rejections(&[
        (
            r#"{ "hooks": [] }"#,
            "Configuration key hooks must be an object, found an array.",
        ),
        (
            r#"{ "indexLock": 1000 }"#,
            "Configuration key indexLock must be an object, found a number.",
        ),
        (
            r#"{ "landing": "1" }"#,
            "Configuration key landing must be an object, found a string.",
        ),
        (
            r#"{ "hooks": { "concurrent": true } }"#,
            "Unknown configuration key: hooks.concurrent. The only accepted key under hooks is concurrentCommits.",
        ),
        (
            r#"{ "indexLock": { "timeoutMs": 1 } }"#,
            "Unknown configuration key: indexLock.timeoutMs. The only accepted key under indexLock is unprovenOwnerTimeoutMs.",
        ),
        (
            r#"{ "landing": { "reserveAfterLostRaces": 1, "extra": 1 } }"#,
            "Unknown configuration key: landing.extra. The only accepted key under landing is reserveAfterLostRaces.",
        ),
        (
            r#"{ "hooks": { "unprovenOwnerTimeoutMs": 1 } }"#,
            "Unknown configuration key: hooks.unprovenOwnerTimeoutMs.",
        ),
        (
            r#"{ "hooks": { "concurrentCommits": "true" } }"#,
            "Configuration key hooks.concurrentCommits must be true or false, found a string.",
        ),
        (
            r#"{ "hooks": { "concurrentCommits": 1 } }"#,
            "Configuration key hooks.concurrentCommits must be true or false, found a number.",
        ),
        (
            r#"{ "indexLock": { "unprovenOwnerTimeoutMs": -1 } }"#,
            "Configuration key indexLock.unprovenOwnerTimeoutMs must be a whole number from 0 to 9007199254740991, found -1.",
        ),
        (
            r#"{ "indexLock": { "unprovenOwnerTimeoutMs": 0.5 } }"#,
            "Configuration key indexLock.unprovenOwnerTimeoutMs must be a whole number from 0",
        ),
        (
            r#"{ "indexLock": { "unprovenOwnerTimeoutMs": 9007199254740992 } }"#,
            "Configuration key indexLock.unprovenOwnerTimeoutMs must be a whole number from 0",
        ),
        (
            r#"{ "indexLock": { "unprovenOwnerTimeoutMs": "1000" } }"#,
            "Configuration key indexLock.unprovenOwnerTimeoutMs must be a whole number from 0 to 9007199254740991, found a string.",
        ),
        (
            r#"{ "landing": { "reserveAfterLostRaces": 0 } }"#,
            "Configuration key landing.reserveAfterLostRaces must be a whole number from 1 to 9007199254740991, found 0.",
        ),
        (
            r#"{ "landing": { "reserveAfterLostRaces": true } }"#,
            "Configuration key landing.reserveAfterLostRaces must be a whole number from 1",
        ),
        (
            r#"{ "policies": { "worktree-place": ["error", { "place": "../outside" }] } }"#,
            "Configuration key policies.worktree-place[1].place has a . or .. component.",
        ),
        (
            r#"{ "policies": { "worktree-place": ["error", { "place": "/var/lib/worktrees" }] } }"#,
            "Configuration key policies.worktree-place[1].place starts with /.",
        ),
        (
            r#"{ "policies": { "worktree-place": ["error", { "placeDir": ".claude/worktrees" }] } }"#,
            "Unknown configuration key: policies.worktree-place[1].placeDir. Accepted options: place.",
        ),
        (
            r#"{ "policies": { "worktree-place": [] } }"#,
            "Configuration key policies.worktree-place must be a severity or exactly [severity, options]; found an array of 0 items.",
        ),
    ]);
}

/// Unknown policy IDs,
///  including traversal-shaped and namespace near misses,
///  list the shipped IDs.
#[test]
fn unknown_policy_ids_are_rejected_with_the_shipped_list() {
    let listed: &str = "Shipped policies: require-root, linked-worktree-only, branch-worktree-only, \
                        name-description, worktree-place, add-explicit, final-newline, markdown/autofix, \
                        mono/forbidden-root-context, mono/dependent-version-bump, mono/changed-package-version-bump, mono/catalog-specifiers, \
                        security/forbidden-strings, forced-push, shallow-fetch, real-home.";
    for id in [
        "forbidden-strings",
        "security/forbidden-string",
        "Security/forbidden-strings",
        "../security/forbidden-strings",
        "security/forbidden-strings/",
        "my-plugin/custom",
        "",
        "require root",
        "--no-enforce-require-root",
    ] {
        let source: String = format!(r#"{{ "policies": {{ "{id}": "off" }} }}"#);
        let message: String = rejection(source.as_str());
        assert_eq!(
            message,
            format!("Unknown policy ID: {id}. {listed}"),
            "{source}"
        );
    }
}

/// Settings of the wrong shape or with an unknown severity word are rejected by key.
#[test]
fn invalid_policy_settings_are_rejected_by_key() {
    assert_rejections(&[
        (
            r#"{ "policies": [] }"#,
            "Configuration key policies must be an object mapping policy IDs to settings, found an array.",
        ),
        (
            r#"{ "policies": { "require-root": "fatal" } }"#,
            "Configuration key policies.require-root has an invalid severity \"fatal\"; use \"off\", \"warn\" or \"error\".",
        ),
        (
            r#"{ "policies": { "require-root": "Error" } }"#,
            "Configuration key policies.require-root has an invalid severity \"Error\"",
        ),
        (
            r#"{ "policies": { "require-root": "" } }"#,
            "Configuration key policies.require-root has an invalid severity \"\"",
        ),
        (
            r#"{ "policies": { "require-root": 2 } }"#,
            "Configuration key policies.require-root must be a severity string, found a number.",
        ),
        (
            r#"{ "policies": { "require-root": true } }"#,
            "Configuration key policies.require-root must be a severity string, found a boolean.",
        ),
        (
            r#"{ "policies": { "require-root": { "severity": "error" } } }"#,
            "Configuration key policies.require-root must be a severity string, found an object.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": 1 } }"#,
            "Configuration key policies.markdown/autofix must be a severity string, [severity, options] or an options object, found a number.",
        ),
        (
            r#"{ "policies": { "require-root": ["error", {}] } }"#,
            "Configuration key policies.require-root does not accept options; write the severity alone",
        ),
        (
            r#"{ "policies": { "mono/dependent-version-bump": ["error"] } }"#,
            "Configuration key policies.mono/dependent-version-bump does not accept options",
        ),
        (
            r#"{ "policies": { "markdown/autofix": [] } }"#,
            "Configuration key policies.markdown/autofix must be a severity or exactly [severity, options]; found an array of 0 items.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn"] } }"#,
            "found an array of 1 items.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["warn", {}, {}] } }"#,
            "Configuration key policies.security/forbidden-strings must be a severity or exactly [severity, options]; found an array of 3 items.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": [{}, "warn"] } }"#,
            "Configuration key policies.markdown/autofix[0] must be a string, found an object.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["loud", {}] } }"#,
            "Configuration key policies.markdown/autofix[0] has an invalid severity \"loud\"",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", []] } }"#,
            "Configuration key policies.markdown/autofix[1] must be an options object, found an array.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["warn", "x"] } }"#,
            "Configuration key policies.security/forbidden-strings[1] must be an options object, found a string.",
        ),
    ]);
}

/// Option keys outside each policy's schema,
///  including program-selecting ones,
///  are rejected.
#[test]
fn invalid_policy_options_are_rejected_by_key() {
    assert_rejections(&[
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "executable": "./scanner" }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].executable is retired",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rules": [] }] } }"#,
            "Unknown configuration key: policies.security/forbidden-strings[1].rules. Accepted options: builtinRules, rulesFile.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": 1 }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile must be a file name, or an array of file names and objects with \"path\" and an optional \"optional\", found a number.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile must name at least one file",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": ["a.txt", 1] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[1] must be a file name or an object with \"path\" and an optional \"optional\", found a number.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": ["a.txt", "b/../c.txt"] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[1] must name a file relative to the repository's top level that stays inside it, but the value has a . or .. component.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [{ "path": "/etc/rules.txt" }] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[0].path must name a file relative to the repository's top level that stays inside it, but the value starts with /.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [{ "optional": true }] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[0] must have a \"path\" key naming the rules file.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [{ "path": "a.txt", "optionnal": true }] }] } }"#,
            "Unknown configuration key: policies.security/forbidden-strings[1].rulesFile[0].optionnal. Accepted keys: path, optional.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [{ "path": "a.txt", "optional": "yes" }] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[0].optional must be true or false, found a string.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": [{ "path": "a.txt", "path": "b.txt" }] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[0].path is defined more than once",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": ["a.txt", { "path": "a.txt", "optional": true }] }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile[1] names the same file as policies.security/forbidden-strings[1].rulesFile[0]",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "rulesFile": "../outside.txt" }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].rulesFile must name a file relative to the repository's top level that stays inside it, but the value has a . or .. component.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": { "rulesFile": "/etc/rules.txt" } } }"#,
            "Configuration key policies.security/forbidden-strings.rulesFile must name a file relative to the repository's top level that stays inside it, but the value starts with /.",
        ),
        (
            r#"{ "policies": { "security/forbidden-strings": ["error", { "builtinRules": "yes" }] } }"#,
            "Configuration key policies.security/forbidden-strings[1].builtinRules must be true or false, found a string.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "command": ["node", "x.ts"] }] } }"#,
            "Configuration key policies.markdown/autofix[1].command is retired",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "builtinRules": true }] } }"#,
            "Unknown configuration key: policies.markdown/autofix[1].builtinRules. Accepted options: rules, exclude.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": "lfs-image-url" }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules must be an array of strings, found a string.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": [] }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules must name at least one rule",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": ["lfs-image-url", "unknown-rule"] }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules[1] names an unknown Markdown rule \"unknown-rule\"",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": ["--fix"] }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules[0] names an unknown Markdown rule \"--fix\"",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": ["lfs-image-url", "lfs-image-url"] }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules[1] repeats the Markdown rule \"lfs-image-url\"",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "rules": [1] }] } }"#,
            "Configuration key policies.markdown/autofix[1].rules[0] must be a string, found a number.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "exclude": "package/ssg/" }] } }"#,
            "Configuration key policies.markdown/autofix[1].exclude must be an array of strings, found a string.",
        ),
        (
            r#"{ "policies": { "markdown/autofix": ["warn", { "exclude": ["a", ["b"]] }] } }"#,
            "Configuration key policies.markdown/autofix[1].exclude[1] must be a string, found an array.",
        ),
    ]);
}

/// A rejected later key never leaks earlier settings:
///  the whole document fails.
#[test]
fn any_invalid_key_rejects_the_whole_document() {
    assert!(
        parse_config(r#"{ "hooks": { "concurrentCommits": true }, "landing": { "reserveAfterLostRaces": 0 } }"#)
            .is_err()
    );
    assert!(
        parse_config(r#"{ "policies": { "final-newline": "error", "unknown": "off" } }"#).is_err()
    );
}

/// What:
///  `keepOrphanedOwedIndexRecords` rejects every value that is not a boolean,
///  and a null says how to use the default.
/// Why:
///  The key decides a settling the person cannot undo,
///  so a value nothing can read is a configuration failure rather than a silent `false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseConfig('{"keepOrphanedOwedIndexRecords": "yes"}')).toThrow(/keepOrphanedOwedIndexRecords/);
/// ```
#[test]
fn invalid_keep_orphaned_records_values_are_rejected_by_key() {
    assert_rejections(&[
        (
            r#"{ "keepOrphanedOwedIndexRecords": "yes" }"#,
            "Configuration key keepOrphanedOwedIndexRecords must be true or false, found a string.",
        ),
        (
            r#"{ "keepOrphanedOwedIndexRecords": 1 }"#,
            "Configuration key keepOrphanedOwedIndexRecords must be true or false, found a number.",
        ),
        (
            r#"{ "keepOrphanedOwedIndexRecords": [] }"#,
            "Configuration key keepOrphanedOwedIndexRecords must be true or false, found an array.",
        ),
        (
            r#"{ "keepOrphanedOwedIndexRecords": null }"#,
            "Configuration key keepOrphanedOwedIndexRecords must not be null; remove it to use the default or give it true or false.",
        ),
    ]);
}

/// Read the `<policy name> <option key>` pairs the fuzz configuration generator lists.
fn fuzz_generator_option_pairs() -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::<(String, String)>::new();
    for line in THE_FUZZ_CONFIGURATION_GENERATOR_OPTIONS.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        assert_eq!(
            words.len(),
            2,
            "a line of the fuzz generator's option list at package/git-policy/cli/src/source_guard/fuzz_generator_policy_options.txt must name one policy and one option key: {line}"
        );
        pairs.push((String::from(words[0]), String::from(words[1])));
    }
    return pairs;
}

/// Read the option keys the wrapper's configuration reader accepts for one policy.
fn accepted_option_keys_of(
    descriptor: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyDescriptor
) -> Vec<String> {
    let unknown: &str = "__unknown_option_of_the_fuzz_generator_guard__";
    let source: String = format!(
        r#"{{ "policies": {{ "{}": ["error", {{ "{unknown}": 1 }}] }} }}"#,
        descriptor.name
    );
    let message: String = rejection(source.as_str());
    let prefix: String = format!(
        "Unknown configuration key: policies.{}[1].{unknown}. Accepted options: ",
        descriptor.name
    );
    let rest: &str = message.strip_prefix(prefix.as_str()).unwrap_or_else(|| {
        panic!(
            "{THE_FUZZ_CONFIGURATION_GENERATOR}: the wrapper's unknown-option refusal for {} did not list its accepted options: {message}",
            descriptor.name
        )
    });
    let list: &str = rest.strip_suffix('.').unwrap_or_else(|| {
        panic!(
            "{THE_FUZZ_CONFIGURATION_GENERATOR}: the wrapper's unknown-option refusal for {} did not end after its option list: {message}",
            descriptor.name
        )
    });
    return list
        .split(", ")
        .filter(|key| return !key.is_empty())
        .map(String::from)
        .collect();
}

/// Find every option pair one list names that the other omits,
/// and say which list names the generator.
fn fuzz_generator_option_findings(
    accepted: &[(String, String)],
    generator: &[(String, String)],
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::<String>::new();
    for pair in accepted {
        if !generator.contains(pair) {
            findings.push(format!(
                "{THE_FUZZ_CONFIGURATION_GENERATOR} does not know policy option {} {} (add it to package/git-policy/cli/src/source_guard/fuzz_generator_policy_options.txt)",
                pair.0, pair.1
            ));
        }
    }
    for pair in generator {
        if !accepted.contains(pair) {
            findings.push(format!(
                "{THE_FUZZ_CONFIGURATION_GENERATOR} lists policy option {} {}, which the wrapper's configuration reader does not accept (remove it from package/git-policy/cli/src/source_guard/fuzz_generator_policy_options.txt)",
                pair.0, pair.1
            ));
        }
    }
    return findings;
}

/// What:
///  The fuzz configuration generator knows every option key of every option-bearing policy the wrapper reads,
///  and no other.
/// Why:
///  The wrapper keeps its typed policy options crate-private,
///  so the generator cannot import them without a public name the published-surface check refuses;
///  this control fails naming the generator when a policy or its options change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fuzzGeneratorOptionFindings(accepted, generator)).toEqual([]);
/// ```
#[test]
fn the_fuzz_configuration_generator_knows_every_policy_option() {
    let generator: Vec<(String, String)> = fuzz_generator_option_pairs();
    let mut accepted: Vec<(String, String)> = Vec::<(String, String)>::new();
    for descriptor in POLICY_REGISTRY {
        if !descriptor.accepts_options {
            continue;
        }
        for key in accepted_option_keys_of(descriptor) {
            accepted.push((String::from(descriptor.name), key));
        }
    }
    assert!(
        !accepted.is_empty(),
        "the wrapper's option-bearing policies yielded no accepted option keys, so this control read nothing"
    );
    let findings: Vec<String> =
        fuzz_generator_option_findings(accepted.as_slice(), generator.as_slice());
    assert!(
        findings.is_empty(),
        "the fuzz configuration generator and the wrapper's policy options disagree:\n{}",
        findings.join("\n")
    );
}

/// A made-up policy option the generator does not know is a finding that names the generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fuzzGeneratorOptionFindings([['made-up-policy', 'place']], generator)).toContain('configuration.rs');
/// ```
#[test]
fn a_planted_policy_the_generator_lacks_is_named() {
    let mut accepted: Vec<(String, String)> = Vec::<(String, String)>::new();
    for descriptor in POLICY_REGISTRY {
        if !descriptor.accepts_options {
            continue;
        }
        for key in accepted_option_keys_of(descriptor) {
            accepted.push((String::from(descriptor.name), key));
        }
    }
    accepted.push((
        String::from("made-up-policy"),
        String::from("made-up-option"),
    ));
    let findings: Vec<String> = fuzz_generator_option_findings(
        accepted.as_slice(),
        fuzz_generator_option_pairs().as_slice(),
    );
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert!(
        findings[0].contains(THE_FUZZ_CONFIGURATION_GENERATOR),
        "{findings:?}"
    );
    assert!(
        findings[0].contains("made-up-policy made-up-option"),
        "{findings:?}"
    );
}
