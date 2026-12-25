//! What:
//! Which variables programs get and lose.
//! Why:
//! A variable that loads code would give a real value away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settings for programs', () => {});
//! ```

/// What:
/// The functions under test.
/// Why:
/// Each test looks at the names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadsCode /* ... */ } from './settings_for_programs.ts';
/// ```
use super::{
    CertificateFiles,
    EVERY_GO_BETWEEN,
    loads_code,
    to_go_through_the_service,
    to_trust_the_service,
};

/// Variables that load code are recognised,
/// and ordinary settings are not.
#[test]
fn variables_that_load_code() {
    for name in [
        "LD_PRELOAD",
        "LD_AUDIT",
        "PYTHONPATH",
        "PYTHONSTARTUP",
        "NODE_OPTIONS",
        "BASH_ENV",
        "PERL5LIB",
        "RUBYOPT",
    ] {
        assert!(loads_code(name), "{name}");
    }
    for name in [
        "PATH",
        "HOME",
        "LANG",
        "PGHOST",
        "SSH_AUTH_SOCK",
        "OLD_PATH",
        "MY_PYTHON",
        "TERM",
    ] {
        assert!(!loads_code(name), "{name}");
    }
}

/// A program that adds one certificate gets only ours,
/// and one that replaces its list gets all of them.
#[test]
fn each_program_gets_the_right_file() {
    let files = CertificateFiles {
        ours: String::from("/ours"),
        all_and_ours: String::from("/all"),
    };
    for one in to_trust_the_service(&files) {
        let expected: &str = if one.name == "NODE_EXTRA_CA_CERTS" {
            "/ours"
        } else {
            "/all"
        };
        assert_eq!(one.value, expected, "{one:?}");
    }
}

/// Everything that leads to the service can be taken away again.
#[test]
fn every_way_to_the_service_is_known() {
    for one in to_go_through_the_service("127.0.0.1:1") {
        assert!(EVERY_GO_BETWEEN.contains(&one.name.as_str()), "{one:?}");
    }
}
