//! What:
//! `secret shell`.
//! Why:
//! Programs in this shell get stand-ins and go through the service.
//! Other shells stay as they are.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! execFileSync(process.env.SHELL, { env: { ...process.env, ...standIns, ...settings }, stdio: 'inherit' });
//! ```

/// What:
/// Text of the system.
/// Why:
/// Variables come in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// Turning this program into another one.
/// Why:
/// The shell keeps the number of this process,
/// and the stand-ins are made for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js can only start a second program.
/// ```
use std::os::unix::process::CommandExt;

/// What:
/// Another program.
/// Why:
/// It is the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// The type for a path that belongs to this program.
/// Why:
/// The present folder is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The number of the person this program runs for.
/// Why:
/// The certificates of each person are in files of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Asking the service.
/// Why:
/// It says what a program gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheService, unexpected } from './asking_the_service.ts';
/// ```
use crate::doing_what_is_asked::asking_the_service::{
    ask_the_service,
    unexpected,
};

/// What:
/// The variables of the person and giving up the group.
/// Why:
/// What is started from here gets the first and not the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Variables, variablesOfThePerson } from './giving_up_the_group.ts';
/// ```
use crate::doing_what_is_asked::giving_up_the_group::{
    Variables,
    variables_of_the_person,
};

/// What:
/// A person and the files of theirs.
/// Why:
/// The shell and the certificates are found through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    where_everything_is::{
        all_certificates_of,
        certificate_of,
    },
};

/// What:
/// What can be asked and answered.
/// Why:
/// This asks for the stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
    Variable,
};

/// What:
/// The variables that lead programs to the service.
/// Why:
/// They are set only for this shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CertificateFiles, toGoThroughTheService, toTrustTheService } from '../starting_programs/settings_for_programs.ts';
/// ```
use crate::starting_programs::settings_for_programs::{
    CertificateFiles,
    to_go_through_the_service,
    to_trust_the_service,
};

/// What:
/// A variable that says that this is such a shell.
/// Why:
/// A person can show it in their prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARK = 'SECRET_SHELL';
/// ```
pub const MARK: &str = "SECRET_SHELL";

/// What:
/// The variable that tells SSH programs where to ask.
/// Why:
/// It is an old agreement among them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SSH_ASKS_AT = 'SSH_AUTH_SOCK';
/// ```
const SSH_ASKS_AT: &str = "SSH_AUTH_SOCK";

/// What:
/// Starts the shell of the person.
/// It returns only when that failed.
/// Why:
/// The shell is told before it starts which secrets it has,
/// because nothing else about it looks different.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAShell(): never
/// ```
pub fn start_a_shell() -> Result<i32, String> {
    let answer: Answer = ask_the_service(&Question::ForThisShell {
        process: None,
        folder: this_folder()?,
    })?;
    let Answer::Shell {
        variables,
        for_ssh,
        go_between,
        ..
    } = answer
    else {
        return Err(unexpected(&answer));
    };
    let of_the_person: Variables = variables_of_the_person()?;
    if let Some(own) = value_of(&of_the_person, "HTTPS_PROXY")
        && value_of(&of_the_person, MARK).is_none()
        && !own.is_empty()
    {
        remark(&format!(
            "secret: your own setting HTTPS_PROXY={} does not count in this shell",
            own.display()
        ));
    }
    if for_ssh.is_some() {
        remark("SSH programs in this shell sign in with your keys in secret.");
    }
    let settings: Vec<Variable> = settings_of_a_shell(&go_between, for_ssh);
    let shell: OsString = shell_of_the_person(&of_the_person)?;
    remark(&what_this_shell_has(&variables));
    let problem: std::io::Error = Command::new(&shell)
        .env_clear()
        .envs(of_the_person)
        .envs(as_pairs(settings))
        .envs(as_pairs(variables))
        .exec();
    return Err(format!("{} cannot be started: {problem}", shell.display()));
}

/// What:
/// The variables that a shell needs beside its stand-ins,
/// with the mark that says what it is.
/// Why:
/// A terminal that gets stand-ins by itself needs the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsOfAShell(goBetween: string, forSsh?: string): Variable[]
/// ```
pub fn settings_of_a_shell(
    go_between: &str,
    for_ssh: Option<String>,
) -> Vec<Variable> {
    let mut settings: Vec<Variable> = to_trust_the_service(&certificate_files());
    settings.extend(to_go_through_the_service(go_between));
    if let Some(place) = for_ssh {
        settings.push(Variable {
            name: SSH_ASKS_AT.to_owned(),
            value: place,
        });
    }
    settings.push(Variable {
        name: MARK.to_owned(),
        value: String::from("1"),
    });
    return settings;
}

/// What:
/// The folder that this command was started in.
/// Why:
/// A folder can have a second name through a link.
/// The shell knows the name that the person typed,
/// and rules are written with that one.
/// It counts only while it leads to the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisFolder = () => realpathSync(process.env.PWD) === process.cwd() ? process.env.PWD : process.cwd();
/// ```
pub fn this_folder() -> Result<String, String> {
    let real: PathBuf = match std::env::current_dir() {
        Ok(folder) => folder,
        Err(problem) => return Err(format!("the present folder cannot be found: {problem}")),
    };
    if let Ok(typed) = std::env::var("PWD")
        && let Ok(leads_to) = std::fs::canonicalize(&typed)
        && leads_to == real
    {
        return Ok(typed);
    }
    return Ok(real.to_string_lossy().into_owned());
}

/// What:
/// The files with certificates for this person.
/// Why:
/// `secret run` needs them as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function certificateFiles(): CertificateFiles
/// ```
pub fn certificate_files() -> CertificateFiles {
    let person: u32 = getuid().as_raw();
    return CertificateFiles {
        ours: certificate_of(person).display().to_string(),
        all_and_ours: all_certificates_of(person).display().to_string(),
    };
}

/// What:
/// Variables in the form in which a program gets them.
/// Why:
/// The service and the system use different forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asPairs = (variables: Variable[]) => variables.map(({ name, value }) => [name, value]);
/// ```
pub fn as_pairs(variables: Vec<Variable>) -> Vec<(OsString, OsString)> {
    let mut pairs: Vec<(OsString, OsString)> = Vec::new();
    for variable in variables {
        pairs.push((
            OsString::from(variable.name),
            OsString::from(variable.value),
        ));
    }
    return pairs;
}

/// What:
/// The value of one variable.
/// Why:
/// There are few of them,
/// so looking through the list is fast enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueOf = (variables: Variables, name: string) => new Map(variables).get(name);
/// ```
pub fn value_of<'a>(
    variables: &'a Variables,
    name: &str,
) -> Option<&'a OsStr> {
    for (own_name, value) in variables {
        if own_name == name {
            return Some(value);
        }
    }
    return None;
}

/// What:
/// The shell that the person uses.
/// Why:
/// The variable counts first,
/// because some change it without changing it for the whole computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellOfThePerson = () => process.env.SHELL ?? userInfo().shell;
/// ```
fn shell_of_the_person(variables: &Variables) -> Result<OsString, String> {
    if let Some(shell) = value_of(variables, "SHELL")
        && !shell.is_empty()
    {
        return Ok(shell.to_owned());
    }
    return Ok(Person::with_number(getuid().as_raw())?
        .shell
        .into_os_string());
}

/// What:
/// One line about the shell.
/// Why:
/// It names the variables,
/// and a shell without any says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatThisShellHas(variables: Variable[]): string
/// ```
fn what_this_shell_has(variables: &[Variable]) -> String {
    if variables.is_empty() {
        return String::from(
            "No rule gives this shell a stand-in. To write one, type: secret rules",
        );
    }
    let mut names: Vec<&str> = Vec::new();
    for variable in variables {
        names.push(&variable.name);
    }
    return format!(
        "This shell has stand-ins for {}. To leave it, type: exit",
        names.join(", ")
    );
}
