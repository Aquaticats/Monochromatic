//! What:
//!  Direct controls of the concurrent image command line grammar and environment options.
//! Why:
//!  The captured rejection cases exercise the binary,
//!  while these controls check the library parser and clap fields directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseContainerLimitOptions and subcommand grammar controls
//! ```

/// Import ordered environment map.
use std::collections::BTreeMap;

/// Import clap's parser trait to exercise the declared grammar.
use clap::Parser;

/// Import the parser types and error type under test.
use git_policy_cli_container_tests::concurrent_image_arguments::{
    ConcurrentImageActionKind,
    ConcurrentImageClapCommand,
    ConcurrentImageCli,
    USAGE_MESSAGE,
    parse_concurrent_image_invocation,
};
use git_policy_cli_container_tests::concurrent_image_error::ConcurrentImageError;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

#[test]
fn concurrent_image_arguments_match_the_captured_grammar() {
    let mut empty_environment: BTreeMap<String, String> = BTreeMap::new();
    let default_invocation = parse_concurrent_image_invocation(
        &[String::from("base")],
        &empty_environment,
    )
    .expect("base parses");
    assert_eq!(default_invocation.action, ConcurrentImageActionKind::Base);
    assert_eq!(
        default_invocation.limits,
        ContainerLimits {
            memory: String::from("2g"),
            cpus: 2.0,
            pids_limit: 512,
        }
    );
    empty_environment.insert(String::from("usage_memory"), String::from("1g"));
    empty_environment.insert(String::from("usage_cpus"), String::from("4"));
    let combined_invocation = parse_concurrent_image_invocation(
        &[
            String::from("base"),
            String::from("--memory"),
            String::from("3g"),
            String::from("--cpus"),
            String::from("1.5"),
        ],
        &empty_environment,
    )
    .expect("later CLI limits win");
    assert_eq!(combined_invocation.limits.memory, "3g");
    assert_eq!(combined_invocation.limits.cpus, 1.5);
    let mut malformed_environment: BTreeMap<String, String> = BTreeMap::new();
    malformed_environment.insert(String::from("usage_memory"), String::from("bogus"));
    let error: ConcurrentImageError = match parse_concurrent_image_invocation(
        &[
            String::from("run"),
            String::from("--memory"),
            String::from("1g"),
        ],
        &malformed_environment,
    ) {
        Ok(_) => panic!("malformed environment memory is refused"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert!(error.message().contains("got bogus."));
    let mut empty_options: BTreeMap<String, String> = BTreeMap::new();
    empty_options.insert(String::from("usage_memory"), String::new());
    empty_options.insert(String::from("usage_cpus"), String::new());
    let empty_limit_invocation = parse_concurrent_image_invocation(
        &[String::from("run")],
        &empty_options,
    )
    .expect("empty environment limit options are ignored");
    assert_eq!(empty_limit_invocation.limits.memory, "2g");
    let pids_error: ConcurrentImageError = match parse_concurrent_image_invocation(
        &[
            String::from("run"),
            String::from("--pids-limit"),
            String::from("5"),
        ],
        &BTreeMap::new(),
    ) {
        Ok(_) => panic!("pids limit is refused"),
        Err(found) => found,
    };
    assert_eq!(pids_error.name(), "CargoMutantsToolingError");
    let missing_memory: ConcurrentImageError = match parse_concurrent_image_invocation(
        &[String::from("run"), String::from("--memory")],
        &BTreeMap::new(),
    ) {
        Ok(_) => panic!("missing memory value is refused"),
        Err(found) => found,
    };
    assert_eq!(missing_memory.name(), "CargoMutantsToolingError");
    assert!(missing_memory.message().contains("got no value."));
    for words in [
        vec![String::from("run"), String::from("extra")],
        vec![
            String::from("run"),
            String::from("--bogus"),
            String::from("value"),
        ],
        vec![String::from("other")],
        Vec::<String>::new(),
    ] {
        let usage_error: ConcurrentImageError =
            match parse_concurrent_image_invocation(words.as_slice(), &BTreeMap::new()) {
                Ok(_) => panic!("usage error expected for {words:?}"),
                Err(found) => found,
            };
        assert_eq!(usage_error.name(), "NativeVerificationError");
        assert_eq!(usage_error.message(), USAGE_MESSAGE);
    }
    let cli = ConcurrentImageCli::try_parse_from([
        "e2e-native-container.ts",
        "image",
        "--memory",
        "4g",
        "--cpus",
        "3.5",
    ])
    .expect("clap parses image options");
    match cli.command {
        ConcurrentImageClapCommand::Image(options) => {
            assert_eq!(options.memory, vec![String::from("4g")]);
            assert_eq!(options.cpus, vec![String::from("3.5")]);
            assert!(options.extra.is_empty());
        }
        _ => panic!("clap selected image"),
    }
}
