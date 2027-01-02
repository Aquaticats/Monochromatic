//! What:
//! Starts the real service with sockets that it takes from systemd.
//! Why:
//! A client of each door must hear something within a bound,
//! also while other clients say nothing and while no open file is left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the service behind the command', () => {});
//! ```

/// What:
/// Files and folders.
/// Why:
/// The service reads its rules,
/// keys and credentials from a folder of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Reading and writing connections and files.
/// Why:
/// The clients talk over real sockets and the service writes its troubles to a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    Read,
    Write,
};

/// What:
/// Addresses and sockets for connections and packets.
/// Why:
/// The service takes four doors and the test connects to three of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// import { createSocket } from 'node:dgram';
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
    UdpSocket,
};

/// What:
/// The number of an open file.
/// Why:
/// The sockets are reached by a short path through the test's open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the number that `openSync` returns.
/// ```
use std::os::fd::AsRawFd;

/// What:
/// The number of the folder on its disk.
/// Why:
/// The service checks that it is the same folder as at installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};

/// What:
/// Connections within this computer.
/// Why:
/// Two of the doors and the command use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

/// What:
/// Changing a program before it starts.
/// Why:
/// The service takes its sockets as descriptors 3 to 6 and gets its open file limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `spawn` options `stdio` and `uid`.
/// ```
use std::os::unix::process::CommandExt;

/// What:
/// The types for paths.
/// Why:
/// The fixture files and the socket paths are named by them.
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
/// Starting another program and what became of it.
/// Why:
/// The service is a real child process and the test stops it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// What:
/// A point in time and a length of time.
/// Why:
/// Every wait of the test has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// A folder for one test,
/// deleted afterwards.
/// Why:
/// The service never touches the installation of the person at this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// Making the authority for certificates.
/// Why:
/// The service needs one before it answers anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newAuthority } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::certificates_for_sites::the_authority::new_authority;

/// What:
/// The rules that a new installation starts with.
/// Why:
/// The service reads the rules file from its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import FIRST_RULES from '@monochromatic-dev/secret-store-cli/texts/first_rules.jsonc';
/// ```
use secret_store::installing::texts_for_other_programs::FIRST_RULES;

/// What:
/// The names and the key of the master keys.
/// Why:
/// The service takes its master key from the runtime folder before it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName, TheKey } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    the_key::TheKey,
};

/// What:
/// The refusal message of an SSH agent.
/// Why:
/// The SSH door answers a client that said too little with this message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_POSSIBLE } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::signing_in_with_ssh::messages_of_an_agent::NOT_POSSIBLE;

/// What:
/// The lines of questions and answers.
/// Why:
/// The command door speaks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asLine, fromLine } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::speaking_with_the_service::one_message_at_a_time::{
    as_line,
    from_line,
};

/// What:
/// Questions and answers of the command.
/// Why:
/// The test asks how the service is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// How long a connection may say nothing before its door answers it.
/// Why:
/// The tests wait just beyond this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_LIMIT = 10_000;
/// ```
use secret_store::starting_programs::limits_of_the_door::WAITING_LIMIT;

/// What:
/// The soft open file limit of the service in the no-open-file test.
/// Why:
/// Measured on the shared check,
/// thirty-two descriptors leave room for a small server while its clients fill the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPEN_FILE_LIMIT = 32;
/// ```
const OPEN_FILE_LIMIT: u64 = 32;

/// What:
/// How many silent clients fill the open file table before the probe connects.
/// Why:
/// The service itself needs descriptors,
/// so this many clients leave it with none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SILENT_CLIENTS = 32;
/// ```
const SILENT_CLIENTS: usize = 32;

/// What:
/// How long a client waits for an answer that should come at once.
/// Why:
/// A loaded machine still answers promptly,
/// and a red test must not wait for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_WITHIN = 5_000;
/// ```
const ANSWER_WITHIN: Duration = Duration::from_secs(5);

/// What:
/// The request of an SSH program for the list of keys:
/// a length of one byte and the request's number.
/// Why:
/// It is the shortest whole request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_THE_KEYS = Uint8Array.of(0, 0, 0, 1, 11);
/// ```
const LIST_THE_KEYS: [u8; 5] = [0, 0, 0, 1, 11];

/// What:
/// How long the test listens to see that nothing comes.
/// Why:
/// The line nobody asked for would already stand in the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_COMES = 200;
/// ```
const NOTHING_COMES: Duration = Duration::from_millis(200);

/// What:
/// The first words of a program on the programs door.
/// Why:
/// A program asks the service to lead it to a site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAMS_REQUEST = 'CONNECT localhost:443 HTTP/1.1\r\nHost: localhost:443\r\n\r\n';
/// ```
const PROGRAMS_REQUEST: &[u8] = b"CONNECT localhost:443 HTTP/1.1\r\nHost: localhost:443\r\n\r\n";

/// What:
/// Makes the files and folders that gather needs.
/// Why:
/// The service starts only when its folder,
/// its credentials and its master key are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheInstalledFolders(base: string): void
/// ```
fn make_the_installed_folders(base: &Path) {
    let files: PathBuf = base.join("secret");
    fs::create_dir_all(files.join("secrets")).expect("the secrets folder can be made");
    fs::create_dir_all(files.join("app-passwords")).expect("the app passwords folder can be made");
    fs::write(files.join("rules.jsonc"), FIRST_RULES).expect("the rules file can be written");
    // What:
    // The folder of the person is checked as belonging to the administrator and to nobody else's writing.
    // Why:
    // Inside the user namespace of the service the test's account is the administrator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(files, 0o755);
    // ```
    fs::set_permissions(&files, fs::Permissions::from_mode(0o755))
        .expect("the folder mode can be set");
    let credentials: PathBuf = base.join("credentials");
    fs::create_dir(&credentials).expect("the credentials folder can be made");
    let authority = new_authority().expect("an authority can be made");
    fs::write(credentials.join("authority.key"), authority.key.as_bytes())
        .expect("the authority key can be written");
    fs::write(
        credentials.join("authority.pem"),
        authority.certificate.as_bytes(),
    )
    .expect("the authority certificate can be written");
    let number: u64 = fs::metadata(&files).expect("the folder exists").ino();
    fs::write(credentials.join("number-of-the-folder"), number.to_string())
        .expect("the folder number can be written");
    let runtime: PathBuf = base.join("runtime");
    fs::create_dir(&runtime).expect("the runtime folder can be made");
    let key: TheKey = TheKey::new_random();
    fs::write(
        runtime.join(MasterKeyName::this_computer().as_text()),
        key.to_text().as_bytes(),
    )
    .expect("the master key can be written");
}

/// What:
/// The real service started with systemd's sockets and its own files.
/// Why:
/// Each test connects to the same program a person's systemd starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningService { start(limit?: number): RunningService; commandDoor(): Socket; /* ... */ }
/// ```
struct RunningService {
    /// The child process that becomes the service.
    child: Child,
    /// Where the command door listens.
    command_door: PathBuf,
    /// Where programs reach the go-between.
    programs_door: SocketAddr,
    /// Where SSH programs ask for signatures.
    ssh_door: PathBuf,
    /// The open folder that keeps the socket paths short.
    _folder: fs::File,
    /// The file that holds the service's standard error.
    stderr: PathBuf,
}

/// What:
/// Starting and stopping the service.
/// Why:
/// The tests only need its doors and a way to end it.
impl RunningService {
    /// What:
    /// Starts the service and hands it the four doors as descriptors three to six.
    /// Why:
    /// `listenfd` reads them in the order that the installation writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const service = RunningService.start(limit);
    /// ```
    fn start(open_file_limit: Option<u64>) -> RunningService {
        let base: PathBuf = fixture("the-service-behind-the-command");
        make_the_installed_folders(&base);
        let files: PathBuf = base.join("secret");
        let credentials: PathBuf = base.join("credentials");
        let runtime: PathBuf = base.join("runtime");
        // What:
        // The short path that reaches the socket files through the open fixture folder.
        // Why:
        // Linux accepts no socket path longer than about a hundred bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const short = `/proc/self/fd/${folderFd}/command`;
        // ```
        let folder: fs::File = fs::File::open(&base).expect("the fixture folder opens");
        let short: PathBuf = PathBuf::from(format!("/proc/self/fd/{}", folder.as_raw_fd()));
        let command_door: PathBuf = short.join("command");
        let ssh_door: PathBuf = short.join("ssh");
        let command_listener: UnixListener =
            UnixListener::bind(&command_door).expect("the command door can be bound");
        let programs_listener: TcpListener =
            TcpListener::bind("127.0.0.1:0").expect("the programs door can be bound");
        let programs_door: SocketAddr = programs_listener
            .local_addr()
            .expect("the programs door has an address");
        let http3_socket: UdpSocket =
            UdpSocket::bind("127.0.0.1:0").expect("the HTTP/3 door can be bound");
        let ssh_listener: UnixListener =
            UnixListener::bind(&ssh_door).expect("the SSH door can be bound");
        let descriptors: [i32; 4] = [
            command_listener.as_raw_fd(),
            programs_listener.as_raw_fd(),
            http3_socket.as_raw_fd(),
            ssh_listener.as_raw_fd(),
        ];
        let stderr: PathBuf = base.join("service-stderr");
        let stderr_file: fs::File = fs::File::create(&stderr).expect("the error file can be made");
        let mut command: Command = Command::new("unshare");
        command.args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            env!("CARGO_BIN_EXE_secret"),
            "service",
            "--files",
            files.to_str().expect("the files path is text"),
            "--home",
            base.to_str().expect("the home path is text"),
            "--person",
            "0",
            "--group-of-the-command",
            "0",
        ]);
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &base)
            .env("LANG", "C.UTF-8")
            .env("CREDENTIALS_DIRECTORY", &credentials)
            .env("RUNTIME_DIRECTORY", &runtime)
            .env("LISTEN_FDS", descriptors.len().to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(stderr_file));
        // What:
        // The service gets its own process group,
        // so stopping the test also ends anything it started.
        // Why:
        // A failed test must leave no service standing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(..., { detached: true });
        // ```
        command.process_group(0);
        // SAFETY: between fork and exec only `fcntl`, `dup2`, `close`, `getrlimit` and `setrlimit` run on saved numbers.
        unsafe {
            command.pre_exec(move || {
                // What:
                // Copies of the four doors above every descriptor the test holds.
                // Why:
                // The duplicates can then move onto 3 to 6 without overwriting one another,
                // and `dup2` clears the close-on-exec flag of its target.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const copies = descriptors.map(fd => fcntl(fd, F_DUPFD_CLOEXEC, 20));
                // copies.forEach((copy, i) => dup2(copy, 3 + i));
                // copies.forEach(close);
                // ```
                let mut copies: [i32; 4] = [0; 4];
                for (index, descriptor) in descriptors.iter().enumerate() {
                    let copy: i32 = libc::fcntl(*descriptor, libc::F_DUPFD_CLOEXEC, 20);
                    if copy < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    copies[index] = copy;
                }
                for (index, copy) in copies.iter().enumerate() {
                    if libc::dup2(*copy, 3 + i32::try_from(index).expect("four fits in i32")) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                for copy in copies {
                    libc::close(copy);
                }
                if let Some(limit) = open_file_limit {
                    let mut found = libc::rlimit {
                        rlim_cur: 0,
                        rlim_max: 0,
                    };
                    if libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut found) != 0 {
                        return Err(io::Error::last_os_error());
                    }
                    let wanted = libc::rlimit {
                        rlim_cur: limit.min(found.rlim_max),
                        rlim_max: found.rlim_max,
                    };
                    if libc::setrlimit(libc::RLIMIT_NOFILE, &raw const wanted) != 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                return Ok(());
            });
        }
        let child: Child = command.spawn().expect("unshare starts the service");
        drop(command_listener);
        drop(programs_listener);
        drop(http3_socket);
        drop(ssh_listener);
        return RunningService {
            child,
            command_door,
            programs_door,
            ssh_door,
            _folder: folder,
            stderr,
        };
    }

    /// What:
    /// Opens one connection to the command door.
    /// Why:
    /// The tests ask the service as the installed command does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(): Socket { return connect(this.commandDoor); }
    /// ```
    fn command(&self) -> UnixStream {
        return UnixStream::connect(&self.command_door).expect("the command door is open");
    }

    /// What:
    /// Opens one connection to the programs door.
    /// Why:
    /// Programs ask the service to lead them to sites through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programs(): TcpStream { return connect(this.programsDoor); }
    /// ```
    fn programs(&self) -> TcpStream {
        return TcpStream::connect(self.programs_door).expect("the programs door is open");
    }

    /// What:
    /// Opens one connection to the SSH door.
    /// Why:
    /// SSH programs ask the service for signatures through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ssh(): Socket { return connect(this.sshDoor); }
    /// ```
    fn ssh(&self) -> UnixStream {
        return UnixStream::connect(&self.ssh_door).expect("the SSH door is open");
    }

    /// What:
    /// Asks the service one question within a bound.
    /// Why:
    /// A new client must be answered whatever the other clients are doing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ask(question: Question, within: number): Answer
    /// ```
    fn ask_within(
        &self,
        question: &Question,
        within: Duration,
    ) -> Result<Answer, String> {
        let mut connection: UnixStream = self.command();
        let _ = connection.set_read_timeout(Some(within));
        let _ = connection.set_write_timeout(Some(within));
        // What: Copies the line out of the wrapper that clears it from memory.
        // Why: The test sends these bytes itself.
        let line: Vec<u8> = as_line(question)
            .map_err(|problem| return problem.to_string())?
            .to_vec();
        connection
            .write_all(&line)
            .map_err(|problem| return problem.to_string())?;
        let answer: Vec<u8> = read_one_line(&mut connection)?;
        return from_line::<Answer>(&answer).map_err(|problem| return problem.to_string());
    }

    /// What:
    /// Reads what the service wrote to its standard error.
    /// Why:
    /// A failed start is understood from the service's own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr(): string { return readFileSync(this.stderr, 'utf8'); }
    /// ```
    fn stderr_text(&self) -> String {
        return fs::read_to_string(&self.stderr).unwrap_or_default();
    }
}

/// What:
/// Stops the service when the test ends,
/// also when it failed.
/// Why:
/// No service of a test may keep running.
impl Drop for RunningService {
    /// Kills the service's process group and waits for it.
    fn drop(&mut self) {
        // SAFETY: `killpg` sends a signal to the group of the child this value started.
        let _ = unsafe {
            libc::killpg(
                i32::try_from(self.child.id()).expect("a process number fits in i32"),
                libc::SIGKILL,
            )
        };
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// Reads one line from a connection.
/// Why:
/// The command door sends every answer as one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneLine(stream: Readable): Uint8Array
/// ```
fn read_one_line(connection: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut line: Vec<u8> = Vec::new();
    BufReader::new(connection)
        .read_until(b'\n', &mut line)
        .map_err(|problem| return problem.to_string())?;
    if line.is_empty() {
        return Err(String::from("the connection closed without a line"));
    }
    return Ok(line);
}

/// What:
/// Reads until the other side closes the connection.
/// Why:
/// A plain HTTP answer and a closed connection of the programs door are read as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readToEnd(stream: Readable): string
/// ```
fn read_to_end(connection: &mut impl Read) -> Result<String, String> {
    // What: `read_to_end` keeps what it read in the buffer also when it ends with an error.
    // Why: An answer whose connection stays open is told apart from no answer at all.
    let mut bytes: Vec<u8> = Vec::new();
    let outcome: io::Result<usize> = connection.read_to_end(&mut bytes);
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    return match outcome {
        Ok(_) => Ok(text),
        Err(problem) => Err(format!("{problem}, after {text:?}")),
    };
}

/// What:
/// Checks that the other side closed the connection.
/// Why:
/// A connection that stays open still counts as work for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectClosed(stream: Readable): void { assert.equal(stream.read(1).length, 0); }
/// ```
fn expect_closed(connection: &mut impl Read) {
    let mut one: [u8; 1] = [0; 1];
    let read: usize = connection
        .read(&mut one)
        .expect("the connection closes cleanly");
    assert_eq!(read, 0, "the connection was not closed");
}

/// What:
/// Checks the one refusal line of the command door and that it closed.
/// Why:
/// A silent or partial command client must hear why it was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectCommandRefusal(stream: Socket): void
/// ```
fn expect_command_refusal(connection: &mut UnixStream) {
    let line: Vec<u8> = read_one_line(connection).expect("the command door answers a line");
    let answer: Answer = from_line(&line).expect("the answer is one the command understands");
    let Answer::Refused {
        why,
    } = answer
    else {
        panic!("was not refused: {answer:?}");
    };
    assert!(!why.is_empty(), "the refusal says why");
    expect_closed(connection);
}

/// What:
/// Checks that the programs door answered with a request timeout and closed.
/// Why:
/// A program that sent too little must read one plain line from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectProgramsTimeout(stream: Socket): void
/// ```
fn expect_programs_timeout(connection: &mut TcpStream) {
    let text: String = read_to_end(connection).expect("the programs door answers and closes");
    assert!(
        text.starts_with("HTTP/1.1 408 Request Timeout\r\n"),
        "the programs door did not answer with a timeout: {text:?}"
    );
    assert!(
        text.contains("\r\n\r\nsecret: "),
        "the answer has no plain line for a person: {text:?}"
    );
    assert_eq!(
        text.matches("\r\n\r\n").count(),
        1,
        "the answer has more than one line: {text:?}"
    );
}

/// What:
/// Checks that the SSH door answered with the agent's refusal and closed.
/// Why:
/// An SSH program that sent too little must hear a message it understands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectSshRefusal(stream: Socket): void
/// ```
fn expect_ssh_refusal(connection: &mut UnixStream) {
    let mut length_bytes: [u8; 4] = [0; 4];
    connection
        .read_exact(&mut length_bytes)
        .expect("the SSH door answers a length");
    let length: usize = usize::try_from(u32::from_be_bytes(length_bytes)).expect("a length fits");
    let mut message: Vec<u8> = vec![0; length];
    connection
        .read_exact(&mut message)
        .expect("the SSH door answers a message");
    assert_eq!(
        message,
        NOT_POSSIBLE.to_vec(),
        "the SSH door refused differently"
    );
    expect_closed(connection);
}

/// What:
/// Checks the short line of the programs door when no open file is left.
/// Why:
/// A program must hear that the service is full instead of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectProgramsFull(stream: Socket, service: RunningService): void
/// ```
fn expect_programs_full(
    connection: &mut TcpStream,
    service: &RunningService,
) {
    let text: String = read_to_end(connection).unwrap_or_else(|problem| {
        panic!(
            "the programs door did not answer and close: {problem}; {} files open; stderr: {}",
            open_files_of(service),
            service.stderr_text()
        )
    });
    assert!(
        text.starts_with("HTTP/1.1 503 Service Unavailable\r\n"),
        "the programs door did not say it is full: {text:?}"
    );
    assert!(
        text.contains("\r\n\r\nsecret: "),
        "the answer has no plain line for a person: {text:?}"
    );
}

/// What:
/// A client that stops in the middle hears one line on every door after the bound,
/// and a program or an SSH program that only says nothing keeps its connection and can ask later.
/// Why:
/// A client that stopped used to hold its task and the service for ever.
/// A program may keep a connection open and use it much later,
/// so an answer nobody asked for would be taken for the answer to its next request.
/// A new client is answered while they are all still silent.
#[test]
fn a_client_that_stops_in_the_middle_hears_a_line_and_a_silent_program_can_ask_later() {
    let service = RunningService::start(None);
    // What: Copies the line out of the wrapper that clears it from memory.
    // Why: The test sends these bytes itself.
    let question: Vec<u8> = as_line(&Question::Status {})
        .expect("the question can be written")
        .to_vec();
    let mut silent_command: UnixStream = service.command();
    let mut partial_command: UnixStream = service.command();
    partial_command
        .write_all(&question[..question.len() / 2])
        .expect("half the question can be sent");
    let mut silent_programs: TcpStream = service.programs();
    let mut partial_programs: TcpStream = service.programs();
    partial_programs
        .write_all(&PROGRAMS_REQUEST[..PROGRAMS_REQUEST.len() / 2])
        .expect("half the request can be sent");
    let mut silent_ssh: UnixStream = service.ssh();
    let mut partial_ssh: UnixStream = service.ssh();
    partial_ssh
        .write_all(&[0, 0])
        .expect("half a length can be sent");
    let answer: Answer = service
        .ask_within(&Question::Status {}, ANSWER_WITHIN)
        .expect("a new client is answered while others are silent");
    assert!(
        matches!(answer, Answer::Status { .. }),
        "the new client got another answer: {answer:?}"
    );
    let deadline: Instant = Instant::now() + WAITING_LIMIT + ANSWER_WITHIN;
    let left = || {
        return deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(1));
    };
    silent_command
        .set_read_timeout(Some(left()))
        .expect("can be set");
    partial_command
        .set_read_timeout(Some(left()))
        .expect("can be set");
    partial_programs
        .set_read_timeout(Some(left()))
        .expect("can be set");
    partial_ssh
        .set_read_timeout(Some(left()))
        .expect("can be set");
    expect_command_refusal(&mut silent_command);
    expect_command_refusal(&mut partial_command);
    expect_programs_timeout(&mut partial_programs);
    expect_ssh_refusal(&mut partial_ssh);
    // The bound is over now: the others have heard their line.
    silent_programs
        .set_read_timeout(Some(NOTHING_COMES))
        .expect("can be set");
    silent_ssh
        .set_read_timeout(Some(NOTHING_COMES))
        .expect("can be set");
    let mut one: [u8; 1] = [0; 1];
    assert!(
        silent_programs.read(&mut one).is_err(),
        "a silent program got something nobody asked for, or lost its connection"
    );
    assert!(
        silent_ssh.read(&mut one).is_err(),
        "a silent SSH program got something nobody asked for, or lost its connection"
    );
    silent_programs
        .set_read_timeout(Some(ANSWER_WITHIN))
        .expect("can be set");
    silent_ssh
        .set_read_timeout(Some(ANSWER_WITHIN))
        .expect("can be set");
    silent_programs
        .write_all(PROGRAMS_REQUEST)
        .expect("a program can ask after a long silence");
    let mut first_line: Vec<u8> = Vec::new();
    BufReader::new(&mut silent_programs)
        .read_until(b'\n', &mut first_line)
        .expect("a program is answered after a long silence");
    let said: String = String::from_utf8_lossy(&first_line).into_owned();
    assert!(
        said.starts_with("HTTP/1.1 ") && !said.contains("408"),
        "the program got another answer: {said:?}"
    );
    silent_ssh
        .write_all(&LIST_THE_KEYS)
        .expect("an SSH program can ask after a long silence");
    let mut length: [u8; 4] = [0; 4];
    silent_ssh
        .read_exact(&mut length)
        .expect("an SSH program is answered after a long silence");
    let _ = service.stderr_text();
}

/// What:
/// Counts the open files of the running service.
/// Why:
/// Linux gives a new file the lowest free number,
/// so a count at the limit means that no number is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFilesOf(service: RunningService): number { return readdirSync(`/proc/${service.pid}/fd`).length; }
/// ```
fn open_files_of(service: &RunningService) -> u64 {
    let counted: usize = fs::read_dir(format!("/proc/{}/fd", service.child.id()))
        .map(|entries| return entries.count())
        .unwrap_or(0);
    return u64::try_from(counted).expect("the count of open files fits in u64");
}

/// What:
/// Adds silent clients until the running service refuses one and no file of its table is free.
/// Why:
/// The service opens a file for a moment while it starts,
/// so its table can look full and have a free place again.
/// The newest client is the last one the door takes,
/// so its refusal says that no client waits before the probes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillTheFileTable(service: RunningService, limit: number): Socket[]
/// ```
fn fill_the_file_table(
    service: &RunningService,
    limit: u64,
) -> Vec<UnixStream> {
    let deadline: Instant = Instant::now() + ANSWER_WITHIN;
    let mut silent: Vec<UnixStream> = Vec::new();
    for _ in 0..SILENT_CLIENTS {
        silent.push(service.command());
    }
    loop {
        let mut newest: UnixStream = service.command();
        newest
            .set_read_timeout(Some(NOTHING_COMES))
            .expect("can be set");
        let refused: bool = read_one_line(&mut newest).is_ok();
        silent.push(newest);
        let open_count: u64 = open_files_of(service);
        if refused && open_count >= limit {
            return silent;
        }
        assert!(
            Instant::now() < deadline,
            "the service did not fill its file table to {limit}: {open_count} open; stderr: {}",
            service.stderr_text()
        );
    }
}

/// What:
/// A new client is answered on every door while no open file is left.
/// Why:
/// The service kept its accept loops asleep when the file table was full.
/// One descriptor in reserve belongs to the service and serves all its doors.
#[test]
fn a_new_client_is_answered_on_every_door_when_no_open_file_is_left() {
    let service = RunningService::start(Some(OPEN_FILE_LIMIT));
    let held: Vec<UnixStream> = fill_the_file_table(&service, OPEN_FILE_LIMIT);
    // What: Copies the line out of the wrapper that clears it from memory.
    // Why: The test sends these bytes itself.
    let question: Vec<u8> = as_line(&Question::Status {})
        .expect("the question can be written")
        .to_vec();
    let mut command_probe: UnixStream = service.command();
    command_probe
        .write_all(&question)
        .expect("the probe can ask");
    let mut programs_probe: TcpStream = service.programs();
    programs_probe
        .write_all(PROGRAMS_REQUEST)
        .expect("the probe can ask");
    let deadline: Instant = Instant::now() + ANSWER_WITHIN;
    command_probe
        .set_read_timeout(Some(ANSWER_WITHIN))
        .expect("can be set");
    programs_probe
        .set_read_timeout(Some(ANSWER_WITHIN))
        .expect("can be set");
    let command_line: Vec<u8> = read_one_line(&mut command_probe).unwrap_or_else(|problem| {
        panic!(
            "the command door did not answer: {problem}; stderr: {}",
            service.stderr_text()
        )
    });
    let answer: Answer =
        from_line(&command_line).expect("the answer is one the command understands");
    assert!(
        matches!(answer, Answer::Refused { .. }),
        "the command probe got another answer: {answer:?}; stderr: {}",
        service.stderr_text()
    );
    expect_programs_full(&mut programs_probe, &service);
    let mut ssh_probe: UnixStream = service.ssh();
    let left: Duration = deadline
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(1));
    ssh_probe.set_read_timeout(Some(left)).expect("can be set");
    expect_ssh_refusal(&mut ssh_probe);
    drop(held);
}
