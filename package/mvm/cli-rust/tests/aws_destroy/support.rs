//! What:
//!     The local Amazon stand-in,
//!     sandbox and comparison helpers the AWS destroy tests share.
//! Why:
//!     Every destroy case runs both programs over one reset world and compares answers,
//!     requests and files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aws-destroy.fixture.ts: a local HTTP server, a sandbox and runBoth.
//! ```

/// Import the JSON value type that writes the stand-in's scenario and records.
use serde_json::Value;
/// Import the SHA-1 digest that names an AWS CLI role-credential cache file.
use sha1::{
    Digest as _,
    Sha1,
};
/// Import the sorted map that stores per-region refusals and one request's headers.
use std::collections::BTreeMap;
/// Import the filesystem calls that build the sandbox and read its results.
use std::fs;
/// Import the server's TCP listener and stream types.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` to make the stand-in programs executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts one program.
use std::process::{
    Command,
    Output,
};
/// Import the mutex and atomic types that share the stand-in world and stop flag.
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
/// Import the clock span type used by the hanging server.
use std::time::Duration;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
pub const BIN: &str = env!("CARGO_BIN_EXE_mvm");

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
pub const FRESH_EXPIRATION: &str = "2999-01-01T00:00:00Z";

/// Made-up expiration that is already stale.
pub const STALE_EXPIRATION: &str = "2000-01-01T00:00:00Z";

/// Made-up readiness time in a provider record.
const RECORD_CREATED_AT: &str = "2026-01-01T00:00:00Z";

/// Made-up attempt word in a provider record.
const RECORD_ATTEMPT: &str = "made-up-attempt";

/// Made-up process start tick in a provider record.
const RECORD_PROCESS_START: &str = "0";

/// Machine name used by the destroy cases.
pub const MACHINE_NAME: &str = "dev";

/// Full name Amazon's tags carry for that machine.
pub const FULL_NAME: &str = "mvm-dev";

/// Made-up instance id of the machine the destroy ends.
pub const INSTANCE_ID: &str = "i-made-up-one";

/// Made-up instance id of a second machine.
pub const INSTANCE_ID_TWO: &str = "i-made-up-two";

/// Made-up instance id of a machine carrying no mvm mark.
pub const FOREIGN_INSTANCE_ID: &str = "i-made-up-foreign";

/// The first region several cases ask.
pub const REGION: &str = "us-east-1";

/// The second region several cases ask.
pub const SECOND_REGION: &str = "eu-west-1";

/// Made-up schedule name of the machine.
pub const SCHEDULE_NAME: &str = "mvm-dev-9abcdef0";

/// Made-up schedule name of another machine.
pub const OTHER_SCHEDULE_NAME: &str = "mvm-other-12345678";

/// Made-up launch template id left by a stopped create.
pub const LEFT_TEMPLATE_ID: &str = "lt-made-up-left";

/// Made-up launch template name left by a stopped create.
pub const LEFT_TEMPLATE_NAME: &str = "mvm-dev-abcd1234";

/// Made-up launch template id of another machine.
pub const OTHER_TEMPLATE_ID: &str = "lt-made-up-other";

/// Made-up launch template name of another machine.
pub const OTHER_TEMPLATE_NAME: &str = "mvm-dev-other-abcd";

/// Made-up account number in two pieces so no file holds it in account shape.
fn made_up_account() -> String {
    return ["0000", "00000000"].join("");
}

/// One machine the stand-in lists and can terminate.
#[derive(Clone)]
pub struct Machine {
    /// Made-up instance id.
    pub id: String,
    /// Value of its `Name` tag,
    /// or nothing when it carries none.
    pub name: Option<String>,
    /// Region it stands in.
    pub region: String,
    /// Current state word.
    pub state: String,
    /// Whether it carries the `mvm=true` tag.
    pub ours: bool,
}

/// One launch template the stand-in lists.
#[derive(Clone)]
pub struct Template {
    /// Made-up template id.
    pub id: String,
    /// Made-up template name.
    pub name: String,
    /// Region it stands in.
    pub region: String,
    /// Whether it carries the `mvm=true` tag.
    pub ours: bool,
}

/// One schedule the stand-in holds.
#[derive(Clone)]
pub struct Schedule {
    /// Region it stands in.
    pub region: String,
    /// Schedule name.
    pub name: String,
}

/// What the stand-in does with a terminate request.
#[derive(Clone)]
pub enum TerminateMode {
    /// Ends the machines and reports success.
    Normal,
    /// Reports success but leaves the machines running.
    NeverTerminates,
    /// Refuses every call with one XML code and message.
    Refuse {
        /// Amazon's code.
        code: String,
        /// Amazon's message.
        message: String,
    },
    /// Refuses the first call with a 500 and succeeds after it.
    FailOnceThenOk,
    /// Accepts the call but answers text that is not XML.
    CutOff,
    /// Holds the connection until the stand-in stops.
    Hang,
}

/// What the stand-in does with a schedule delete request.
#[derive(Clone)]
pub enum ScheduleDeleteMode {
    /// Deletes the schedule when present,
    /// and refuses a missing one.
    Normal,
    /// Refuses the first call with a 500 and succeeds after it.
    FailOnceThenOk,
}

/// The whole stand-in world one case resets before each program.
#[derive(Clone)]
pub struct World {
    /// Enabled regions the stand-in lists.
    pub regions: Vec<String>,
    /// Machines the stand-in holds.
    pub machines: Vec<Machine>,
    /// Templates the stand-in holds.
    pub templates: Vec<Template>,
    /// Schedules the stand-in holds.
    pub schedules: Vec<Schedule>,
    /// How terminate requests behave.
    pub terminate: TerminateMode,
    /// How schedule delete requests behave.
    pub schedule_delete: ScheduleDeleteMode,
    /// Whether the first launch-template delete refuses with a 500.
    pub template_fails_once: bool,
    /// Whether the scheduler list answer is unreadable text.
    pub schedule_list_unreadable: bool,
    /// Whether the launch-template answer is unreadable text.
    pub templates_unreadable: bool,
    /// Per-region refusal body of `DescribeInstances`,
    /// keyed by region.
    pub describe_refusals: BTreeMap<String, String>,
    /// Terminate calls seen so far.
    pub terminate_calls: usize,
    /// Schedule delete calls seen so far.
    pub schedule_delete_calls: usize,
    /// Template delete calls seen so far.
    pub template_delete_calls: usize,
}

/// What the stand-in answers one request.
enum Reply {
    /// An HTTP answer with status,
    /// body and extra headers.
    Answer {
        /// HTTP status code.
        status: u16,
        /// Response body text.
        body: String,
        /// Extra response headers.
        headers: Vec<(String, String)>,
    },
    /// Hold the connection open until the server stops.
    Hang,
}

/// One request the stand-in server received.
#[derive(Clone)]
struct RecordedRequest {
    /// HTTP method.
    method: String,
    /// Request path and query.
    target: String,
    /// Lower-cased request headers.
    headers: BTreeMap<String, String>,
    /// Request body text.
    body: String,
}

/// A running local HTTP stand-in for Amazon.
pub struct TestServer {
    /// URL handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop and hanging workers.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Requests received in arrival order.
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
}

impl TestServer {
    /// Forget every request recorded so far.
    fn clear_requests(&self) {
        self.requests
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .clear();
    }

    /// Answer the recorded requests in arrival order,
    /// requiring every one to carry today's signature header.
    fn recorded(&self) -> Vec<String> {
        let held = self
            .requests
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        for request in held.iter() {
            let signed: bool = request
                .headers
                .get("authorization")
                .map(|value| return value.starts_with("AWS4-HMAC-SHA256 Credential="))
                .unwrap_or(false);
            assert!(
                signed,
                "every request must carry today's signature header: {:?}",
                request.headers
            );
        }
        return held.iter().map(normalized_request).collect();
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Replace one schedule delete request's random client token with `TOKEN`.
fn normalized_target(target: &str) -> String {
    let Some((head, tail)) = target.split_once("clientToken=") else {
        return target.to_owned();
    };
    let end: usize = tail.find('&').unwrap_or(tail.len());
    return format!("{head}clientToken=TOKEN{}", &tail[end..]);
}

/// One recorded request as a comparable line.
fn normalized_request(request: &RecordedRequest) -> String {
    return format!(
        "{} {} BODY={}",
        request.method,
        normalized_target(request.target.as_str()),
        request.body
    );
}

/// Start a local server answering every request through the shared world.
pub fn start_server(world: Arc<Mutex<World>>) -> TestServer {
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
    let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let requests_for_connection: Arc<Mutex<Vec<RecordedRequest>>> =
                        Arc::clone(&worker_requests);
                    let world_for_connection: Arc<Mutex<World>> = Arc::clone(&world);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            world_for_connection,
                            stop_for_connection,
                            requests_for_connection,
                        );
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
    return TestServer {
        api_url: format!("http://127.0.0.1:{port}"),
        stop,
        handle: Some(handle),
        requests,
    };
}

/// Read one HTTP request,
/// record it and answer it through the world.
fn handle_connection(
    mut stream: TcpStream,
    world: Arc<Mutex<World>>,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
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
    let mut lines = head.lines();
    let first_line: &str = lines.next().unwrap_or("");
    let mut first_parts = first_line.split_whitespace();
    let method: String = first_parts.next().unwrap_or("").to_owned();
    let target: String = first_parts.next().unwrap_or("").to_owned();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for line in lines {
        let Some((header_name, header_value)) = line.split_once(':') else {
            continue;
        };
        headers.insert(
            header_name.trim().to_ascii_lowercase(),
            header_value.trim().to_owned(),
        );
    }
    let length: usize = headers
        .get("content-length")
        .and_then(|text| return text.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body_bytes: Vec<u8> = buffer[split..].to_vec();
    while body_bytes.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body_bytes.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    let request_body: String =
        String::from_utf8_lossy(&body_bytes[..body_bytes.len().min(length)]).into_owned();
    let recorded: RecordedRequest = RecordedRequest {
        method,
        target,
        headers,
        body: request_body,
    };
    if let Ok(mut stored) = requests.lock() {
        stored.push(recorded.clone());
    }
    let reply: Reply = {
        let mut held = world
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        answer_request(&mut held, &recorded)
    };
    match reply {
        Reply::Answer {
            status,
            body,
            headers: response_headers,
        } => {
            let mut text: String = format!(
                "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n",
                body.len()
            );
            for (header_name, header_value) in response_headers {
                text.push_str(format!("{header_name}: {header_value}\r\n").as_str());
            }
            text.push_str("\r\n");
            text.push_str(body.as_str());
            let _ = stream.write_all(text.as_bytes());
            let _ = stream.flush();
        }
        Reply::Hang => {
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
    return;
}

/// Decode one URL-encoded form or query value.
fn percent_decode(text: &str) -> String {
    let bytes: Vec<u8> = text.as_bytes().to_vec();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'+' {
            out.push(b' ');
            index += 1;
            continue;
        }
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(value) = u8::from_str_radix(
                String::from_utf8_lossy(&bytes[index + 1..index + 3]).as_ref(),
                16,
            )
        {
            out.push(value);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    return String::from_utf8_lossy(out.as_slice()).into_owned();
}

/// Split one form or query string into decoded name and value pairs.
fn form_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for piece in text.split('&') {
        if piece.is_empty() {
            continue;
        }
        let (name, value) = piece.split_once('=').unwrap_or((piece, ""));
        pairs.push((percent_decode(name), percent_decode(value)));
    }
    return pairs;
}

/// Read the numbered filters of one `DescribeInstances` form body.
fn form_filters(body: &str) -> Vec<(String, Vec<String>)> {
    let mut names: BTreeMap<usize, String> = BTreeMap::new();
    let mut values: BTreeMap<usize, Vec<(usize, String)>> = BTreeMap::new();
    for (key, value) in form_pairs(body) {
        if let Some(rest) = key.strip_prefix("Filter.")
            && let Some((number, field)) = rest.split_once('.')
            && let Ok(index) = number.parse::<usize>()
        {
            if field == "Name" {
                names.insert(index, value);
            } else if let Some(value_rest) = field.strip_prefix("Value.")
                && let Ok(value_index) = value_rest.parse::<usize>()
            {
                values.entry(index).or_default().push((value_index, value));
            }
        }
    }
    let mut filters: Vec<(String, Vec<String>)> = Vec::new();
    for (index, name) in names {
        let mut ordered = values.remove(&index).unwrap_or_default();
        ordered.sort_by_key(|entry| return entry.0);
        filters.push((
            name,
            ordered.into_iter().map(|entry| return entry.1).collect(),
        ));
    }
    return filters;
}

/// The value of one tag of a stand-in machine.
fn machine_tag(
    machine: &Machine,
    key: &str,
) -> Option<String> {
    if key == "Name" {
        return machine.name.clone();
    }
    if key == "mvm" {
        return if machine.ours {
            Some(String::from("true"))
        } else {
            None
        };
    }
    return None;
}

/// Whether one machine passes every filter of a describe request.
fn machine_passes(
    machine: &Machine,
    filters: &[(String, Vec<String>)],
) -> bool {
    for (name, values) in filters {
        let passed: bool = if let Some(key) = name.strip_prefix("tag:") {
            match machine_tag(machine, key) {
                Some(value) => values.contains(&value),
                None => false,
            }
        } else if name == "instance-state-name" {
            values.contains(&machine.state)
        } else if name == "instance-id" {
            let mut accepted: Vec<&str> = Vec::new();
            for value in values {
                for one in value.split(',') {
                    accepted.push(one);
                }
            }
            accepted.contains(&machine.id.as_str())
        } else {
            false
        };
        if !passed {
            return false;
        }
    }
    return true;
}

/// XML-escape one text value for the stand-in's answers.
fn xml_escape(value: &str) -> String {
    return value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;");
}

/// An EC2 Query refusal XML body.
fn refusal_xml(
    code: &str,
    message: &str,
) -> String {
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Response><Errors><Error><Code>{}</Code><Message>{}</Message></Error></Errors></Response>",
        xml_escape(code),
        xml_escape(message)
    );
}

/// A JSON refusal answer with its error-type header.
fn json_refusal(
    code: &str,
    message: &str,
    status: u16,
) -> Reply {
    return Reply::Answer {
        status,
        body: format!(
            "{{\"Message\":{}}}",
            serde_json::to_string(message).unwrap_or_default()
        ),
        headers: vec![
            (
                String::from("content-type"),
                String::from("application/json"),
            ),
            (String::from("x-amzn-errortype"), code.to_owned()),
        ],
    };
}

/// The XML of an EC2 DescribeRegions answer.
fn regions_xml(regions: &[String]) -> String {
    let mut items: String = String::new();
    for region in regions {
        items.push_str(format!("<item><regionName>{region}</regionName></item>").as_str());
    }
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeRegionsResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><regionInfo>{items}</regionInfo></DescribeRegionsResponse>"
    );
}

/// The XML of an EC2 DescribeInstances answer for one list of machines.
fn instances_xml(machines: &[&Machine]) -> String {
    let mut items: String = String::new();
    for machine in machines {
        let mut tags: String = String::new();
        if let Some(name) = machine.name.as_ref() {
            tags.push_str(
                format!(
                    "<item><key>Name</key><value>{}</value></item>",
                    xml_escape(name)
                )
                .as_str(),
            );
        }
        if machine.ours {
            tags.push_str("<item><key>mvm</key><value>true</value></item>");
        }
        items.push_str(
            format!(
                "<item><instanceId>{}</instanceId><instanceState><name>{}</name></instanceState><tagSet>{tags}</tagSet></item>",
                xml_escape(machine.id.as_str()),
                xml_escape(machine.state.as_str())
            )
            .as_str(),
        );
    }
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><reservationSet><item><instancesSet>{items}</instancesSet></item></reservationSet></DescribeInstancesResponse>"
    );
}

/// The XML of an EC2 DescribeLaunchTemplates answer.
fn launch_templates_xml(templates: &[&Template]) -> String {
    let mut items: String = String::new();
    for template in templates {
        let mut item: String = String::from("<item>");
        if !template.id.is_empty() {
            item.push_str(
                format!(
                    "<launchTemplateId>{}</launchTemplateId>",
                    xml_escape(template.id.as_str())
                )
                .as_str(),
            );
        }
        if !template.name.is_empty() {
            item.push_str(
                format!(
                    "<launchTemplateName>{}</launchTemplateName>",
                    xml_escape(template.name.as_str())
                )
                .as_str(),
            );
        }
        item.push_str("</item>");
        items.push_str(item.as_str());
    }
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeLaunchTemplatesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><launchTemplates>{items}</launchTemplates></DescribeLaunchTemplatesResponse>"
    );
}

/// Answer one recorded request from the stand-in world.
fn answer_request(
    world: &mut World,
    request: &RecordedRequest,
) -> Reply {
    let (path, query) = request
        .target
        .split_once('?')
        .unwrap_or((request.target.as_str(), ""));
    if let Some(region) = path.strip_prefix("/ec2/") {
        return answer_ec2(world, request, region);
    }
    if let Some(rest) = path.strip_prefix("/scheduler/")
        && let Some((region, schedules_path)) = rest.split_once('/')
        && schedules_path.starts_with("schedules")
    {
        return answer_scheduler(world, request, region, schedules_path, query);
    }
    return Reply::Answer {
        status: 404,
        body: String::from("not found"),
        headers: vec![(String::from("content-type"), String::from("text/plain"))],
    };
}

/// Answer one EC2 Query request.
fn answer_ec2(
    world: &mut World,
    request: &RecordedRequest,
    region: &str,
) -> Reply {
    let form = form_pairs(request.body.as_str());
    let action: String = form
        .iter()
        .find(|pair| return pair.0 == "Action")
        .map(|pair| return pair.1.clone())
        .unwrap_or_default();
    if action == "DescribeRegions" {
        return Reply::Answer {
            status: 200,
            body: regions_xml(world.regions.as_slice()),
            headers: vec![(String::from("content-type"), String::from("text/xml"))],
        };
    }
    if action == "DescribeInstances" {
        if let Some(refusal) = world.describe_refusals.get(region) {
            let (code, message) = refusal.split_once('\n').unwrap_or(("InvalidRegion", "no"));
            return Reply::Answer {
                status: 400,
                body: refusal_xml(code, message),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
        let filters: Vec<(String, Vec<String>)> = form_filters(request.body.as_str());
        let listed: Vec<&Machine> = world
            .machines
            .iter()
            .filter(|machine| {
                return machine.region == region && machine_passes(machine, filters.as_slice());
            })
            .collect();
        return Reply::Answer {
            status: 200,
            body: instances_xml(listed.as_slice()),
            headers: vec![(String::from("content-type"), String::from("text/xml"))],
        };
    }
    if action == "TerminateInstances" {
        return answer_terminate(world, request);
    }
    if action == "DescribeLaunchTemplates" {
        if world.templates_unreadable {
            return Reply::Answer {
                status: 200,
                body: String::from("not xml"),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
        let filters: Vec<(String, Vec<String>)> = form_filters(request.body.as_str());
        let wanted_ours: bool = filters.iter().any(|pair| {
            return pair.0 == "tag:mvm" && pair.1.contains(&String::from("true"));
        });
        let listed: Vec<&Template> = world
            .templates
            .iter()
            .filter(|template| {
                return template.region == region && (!wanted_ours || template.ours);
            })
            .collect();
        return Reply::Answer {
            status: 200,
            body: launch_templates_xml(listed.as_slice()),
            headers: vec![(String::from("content-type"), String::from("text/xml"))],
        };
    }
    if action == "DeleteLaunchTemplate" {
        let template_id: String = form
            .iter()
            .find(|pair| return pair.0 == "LaunchTemplateId")
            .map(|pair| return pair.1.clone())
            .unwrap_or_default();
        if world.template_fails_once && world.template_delete_calls == 0 {
            world.template_delete_calls += 1;
            return Reply::Answer {
                status: 500,
                body: refusal_xml("InternalError", "try later"),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
        world.template_delete_calls += 1;
        world
            .templates
            .retain(|template| return template.id != template_id);
        return Reply::Answer {
            status: 200,
            body: String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DeleteLaunchTemplateResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"/>",
            ),
            headers: vec![(String::from("content-type"), String::from("text/xml"))],
        };
    }
    return Reply::Answer {
        status: 400,
        body: refusal_xml("StandInDoesNotAnswer", "the stand-in does not answer this"),
        headers: vec![(String::from("content-type"), String::from("text/xml"))],
    };
}

/// Answer one EC2 terminate request.
fn answer_terminate(
    world: &mut World,
    request: &RecordedRequest,
) -> Reply {
    let form = form_pairs(request.body.as_str());
    let mut ids: Vec<String> = Vec::new();
    for (key, value) in &form {
        if key.starts_with("InstanceId.") {
            ids.push(value.clone());
        }
    }
    let mode: TerminateMode = world.terminate.clone();
    match mode {
        TerminateMode::Hang => return Reply::Hang,
        TerminateMode::CutOff => {
            return Reply::Answer {
                status: 200,
                body: String::from("{\"cut off"),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
        TerminateMode::Refuse {
            code,
            message,
        } => {
            return Reply::Answer {
                status: 400,
                body: refusal_xml(code.as_str(), message.as_str()),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
        TerminateMode::FailOnceThenOk => {
            if world.terminate_calls == 0 {
                world.terminate_calls += 1;
                return Reply::Answer {
                    status: 500,
                    body: refusal_xml("InternalError", "try later"),
                    headers: vec![(String::from("content-type"), String::from("text/xml"))],
                };
            }
            world.terminate_calls += 1;
        }
        TerminateMode::Normal => {}
        TerminateMode::NeverTerminates => {
            return Reply::Answer {
                status: 200,
                body: String::from(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><TerminateInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><instancesSet/></TerminateInstancesResponse>",
                ),
                headers: vec![(String::from("content-type"), String::from("text/xml"))],
            };
        }
    }
    for machine in world.machines.iter_mut() {
        if ids.contains(&machine.id) {
            machine.state = String::from("terminated");
        }
    }
    return Reply::Answer {
        status: 200,
        body: String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><TerminateInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><instancesSet/></TerminateInstancesResponse>",
        ),
        headers: vec![(String::from("content-type"), String::from("text/xml"))],
    };
}

/// Answer one scheduler request.
fn answer_scheduler(
    world: &mut World,
    request: &RecordedRequest,
    region: &str,
    schedules_path: &str,
    query: &str,
) -> Reply {
    if request.method == "GET" {
        if world.schedule_list_unreadable {
            return Reply::Answer {
                status: 200,
                body: String::from("not json"),
                headers: vec![(
                    String::from("content-type"),
                    String::from("application/json"),
                )],
            };
        }
        let mut prefix: String = String::new();
        for (name, value) in form_pairs(query) {
            if name == "NamePrefix" {
                prefix = value;
            }
        }
        let mut entries: Vec<String> = Vec::new();
        for schedule in world.schedules.iter() {
            if schedule.region == region && schedule.name.starts_with(prefix.as_str()) {
                entries.push(format!(
                    "{{\"Name\":{}}}",
                    serde_json::to_string(&schedule.name).unwrap_or_default()
                ));
            }
        }
        return Reply::Answer {
            status: 200,
            body: format!("{{\"Schedules\":[{}]}}", entries.join(",")),
            headers: vec![(
                String::from("content-type"),
                String::from("application/json"),
            )],
        };
    }
    if request.method != "DELETE" {
        return Reply::Answer {
            status: 200,
            body: String::from("{\"Schedules\":[]}"),
            headers: vec![(
                String::from("content-type"),
                String::from("application/json"),
            )],
        };
    }
    let name: String = percent_decode(schedules_path.strip_prefix("schedules/").unwrap_or(""));
    let mode: ScheduleDeleteMode = world.schedule_delete.clone();
    if let ScheduleDeleteMode::FailOnceThenOk = mode {
        if world.schedule_delete_calls == 0 {
            world.schedule_delete_calls += 1;
            return json_refusal("InternalServerException", "try later", 500);
        }
        world.schedule_delete_calls += 1;
    }
    let existed: bool = world
        .schedules
        .iter()
        .any(|schedule| return schedule.region == region && schedule.name == name);
    if existed {
        world
            .schedules
            .retain(|schedule| return !(schedule.region == region && schedule.name == name));
        return Reply::Answer {
            status: 200,
            body: String::new(),
            headers: vec![(
                String::from("content-type"),
                String::from("application/json"),
            )],
        };
    }
    return json_refusal("ResourceNotFoundException", "Schedule does not exist.", 400);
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

/// One case's disposable folder and stand-in programs.
pub struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    pub home: PathBuf,
    /// The only folder on both programs' `PATH`.
    pub bin: PathBuf,
    /// The provider-record folder both programs read.
    pub records: PathBuf,
    /// The AWS data folder both programs read.
    pub data_dir: PathBuf,
    /// Empty hosts file handed to both programs.
    hosts_file: PathBuf,
    /// File the `node` wrapper writes when anything starts it.
    node_marker: PathBuf,
    /// File the stand-in `aws` script appends non-credential calls to.
    aws_log: PathBuf,
}

/// Build a sandbox with a logging `node` wrapper and an `aws` stand-in.
pub fn make_sandbox(
    prefix: &str,
    schedules_answer: Option<&str>,
) -> Sandbox {
    return make_sandbox_inner(prefix, schedules_answer, None);
}

/// Build a sandbox whose `aws` stand-in also answers launch-template reads.
pub fn make_sandbox_with_template_answer(
    prefix: &str,
    templates_answer: &str,
) -> Sandbox {
    return make_sandbox_inner(prefix, None, Some(templates_answer));
}

/// Build a sandbox with optional `aws` stand-in answers.
fn make_sandbox_inner(
    prefix: &str,
    schedules_answer: Option<&str>,
    templates_answer: Option<&str>,
) -> Sandbox {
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
    let hosts_file: PathBuf = root.path().join("no-hosts");
    fs::write(hosts_file.as_path(), "").expect("the empty hosts file must be writable");
    let node_marker: PathBuf = root.path().join("node-started");
    let aws_log: PathBuf = root.path().join("aws-calls");
    let real_node: PathBuf = node_on_path();
    write_script(
        bin.join("node").as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nexec \"{}\" \"$@\"\n",
            node_marker.display(),
            real_node.display()
        )
        .as_str(),
    );
    let credentials: String = format!(
        "{{\"Version\":1,\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{FRESH_EXPIRATION}\"}}"
    );
    let schedules_branch: String = match schedules_answer {
        Some(answer) => format!(
            "if [ \"$1\" = scheduler ] && [ \"$2\" = list-schedules ]; then\n  printf '%s' '{}'\n  exit 0\nfi\n",
            answer.replace('\'', "'\\''")
        ),
        None => String::new(),
    };
    let templates_branch: String = match templates_answer {
        Some(answer) => format!(
            "if [ \"$1\" = ec2 ] && [ \"$2\" = describe-launch-templates ]; then\n  printf '%s' '{}'\n  exit 0\nfi\n",
            answer.replace('\'', "'\\''")
        ),
        None => String::new(),
    };
    write_script(
        bin.join("aws").as_path(),
        format!(
            "#!/bin/sh\nif [ \"$1\" = configure ] && [ \"$2\" = export-credentials ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nprintf '%s\\n' \"$*\" >> \"{}\"\n{}{}printf 'unexpected aws call %s\\n' \"$*\" >&2\nexit 1\n",
            credentials.replace('\'', "'\\''"),
            aws_log.display(),
            schedules_branch,
            templates_branch
        )
        .as_str(),
    );
    return Sandbox {
        _root: root,
        home,
        bin,
        records,
        data_dir,
        hosts_file,
        node_marker,
        aws_log,
    };
}

/// Write a plain Identity Center profile and one fresh or stale role-credential cache file.
fn write_credentials(
    sandbox: &Sandbox,
    expiration: &str,
) {
    let account: String = made_up_account();
    let config: String = format!(
        "[profile {PROFILE}]\nsso_session = {SESSION_NAME}\nsso_account_id = {account}\nsso_role_name = {ROLE_NAME}\n\n[sso-session {SESSION_NAME}]\nsso_start_url = {START_URL}\nsso_region = us-east-1\n"
    );
    let aws_folder: PathBuf = sandbox.home.join(".aws");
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
        "{{\"ProviderType\":\"sso\",\"Credentials\":{{\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{expiration}\",\"AccountId\":\"{account}\"}}}}"
    );
    fs::write(cache_folder.join(format!("{hex}.json")).as_path(), cache)
        .expect("the role-credential cache must be writable");
}

/// Write one AWS machine record both programs read for region and schedule.
pub fn write_machine_record(
    sandbox: &Sandbox,
    name: &str,
    region: &str,
    schedule: Option<&str>,
) {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("region".to_owned(), Value::from(region));
    record.insert("endsAt".to_owned(), Value::from(FRESH_EXPIRATION));
    if let Some(schedule_name) = schedule {
        record.insert("scheduleName".to_owned(), Value::from(schedule_name));
    }
    let path: PathBuf = sandbox
        .data_dir
        .join("machines")
        .join(format!("{name}.json"));
    fs::write(path.as_path(), Value::Object(record).to_string())
        .expect("the machine record must be writable");
}

/// Write one plain provider record for the AWS backend.
pub fn write_provider_record(
    sandbox: &Sandbox,
    name: &str,
    provider: &str,
) {
    let record: String = format!(
        "{{\"version\":1,\"provider\":\"{provider}\",\"state\":\"ready\",\"name\":\"{name}\",\"attempt\":\"{RECORD_ATTEMPT}\",\"createdAt\":\"{RECORD_CREATED_AT}\",\"pid\":1,\"processStart\":\"{RECORD_PROCESS_START}\"}}"
    );
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    fs::write(
        sandbox.records.join(format!("{name}.json")).as_path(),
        record,
    )
    .expect("the provider record must be writable");
}

/// Write one leftover folder with one shared file and no local machine record.
pub fn write_leftover_folder(
    sandbox: &Sandbox,
    name: &str,
) {
    let folder: PathBuf = sandbox.home.join(".local/share/mvm/vms").join(name);
    fs::create_dir_all(folder.join("shared").as_path())
        .expect("the leftover folder must be creatable");
    fs::write(folder.join("shared/kept.txt").as_path(), "kept\n")
        .expect("the shared file must be writable");
}

/// Write one local machine folder holding a disk and metadata.
pub fn write_local_machine_folder(
    sandbox: &Sandbox,
    name: &str,
) {
    let folder: PathBuf = sandbox.home.join(".local/share/mvm/vms").join(name);
    fs::create_dir_all(folder.as_path()).expect("the machine folder must be creatable");
    fs::write(folder.join("disk.qcow2").as_path(), "disk\n")
        .expect("the disk file must be writable");
    fs::write(folder.join("meta.json").as_path(), "{}")
        .expect("the metadata file must be writable");
}

/// Replace every logger timestamp with `TIME` and drop logger notices.
fn normalized_logs(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("logger notice:") {
            continue;
        }
        let mut handled = false;
        for level in ["[info] [", "[warn] ["] {
            if let Some(rest) = line.strip_prefix(level)
                && let Some(end) = rest.find("] ")
            {
                out.push_str(level);
                out.push_str("TIME] ");
                out.push_str(&rest[end + 2..]);
                handled = true;
                break;
            }
        }
        if !handled {
            out.push_str(line);
        }
    }
    return out;
}

/// Read every path and file under a folder,
/// sorted.
fn walk_entries(
    root: &Path,
    current: &Path,
    entries: &mut Vec<(String, bool, Vec<u8>)>,
) {
    let mut names: Vec<PathBuf> = match fs::read_dir(current) {
        Ok(found) => found.flatten().map(|entry| return entry.path()).collect(),
        Err(_) => return,
    };
    names.sort();
    for path in names {
        let relative: String = path
            .strip_prefix(root)
            .expect("a walked path stands under the root")
            .to_string_lossy()
            .into_owned();
        let metadata =
            fs::symlink_metadata(path.as_path()).expect("a walked entry must be readable");
        if metadata.is_dir() {
            entries.push((relative, true, Vec::new()));
            walk_entries(root, path.as_path(), entries);
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("a walked file must be readable");
            entries.push((relative, false, bytes));
        }
    }
}

/// The files and paths under one home folder.
fn home_snapshot(home: &Path) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(home, home, &mut entries);
    return entries;
}

/// The sorted file names and bytes in one provider-record folder.
fn record_snapshot(records: &Path) -> Vec<(String, Vec<u8>)> {
    let entries = match fs::read_dir(records) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("the record folder must be readable: {error}"),
    };
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::new();
    for item in entries.flatten() {
        let path: PathBuf = item.path();
        if path.is_file() {
            let name: String = item.file_name().to_string_lossy().into_owned();
            let bytes: Vec<u8> =
                fs::read(path.as_path()).expect("a file in the record folder must be readable");
            snapshot.push((name, bytes));
        }
    }
    snapshot.sort();
    return snapshot;
}

/// The world's machines,
/// schedules and templates as sorted lines both runs must share.
fn world_after(world: &World) -> String {
    let mut lines: Vec<String> = Vec::new();
    for machine in world.machines.iter() {
        lines.push(format!(
            "machine {} {} {}",
            machine.id, machine.region, machine.state
        ));
    }
    for schedule in world.schedules.iter() {
        lines.push(format!("schedule {} {}", schedule.region, schedule.name));
    }
    for template in world.templates.iter() {
        lines.push(format!(
            "template {} {} {}",
            template.id, template.region, template.name
        ));
    }
    lines.sort();
    return lines.join("\n");
}

/// One program's complete result and world after its destroy ran.
pub struct Snapshot {
    /// Exit status the program reported.
    pub status: Option<i32>,
    /// Standard output with logger timestamps replaced.
    pub stdout: String,
    /// Standard error with logger timestamps replaced.
    pub stderr: String,
    /// Recorded requests in arrival order.
    pub requests: Vec<String>,
    /// Every path and file left under the home folder.
    pub home: Vec<(String, bool, Vec<u8>)>,
    /// Every file left in the provider-record folder.
    pub records: Vec<(String, Vec<u8>)>,
    /// Non-credential `aws` command calls,
    /// sorted by line.
    pub aws_calls: Vec<String>,
    /// World machines,
    /// schedules and templates after the run.
    pub world_after: String,
}

/// Build the command that runs one of the two programs.
fn program_command(
    program: &Path,
    leading: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(leading);
    command.args(["--backend", "aws"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_HOSTS_FILE", sandbox.hosts_file.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_AWS_DATA_DIR", sandbox.data_dir.as_os_str());
    command.env("MVM_AWS_API_URL", api_url);
    command.env("MVM_AWS_RETRY_MS", "1");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return super::file_sink_off::with_file_sink_off(command);
}

/// Reset one sandbox and its stand-in world before a program runs.
fn prepare(
    sandbox: &Sandbox,
    world: &Arc<Mutex<World>>,
    initial: &World,
    setup: &dyn Fn(&Sandbox),
    expiration: &str,
) {
    let _ = fs::remove_dir_all(sandbox.home.as_path());
    let _ = fs::remove_dir_all(sandbox.records.as_path());
    let _ = fs::remove_file(sandbox.node_marker.as_path());
    let _ = fs::remove_file(sandbox.aws_log.as_path());
    fs::create_dir_all(sandbox.home.as_path()).expect("the home folder must be creatable");
    fs::create_dir_all(sandbox.records.as_path()).expect("the records folder must be creatable");
    fs::create_dir_all(sandbox.data_dir.join("machines").as_path())
        .expect("the AWS machine records folder must be creatable");
    write_credentials(sandbox, expiration);
    setup(sandbox);
    *world
        .lock()
        .unwrap_or_else(|error| return error.into_inner()) = initial.clone();
}

/// Run one program over a freshly prepared world and snapshot its answer and world.
fn run_one(
    program: &Path,
    leading: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    world: &Arc<Mutex<World>>,
    initial: &World,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
    expiration: &str,
) -> Snapshot {
    prepare(sandbox, world, initial, setup, expiration);
    server.clear_requests();
    let output: Output = program_command(
        program,
        leading,
        args,
        sandbox,
        server.api_url.as_str(),
        extra_env,
    )
    .output()
    .expect("the program must start");
    let mut aws_calls: Vec<String> = fs::read_to_string(sandbox.aws_log.as_path())
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    aws_calls.sort();
    let stand: String = {
        let held = world
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        world_after(&held)
    };
    return Snapshot {
        status: output.status.code(),
        stdout: normalized_logs(String::from_utf8_lossy(output.stdout.as_slice()).as_ref()),
        stderr: normalized_logs(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
        requests: server.recorded(),
        home: home_snapshot(sandbox.home.as_path()),
        records: record_snapshot(sandbox.records.as_path()),
        aws_calls,
        world_after: stand,
    };
}

/// Run both programs over the same prepared world and compare every result.
pub fn check_both_in(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    world: &Arc<Mutex<World>>,
    initial: &World,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
    expiration: &str,
    ordered_requests: bool,
) -> Snapshot {
    let rust_snapshot: Snapshot = run_one(
        Path::new(BIN),
        &[],
        args,
        sandbox,
        server,
        world,
        initial,
        setup,
        extra_env,
        expiration,
    );
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node"
    );
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_snapshot: Snapshot = run_one(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        server,
        world,
        initial,
        setup,
        extra_env,
        expiration,
    );
    assert_eq!(
        (
            rust_snapshot.status,
            rust_snapshot.stdout.as_str(),
            rust_snapshot.stderr.as_str()
        ),
        (
            ts_snapshot.status,
            ts_snapshot.stdout.as_str(),
            ts_snapshot.stderr.as_str()
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        rust_snapshot.stdout,
        rust_snapshot.stderr,
        ts_snapshot.stdout,
        ts_snapshot.stderr
    );
    if ordered_requests {
        assert_eq!(
            rust_snapshot.requests, ts_snapshot.requests,
            "both programs must send the same requests in the same order for {name}"
        );
    } else {
        let mut rust_sorted: Vec<String> = rust_snapshot.requests.clone();
        let mut ts_sorted: Vec<String> = ts_snapshot.requests.clone();
        rust_sorted.sort();
        ts_sorted.sort();
        assert_eq!(
            rust_sorted, ts_sorted,
            "both programs must send the same requests for {name}"
        );
    }
    assert_eq!(
        rust_snapshot.aws_calls, ts_snapshot.aws_calls,
        "both programs must run the same aws command calls for {name}"
    );
    assert_eq!(
        rust_snapshot.home, ts_snapshot.home,
        "both programs must leave the same home files for {name}"
    );
    assert_eq!(
        rust_snapshot.records, ts_snapshot.records,
        "both programs must leave the same provider records for {name}"
    );
    assert_eq!(
        rust_snapshot.world_after, ts_snapshot.world_after,
        "both programs must leave the same stand-in world for {name}"
    );
    return rust_snapshot;
}

/// Run the Rust program on a plain call and require it to hand over and start Node.
pub fn check_hand_over_in(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    world: &Arc<Mutex<World>>,
    initial: &World,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
    expiration: &str,
) -> Snapshot {
    let rust_snapshot: Snapshot = run_one(
        Path::new(BIN),
        &[],
        args,
        sandbox,
        server,
        world,
        initial,
        setup,
        extra_env,
        expiration,
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must hand {name} over to Node"
    );
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_snapshot: Snapshot = run_one(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        server,
        world,
        initial,
        setup,
        extra_env,
        expiration,
    );
    assert_eq!(
        (
            rust_snapshot.status,
            rust_snapshot.stdout.as_str(),
            rust_snapshot.stderr.as_str()
        ),
        (
            ts_snapshot.status,
            ts_snapshot.stdout.as_str(),
            ts_snapshot.stderr.as_str()
        ),
        "the handed-over and direct answers for {name} must match"
    );
    return rust_snapshot;
}

/// An empty world whose regions answer with nothing.
pub fn empty_world() -> World {
    return World {
        regions: vec![String::from(REGION), String::from(SECOND_REGION)],
        machines: Vec::new(),
        templates: Vec::new(),
        schedules: Vec::new(),
        terminate: TerminateMode::Normal,
        schedule_delete: ScheduleDeleteMode::Normal,
        template_fails_once: false,
        schedule_list_unreadable: false,
        templates_unreadable: false,
        describe_refusals: BTreeMap::new(),
        terminate_calls: 0,
        schedule_delete_calls: 0,
        template_delete_calls: 0,
    };
}

/// A world with the one named machine in the first region.
pub fn world_with_machine() -> World {
    let mut world: World = empty_world();
    world.regions = vec![String::from(REGION)];
    world.machines.push(Machine {
        id: String::from(INSTANCE_ID),
        name: Some(String::from(FULL_NAME)),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    return world;
}

/// Count recorded requests whose line carries one word.
pub fn count_requests(
    snapshot: &Snapshot,
    word: &str,
) -> usize {
    return snapshot
        .requests
        .iter()
        .filter(|line| return line.contains(word))
        .count();
}
