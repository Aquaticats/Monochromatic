//! What:
//!  The programs and transport settings one request or wake carries,
//!  every name and value checked,
//!  read from the socket,
//!  and the value that checking builds:
//!  the five variables a push's children find their programs through,
//!  the three that name a transport,
//!  the two marks a refusal reads,
//!  and the list those children take their environment from.
//! Why:
//!   These values become the environment of a child a push starts,
//!  so a name this release never carries and a value a line cannot hold whole are refused rather than passed on.
//!  A push must not fail where the same push typed in the same shell would succeed,
//!  and the shell that asked for the push is the only place its list exists:
//!  the service takes the environment the user manager started it with,
//!  and the person committing can see neither that list nor a way to change it.
//!  On 2026-11-12 the manager's `PATH` held no folder `git-lfs` is installed in while the shell that committed had one,
//!  so two runs' commits landed and their pushes were refused for a program their own shell could start.
//!  Nothing of the value is written:
//!  `GIT_SSH`,
//!  `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` are whole command lines that can hold a password,
//!  a record of them outlives the command that made it,
//!  and every program of the account can read it.
//!  The owner's decision of 2026-11-12T11:58:45-05:00 is "Memory only",
//!  so a value lives in the memory of the process that runs the push,
//!  which is `push_record_waiting_for_its_programs`'s list,
//!  and a service that restarted has none of it.
//! It sits beside `service_protocol_decode_lines_to_messages.rs`,
//!  which reads every other field of those messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const programs = programsOf(value.programs); // PushPrograms, or a refusal
//! ```

/// Reads the request's JSON object and its field values.
use serde_json::Value;
/// Operating-system strings that hold environment names and values as bytes.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
///  The variables a push's children find their programs through,
///  by the names Git and `git-lfs` read them.
/// Why:
///  `PATH` is where `git-lfs`,
/// a credential helper and `ssh` are found;
/// `GIT_SSH`,
/// `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` name those programs outright,
/// and `GIT_EXEC_PATH` is where Git looks for `git-upload-pack` and its other subcommands.
/// A login prompt is not carried:
/// the service's pushes carry the never-prompt pair by the owner's decision
/// (`doc/troubleshooting/git-askpass-dialog-despite-terminal-prompt-off.md`),
/// so `GIT_ASKPASS` and `SSH_ASKPASS` would be overwritten anyway and are left out rather than pretending to travel.
pub const CARRIED: &[&str] = &[
    "PATH",
    "GIT_EXEC_PATH",
    "GIT_SSH",
    "GIT_SSH_COMMAND",
    "GIT_PROXY_COMMAND",
];

/// What:
///  The carried variables that name the transport a push speaks through.
/// Why:
///  A push whose command set one of these must never run through another after a service restart:
/// the person chose the way out of their network,
/// the service's own environment may name none at all,
/// and a credential that lets the push out may be gone with the command that had it.
/// `PATH` and `GIT_EXEC_PATH` are not here on purpose:
/// they say where programs are found,
/// never which program or which host,
/// and a push whose list is gone searches the service's own and says so in its refusal
/// (`lfs_pre_push::ProgramSearch`).
pub const TRANSPORT: &[&str] = &["GIT_SSH", "GIT_SSH_COMMAND", "GIT_PROXY_COMMAND"];

/// What:
///  The variable a service's push carries so its refusals can say the list came from the command that asked for it.
/// Why:
///   The values are the environment's,
/// and nothing in an environment says where a value came from,
/// so the push marks the list it was handed.
/// A push without the mark searched the service's own environment,
/// which the manager fixed.
pub const FROM_THE_REQUEST: &str = "MONOCHROMATIC_PUSH_PROGRAMS_OF_THE_REQUEST";

/// What:
///  The variable a service's push carries when no list came with the request it belongs to,
///  so its refusals can say the list is the service's own.
/// Why:
///   A service that restarted has none of the settings of the command that asked for the push,
/// and the refusal must not let the person believe their own shell was searched.
pub const FROM_THE_SERVICE: &str = "MONOCHROMATIC_PUSH_PROGRAMS_OF_THE_SERVICE";

/// What:
///  The program search list and the transport settings of the command that asked for a push.
/// Why:
///   They travel together because they come from one place and are needed at one moment:
/// the four names Git reads to find a program,
/// the `PATH` it finds one through,
/// and whether the transport itself was chosen by that command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushPrograms = { variables: [string, string][]; transport: boolean };
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct PushPrograms {
    /// The variables that command set,
    /// in [`CARRIED`] order,
    /// as text.
    /// A value that is not text is left out:
    /// it cannot be carried without inventing bytes,
    /// and a lossy value could name a folder no shell searched.
    pub variables: Vec<(String, String)>,
    /// The names that command held a value for that is not text,
    /// in [`CARRIED`] order.
    /// Why:
    ///  A name the command set and a name the command left unset are not the same thing:
    /// the first keeps the service's own value available to the push,
    /// because the only other list is none at all,
    /// and the second must have none,
    /// because the manager's value is not the command's;
    /// without this list a value that cannot travel reads as a name the command cleared
    /// (`service_work_push_environment`).
    /// The names are carried,
    /// never the values:
    /// a value that is not text is no more writable in a line than a password is.
    pub not_text: Vec<String>,
    /// Whether that command set one of [`TRANSPORT`],
    /// read from the environment before a value that is not text is left out,
    /// so a transport this release cannot spell still stops a push whose settings are gone.
    pub transport: bool,
}

/// What:
///  The names this list carries and the flag alone,
///  never a value.
/// Why:
///   One of the values can be a whole command line with a password in it,
/// and a panic,
/// an assertion or a debug print would otherwise write it wherever that output goes;
/// the names say which variables travel,
/// which is all a reader needs to recognize a list (`service_review_key.rs` redacts its credential the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const debug = (programs) => `PushPrograms { variables: [${programs.variables.map(([name]) => `"${name}"`).join(', ')}], notText: [${programs.notText.join(', ')}], transport: ${programs.transport} }`;
/// ```
impl std::fmt::Debug for PushPrograms {
    /// Writes the names,
    /// and a placeholder for each value.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let mut names: Vec<&str> = Vec::with_capacity(self.variables.len());
        for (name, _value) in &self.variables {
            names.push(name.as_str());
        }
        return write!(
            formatter,
            "PushPrograms {{ variables: {names:?}, not_text: {:?}, transport: {} }}",
            self.not_text, self.transport
        );
    }
}

/// What:
///  The programs of the environment this process was given.
/// Why:
///   A wrapper command is the person's shell:
/// its environment is the list the same push typed there would search,
/// and it is the only process that knows what that list resolves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programsOfThisProcess = () => programsOf(process.env);
/// ```
pub fn of_this_process() -> PushPrograms {
    return of(std::env::vars_os()
        .collect::<Vec<(OsString, OsString)>>()
        .as_slice());
}

/// What:
///  The programs of `environment`,
///  in the order [`CARRIED`] names them.
/// Why:
///   A name that is set more than once keeps its last value,
/// as it does for Git's own configuration,
/// and a name or value that is not text is left out,
/// so every value here can be written in a protocol line and read back whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CARRIED.flatMap((name) => { const value = lastOf(env, name); return value === undefined || !isText(value) ? [] : [[name, value]]; })
/// ```
pub fn of(environment: &[(OsString, OsString)]) -> PushPrograms {
    let mut variables: Vec<(String, String)> = Vec::new();
    let mut not_text: Vec<String> = Vec::new();
    for &name in CARRIED {
        let mut value: Option<&OsString> = None;
        for (held, held_value) in environment.iter().rev() {
            if held == OsStr::new(name) {
                value = Some(held_value);
                break;
            }
        }
        let Some(held_value) = value else {
            continue;
        };
        let Some(plain_value) = held_value.to_str() else {
            // The command named this variable and its value cannot be written in a line, which the push has to know apart
            //  from a name the command left unset.
            not_text.push(String::from(name));
            continue;
        };
        variables.push((String::from(name), String::from(plain_value)));
    }
    let mut transport: bool = false;
    for &name in TRANSPORT {
        transport = transport || last_value(environment, name).is_some();
    }
    return PushPrograms {
        variables,
        not_text,
        transport,
    };
}

/// What:
///  The last value `environment` gives `name`.
/// Why:
///   A name that is set twice keeps its last value,
/// and the transport question is asked of the environment itself rather than of the text-only list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastValue = (env, name) => env.findLast(([held]) => held === name)?.[1];
/// ```
fn last_value(
    environment: &[(OsString, OsString)],
    name: &str,
) -> Option<OsString> {
    for (held, value) in environment.iter().rev() {
        if held == OsStr::new(name) {
            return Some(value.clone());
        }
    }
    return None;
}

/// The queries that test a carried list and build a child's environment from it.
impl PushPrograms {
    /// What:
    ///  Whether this list names `name`,
    ///  which a push's environment is built from.
    /// Why:
    ///   The base's own bookkeeping asks which of the five names travelled,
    /// so a push never carries a value from two sources.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const has = (name) => this.variables.some(([held]) => held === name);
    /// ```
    pub fn holds(
        &self,
        name: &str,
    ) -> bool {
        for (held, _value) in &self.variables {
            if held == name {
                return true;
            }
        }
        return false;
    }

    /// What:
    ///  The pairs a child's environment takes.
    /// Why:
    ///   The overlay is built from this list,
    /// and the order the variables travel in is the order [`CARRIED`] names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.variables.map(([name, value]) => [name, value]);
    /// ```
    pub fn as_pairs(&self) -> Vec<(OsString, OsString)> {
        let mut pairs: Vec<(OsString, OsString)> = Vec::with_capacity(self.variables.len());
        for (name, value) in &self.variables {
            pairs.push((OsString::from(name), OsString::from(value)));
        }
        return pairs;
    }
}

/// What:
///  The programs and transport settings one request carries,
///  every name and value checked.
/// Why:
///   The line is a socket's:
/// a name this release would never carry is refused rather than put into a child's environment,
/// and so is a value that is not text or holds a NUL.
/// The flag reaches no file:
/// it says only that the command chose a transport.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programsOf = (entry) => ({ transport: entry.transport === true, notText: (entry.not_text ?? []).map(checkName), variables: entry.variables.map(([name, value]) => { if (!CARRIED.includes(name)) throw ...; return [name, value]; }) });
/// ```
pub fn programs_of(entry: &Value) -> Result<PushPrograms, String> {
    let mut variables: Vec<(String, String)> = Vec::new();
    for item in entry
        .get("variables")
        .and_then(Value::as_array)
        .ok_or("the programs carry no list of variables")?
    {
        let pair: &Vec<Value> = match item.as_array() {
            Some(pair) if pair.len() == 2 => pair,
            _ => return Err(String::from("a carried variable is not a name and a value")),
        };
        let (Some(name), Some(value)) = (pair[0].as_str(), pair[1].as_str()) else {
            return Err(String::from("a carried variable is not text"));
        };
        if !CARRIED.contains(&name) {
            return Err(format!(
                "a carried variable this release never carries: {name}"
            ));
        }
        if value.contains('\0') {
            return Err(String::from("a carried variable holds a NUL"));
        }
        variables.push((String::from(name), String::from(value)));
    }
    // The names whose value could not travel, which a request that predates them leaves out entirely.
    let mut not_text: Vec<String> = Vec::new();
    if let Some(field) = entry.get("not_text") {
        // A field that is there and is not a list is a line this release cannot read, not an older request.
        let names: &Vec<Value> = field
            .as_array()
            .ok_or("the names whose value could not travel are not a list")?;
        for item in names {
            let name: &str = item
                .as_str()
                .ok_or("a name whose value could not travel is not text")?;
            if !CARRIED.contains(&name) {
                return Err(format!(
                    "a variable this release never carries was named as one whose value could not travel: {name}"
                ));
            }
            not_text.push(String::from(name));
        }
    }
    let transport: bool = entry
        .get("transport")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    return Ok(PushPrograms {
        variables,
        not_text,
        transport,
    });
}

/// The controls of the value are in the sidecar.
#[cfg(test)]
#[path = "service_protocol_programs_of_a_request_tests.rs"]
mod tests;
