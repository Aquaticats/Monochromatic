//! What:
//!  Runs two Amazon listing commands at once in this one process,
//!  each with its own home,
//!  sign-in files and local Amazon stand-in,
//!  and checks that each command answers from its own stand-in.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment,
//!  home and output must reach only that command.

// What: `#![cfg(unix)]` builds these controls only on Unix systems.
// Why:  the local stand-in server is an ordinary Unix socket listener.
#![cfg(unix)]

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to the dispatcher,
///     `WhoAskedParts` builds one from a test's words and environment,
///     and `AskedToEnd` is the command's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Both commands run in this process with different parts,
/// so they must not share process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// Import the dispatcher's answer type and answer function.
/// What:
///     `answer` reads one command line from who asked and answers it,
///     and `Answer` says whether a command was answered or handed over.
///     Their siblings are the provider folders that answer each backend.
/// Why:
///     The dispatcher is the one place the command line reaches the Amazon folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the SHA-1 digest that names the role-credential cache file.
use sha1::{
    Digest as _,
    Sha1,
};

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the filesystem calls that write the homes and their sign-in files.
use std::fs;

/// Import the server's TCP listener and stream types.
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the barrier that releases both command threads together.
/// What:
///     `Barrier` holds threads until the stated count reaches it.
///     Its sibling `Mutex` guards data,
/// not a shared start moment.
/// Why:
///     Both commands must run while the other is in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.all([runA(), runB()])
/// ```
use std::sync::{
    Arc,
    Barrier,
};

/// Import the atomic flag and ordering that stop each stand-in server.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import the thread handle and sleep each stand-in server uses.
use std::thread;

/// Import the clock span each stand-in server's accept loop sleeps for.
use std::time::Duration;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Made-up account number in two pieces so no file holds it in account shape.
fn made_up_account() -> String {
    return ["0000", "00000000"].join("");
}

/// Profile their first home holds.
const FIRST_PROFILE: &str = "mvm";

/// Profile their second home holds.
const SECOND_PROFILE: &str = "second";

/// Made-up session name in the sandbox configuration.
const SESSION_NAME: &str = "made-up-session";

/// Made-up role name in the sandbox configuration.
const ROLE_NAME: &str = "made-up-role";

/// Made-up start address in the sandbox configuration.
const START_URL: &str = "https://made-up.example/start";

/// Made-up access key id in the sandbox cache.
const ACCESS_KEY_ID: &str = "made-up-access-key-id";

/// Made-up secret key in the sandbox cache.
const SECRET_ACCESS_KEY: &str = "made-up-secret-key";

/// Made-up session token in the sandbox cache.
const SESSION_TOKEN: &str = "made-up-session-token";

/// Made-up expiration that stays fresh for the whole test.
const FRESH_EXPIRATION: &str = "2999-01-01T00:00:00Z";

/// One answered command's streams and status.
/// What:
///     `Answered` holds what the dispatcher printed on both streams and the exit status.
///     Its sibling is the hand-over answer,
/// which this control refuses.
/// Why:
///     Each concurrent command must answer itself instead of handing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered = { stdout: string; stderr: string; status: number };
/// ```
type Answered = (String, String, i32);

/// Write one command's home with the AWS config and fresh role-credential cache.
/// What:
///     `write_credentials` writes the same sign-in files today's program reads under this home.
///     Its sibling is the second command's home.
/// Why:
///     Each command must read the sign-in files below its own home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCredentials(home: Path, profile: string) { ... }
/// ```
fn write_credentials(
    home: &Path,
    profile: &str,
) {
    // What: the made-up account number the cache digest is keyed with.
    // Why:  the cache file name is the SHA-1 of these profile arguments.
    let account: String = made_up_account();
    // What: the configuration naming the plain Identity Center profile.
    // Why:  the sign-in reader refuses every other profile shape.
    let config: String = format!(
        "[profile {profile}]\nsso_session = {SESSION_NAME}\nsso_account_id = {account}\nsso_role_name = {ROLE_NAME}\n\n[sso-session {SESSION_NAME}]\nsso_start_url = {START_URL}\nsso_region = us-east-1\n"
    );
    // What: the hidden folder under this home holding the sign-in files.
    // Why:  both files lie below the home folder of who asked.
    let aws_folder: PathBuf = home.join(".aws");
    fs::create_dir_all(aws_folder.as_path()).expect("the .aws folder must be creatable");
    fs::write(aws_folder.join("config").as_path(), config)
        .expect("the AWS config must be writable");
    // What: the JSON arguments the cache file is named after.
    // Why:  installed botocore hashes the same fields.
    let arguments: String = format!(
        "{{\"accountId\":\"{account}\",\"roleName\":\"{ROLE_NAME}\",\"sessionName\":\"{SESSION_NAME}\"}}"
    );
    let mut hasher = Sha1::new();
    hasher.update(arguments.as_bytes());
    let digest = hasher.finalize();
    let mut hex: String = String::new();
    for byte in digest {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    // What: the folder holding the hashed role-credential cache file.
    // Why:  the reader looks there under this command's home.
    let cache_folder: PathBuf = aws_folder.join("cli").join("cache");
    fs::create_dir_all(cache_folder.as_path()).expect("the cache folder must be creatable");
    // What: the fresh cached role credentials for this profile.
    // Why:  the listing signs its requests with them.
    let cache: String = format!(
        "{{\"ProviderType\":\"sso\",\"Credentials\":{{\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{FRESH_EXPIRATION}\",\"AccountId\":\"{account}\"}}}}"
    );
    fs::write(cache_folder.join(format!("{hex}.json")).as_path(), cache)
        .expect("the role-credential cache must be writable");
}

/// One local Amazon stand-in's stop flag and accept-loop thread.
/// What:
///     `StandIn` holds what stops the server and waits for its accept loop.
///     Its sibling is the port it answers on.
/// Why:
///     both stand-ins stop when the control ends.
struct StandIn {
    /// The flag that asks the accept loop to stop.
    stop: Arc<AtomicBool>,
    /// The accept loop's thread.
    handle: thread::JoinHandle<()>,
}

/// Start a local HTTP stand-in answering one listing naming one machine.
/// What:
///     `start_stand_in` starts a loopback server that answers regions and instances XML with `machine`.
///     Its siblings are the second stand-in and the commands that point at each one.
/// Why:
///     Only the stand-in a caller's environment names can produce that caller's row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startStandIn(machine: string): { port: number; stop: () => void } { ... }
/// ```
fn start_stand_in(machine: &'static str) -> (u16, StandIn) {
    // What: the listener bound to a free loopback port.
    // Why:  each command's environment names its own stand-in address.
    let listener: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("the stand-in server must bind a free port");
    let port: u16 = listener
        .local_addr()
        .expect("the stand-in server must report its address")
        .port();
    listener
        .set_nonblocking(true)
        .expect("the stand-in listener must be non-blocking");
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    // What: the thread that accepts and answers every request.
    // Why:  both commands ask their stand-in while the other runs.
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _address)) => {
                    let request: String = read_request(&mut stream);
                    // What: the XML answer for the requested operation.
                    // Why:  regions and instances are the two reads a listing makes.
                    let answer: String = if request.contains("Action=DescribeRegions") {
                        // Stand-in response with the shape of `regionsXml` in
                        // package/mvm/cli/src/backend/aws/fixture.aws-direct-server.ts:151.
                        String::from(
                            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeRegionsResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><regionInfo><item><regionName>us-east-1</regionName></item></regionInfo></DescribeRegionsResponse>",
                        )
                    } else {
                        // Stand-in response with the shape of `INSTANCES_XML` in
                        // package/mvm/cli/src/backend/aws/fixture.aws-direct-answers.ts:152.
                        format!(
                            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><reservationSet><item><instancesSet><item><instanceId>i-made-up-{machine}</instanceId><instanceType>m7i.xlarge</instanceType><placement><availabilityZone>us-east-1a</availabilityZone></placement><instanceState><name>running</name></instanceState><cpuOptions><coreCount>2</coreCount><threadsPerCore>2</threadsPerCore></cpuOptions><tagSet><item><key>Name</key><value>{machine}</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>"
                        )
                    };
                    // What: the complete HTTP answer closing the connection.
                    // Why:  the reader reads one answer and then ends the connection.
                    let response: String = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                        answer.len()
                    );
                    use std::io::Write as _;
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.flush();
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    // What: the stop handle and accept-loop thread for this stand-in.
    // Why:  the control stops both stand-ins after both commands answer.
    let stand_in: StandIn = StandIn {
        stop,
        handle,
    };
    return (port, stand_in);
}

/// Read one HTTP request's head and body from a stream.
/// What:
///     `read_request` reads bytes until the header ends and then the stated body length.
///     Its sibling is the stand-in that answers the request.
/// Why:
///     the instance read's action is in the form body rather than the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRequest(stream: Socket): string { ... }
/// ```
fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    use std::io::Read as _;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return String::new(),
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.windows(4).any(|window| {
                    return window == b"\r\n\r\n";
                }) {
                    break;
                }
            }
            Err(_) => return String::new(),
        }
    }
    // What: where the header ends and the body begins.
    // Why:  the body carries the action of an instance read.
    let split: usize = buffer
        .windows(4)
        .position(|window| {
            return window == b"\r\n\r\n";
        })
        .map(|index| {
            return index + 4;
        })
        .unwrap_or(buffer.len());
    let head: String = String::from_utf8_lossy(&buffer[..split]).into_owned();
    let mut length: usize = 0;
    for line in head.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length")
            && let Ok(found) = value.trim().parse::<usize>()
        {
            length = found;
        }
    }
    let mut body: Vec<u8> = buffer[split..].to_vec();
    while body.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    return String::from_utf8_lossy(&body[..body.len().min(length)]).into_owned();
}

/// Make who asked for one Amazon listing over one stand-in and home.
/// What:
///     `who_for_listing` builds the words,
/// environment,
/// home,
/// folder and streams for one command.
///     Its sibling is the second command built from the other home and stand-in.
/// Why:
///     Two commands in one process differ only in the home,
/// profile and address in their environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForListing(root: Path, home: Path, profile: string, port: number): WhoAsked { ... }
/// ```
fn who_for_listing(
    root: &Path,
    home: &Path,
    profile: &str,
    port: u16,
) -> WhoAsked {
    // What: the folders this command reads records from and writes no records to.
    // Why:  a plain empty records folder keeps the listing from handing over.
    let records: PathBuf = root.join("records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    let data_dir: PathBuf = home.join("aws-data");
    fs::create_dir_all(data_dir.join("machines").as_path())
        .expect("the AWS data folder must be creatable");
    // What: the empty hosts file keeping the test off other machines.
    // Why:  the computer mark read of the listing looks at the hosts file.
    let hosts_file: PathBuf = root.join("no-hosts");
    if !hosts_file.exists() {
        fs::write(hosts_file.as_path(), "").expect("the empty hosts file must be writable");
    }
    // What: the environment of this one command.
    // Why:  its home, address and records folder are its own.
    let mut environment: HashMap<std::ffi::OsString, std::ffi::OsString> = HashMap::new();
    environment.insert(
        std::ffi::OsString::from("HOME"),
        home.as_os_str().to_os_string(),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_AWS_PROFILE"),
        std::ffi::OsString::from(profile),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_AWS_API_URL"),
        std::ffi::OsString::from(format!("http://127.0.0.1:{port}")),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_PROVIDER_RECORDS_DIR"),
        records.as_os_str().to_os_string(),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_AWS_DATA_DIR"),
        data_dir.as_os_str().to_os_string(),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_HOSTS_FILE"),
        hosts_file.as_os_str().to_os_string(),
    );
    environment.insert(
        std::ffi::OsString::from("MONOCHROMATIC_LOG_CONSOLE"),
        std::ffi::OsString::from("off"),
    );
    // What: the command's caller with the Amazon listing words and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'aws', 'list'], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            std::ffi::OsString::from("--backend"),
            std::ffi::OsString::from("aws"),
            std::ffi::OsString::from("list"),
        ],
        environment,
        working_folder: Some(root.to_path_buf()),
        home: Some(home.to_path_buf()),
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Run one command line in this process and answer its streams and status.
/// What:
///     `answered` calls the dispatcher and answers its answered streams and status,
///     or an error word when the call handed over.
///     Its sibling is the dispatcher answer `Answer`.
/// Why:
///     The control wants one answered command,
/// never a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answered(who: WhoAsked): Answered | Error { ... }
/// ```
fn answered(who: &WhoAsked) -> Result<Answered, String> {
    let found: Answer = answer_command_line(who);
    return match found {
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        _ => Err(String::from("the command was not answered")),
    };
}

/// Two Amazon commands at once in one process each answer from their own home and stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two aws list commands at once keep their homes and addresses apart', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_answer_from_their_own_home_and_stand_in() {
    let scratch_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(scratch_parent.as_path()).expect("the test temp folder must be creatable");
    let root: TempDir = Builder::new()
        .prefix("mvm-aws-who-asked-")
        .tempdir_in(scratch_parent.as_path())
        .expect("the case folder must be creatable");
    // What: the first command's home holding its own sign-in files.
    // Why:  each command must read the files under its own home.
    let first_home: PathBuf = root.path().join("first-home");
    fs::create_dir_all(first_home.as_path()).expect("the first home must be creatable");
    write_credentials(first_home.as_path(), FIRST_PROFILE);
    // What: the second command's home holding its own sign-in files.
    // Why:  each command must read the files under its own home.
    let second_home: PathBuf = root.path().join("second-home");
    fs::create_dir_all(second_home.as_path()).expect("the second home must be creatable");
    write_credentials(second_home.as_path(), SECOND_PROFILE);
    // What: the first command's stand-in listing one machine.
    // Why:  only this command's address names this server.
    let (first_port, first_stand_in): (u16, StandIn) = start_stand_in("mvm-wa-a");
    // What: the second command's stand-in listing another machine.
    // Why:  only this command's address names this server.
    let (second_port, second_stand_in): (u16, StandIn) = start_stand_in("mvm-wa-b");
    // What: the first command's caller.
    // Why:  its home and address name the first stand-in.
    let first_who: WhoAsked =
        who_for_listing(root.path(), first_home.as_path(), FIRST_PROFILE, first_port);
    // What: the second command's caller.
    // Why:  its home and address name the second stand-in.
    let second_who: WhoAsked = who_for_listing(
        root.path(),
        second_home.as_path(),
        SECOND_PROFILE,
        second_port,
    );
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    let first_start: Arc<Barrier> = Arc::clone(&start);
    let second_start: Arc<Barrier> = Arc::clone(&start);
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    let first_result: Result<Answered, String> = match first_thread.join() {
        Ok(result) => result,
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    let second_result: Result<Answered, String> = match second_thread.join() {
        Ok(result) => result,
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    first_stand_in.stop.store(true, Ordering::SeqCst);
    second_stand_in.stop.store(true, Ordering::SeqCst);
    let _ = first_stand_in.handle.join();
    let _ = second_stand_in.handle.join();
    let first_answer: Answered = match first_result {
        Ok(answer) => answer,
        Err(message) => panic!("the first command failed: {message}"),
    };
    let second_answer: Answered = match second_result {
        Ok(answer) => answer,
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 0);
    assert_eq!(second_answer.2, 0);
    assert_eq!(first_answer.1, "");
    assert_eq!(second_answer.1, "");
    assert!(first_answer.0.contains("wa-a") && first_answer.0.contains("running"));
    assert!(second_answer.0.contains("wa-b") && second_answer.0.contains("running"));
    assert!(!first_answer.0.contains("wa-b"));
    assert!(!second_answer.0.contains("wa-a"));
}
