//! What:
//!     Times `mvm --backend aws destroy` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Amazon stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-aws-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server and `/bin/sh` script are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the SHA-1 digest that names the role-credential cache file.
use sha1::{
    Digest as _,
    Sha1,
};
/// Import the filesystem calls that write and reset the stand-in's world.
use std::fs;
/// Import the server's TCP listener and stream types.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` to make the stand-in executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts one program.
use std::process::Command;
/// Import the atomic flag and mutex that stop the server and reset its world.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the thread handle and sleep used by the server.
use std::thread;
/// Import the clock span types.
use std::time::{
    Duration,
    Instant,
};

/// Import the comparison of two programs that take turns.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Profile both programs select.
const PROFILE: &str = "mvm";

/// Made-up Identity Center session name in the sandbox configuration.
const SESSION_NAME: &str = "made-up-session";

/// Made-up role name in the sandbox configuration.
const ROLE_NAME: &str = "made-up-role";

/// Made-up Identity Center start address in the sandbox configuration.
const START_URL: &str = "https://made-up.example/start";

/// Made-up access key id in the sandbox cache and credential stand-in.
const ACCESS_KEY_ID: &str = "made-up-access-key-id";

/// Made-up secret access key in the sandbox cache and credential stand-in.
const SECRET_ACCESS_KEY: &str = "made-up-secret-key";

/// Made-up session token in the sandbox cache and credential stand-in.
const SESSION_TOKEN: &str = "made-up-session-token";

/// Made-up expiration that stays fresh for the whole test.
const FRESH_EXPIRATION: &str = "2999-01-01T00:00:00Z";

/// Unprefixed name of the machine the destroy ends.
const SHORT_NAME: &str = "yd-01";

/// Full name of the one machine the stand-in's scenario holds.
const FULL_NAME: &str = "mvm-yd-01";

/// Made-up instance id of the machine.
const INSTANCE_ID: &str = "i-made-up-one";

/// Made-up schedule name of the machine.
const SCHEDULE_NAME: &str = "mvm-yd-01-9abcdef0";

/// Made-up region both programs ask.
const REGION: &str = "us-east-1";

/// The warm-up rounds thrown away before counting.
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
const COUNTED_ROUNDS: usize = 20;

/// The counted rounds at most before a failing verdict.
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most times the Rust program may take what the direct program takes.
const MOST_TIMES_DIRECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Made-up account number in two pieces so no file holds it in account shape.
fn made_up_account() -> String {
    return ["0000", "00000000"].join("");
}

/// Find Node on this test process's `PATH`.
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Write one executable script into the sandbox bin folder.
fn write_script(
    path: &Path,
    body: &str,
) {
    fs::write(path, body).expect("the stand-in script must be writable");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("the stand-in script must be executable");
}

/// Write the sandbox home's AWS config and fresh role-credential cache.
fn write_credentials(home: &Path) {
    let account: String = made_up_account();
    let config: String = format!(
        "[profile {PROFILE}]\nsso_session = {SESSION_NAME}\nsso_account_id = {account}\nsso_role_name = {ROLE_NAME}\n\n[sso-session {SESSION_NAME}]\nsso_start_url = {START_URL}\nsso_region = us-east-1\n"
    );
    let aws_folder: PathBuf = home.join(".aws");
    fs::create_dir_all(aws_folder.as_path()).expect("the .aws folder must be creatable");
    fs::write(aws_folder.join("config").as_path(), config)
        .expect("the AWS config must be writable");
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
    let cache_folder: PathBuf = aws_folder.join("cli").join("cache");
    fs::create_dir_all(cache_folder.as_path()).expect("the cache folder must be creatable");
    let cache: String = format!(
        "{{\"ProviderType\":\"sso\",\"Credentials\":{{\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{FRESH_EXPIRATION}\",\"AccountId\":\"{account}\"}}}}"
    );
    fs::write(cache_folder.join(format!("{hex}.json")).as_path(), cache)
        .expect("the role-credential cache must be writable");
}

/// Write the whole sandbox around the stand-in server's port.
struct Sandbox {
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`.
    bin: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The AWS data folder both programs read.
    data_dir: PathBuf,
    /// Empty hosts file handed to both programs.
    hosts_file: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Build a sandbox with a logging `node` wrapper and an `aws` credential stand-in.
fn make_sandbox(prefix: &str) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let data_dir: PathBuf = home.join("aws-data");
    fs::create_dir_all(data_dir.join("machines").as_path())
        .expect("the AWS data folder must be creatable");
    let hosts_file: PathBuf = root.path().join("no-hosts");
    fs::write(hosts_file.as_path(), "").expect("the empty hosts file must be writable");
    write_credentials(home.as_path());
    let credentials: String = format!(
        "{{\"Version\":1,\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{FRESH_EXPIRATION}\"}}"
    );
    write_script(
        bin.join("aws").as_path(),
        format!(
            "#!/bin/sh\nif [ \"$1\" = configure ] && [ \"$2\" = export-credentials ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nprintf 'unexpected aws call %s\\n' \"$*\" >&2\nexit 1\n",
            credentials.replace('\'', "'\\''")
        )
        .as_str(),
    );
    return Sandbox {
        home,
        bin,
        records,
        data_dir,
        hosts_file,
        _root: root,
    };
}

/// The stand-in world state reset each turn.
struct SpeedWorld {
    /// Whether the machine has been terminated.
    terminated: bool,
}

/// Start a local HTTP stand-in answering the destroy's four requests.
fn start_server(world: Arc<Mutex<SpeedWorld>>) -> (u16, Arc<AtomicBool>, thread::JoinHandle<()>) {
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
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let world_for_connection: Arc<Mutex<SpeedWorld>> = Arc::clone(&world);
                    thread::spawn(move || {
                        handle_connection(stream, world_for_connection, stop_for_connection);
                        return;
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        return;
    });
    return (port, stop, handle);
}

/// Read one request and answer it from the speed world.
fn handle_connection(
    mut stream: TcpStream,
    world: Arc<Mutex<SpeedWorld>>,
    stop: Arc<AtomicBool>,
) {
    use std::io::{
        Read,
        Write,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.windows(4).any(|window| return window == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let split: usize = buffer
        .windows(4)
        .position(|window| return window == b"\r\n\r\n")
        .map(|index| return index + 4)
        .unwrap_or(buffer.len());
    let head: String = String::from_utf8_lossy(&buffer[..split]).into_owned();
    let mut first_parts = head.lines().next().unwrap_or("").split_whitespace();
    let method: String = first_parts.next().unwrap_or("").to_owned();
    let target: String = first_parts.next().unwrap_or("").to_owned();
    let mut length: usize = 0;
    for line in head.lines().skip(1) {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
            && let Ok(found) = value.trim().parse::<usize>()
        {
            length = found;
        }
    }
    let mut body_bytes: Vec<u8> = buffer[split..].to_vec();
    while body_bytes.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body_bytes.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    let body: String =
        String::from_utf8_lossy(&body_bytes[..body_bytes.len().min(length)]).into_owned();
    let answer: String = if body.contains("Action=DescribeRegions") {
        String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeRegionsResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><regionInfo><item><regionName>us-east-1</regionName></item></regionInfo></DescribeRegionsResponse>",
        )
    } else if body.contains("Action=TerminateInstances") {
        world
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .terminated = true;
        String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><TerminateInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><instancesSet/></TerminateInstancesResponse>",
        )
    } else if body.contains("Action=DescribeInstances") {
        let state: String = if world
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .terminated
        {
            String::from("terminated")
        } else {
            String::from("running")
        };
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><reservationSet><item><instancesSet><item><instanceId>{INSTANCE_ID}</instanceId><instanceState><name>{state}</name></instanceState><tagSet><item><key>Name</key><value>{FULL_NAME}</value></item><item><key>mvm</key><value>true</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>"
        )
    } else if method == "DELETE" && target.starts_with("/scheduler/") {
        String::new()
    } else {
        String::from("not found")
    };
    let response: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
        answer.len()
    );
    if !stop.load(Ordering::SeqCst) {
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }
    return;
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The real Node executable that runs today's program.
    real_node: PathBuf,
    /// The home folder both programs read.
    home: PathBuf,
    /// The folder holding the `aws` credential stand-in.
    bin: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The AWS data folder both programs read.
    data_dir: PathBuf,
    /// The empty hosts file handed to both programs.
    hosts_file: PathBuf,
    /// The local Amazon stand-in's port.
    port: u16,
    /// The speed world reset every turn.
    world: Arc<Mutex<SpeedWorld>>,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Reset the world,
    /// run the destroy once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let machine_record: String = format!(
            "{{\"name\":\"{SHORT_NAME}\",\"region\":\"{REGION}\",\"endsAt\":\"{FRESH_EXPIRATION}\",\"scheduleName\":\"{SCHEDULE_NAME}\"}}"
        );
        let provider_record: String = format!(
            "{{\"version\":1,\"provider\":\"aws\",\"state\":\"ready\",\"name\":\"{SHORT_NAME}\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00+00:00\",\"pid\":1,\"processStart\":\"0\"}}"
        );
        self.world
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .terminated = false;
        fs::write(
            self.data_dir
                .join("machines")
                .join(format!("{SHORT_NAME}.json"))
                .as_path(),
            machine_record,
        )
        .expect("the machine record must be writable");
        let _ = fs::remove_dir_all(self.records.as_path());
        fs::create_dir_all(self.records.as_path()).expect("the records folder must be creatable");
        fs::write(
            self.records.join(format!("{SHORT_NAME}.json")).as_path(),
            provider_record,
        )
        .expect("the provider record must be writable");
        let vms: PathBuf = self.home.join(".local/share/mvm/vms");
        let _ = fs::remove_dir_all(vms.as_path());
        let folder: PathBuf = vms.join(SHORT_NAME);
        fs::create_dir_all(folder.join("shared").as_path())
            .expect("the leftover folder must be creatable");
        fs::write(folder.join("shared/kept.txt").as_path(), "kept\n")
            .expect("the shared file must be writable");
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "aws", "destroy", SHORT_NAME]);
            built
        } else {
            let mut direct = Command::new(self.real_node.as_path());
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "aws", "destroy", SHORT_NAME]);
            direct
        };
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("PATH", self.bin.as_os_str());
        command.env("MVM_HOSTS_FILE", self.hosts_file.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MVM_AWS_DATA_DIR", self.data_dir.as_os_str());
        command.env(
            "MVM_AWS_API_URL",
            format!("http://127.0.0.1:{}", self.port).as_str(),
        );
        command.env("MVM_AWS_RETRY_MS", "1");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert!(
            stdout.contains("terminating mvm-yd-01 in us-east-1")
                && stdout.contains("VM yd-01 destroyed: Amazon says terminated"),
            "the timed program must print today's destroy lines: {stdout:?}"
        );
        assert!(
            stderr.is_empty()
                || stderr
                    .lines()
                    .all(|line| return line.starts_with("logger notice:")),
            "the timed program must report no failure on standard error: {stderr:?}"
        );
        return elapsed;
    }
}

/// Answering `--backend aws destroy` takes at most a quarter more time than today's program alone.
#[test]
fn aws_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let sandbox: Sandbox = make_sandbox("mvm-fast-aws-destroy-");
    let world: Arc<Mutex<SpeedWorld>> = Arc::new(Mutex::new(SpeedWorld {
        terminated: false,
    }));
    let (port, stop, handle) = start_server(Arc::clone(&world));
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        real_node: node_on_path(),
        home: sandbox.home,
        bin: sandbox.bin,
        records: sandbox.records,
        data_dir: sandbox.data_dir,
        hosts_file: sandbox.hosts_file,
        port,
        world,
        _root: sandbox._root,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DIRECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    stop.store(true, Ordering::SeqCst);
    let _ = handle.join();
    judged.expect_within("mvm --backend aws destroy answered in Rust");
}
