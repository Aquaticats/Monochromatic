//! What:
//! `secret run`.
//! Why:
//! It is for programs that pay no attention to the service,
//! that bring their own list of certificates,
//! or that need the real value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function runAProgram(program: string, args: string[]): Promise<number>
//! ```

/// What:
/// Text of the system.
/// Why:
/// What was typed is passed on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Parts of the standard library that exist only on Unix-like systems.
/// Why:
/// The program tells its sockets through a connection,
/// and it is prepared right before it begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use std::os::unix::{
    net::UnixStream,
    process::CommandExt,
};

/// What:
/// The types for paths.
/// Why:
/// The rules name programs by their full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Another program.
/// Why:
/// It is the one that was typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
};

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
/// A folder for files that are needed only for a moment.
/// Why:
/// It belongs to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aPlaceForAMoment } from './a_place_for_a_moment.ts';
/// ```
use crate::doing_what_is_asked::a_place_for_a_moment::a_place_for_a_moment;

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
/// Parts of `secret shell`.
/// Why:
/// The settings for certificates and the form of variables are the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asPairs, certificateFiles } from './starting_a_shell.ts';
/// ```
use crate::doing_what_is_asked::starting_a_shell::{
    as_pairs,
    certificate_files,
    this_folder,
};

/// What:
/// Patterns for sites.
/// Why:
/// A program with a real value is held to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Pattern } from '../reading_the_rules/patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::{
    Kind,
    Pattern,
};

/// What:
/// What can be asked and answered.
/// Why:
/// The answer decides how the program is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// The parts for starting programs.
/// Why:
/// This file puts them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lead /* ... */ } from '../starting_programs/index.ts';
/// ```
use crate::starting_programs::{
    a_network_of_its_own::{
        Doors,
        SettingsFiles,
        move_into_a_new_network,
        take_doors,
    },
    finding_a_program::find_program,
    leading_connections::{
        LeadTo,
        lead,
    },
    running_to_the_end::run_to_the_end,
    settings_for_programs::{
        EVERY_GO_BETWEEN,
        loads_code,
        to_trust_the_service,
    },
};

/// What:
/// A program that was found and what the service says about it.
/// Why:
/// The question has to be asked before the special group is given up,
/// and everything else comes afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asked = { typed: string; path: string; answer: Answer };
/// ```
#[derive(Debug)]
pub struct Asked {
    /// How the person wrote it.
    typed: OsString,
    /// Its file.
    path: PathBuf,
    /// What it gets.
    answer: Answer,
}

/// What:
/// Finds the program and asks what it gets.
/// Why:
/// No other program is started here,
/// because this one still has its special group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askAboutAProgram(typed: string): Promise<Asked>
/// ```
pub fn ask_about_a_program(typed: &OsString) -> Result<Asked, String> {
    let folders: OsString = std::env::var_os("PATH").unwrap_or_default();
    let path: PathBuf = match find_program(typed, &folders) {
        Ok(path) => path,
        Err(problem) => return Err(format!("{} was not found: {problem}", typed.display())),
    };
    let Some(as_text) = path.to_str() else {
        return Err(format!(
            "{} has bytes in its path that are no text, so no rule can name it",
            path.display()
        ));
    };
    let answer: Answer = ask_the_service(&Question::ForAProgram {
        path: as_text.to_owned(),
        folder: this_folder()?,
    })?;
    return Ok(Asked {
        typed: typed.clone(),
        path,
        answer,
    });
}

/// What:
/// Starts the program in the way that the rules ask for,
/// and gives back its exit code.
/// Why:
/// A program that no rule names keeps its stand-ins,
/// and all of its connections are led to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runAProgram(asked: Asked, args: string[]): Promise<number>
/// ```
pub fn run_a_program(
    asked: Asked,
    arguments: &[OsString],
) -> Result<i32, String> {
    let mut command: Command = Command::new(&asked.path);
    // Some programs look at the name they were started with.
    command.arg0(&asked.typed).args(arguments).env_clear();
    let of_the_person: Variables = variables_of_the_person()?;
    match asked.answer {
        Answer::RealValuesWithoutLimits {
            variables,
        } => {
            command
                .envs(without_loading(of_the_person))
                .envs(as_pairs(variables));
            let problem: std::io::Error = command.exec();
            return Err(format!(
                "{} cannot be started: {problem}",
                asked.path.display()
            ));
        }
        Answer::RealValuesWithLimits {
            variables,
            only_to,
        } => {
            command
                .envs(without_a_go_between(without_loading(of_the_person)))
                .envs(as_pairs(variables));
            let sites: Vec<Pattern> = read_sites(&only_to)?;
            return start_and_lead(command, &asked.path, LeadTo::OnlyTo(sites));
        }
        Answer::Nothing {
            go_between,
            for_http3,
        } => {
            let stand_ins: Answer = ask_the_service(&Question::ForThisShell {
                process: None,
                folder: this_folder()?,
            })?;
            let Answer::Shell {
                variables,
                ..
            } = stand_ins
            else {
                return Err(unexpected(&stand_ins));
            };
            command
                .envs(without_a_go_between(of_the_person))
                .envs(as_pairs(to_trust_the_service(&certificate_files())))
                .envs(as_pairs(variables));
            return start_and_lead(
                command,
                &asked.path,
                LeadTo::TheService {
                    go_between,
                    for_http3,
                },
            );
        }
        other => return Err(unexpected(&other)),
    }
}

/// What:
/// Reads the patterns that the service sent.
/// Why:
/// It checked them before,
/// so a failure here means that the two have different versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSites = (written: string[]) => written.map(one => Pattern.read(one));
/// ```
fn read_sites(written: &[String]) -> Result<Vec<Pattern>, String> {
    let mut sites: Vec<Pattern> = Vec::new();
    for one in written {
        match Pattern::read(one, Kind::Site, "") {
            Ok(site) => sites.push(site),
            Err(problem) => return Err(format!("the site {one} was not understood: {problem}")),
        }
    }
    return Ok(sites);
}

/// What:
/// The variables without those that could make a program load other code.
/// Why:
/// The program is about to get a real value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutLoading = (variables: Variables) => variables.filter(([name]) => !loadsCode(name));
/// ```
fn without_loading(variables: Variables) -> Variables {
    let mut kept: Variables = Vec::new();
    for (name, value) in variables {
        if !loads_code(&name.to_string_lossy()) {
            kept.push((name, value));
        }
    }
    return kept;
}

/// What:
/// The variables without those that name a go-between.
/// Why:
/// None can be reached from the network of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutAGoBetween = (variables: Variables) => variables.filter(([name]) => !EVERY_GO_BETWEEN.includes(name));
/// ```
fn without_a_go_between(variables: Variables) -> Variables {
    let mut kept: Variables = Vec::new();
    for (name, value) in variables {
        if !EVERY_GO_BETWEEN.contains(&name.to_string_lossy().as_ref()) {
            kept.push((name, value));
        }
    }
    return kept;
}

/// What:
/// Starts a program in a network of its own and serves that network until the program ends.
/// Why:
/// The network belongs to the program,
/// and only its sockets are used from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function startAndLead(command: Command, path: string, to: LeadTo): Promise<number>
/// ```
fn start_and_lead(
    mut command: Command,
    path: &Path,
    to: LeadTo,
) -> Result<i32, String> {
    let (program, doors) = match start_in_a_network(&mut command) {
        Ok(started) => started,
        Err(problem) => {
            return Err(format!(
                "{} cannot be started in a network of its own: {problem}",
                path.display()
            ));
        }
    };
    let runtime: std::io::Result<tokio::runtime::Runtime> =
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
    let ended: std::io::Result<i32> = match runtime {
        Ok(ready) => ready.block_on(serve_until_the_end(program, doors, to)),
        Err(problem) => Err(problem),
    };
    return match ended {
        Ok(code) => Ok(code),
        Err(problem) => Err(format!(
            "the network of {} failed: {problem}",
            path.display()
        )),
    };
}

/// What:
/// Starts the program and takes its sockets over.
/// Why:
/// The settings files can go away right after that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startInANetwork(command: Command): { program: ChildProcess; doors: Doors }
/// ```
fn start_in_a_network(command: &mut Command) -> std::io::Result<(Child, Doors)> {
    let folder: PathBuf = a_place_for_a_moment().map_err(std::io::Error::other)?;
    let files: SettingsFiles = SettingsFiles::write(&folder)?;
    let (inside, outside) = UnixStream::pair()?;
    let prepare = move || return move_into_a_new_network(&files, &outside);
    // SAFETY: the closure runs in the new process, which has a single thread. All files and texts
    // it needs exist already, and what it calls are system calls and short writes to /proc.
    unsafe {
        command.pre_exec(prepare);
    }
    let program: Child = command.spawn()?;
    let doors: Doors = take_doors(&inside)?;
    return Ok((program, doors));
}

/// What:
/// Serves the network and waits for the program at the same time.
/// Why:
/// The end of the program ends both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serveUntilTheEnd = (program, doors, to) => Promise.race([lead(doors, to), runToTheEnd(program)]);
/// ```
async fn serve_until_the_end(
    program: Child,
    doors: Doors,
    to: LeadTo,
) -> std::io::Result<i32> {
    let serving = tokio::spawn(async move {
        if let Err(problem) = lead(doors, to).await {
            remark(&format!(
                "secret: the program has no way out any more: {problem}"
            ));
        }
    });
    let code: std::io::Result<i32> = run_to_the_end(program).await;
    serving.abort();
    return code;
}
