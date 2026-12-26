//! What:
//! Starts everything,
//! and ends when there has been nothing to do for a while.
//! Why:
//! systemd keeps the addresses open and starts the service at the first connection.
//! So it does not matter to a program whether the service was running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function serve(start: Start): Promise<void>
//! ```

/// What:
/// The environment and files.
/// Why:
/// systemd puts the key into a folder and its name into a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::{
    env,
    fs,
};

/// What:
/// The sockets of the standard library.
/// Why:
/// systemd hands them over in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::net::UdpSocket;

/// What:
/// The types for paths.
/// Why:
/// The files are in two different folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A value that several owners share.
/// Why:
/// Everything the service holds is shared by all connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A length of time.
/// Why:
/// The service waits for a certain one without work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The sockets that systemd hands over.
/// `listenfd` is the usual library for that in Rust.
/// Why:
/// It checks that each is of the expected kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `server.listen({ fd: 3 })`.
/// ```
use listenfd::ListenFd;

/// What:
/// Waiting for connections.
/// Why:
/// One listener is for programs and one for the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Server } from 'node:net';
/// ```
use tokio::net::{
    TcpListener,
    UnixListener,
};

/// What:
/// A group of tasks that can be waited for together.
/// Why:
/// Answers that are still on their way are not cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise.allSettled(answering)`.
/// ```
use tokio::task::JoinSet;

/// What:
/// A point in time on the clock of `tokio`.
/// Why:
/// A test can turn that clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use tokio::time::Instant;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The text of the key is read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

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
/// Answering the command.
/// Why:
/// Each question gets a task of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerQuestion, refuse } from './answering_the_command.ts';
/// ```
use crate::being_the_service::answering_the_command::{
    answer_question,
    refuse,
};

/// What:
/// What an answer needs besides the secrets.
/// Why:
/// It is the same for every question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Around } from './who_asks.ts';
/// ```
use crate::being_the_service::who_asks::Around;

/// What:
/// Making certificates.
/// Why:
/// The authority is read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SiteCertificates } from '../certificates_for_sites/the_authority.ts';
/// ```
use crate::certificates_for_sites::the_authority::SiteCertificates;

/// What:
/// The folder with the secrets and the key.
/// Why:
/// The service holds both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::{
    app_passwords::FolderOfAppPasswords,
    master_keys::MasterKeys,
    names_of_master_keys::MasterKeyName,
    one_file_for_each_secret::FolderOfSecrets,
    the_key::TheKey,
};

/// What:
/// Making stand-ins.
/// Why:
/// They are made with the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StandIns } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::StandIns;

/// What:
/// The parts that pass requests on.
/// Why:
/// They run for as long as the service does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Held /* ... */ } from '../passing_requests_on/index.ts';
/// ```
use crate::passing_requests_on::{
    bodies_on_the_way::{
        Problem,
        with_causes,
    },
    how_busy_it_is::Work,
    http3_connections,
    terminals_that_are_open::OpenTerminals,
    the_go_between::answer_connection,
    the_outside::Outside,
    what_the_service_holds::Held,
};

/// What:
/// The folder with the secrets and the names of the files in it.
/// Why:
/// The service refuses any other than the one from the installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::{
    the_folder_of_a_person::{
        ADMINISTRATOR,
        TheFolder,
    },
    where_everything_is::folder_files,
};

/// What:
/// The rules file.
/// Why:
/// It is read again whenever it changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RulesOnDisk } from '../reading_the_rules/rules_on_disk.ts';
/// ```
use crate::reading_the_rules::rules_on_disk::RulesOnDisk;

/// What:
/// Answering SSH programs.
/// Why:
/// They have a place of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerSsh } from '../signing_in_with_ssh/the_agent.ts';
/// ```
use crate::signing_in_with_ssh::the_agent::answer_ssh;

/// What:
/// How long the service stays without any work.
/// An open connection and an open terminal with stand-ins both count as work.
/// Why:
/// It is the time that the server of Bazel waits,
/// which the owner named as the model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIET = 3 * 60 * 60 * 1000;
/// ```
const QUIET: Duration = Duration::from_secs(3 * 60 * 60);

/// What:
/// How long a service that cannot work goes on explaining why.
/// Why:
/// systemd gives up after five starts in ten seconds,
/// and with this there are never that many.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MOMENT = 2000;
/// ```
const A_MOMENT: Duration = Duration::from_secs(2);

/// What:
/// How long to wait after a connection could not be taken.
/// Why:
/// The usual reason is that too many are open.
/// Trying again at once would only use up a processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BREATHER = 100;
/// ```
const BREATHER: Duration = Duration::from_millis(100);

/// What:
/// The names under which systemd hands over the files that only the administrator can read.
/// Why:
/// The installation writes the same names into the settings of systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTHORITY_KEY = 'authority.key', AUTHORITY_CERTIFICATE = 'authority.pem' /* ... */;
/// ```
pub const HANDED_OVER: HandedOver = HandedOver {
    authority_key: "authority.key",
    authority_certificate: "authority.pem",
    number_of_the_folder: "number-of-the-folder",
};

/// What:
/// These names.
/// Why:
/// Each has a name of its own here,
/// so that two cannot be mixed up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HandedOver = { authorityKey: string; authorityCertificate: string; numberOfTheFolder: string };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct HandedOver {
    /// The key of the authority for certificates.
    pub authority_key: &'static str,
    /// The certificate of that authority.
    pub authority_certificate: &'static str,
    /// The number that the folder with the secrets has on its disk.
    pub number_of_the_folder: &'static str,
}

/// What:
/// What the service is told when it starts.
/// Why:
/// The installation writes this into the settings of systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Start = { files: string; home: string; person: number; groupOfTheCommand: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Start {
    /// The folder with the rules and the secrets,
    /// as the service sees it.
    pub files: PathBuf,
    /// The home folder of the person,
    /// which `~/` in the rules stands for.
    pub home: String,
    /// The number of the person.
    pub person: u32,
    /// The group that only the installed command has.
    pub group_of_the_command: u32,
}

/// What:
/// The places where the service can be reached.
/// Why:
/// systemd opened them before the service was started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Doors = { forTheCommand: Server; forPrograms: Server; forHttp3: Socket; forSsh: Server };
/// ```
struct Doors {
    /// For questions.
    for_the_command: UnixListener,
    /// For connections of programs.
    for_programs: TcpListener,
    /// For packets of HTTP/3.
    for_http3: UdpSocket,
    /// For SSH programs.
    for_ssh: UnixListener,
}

/// What:
/// Runs the service until there is nothing to do any more.
/// Why:
/// It returns without a problem then,
/// and systemd starts it again when it is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function serve(start: Start): Promise<void>
/// ```
pub fn serve(start: &Start) -> Result<(), Problem> {
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    return runtime.block_on(serve_until_quiet(start));
}

/// What:
/// Prepares everything and answers until it is quiet.
/// Why:
/// Nothing is answered before everything is ready.
/// Whoever asks early waits a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function serveUntilQuiet(start: Start): Promise<void>
/// ```
async fn serve_until_quiet(start: &Start) -> Result<(), Problem> {
    let doors: Doors = take_doors()?;
    let around: Arc<Around> = Arc::new(Around {
        person: start.person,
        group_of_the_command: start.group_of_the_command,
        go_between: doors.for_programs.local_addr()?.to_string(),
        for_http3: doors.for_http3.local_addr()?.to_string(),
        for_ssh: place_of(&doors.for_ssh)?,
    });
    let held: Arc<Held> = match gather(start) {
        Ok(held) => Arc::new(held),
        Err(problem) => {
            explain_for_a_moment(&doors, &with_causes(problem.as_ref())).await;
            return Err(problem);
        }
    };
    let http3 = http3_connections::listen(Arc::clone(&held), doors.for_http3);
    // What:
    // `select!` waits for several things at once and goes on with the first that ends.
    // Why:
    // Only the quiet is supposed to end.
    // If one of the others does,
    // something is wrong and systemd should start the service anew.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.race([quiet, commands, programs, http3]);
    // ```
    tokio::select! {
        () = held.work.nothing_for(QUIET) => return Ok(()),
        () = take_questions(&held, &around, &doors.for_the_command) => {},
        () = take_connections(&held, &doors.for_programs) => {},
        () = take_ssh_programs(&held, start.person, &doors.for_ssh) => {}
        ended = http3 => ended?,
    }
    return Err(Problem::from("the service stopped answering"));
}

/// What:
/// Tells everyone who asks why the service cannot work,
/// for a moment and not longer,
/// also when they keep asking.
/// Why:
/// If it ended at once,
/// systemd would see that somebody is still waiting and start it again and again.
/// If every question made it stay longer,
/// a person who has repaired something would go on hearing about the old problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function explainForAMoment(doors: Doors, why: string): Promise<void>
/// ```
async fn explain_for_a_moment(
    doors: &Doors,
    why: &str,
) {
    let end: Instant = Instant::now() + A_MOMENT;
    let mut answering: JoinSet<()> = JoinSet::new();
    loop {
        tokio::select! {
            asked = doors.for_the_command.accept() => {
                if let Ok((connection, _)) = asked {
                    answering.spawn(refuse(connection, format!("the service cannot work: {why}")));
                }
            }
            // Taking a connection and letting it go closes it.
            _program = doors.for_programs.accept() => {}
            _ssh = doors.for_ssh.accept() => {}
            () = tokio::time::sleep_until(end) => break,
        }
    }
    // Whoever asked at the last moment still gets the answer.
    if tokio::time::timeout(A_MOMENT, answering.join_all())
        .await
        .is_err()
    {
        remark("somebody began a question and did not finish it");
    }
    let mut packet: [u8; 1] = [0];
    loop {
        if doors.for_http3.recv(&mut packet).is_err() {
            return;
        }
    }
}

/// What:
/// Takes these places over from systemd.
/// Why:
/// Their order is the one in the settings that the installation writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeDoors(): Doors
/// ```
fn take_doors() -> Result<Doors, Problem> {
    let mut handed_over: ListenFd = ListenFd::from_env();
    let command = handed_over.take_unix_listener(0)?;
    let programs = handed_over.take_tcp_listener(1)?;
    let packets = handed_over.take_udp_socket(2)?;
    let ssh = handed_over.take_unix_listener(3)?;
    let (Some(for_the_command), Some(for_programs), Some(for_http3), Some(for_ssh)) =
        (command, programs, packets, ssh)
    else {
        return Err(Problem::from(
            "the service is started by systemd and not by hand; to see how it is doing, type: secret status",
        ));
    };
    for_the_command.set_nonblocking(true)?;
    for_programs.set_nonblocking(true)?;
    for_http3.set_nonblocking(true)?;
    for_ssh.set_nonblocking(true)?;
    return Ok(Doors {
        for_the_command: UnixListener::from_std(for_the_command)?,
        for_programs: TcpListener::from_std(for_programs)?,
        for_http3,
        for_ssh: UnixListener::from_std(for_ssh)?,
    });
}

/// What:
/// Reads the keys and puts together what the service holds.
/// Why:
/// After this,
/// nothing that only the administrator can read is needed any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gather(start: Start): Held
/// ```
fn gather(start: &Start) -> Result<Held, Problem> {
    let Some(folder) = env::var_os("CREDENTIALS_DIRECTORY") else {
        return Err(Problem::from("systemd did not hand over the key"));
    };
    let handed_over: &Path = Path::new(&folder);
    // Nothing in the folder is read before this.
    // systemd has shown it to the service in a place of its own,
    // so it cannot be swapped any more.
    let recorded: Zeroizing<String> = read(&handed_over.join(HANDED_OVER.number_of_the_folder))?;
    if let Err(problem) = TheFolder::open(
        &start.files,
        ADMINISTRATOR,
        Some(recorded.trim().parse::<u64>()?),
    ) {
        // The person knows the folder by the place where it really is.
        let own_place: String = format!("{}/.config/secret", start.home);
        return Err(Problem::from(
            problem
                .to_string()
                .replace(&start.files.display().to_string(), &own_place),
        ));
    }
    let keys: MasterKeys = take_the_master_keys()?;
    let Some(of_this_computer) = keys.of_this_computer() else {
        return Err(Problem::from(
            "none of your master keys can be opened; to see what to do, type: secret doctor",
        ));
    };
    let this_start: Zeroizing<String> = read(Path::new("/proc/sys/kernel/random/boot_id"))?;
    let certificate: Zeroizing<String> =
        read(&handed_over.join(HANDED_OVER.authority_certificate))?;
    let authority_key: Zeroizing<String> = read(&handed_over.join(HANDED_OVER.authority_key))?;
    return Ok(Held {
        rules: RulesOnDisk::new(start.files.join(folder_files::RULES), start.home.clone()),
        stand_ins: StandIns::new(of_this_computer, this_start.trim()),
        secrets: FolderOfSecrets::at(start.files.join(folder_files::SECRETS)),
        app_passwords: FolderOfAppPasswords::at(start.files.join(folder_files::APP_PASSWORDS)),
        keys,
        certificates: SiteCertificates::from_text(&certificate, &authority_key)?,
        outside: Outside::trusting_this_computer()?,
        work: Arc::new(Work::default()),
        terminals: Arc::new(OpenTerminals::default()),
    });
}

/// What:
/// Reads the master keys that were opened for the service,
/// and removes the files.
/// Why:
/// From here on they exist only in the memory of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheMasterKeys(): MasterKeys
/// ```
fn take_the_master_keys() -> Result<MasterKeys, Problem> {
    let mut keys: MasterKeys = MasterKeys::default();
    let Some(folder) = env::var_os("RUNTIME_DIRECTORY") else {
        return Err(Problem::from("systemd did not hand over the master keys"));
    };
    for entry in fs::read_dir(&folder)? {
        let path: std::path::PathBuf = entry?.path();
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        // A file that was not finished has a name that starts with a dot.
        let Ok(name) = MasterKeyName::from_text(&file_name) else {
            continue;
        };
        let text: Zeroizing<String> = read(&path)?;
        fs::remove_file(&path)?;
        keys.add(name, TheKey::from_text(&text)?);
    }
    return Ok(keys);
}

/// What:
/// Reads a file as text,
/// and says which one if that fails.
/// Why:
/// The words of the system leave out the name of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function read(path: string): Promise<string>
/// ```
fn read(path: &Path) -> Result<Zeroizing<String>, Problem> {
    return match fs::read_to_string(path) {
        Ok(text) => Ok(Zeroizing::new(text)),
        Err(cause) => Err(Problem::from(format!(
            "cannot read {}: {cause}",
            path.display()
        ))),
    };
}

/// What:
/// Answers questions of the command,
/// one task for each.
/// Why:
/// It never ends by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.on('connection', connection => answerQuestion(held, around, connection));
/// ```
async fn take_questions(
    held: &Arc<Held>,
    around: &Arc<Around>,
    door: &UnixListener,
) {
    loop {
        match door.accept().await {
            Ok((connection, _)) => {
                tokio::spawn(answer_question(
                    Arc::clone(held),
                    Arc::clone(around),
                    connection,
                ));
            }
            Err(problem) => take_a_breather(&problem).await,
        }
    }
}

/// What:
/// Answers SSH programs,
/// one task for each.
/// Why:
/// It never ends by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.on('connection', connection => answerSsh(held, person, connection));
/// ```
async fn take_ssh_programs(
    held: &Arc<Held>,
    person: u32,
    door: &UnixListener,
) {
    loop {
        match door.accept().await {
            Ok((connection, _)) => {
                tokio::spawn(answer_ssh(Arc::clone(held), person, connection));
            }
            Err(problem) => take_a_breather(&problem).await,
        }
    }
}

/// What:
/// The path of a place where connections are taken.
/// Why:
/// systemd opened it,
/// so only the place itself knows where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeOf = (door: Server) => door.address();
/// ```
fn place_of(door: &UnixListener) -> Result<String, Problem> {
    let address = door.local_addr()?;
    return match address.as_pathname() {
        Some(path) => Ok(path.display().to_string()),
        None => Err(Problem::from("the place for SSH programs has no path")),
    };
}

/// What:
/// Answers connections of programs,
/// one task for each.
/// Why:
/// It never ends by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.on('connection', connection => answerConnection(held, connection));
/// ```
async fn take_connections(
    held: &Arc<Held>,
    door: &TcpListener,
) {
    loop {
        match door.accept().await {
            Ok((connection, _)) => {
                tokio::spawn(answer_connection(Arc::clone(held), connection));
            }
            Err(problem) => take_a_breather(&problem).await,
        }
    }
}

/// What:
/// Logs that a connection could not be taken,
/// and waits a moment.
/// Why:
/// The connection stays in line and is taken at the next try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeABreather = (problem: Error) => { console.error(problem); return wait(BREATHER); };
/// ```
async fn take_a_breather(problem: &std::io::Error) {
    remark(&format!("a connection has to wait: {problem}"));
    tokio::time::sleep(BREATHER).await;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from_start_to_end.unit.test.ts
/// ```
#[cfg(test)]
#[path = "from_start_to_end_tests.rs"]
mod tests;
