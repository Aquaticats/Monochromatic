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
    SETTINGS_OF_PODMAN,
    loads_code,
    to_go_through_the_service,
    to_leave_containers_alone,
    to_trust_the_service,
};

/// What:
/// A borrowed text of the system.
/// Why:
/// The value of a variable comes in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every text is a string.
/// ```
use std::ffi::OsStr;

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

/// Podman is told to keep the address out of containers.
/// A file that the person chose stays,
/// and a missing one is never named,
/// because Podman would not start at all then.
#[test]
fn containers_are_left_alone() {
    let file: &str = "/ours.conf";
    for (is_there, named_already, is_named) in [
        (true, None, true),
        (true, Some(""), true),
        (true, Some(file), true),
        (true, Some("/theirs.conf"), false),
        (false, None, false),
        (false, Some(file), false),
    ] {
        let setting = to_leave_containers_alone(file, is_there, named_already.map(OsStr::new));
        assert_eq!(
            setting.map(|one| return (one.name, one.value)),
            is_named.then(|| return (SETTINGS_OF_PODMAN.to_owned(), file.to_owned())),
            "{is_there} {named_already:?}"
        );
    }
}

/// Everything that leads to the service can be taken away again.
#[test]
fn every_way_to_the_service_is_known() {
    for one in to_go_through_the_service("127.0.0.1:1") {
        assert!(EVERY_GO_BETWEEN.contains(&one.name.as_str()), "{one:?}");
    }
}
