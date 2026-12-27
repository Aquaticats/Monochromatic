//! What:
//! The variables that lead programs to the service and make them trust it.
//! Why:
//! Every program has its own way of being told.
//! None of these change anything outside of the shell they are set in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settings = { HTTPS_PROXY: '...', NODE_EXTRA_CA_CERTS: '...' /* ... */ };
//! ```

/// What:
/// A borrowed text of the system.
/// Its siblings are `&str`,
/// which is always readable text,
/// and `OsString`,
/// which owns what it holds.
/// Why:
/// The value of a variable can be a path that is no readable text,
/// and it is only compared here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every text is a string.
/// ```
use std::ffi::OsStr;

/// What:
/// One variable for a program.
/// Why:
/// The service gives them out in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::Variable;

/// What:
/// The two files with certificates.
/// Why:
/// Some programs add one certificate to those they know,
/// and others replace their whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CertificateFiles = { ours: string; allAndOurs: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateFiles {
    /// The path of a file with only the authority of the service.
    pub ours: String,
    /// The path of a file with that one and all others that this computer trusts.
    pub all_and_ours: String,
}

/// What:
/// Variables that name the go-between for secure connections.
/// Why:
/// Some programs read only the small letters and some only the capitals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GO_BETWEEN = ['HTTPS_PROXY', 'https_proxy'];
/// ```
const GO_BETWEEN: [&str; 2] = ["HTTPS_PROXY", "https_proxy"];

/// What:
/// Variables that replace a program's whole list of certificates.
/// Why:
/// They are for programs built on OpenSSL and Go,
/// curl,
/// Python with `requests`,
/// Git,
/// the tool for Amazon and Cargo,
/// in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHOLE_LIST = ['SSL_CERT_FILE', 'CURL_CA_BUNDLE' /* ... */];
/// ```
const WHOLE_LIST: [&str; 6] = [
    "SSL_CERT_FILE",
    "CURL_CA_BUNDLE",
    "REQUESTS_CA_BUNDLE",
    "GIT_SSL_CAINFO",
    "AWS_CA_BUNDLE",
    "CARGO_HTTP_CAINFO",
];

/// What:
/// The variable that adds one certificate to those of Node.js.
/// Why:
/// Node.js brings its own list,
/// and this leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_MORE = 'NODE_EXTRA_CA_CERTS';
/// ```
const ONE_MORE: &str = "NODE_EXTRA_CA_CERTS";

/// What:
/// The variable that makes Node.js read the ones for a go-between.
/// Why:
/// It does not do that by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_LISTENS = 'NODE_USE_ENV_PROXY';
/// ```
const NODE_LISTENS: &str = "NODE_USE_ENV_PROXY";

/// What:
/// All variables that lead to a go-between.
/// Why:
/// Where every connection is led to the service anyway,
/// or where only certain sites can be reached,
/// a go-between cannot be reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVERY_GO_BETWEEN = ['HTTPS_PROXY', 'https_proxy', 'HTTP_PROXY' /* ... */];
/// ```
pub const EVERY_GO_BETWEEN: [&str; 7] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    NODE_LISTENS,
];

/// What:
/// Starts of variables that make a program load other code.
/// Why:
/// With one of these,
/// anyone could put code into a program that gets a real value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADING_STARTS = ['LD_', 'PYTHON' /* ... */];
/// ```
const LOADING_STARTS: [&str; 5] = ["LD_", "PYTHON", "PERL5", "RUBY", "GLIBC_"];

/// What:
/// Whole names of such variables.
/// Why:
/// These are for shells,
/// Node.js,
/// Java,
/// .NET,
/// Lua and Git,
/// and for how Linux converts between alphabets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADING = ['BASH_ENV', 'ENV', 'NODE_OPTIONS' /* ... */];
/// ```
const LOADING: [&str; 13] = [
    "BASH_ENV",
    "ENV",
    "NODE_OPTIONS",
    "NODE_PATH",
    "JAVA_TOOL_OPTIONS",
    "_JAVA_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "CLASSPATH",
    "DOTNET_STARTUP_HOOKS",
    "LUA_INIT",
    "LUA_PATH",
    "GIT_EXEC_PATH",
    "GCONV_PATH",
];

/// What:
/// The variables for programs that are to trust the service.
/// Why:
/// They are needed wherever the service opens a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toTrustTheService(files: CertificateFiles): Variable[]
/// ```
pub fn to_trust_the_service(files: &CertificateFiles) -> Vec<Variable> {
    let mut settings: Vec<Variable> = vec![variable(ONE_MORE, &files.ours)];
    for name in WHOLE_LIST {
        settings.push(variable(name, &files.all_and_ours));
    }
    return settings;
}

/// What:
/// The variables for programs that are to go through the service.
/// Why:
/// A `secret shell` sets them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toGoThroughTheService(goBetween: string): Variable[]
/// ```
pub fn to_go_through_the_service(go_between: &str) -> Vec<Variable> {
    let mut settings: Vec<Variable> = vec![variable(NODE_LISTENS, "1")];
    for name in GO_BETWEEN {
        settings.push(variable(name, &format!("http://{go_between}")));
    }
    return settings;
}

/// What:
/// The variable that names settings to Podman,
/// which count more than all others.
/// Why:
/// Podman copies the address of a go-between into every container.
/// The address of the service leads to the container itself there,
/// and no setting for a go-between can say that it is only for this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS_OF_PODMAN = 'CONTAINERS_CONF_OVERRIDE';
/// ```
pub const SETTINGS_OF_PODMAN: &str = "CONTAINERS_CONF_OVERRIDE";

/// What:
/// The variable that keeps the address of the service out of containers.
/// `file` is the one from the installation,
/// `is_there` says whether it exists,
/// and `named_already` is what the terminal names now.
/// `None` means that the variable stays as it is.
/// Why:
/// Podman refuses to start when the file is missing.
/// It reads only one such file,
/// so one that the person chose stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toLeaveContainersAlone(options: { file: string; isThere: boolean; namedAlready?: string }): Variable | undefined
/// ```
pub fn to_leave_containers_alone(
    file: &str,
    is_there: bool,
    named_already: Option<&OsStr>,
) -> Option<Variable> {
    let is_theirs: bool = match named_already {
        Some(named) => !named.is_empty() && named != file,
        None => false,
    };
    if is_theirs || !is_there {
        return None;
    }
    return Some(variable(SETTINGS_OF_PODMAN, file));
}

/// What:
/// Whether a variable could make a program load other code.
/// Why:
/// It is taken away from a program that gets a real value.
/// Its other settings stay,
/// because it would not work as usual without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadsCode(name: string): boolean
/// ```
pub fn loads_code(name: &str) -> bool {
    for start in LOADING_STARTS {
        if name.starts_with(start) {
            return true;
        }
    }
    return LOADING.contains(&name);
}

/// What:
/// Makes a variable.
/// Why:
/// It keeps the lists short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variable = (name: string, value: string): Variable => ({ name, value });
/// ```
fn variable(
    name: &str,
    value: &str,
) -> Variable {
    return Variable {
        name: name.to_owned(),
        value: value.to_owned(),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settings_for_programs.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settings_for_programs_tests.rs"]
mod tests;
