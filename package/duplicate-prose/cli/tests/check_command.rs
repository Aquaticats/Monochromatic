#![cfg(unix)]

//! What:
//!     Binary-boundary tests for `duplicate-prose check` against a loopback stand-in server.
//! Why:
//!     A check reads a change against the merge base,
//!     embeds and scores only through stored answers,
//!     applies both thresholds and dismissals,
//!     and must work in a fixture repository without reaching real Voyage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkCommand.test.ts: fixture repo, loopback HTTP stand-in, built duplicate-prose binary
//! ```

use monochromatic_empty_home as _;

/// Import the statement cutter so planted statement scores use the exact texts step 5 asks.
/// What:
///     `statements_of_place` cuts a place into the statements step 5 compares;
///     its sibling `Place` holds whole places.
/// Why:
///     Fixtures plant `says` scores under the same statement texts the check reads.
use monochromatic_duplicate_prose::statements::statements_of_place;
/// Import the crate's public names and settings.
/// What:
///     The database names,
///     model and instruction names,
///     check and report thresholds,
///     identification width and word minimum come from the library;
///     their siblings are the private module helpers.
/// Why:
///     Tests derive every fixture key and expected value from these named settings.
use monochromatic_duplicate_prose::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    GROUP_ID_HEX_DIGITS,
    IGNORE_FILE_NAME,
    MINIMUM_PASSAGE_WORDS,
    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    PLACE_RULE_SECOND_PASS_AT_LEAST,
    PLACE_RULE_SHOW_CUTOFF,
    PlacePairAnswer,
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
    SCHEMA_VERSION,
    VOYAGE_API_KEY_ENV,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_MODEL,
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_VECTOR_WIDTH,
    evaluate_stored_place_pair,
};
/// Import the vector collection that quantizes fixture vectors.
/// What:
///     `Vectors::add_f32` and `bytes_of` are the one place that turns float vectors into signed bytes;
///     its sibling is `Neighbour`.
/// Why:
///     Fixture vectors must match what `embed` stores.
use monochromatic_nearest_vectors::Vectors;
/// Import the SQLite connection and parameter macro.
/// What:
///     `Connection` opens and locks the fixture database and `params!` binds query values;
///     their sibling `Transaction` groups writes.
/// Why:
///     Tests plant rows,
///     inspect stored answers and simulate another writer.
use rusqlite::{
    Connection,
    params,
};
/// Import the JSON serializer derive and value reader.
/// What:
///     `Serialize` writes stand-in Voyage answers without `serde_json::json!`,
///     and `Value` reads printed JSON lines;
///     their sibling `Deserialize` reads typed fields.
/// Why:
///     The server answers Voyage-shaped JSON and tests check the check output contract.
use serde::Serialize;
use serde_json::Value;
/// Import the SHA-256 hasher for database keys.
/// What:
///     `Sha256::digest` hashes one passage text into the 32-byte key;
///     its sibling `Sha1` has a shorter digest.
/// Why:
///     Fixture score rows must use the same key the check reads.
use sha2::{
    Digest,
    Sha256,
};
/// Import the owned OS string type for PATH values.
/// What:
///     `OsString` owns a PATH value without forcing UTF-8;
///     its sibling `String` is UTF-8 text only.
/// Why:
///     PATH is built from the fixture bin folder and the inherited PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.PATH is a string.
/// ```
use std::ffi::OsString;
/// Import file operations for fixture files and executable permissions.
/// What:
///     `std::fs` writes fixture files and folders;
///     its sibling `std::fs::File` is an open handle.
/// Why:
///     Each test builds a tiny Git checkout and a stand-in `file-enforcer`.
use std::fs;
/// Import the stream traits for the test HTTP server.
/// What:
///     `Read` reads request bytes from a socket and `Write` writes the stand-in answer;
///     their sibling `BufReader` adds buffering.
/// Why:
///     The server parses one HTTP/1.1 request and sends one response per connection.
use std::io::{
    Read,
    Write,
};
/// Import the loopback listener and stream types.
/// What:
///     `TcpListener` accepts test connections on 127.0.0.1 and `TcpStream` carries one request;
///     their sibling `UdpSocket` is connectionless.
/// Why:
///     Every test reaches a server it starts itself and never real Voyage.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` for setting the stand-in script executable.
/// What:
///     `set_mode(0o755)` sets the permission bits a shell script needs;
///     its siblings describe owner and group bits separately.
/// Why:
///     The operating system starts the stand-in script only when its executable bit is set.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path type.
/// What:
///     `PathBuf` owns a file-system path;
///     its sibling `Path` borrows one.
/// Why:
///     Fixture folders own their repo and bin paths.
use std::path::PathBuf;
/// Import the child process types.
/// What:
///     `Command` starts Git and the built command,
///     `Output` holds its streams and status,
///     and `Stdio::piped` captures them;
///     their sibling `Child` is a running process.
/// Why:
///     The busy-database test needs a running check child while another connection holds a lock.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the shared stop flag and synchronization types.
/// What:
///     `Arc` shares ownership across threads,
///     `Mutex` guards the request list,
///     and `AtomicBool` holds the server stop flag;
///     their siblings are single-threaded `Rc` and `RefCell`.
/// Why:
///     The server runs on its own thread and tests read its recorded requests.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the thread spawn and join handle.
/// What:
///     `thread::spawn` starts the server thread and `JoinHandle::join` waits for it to end;
///     its sibling `thread::sleep` pauses the test while it holds a lock.
/// Why:
///     Dropping a server closes its listener and joins its thread.
use std::thread::{
    self,
    JoinHandle,
};
/// Import the time span type.
/// What:
///     `Duration` is a length of time;
///     its sibling `Instant` is a monotonic clock reading.
/// Why:
///     The busy-database test holds its lock for a measurable span before releasing it.
use std::time::Duration;
/// Import the disposable folder builder.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory,
///     and `TempDir` deletes it when dropped;
///     its sibling `tempdir()` uses the system temporary folder.
/// Why:
///     A failed assertion must not leave a fixture repository behind.
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     The stand-in key the tests send when a key is needed.
/// Why:
///     The secret command provides a predictable stand-in and the tool sends it unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_KEY = 'stand-in-for-DUPLICATE_PROSE_VOYAGE_API_KEY';
/// ```
const STAND_IN_KEY: &str = "stand-in-for-DUPLICATE_PROSE_VOYAGE_API_KEY";

/// What:
///     The name of the Git wrapper this repository puts on PATH.
/// Why:
///     The wrapper starts its version line with it,
///     takes its own commands after it,
///     and names its folder in the runtime folder with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_WRAPPER = 'monochromatic-git-policy-cli';
/// ```
const GIT_WRAPPER: &str = "monochromatic-git-policy-cli";

/// What:
///     A fixture settings file with no exclusions and no never-compared pairs.
/// Why:
///     Most check tests need the plain settings shape without pattern rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_SETTINGS = '{ "excludedPatterns": [], "neverComparedPairs": [] }';
/// ```
const EMPTY_SETTINGS: &str = "{\n  // No exclusions in this fixture.\n  \"excludedPatterns\": [],\n  // No pairs in this fixture.\n  \"neverComparedPairs\": []\n}\n";

/// What:
///     Stand-in token counts for embedding and reranking answers.
/// Why:
///     Made-up boundary values let tests check cost rows;
///     they are not Voyage captures and no claim about real token behaviour rests on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMBEDDING_TOKENS = 23;
/// const RERANK_TOKENS = 31;
/// ```
const EMBEDDING_TOKENS: u64 = 23;
const RERANK_TOKENS: u64 = 31;

/// What:
///     One request the stand-in server received.
/// Why:
///     Tests assert the endpoint path and JSON body the binary sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedRequest = { path: string; body: Record<string, unknown> };
/// ```
#[derive(Clone, Debug)]
struct RecordedRequest {
    /// The request path,
    /// such as `/v1/rerank` or `/v1/embeddings`.
    path: String,
    /// The parsed JSON request body.
    body: Value,
}

/// What:
///     Reads request fields the check tests compare.
/// Why:
///     Tests check which texts were embedded and which pairs were reranked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordedRequest { inputTexts(); queryText(); documentTexts(); model(); }
/// ```
impl RecordedRequest {
    /// Returns the request's `input` strings in order.
    fn input_texts(&self) -> Vec<String> {
        let Some(items) = self.body.get("input").and_then(Value::as_array) else {
            return Vec::new();
        };
        return items
            .iter()
            .map(|item| return item.as_str().unwrap_or_default().to_string())
            .collect();
    }

    /// Returns the request's `query` string.
    fn query_text(&self) -> String {
        return self
            .body
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
    }

    /// Returns the request's `documents` strings in order.
    fn document_texts(&self) -> Vec<String> {
        let Some(items) = self.body.get("documents").and_then(Value::as_array) else {
            return Vec::new();
        };
        return items
            .iter()
            .map(|item| return item.as_str().unwrap_or_default().to_string())
            .collect();
    }

    /// Returns the request's `model` string.
    fn model(&self) -> String {
        return self
            .body
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
    }
}

/// What:
///     One stand-in HTTP response.
/// Why:
///     The handler decides the status and JSON body for each request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerReply = { status: number; body: string };
/// ```
struct ServerReply {
    /// The HTTP status code to send.
    status: u16,
    /// The response body text.
    body: String,
}

/// What:
///     Builds successful stand-in responses.
/// Why:
///     Every test needs Voyage-shaped JSON with status 200.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServerReply { static ok(body: string): ServerReply; }
/// ```
impl ServerReply {
    /// Makes a 200 response with the given body.
    fn ok(body: String) -> ServerReply {
        return ServerReply {
            status: 200,
            body,
        };
    }
}

/// What:
///     The handler closure type of the test server.
/// Why:
///     Each test scripts the response for each request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handler = (request: RecordedRequest, index: number) => ServerReply;
/// ```
type Handler = Box<dyn Fn(&RecordedRequest, usize) -> ServerReply + Send + 'static>;

/// What:
///     One loopback HTTP server started and stopped by a test.
/// Why:
///     Tests need real HTTP responses on 127.0.0.1 without touching Voyage or the network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestServer { port: number; requests: RecordedRequest[]; close(): void; }
/// ```
struct TestServer {
    /// The loopback port the server listens on.
    port: u16,
    /// Every request received,
    /// in arrival order.
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    /// The stop flag shared with the accept loop.
    stop: Arc<AtomicBool>,
    /// The server thread handle,
    /// joined on drop.
    handle: Option<JoinHandle<()>>,
}

/// What:
///     Starts,
///     records and answers requests for one test.
/// Why:
///     Keeping the server lifecycle in one type makes every test stop its listener and thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestServer { static start(handler: Handler): TestServer; close(): void; }
/// ```
impl TestServer {
    /// Binds 127.0.0.1:0 and starts the server thread with the chosen handler.
    fn start(
        handler: impl Fn(&RecordedRequest, usize) -> ServerReply + Send + 'static
    ) -> TestServer {
        let listener: TcpListener =
            TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback listener");
        let port: u16 = listener
            .local_addr()
            .expect("read the loopback port")
            .port();
        let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
        let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let thread_stop: Arc<AtomicBool> = Arc::clone(&stop);
        let boxed: Handler = Box::new(handler);
        let handle: JoinHandle<()> = thread::spawn(move || {
            for incoming in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let mut stream: TcpStream = match incoming {
                    Ok(stream) => stream,
                    Err(_) => break,
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let Some(request) = read_http_request(&mut stream) else {
                    continue;
                };
                let index: usize = {
                    let mut list = recorded.lock().expect("lock the request list");
                    let position: usize = list.len();
                    list.push(request.clone());
                    position
                };
                let reply: ServerReply = boxed(&request, index);
                let _ = write_http_reply(&mut stream, &reply);
            }
        });
        return TestServer {
            port,
            requests,
            stop,
            handle: Some(handle),
        };
    }

    /// Returns the rerank endpoint URL for this server.
    fn rerank_endpoint(&self) -> String {
        return format!("http://127.0.0.1:{}/v1/rerank", self.port);
    }

    /// Returns a copy of every recorded request.
    fn recorded_requests(&self) -> Vec<RecordedRequest> {
        return self.requests.lock().expect("lock the request list").clone();
    }
}

/// What:
///     Stops the server thread and closes its listener when the test ends.
/// Why:
///     No test leaves a listener or a server thread behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // afterEach(() => server.close())
/// ```
impl Drop for TestServer {
    /// Stops the accept loop and joins the thread.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// What:
///     Finds the end of an HTTP header block.
/// Why:
///     The server reads bytes until the blank line and then reads Content-Length body bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findHeaderEnd(bytes: Uint8Array): number | undefined
/// ```
fn find_header_end(bytes: &[u8]) -> Option<usize> {
    return bytes
        .windows(4)
        .position(|window| return window == b"\r\n\r\n");
}

/// What:
///     Reads one HTTP/1.1 request from a test connection.
/// Why:
///     The server records the path and JSON body the binary sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readHttpRequest(stream: TcpStream): RecordedRequest | undefined { ... }
/// ```
fn read_http_request(stream: &mut TcpStream) -> Option<RecordedRequest> {
    let mut collected: Vec<u8> = Vec::new();
    let mut buffer: [u8; 4096] = [0; 4096];
    let header_end: usize;
    loop {
        let read: usize = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return None;
        }
        collected.extend_from_slice(&buffer[..read]);
        if let Some(position) = find_header_end(collected.as_slice()) {
            header_end = position;
            break;
        }
    }
    let header_text: &str = std::str::from_utf8(&collected[..header_end]).ok()?;
    let mut lines = header_text.lines();
    let request_line: &str = lines.next().unwrap_or("");
    let path: String = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_string();
    let mut content_length: usize = 0;
    for line in lines {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = value.trim().parse::<usize>().unwrap_or(0);
        }
    }
    let body_start: usize = header_end + 4;
    while collected.len() < body_start + content_length {
        let read: usize = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return None;
        }
        collected.extend_from_slice(&buffer[..read]);
    }
    let body_bytes: &[u8] = &collected[body_start..body_start + content_length];
    let body: Value = serde_json::from_slice(body_bytes).unwrap_or(Value::Null);
    return Some(RecordedRequest {
        path,
        body,
    });
}

/// What:
///     Writes one HTTP/1.1 response to a test connection.
/// Why:
///     The binary's HTTP client expects status,
///     Content-Length and a JSON body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeHttpReply(stream: TcpStream, reply: ServerReply): void { ... }
/// ```
fn write_http_reply(
    stream: &mut TcpStream,
    reply: &ServerReply,
) -> std::io::Result<()> {
    let reason: &str = if reply.status == 200 { "OK" } else { "Status" };
    let head: String = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.body.len()
    );
    stream.write_all(head.as_bytes())?;
    return stream.write_all(reply.body.as_bytes());
}

/// What:
///     One embedding entry of a stand-in Voyage answer.
/// Why:
///     Voyage returns each requested text's vector under `data` with its index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingItem = { index: number; embedding: number[] };
/// ```
#[derive(Serialize)]
struct EmbeddingItem {
    /// Zero-based position of the text in the request input.
    index: usize,
    /// The float numbers of this stand-in vector.
    embedding: Vec<f32>,
}

/// What:
///     One rerank entry of a stand-in Voyage answer.
/// Why:
///     Voyage returns each requested document's index and relevance score under `data`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankItem = { index: number; relevance_score: number };
/// ```
#[derive(Serialize)]
struct RerankItem {
    /// Zero-based position of the scored document in the request list.
    index: usize,
    /// The relevance score this stand-in returns for that document.
    relevance_score: f64,
}

/// What:
///     The usage section of a stand-in answer.
/// Why:
///     The tool reads `usage.total_tokens` for its cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerUsage = { total_tokens: number };
/// ```
#[derive(Serialize)]
struct AnswerUsage {
    /// The token total reported by this stand-in answer.
    total_tokens: u64,
}

/// What:
///     One complete embedding answer body.
/// Why:
///     The fields match the documented `data` and `usage` shape the tool reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingAnswerBody = { data: EmbeddingItem[]; usage: AnswerUsage };
/// ```
#[derive(Serialize)]
struct EmbeddingAnswerBody {
    /// One vector per requested text.
    data: Vec<EmbeddingItem>,
    /// The usage of this stand-in answer.
    usage: AnswerUsage,
}

/// What:
///     One complete rerank answer body.
/// Why:
///     The fields match the documented `data` and `usage` shape the tool reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankAnswerBody = { data: RerankItem[]; usage: AnswerUsage };
/// ```
#[derive(Serialize)]
struct RerankAnswerBody {
    /// One score per requested document.
    data: Vec<RerankItem>,
    /// The usage of this stand-in answer.
    usage: AnswerUsage,
}

/// What:
///     Builds one vector of the model width along one axis.
/// Why:
///     Tests need deterministic vectors whose nearest neighbours are known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function axisVector(axis: number): number[] { const v = Array(1024).fill(0); v[axis] = 1; return v; }
/// ```
fn axis_vector(axis: usize) -> Vec<f32> {
    let mut values: Vec<f32> = vec![0.0; VOYAGE_VECTOR_WIDTH];
    values[axis] = 1.0;
    return values;
}

/// What:
///     Builds a stand-in embedding answer giving every input text one vector.
/// Why:
///     The check embeds missing texts before its search,
///     so the stand-in must answer the embeddings endpoint too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniform_embedding_answer(request: RecordedRequest): ServerReply {
///   const data = request.inputTexts().map((_, index) => ({ index, embedding: axisVector(0) }));
///   return ServerReply.ok(JSON.stringify({ data, usage: { total_tokens: EMBEDDING_TOKENS } }));
/// }
/// ```
fn uniform_embedding_answer(request: &RecordedRequest) -> ServerReply {
    let count: usize = request.input_texts().len();
    let mut items: Vec<EmbeddingItem> = Vec::with_capacity(count);
    for index in 0..count {
        items.push(EmbeddingItem {
            index,
            embedding: axis_vector(0),
        });
    }
    let body: EmbeddingAnswerBody = EmbeddingAnswerBody {
        data: items,
        usage: AnswerUsage {
            total_tokens: EMBEDDING_TOKENS,
        },
    };
    return ServerReply::ok(
        serde_json::to_string(&body).expect("a stand-in embedding answer serializes"),
    );
}

/// What:
///     Builds a rerank answer from chosen index and score entries.
/// Why:
///     A handler can return per-document scores while the tool reads them by index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rerank_answer(entries: [number, number][]): ServerReply {
///   return ServerReply.ok(JSON.stringify({ data: entries.map(([index, relevance_score]) => ({ index, relevance_score })), usage: { total_tokens: RERANK_TOKENS } }));
/// }
/// ```
fn rerank_answer(entries: &[(usize, f64)]) -> ServerReply {
    let items: Vec<RerankItem> = entries
        .iter()
        .map(|(index, score)| {
            return RerankItem {
                index: *index,
                relevance_score: *score,
            };
        })
        .collect();
    let body: RerankAnswerBody = RerankAnswerBody {
        data: items,
        usage: AnswerUsage {
            total_tokens: RERANK_TOKENS,
        },
    };
    return ServerReply::ok(
        serde_json::to_string(&body).expect("a stand-in rerank answer serializes"),
    );
}

/// What:
///     Builds an answer giving every requested document the same score.
/// Why:
///     Most tests care that requests happened and that scores were stored,
///     not per-document differences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniform_rerank_answer(request: RecordedRequest, score: number): ServerReply
/// ```
fn uniform_rerank_answer(
    request: &RecordedRequest,
    score: f64,
) -> ServerReply {
    let count: usize = request.document_texts().len();
    let entries: Vec<(usize, f64)> = (0..count).map(|index| return (index, score)).collect();
    return rerank_answer(entries.as_slice());
}

/// What:
///     A disposable folder holding one fixture repository and one stand-in bin folder.
/// Why:
///     Each test gets its own repo and PATH so parallel tests cannot see each other's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { folder: TempDir; repo: string; bin: string };
/// ```
struct Fixture {
    /// The disposable parent folder that deletes both subfolders on drop.
    _folder: TempDir,
    /// The Git checkout the command runs in.
    repo: PathBuf,
    /// The folder placed first on PATH for the stand-in `file-enforcer`.
    bin: PathBuf,
    /// The runtime folder of this fixture alone,
    /// where the Git wrapper's commit service of its repository listens.
    runtime: PathBuf,
}

/// What:
///     Creates,
///     configures and runs fixture repositories.
/// Why:
///     The setup repeated by every boundary test lives in one named place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { write(...); git(...); commit(...); runCheck(...); }
/// ```
impl Fixture {
    /// Makes an empty fixture repository and bin folder under Cargo's build directory.
    fn new(label: &str) -> Fixture {
        let prefix: String = format!("duplicate-prose-check-{label}-");
        let folder: TempDir = Builder::new()
            .prefix(prefix.as_str())
            .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("make the fixture folder");
        let repo: PathBuf = folder.path().join("repo");
        let bin: PathBuf = folder.path().join("bin");
        fs::create_dir_all(&repo).expect("make the fixture repository folder");
        fs::create_dir_all(&bin).expect("make the stand-in bin folder");
        let runtime: PathBuf = folder.path().join("runtime");
        fs::create_dir_all(&runtime).expect("make the fixture runtime folder");
        // Programs refuse a runtime folder that others can open.
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700))
            .expect("keep the fixture runtime folder to its owner");
        return Fixture {
            _folder: folder,
            repo,
            bin,
            runtime,
        };
    }

    /// Writes one file under the fixture repository,
    /// creating parent folders.
    fn write(
        &self,
        relative: &str,
        text: &str,
    ) {
        let target: PathBuf = self.repo.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("make the fixture folder for a file");
        }
        fs::write(&target, text).expect("write a fixture file");
    }

    /// Builds a command that starts in the repository
    /// and gets nothing of the caller's environment but the given PATH.
    /// Its home and runtime folder are the fixture's own:
    /// without a runtime folder the repository's Git wrapper falls back to the login's,
    /// where the service that lands a commit stays for hours after the test.
    fn isolated_command(
        &self,
        program: &str,
        path: OsString,
    ) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.repo)
            .env("XDG_RUNTIME_DIR", &self.runtime);
        return command;
    }

    /// Builds one git command inside the fixture repository with isolated git configuration.
    /// The fixture's Git is the one this test binary was started with,
    /// so a test about the wrapper finds it:
    /// the empty home gives plain `git` the real Git first on `PATH`.
    fn git_command(
        &self,
        args: &[&str],
    ) -> Command {
        let original_path: OsString = monochromatic_empty_home::real_search_path();
        let mut command = self.isolated_command("git", original_path);
        command
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG);
        return command;
    }

    /// Runs one git command inside the fixture repository and expects it to succeed.
    fn git(
        &self,
        args: &[&str],
    ) {
        let status = self
            .git_command(args)
            .status()
            .expect("start git in the fixture repository");
        assert!(status.success(), "git {args:?} must succeed");
    }

    /// Writes an executable stand-in `file-enforcer` script in the fixture bin folder.
    fn stand_in_file_enforcer(&self) {
        let script: PathBuf = self.bin.join("file-enforcer");
        fs::write(&script, "#!/bin/sh\n:\n").expect("write the stand-in script");
        let mut permissions = fs::metadata(&script)
            .expect("read the stand-in script metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).expect("make the stand-in script executable");
    }

    /// Initializes the fixture repository on an unborn main branch.
    fn init_main(&self) {
        self.git(&["init", "--quiet"]);
        self.git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
    }

    /// Stages the named fixture paths and commits them on the current branch.
    fn commit_all(
        &self,
        message: &str,
        paths: &[&str],
    ) {
        let mut add_args: Vec<&str> = vec!["add", "--"];
        add_args.extend(paths.iter());
        self.git(add_args.as_slice());
        let mut commit_args: Vec<&str> = vec![
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "--message",
            message,
            "--",
        ];
        commit_args.extend(paths.iter());
        self.git(commit_args.as_slice());
    }

    /// Starts a feature branch at the current commit for the change being checked.
    fn start_change_branch(&self) {
        self.git(&["update-ref", "refs/heads/feature", "HEAD"]);
        self.git(&["symbolic-ref", "HEAD", "refs/heads/feature"]);
    }

    /// Builds a PATH with the fixture bin folder first and the PATH of the start after it,
    /// so the fixture's programs find the wrapper the empty home moved behind the real Git.
    fn path_with_stand_in(&self) -> OsString {
        let original_path: OsString = monochromatic_empty_home::real_search_path();
        let mut path: OsString = OsString::from(self.bin.as_os_str());
        path.push(":");
        path.push(original_path);
        return path;
    }

    /// Builds the command that runs `duplicate-prose check` in this fixture.
    fn check_command(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
    ) -> Command {
        let mut command = self.isolated_command(
            env!("CARGO_BIN_EXE_duplicate-prose"),
            self.path_with_stand_in(),
        );
        command.arg("check").args(args);
        if let Some(key_value) = key {
            command.env(VOYAGE_API_KEY_ENV, key_value);
        }
        if let Some(endpoint_value) = endpoint {
            command.env(VOYAGE_RERANK_ENDPOINT_ENV, endpoint_value);
            command.env(
                VOYAGE_ENDPOINT_ENV,
                endpoint_value.replace("/v1/rerank", "/v1/embeddings"),
            );
        }
        return command;
    }

    /// Runs `duplicate-prose check` to completion and returns its captured streams.
    fn run_check(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
    ) -> Output {
        return self
            .check_command(args, key, endpoint)
            .output()
            .expect("run duplicate-prose check in the fixture repository");
    }

    /// Runs `duplicate-prose report` to completion and returns its captured streams.
    fn run_report(
        &self,
        args: &[&str],
    ) -> Output {
        return self
            .isolated_command(
                env!("CARGO_BIN_EXE_duplicate-prose"),
                self.path_with_stand_in(),
            )
            .arg("report")
            .args(args)
            .output()
            .expect("run duplicate-prose report in the fixture repository");
    }

    /// Returns the database path at the repository root.
    fn database_path(&self) -> PathBuf {
        return self.repo.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME);
    }

    /// Opens the fixture database for planting and assertions.
    fn open_database(&self) -> Connection {
        return Connection::open(self.database_path()).expect("open the fixture database");
    }

    /// Creates a schema version 3 fixture database with all tables.
    fn create_database(&self) {
        let database_path: PathBuf = self.database_path();
        fs::create_dir_all(
            database_path
                .parent()
                .expect("the database path has a parent folder"),
        )
        .expect("make the database folder");
        let connection: Connection =
            Connection::open(&database_path).expect("create the fixture database");
        let sql: String = format!(
            "CREATE TABLE vectors (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                text_sha256 BLOB NOT NULL,
                vector BLOB NOT NULL,
                UNIQUE (model, text_sha256)
            );
            CREATE TABLE requests (
                id INTEGER PRIMARY KEY,
                requested_at TEXT NOT NULL,
                model TEXT NOT NULL,
                text_count INTEGER NOT NULL,
                tokens INTEGER NOT NULL,
                us_dollars REAL NOT NULL
            );
            CREATE TABLE rerank_score_keys (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                instruction TEXT NOT NULL,
                UNIQUE (model, instruction)
            );
            CREATE TABLE rerank_scores (
                score_key_id INTEGER NOT NULL,
                query_sha256 BLOB NOT NULL,
                document_sha256 BLOB NOT NULL,
                score REAL NOT NULL,
                PRIMARY KEY (score_key_id, query_sha256, document_sha256)
            ) WITHOUT ROWID;
            PRAGMA user_version = {SCHEMA_VERSION};"
        );
        connection
            .execute_batch(sql.as_str())
            .expect("create the version 3 schema");
    }

    /// Stores one fixture vector for a passage text along one axis.
    fn insert_vector_at(
        &self,
        text: &str,
        axis: usize,
    ) {
        let mut vectors: Vectors =
            Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 1).expect("the model width is nonzero");
        vectors
            .add_f32(axis_vector(axis).as_slice())
            .expect("the fixture vector quantizes");
        let bytes: Vec<u8> = vectors
            .bytes_of(0)
            .expect("index zero exists")
            .iter()
            .map(|value| return *value as u8)
            .collect();
        self.open_database()
            .execute(
                "INSERT OR REPLACE INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
                params![VOYAGE_MODEL, text_hash(text), bytes],
            )
            .expect("insert one fixture vector");
    }

    /// Stores one fixture vector for a passage text along the first axis.
    fn insert_vector(
        &self,
        text: &str,
    ) {
        self.insert_vector_at(text, 0);
    }

    /// Stores one directional rerank score.
    fn insert_score(
        &self,
        query_text: &str,
        document_text: &str,
        model: &str,
        instruction: &str,
        score: f64,
    ) {
        let connection: Connection = self.open_database();
        connection
            .execute(
                "INSERT OR IGNORE INTO rerank_score_keys (model, instruction) VALUES (?1, ?2)",
                params![model, instruction],
            )
            .expect("insert one fixture rerank score key");
        connection
            .execute(
                "INSERT OR REPLACE INTO rerank_scores (score_key_id, query_sha256, document_sha256, score) VALUES ((SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2), ?3, ?4, ?5)",
                params![
                    model,
                    instruction,
                    text_hash(query_text),
                    text_hash(document_text),
                    score
                ],
            )
            .expect("insert one fixture rerank score");
    }

    /// Stores both directions of one model's score for an unordered pair.
    fn insert_pair_score(
        &self,
        first_text: &str,
        second_text: &str,
        model: &str,
        instruction: &str,
        score: f64,
    ) {
        self.insert_score(first_text, second_text, model, instruction, score);
        self.insert_score(second_text, first_text, model, instruction, score);
    }

    /// Stores both once directions and every statement `says` direction for a shown pair.
    fn insert_scored_pair(
        &self,
        first_text: &str,
        second_text: &str,
        instructed_score: f64,
    ) {
        self.insert_pair_score(
            first_text,
            second_text,
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            SECOND_MODEL_THRESHOLD_FOR_SCORE,
        );
        self.insert_pair_score(
            first_text,
            second_text,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            instructed_score,
        );
        for (text, other) in [(first_text, second_text), (second_text, first_text)] {
            for statement in statements_of_place(text) {
                self.insert_score(
                    statement.text.as_str(),
                    other,
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    instructed_score,
                );
            }
        }
    }
}

/// What:
///     Ends the commit service of the fixture's repository before the folder is deleted.
/// Why:
///     The repository's Git wrapper lands a commit through a service
///     that would run on for hours after its repository is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { if (existsSync(services)) spawnSync('git', [GIT_WRAPPER, 'service', 'stop']); }
/// ```
impl Drop for Fixture {
    /// Rust calls this when the fixture's variable goes away,
    /// also when an assertion ended the test.
    fn drop(&mut self) {
        // The wrapper makes this folder for its service, so with plain Git there is nothing to end.
        if !self.runtime.join(GIT_WRAPPER).exists() {
            return;
        }
        let ended: bool = self
            .git_command(&[GIT_WRAPPER, "service", "stop"])
            .output()
            .is_ok_and(|output| return output.status.success());
        // A second panic while a failed assertion unwinds would end the whole test program.
        assert!(
            ended || thread::panicking(),
            "the fixture's commit service must end with the fixture"
        );
    }
}

/// What:
///     A first-model score above both check and score thresholds for planted pairs.
/// Why:
///     Planted report and check pairs need a lite score high enough for both commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_MODEL_THRESHOLD_FOR_SCORE = 0.7;
/// ```
const SECOND_MODEL_THRESHOLD_FOR_SCORE: f64 = 0.7;

/// What:
///     Turns stderr bytes into text for assertion messages.
/// Why:
///     A failed assertion shows the command's exact diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrText(output: Output): string
/// ```
fn stderr_text(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).to_string();
}

/// What:
///     Turns stdout bytes into UTF-8 text.
/// Why:
///     Tests check plain output lines and parse JSON lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdoutText(output: Output): string
/// ```
fn stdout_text(output: &Output) -> String {
    return String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8 text");
}

/// What:
///     Decodes stdout as UTF-8 JSON lines.
/// Why:
///     The check JSON output is one pair record per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonLines(output: Output): JSON[]
/// ```
fn json_lines(output: &Output) -> Vec<Value> {
    return stdout_text(output)
        .lines()
        .map(|line| return serde_json::from_str::<Value>(line).expect("stdout line is JSON"))
        .collect::<Vec<Value>>();
}

/// What:
///     Reads the pairs of a JSON check and checks its first line counts them.
/// Why:
///     The first line says that the check ran,
///     also when it found nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pairLines(output: Output): JSON[]
/// ```
fn pair_lines(output: &Output) -> Vec<Value> {
    let mut lines: Vec<Value> = json_lines(output);
    // `remove` takes the first line out, so only the pairs stay.
    let summary: Value = lines.remove(0);
    assert_eq!(summary["pairs"], lines.len(), "summary: {summary}");
    assert_ne!(summary["touchedPlaces"], 0, "summary: {summary}");
    assert!(summary["usDollars"].is_number(), "summary: {summary}");
    return lines;
}

/// What:
///     Builds a passage of enough distinct words for a test file.
/// Why:
///     Tests must pass the word minimum through the public setting rather than a guessed count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passageText(label: string): string
/// ```
fn passage_text(label: &str) -> String {
    return (0..MINIMUM_PASSAGE_WORDS)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Computes the 32-byte SHA-256 of one text for database rows.
/// Why:
///     The database keys vectors and scores by model,
///     instruction and these digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textHash(text: string): Uint8Array
/// ```
fn text_hash(text: &str) -> [u8; 32] {
    return Sha256::digest(text.as_bytes()).into();
}

/// What:
///     Creates a fixture with a main branch,
///     settings,
///     the stand-in and the listed tracked files committed as the base.
/// Why:
///     A check compares the working tree with the merge base of HEAD and main.
fn fixture_on_main(
    label: &str,
    files: &[(&str, &str)],
) -> Fixture {
    let fixture: Fixture = Fixture::new(label);
    fixture.write("duplicate-prose.config.jsonc", EMPTY_SETTINGS);
    fixture.stand_in_file_enforcer();
    let mut added: Vec<&str> = vec!["duplicate-prose.config.jsonc"];
    for (path, text) in files {
        fixture.write(path, text);
        added.push(path);
    }
    fixture.init_main();
    fixture.commit_all("base", added.as_slice());
    return fixture;
}

/// What:
///     Runs the check and asserts success with empty stderr.
/// Why:
///     Every successful case shares the same status and diagnostic check.
fn expect_success(output: &Output) {
    assert!(output.status.success(), "stderr: {}", stderr_text(output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr_text(output));
}

/// What:
///     Checks a pair identifier is hexadecimal digits of the named width.
/// Why:
///     The brief asks each printed pair for a short identifier made like a report group identifier.
fn assert_pair_id(identifier: &str) {
    assert_eq!(identifier.len(), GROUP_ID_HEX_DIGITS);
    assert!(
        identifier
            .chars()
            .all(|character| return character.is_ascii_hexdigit()),
        "identifier {identifier:?} is hexadecimal"
    );
}

/// What:
///     Checks a new passage repeating another file is embedded,
///     shown with score 1 and both passages ordered touched first.
/// Why:
///     A copied passage is touched,
///     equal texts need no rerank request,
///     and the one check command embeds texts without a vector and stores the cost row.
#[test]
fn a_new_passage_repeating_another_file_is_embedded_and_shown() {
    let shared: String = passage_text("shared");
    let alpha: String = passage_text("alpha");
    let fixture: Fixture = fixture_on_main(
        "new-repeat",
        &[
            ("other.md", format!("{shared}\n").as_str()),
            ("a.md", format!("{alpha}\n").as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write(
        "a.md",
        format!("# Alpha\n\n{alpha}\n\n# Shared\n\n{shared}\n").as_str(),
    );
    fixture.commit_all("add shared copy", &["a.md"]);
    let server: TestServer = TestServer::start(|request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        return uniform_rerank_answer(request, 0.1);
    });
    let output: Output = fixture.run_check(
        &["--json", "--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.rerank_endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let embedding_requests: usize = requests
        .iter()
        .filter(|request| return request.path == "/v1/embeddings")
        .count();
    let rerank_requests: usize = requests
        .iter()
        .filter(|request| return request.path == "/v1/rerank")
        .count();
    assert_eq!(embedding_requests, 1, "requests: {requests:?}");
    assert_eq!(
        rerank_requests, 0,
        "equal texts need no rerank request: {requests:?}"
    );
    let lines: Vec<Value> = pair_lines(&output);
    assert_eq!(lines.len(), 1, "one equal pair is shown");
    let pair: &Value = &lines[0];
    assert_pair_id(pair["id"].as_str().expect("pair has an id"));
    assert_eq!(pair["score"], 1.0);
    let places: &Vec<Value> = pair["places"].as_array().expect("pair has places");
    assert_eq!(places.len(), 2);
    assert_eq!(places[0]["path"], "a.md");
    assert_eq!(places[0]["text"], shared);
    assert_eq!(places[1]["path"], "other.md");
    let database: Connection = fixture.open_database();
    let vector_count: i64 = database
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vector_count, 2);
    let embedding_rows: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM requests WHERE model = ?1 AND tokens = ?2 AND us_dollars > 0",
            params![VOYAGE_MODEL, EMBEDDING_TOKENS as i64],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count embedding cost rows");
    assert_eq!(embedding_rows, 1);
    let free_scores: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM rerank_scores WHERE score = 1.0",
            [],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count free score rows");
    assert_eq!(free_scores, 2);
}

/// What:
///     Checks editing one paragraph of a place touches the whole place.
/// Why:
///     A place holds several paragraphs and counts as changed when the change touches any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('editing one paragraph touches the whole place', () => { ... });
/// ```
#[test]
fn editing_one_paragraph_touches_the_whole_place() {
    let first: String = passage_text("placefirst");
    let old_second: String = passage_text("placeoldsecond");
    let new_second: String = passage_text("placenewsecond");
    let target: String = format!("{first}\n{new_second}");
    let fixture: Fixture = fixture_on_main(
        "place-paragraphs",
        &[
            (
                "other.md",
                format!("# Shared\n\n{first}\n\n{new_second}\n").as_str(),
            ),
            (
                "a.md",
                format!("# Section\n\n{first}\n\n{old_second}\n").as_str(),
            ),
        ],
    );
    fixture.start_change_branch();
    fixture.write(
        "a.md",
        format!("# Section\n\n{first}\n\n{new_second}\n").as_str(),
    );
    fixture.commit_all("edit the second paragraph", &["a.md"]);
    let server: TestServer = TestServer::start(|request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        return uniform_rerank_answer(request, 0.1);
    });
    let output: Output = fixture.run_check(
        &["--json", "--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.rerank_endpoint().as_str()),
    );
    expect_success(&output);
    let lines: Vec<Value> = pair_lines(&output);
    assert_eq!(lines.len(), 1, "one equal place pair is shown");
    let places: &Vec<Value> = lines[0]["places"].as_array().expect("pair has places");
    assert_eq!(places[0]["path"], "a.md");
    assert_eq!(places[0]["text"], target);
    assert_eq!(places[1]["path"], "other.md");
}

/// What:
///     Checks a moved or renamed place is untouched,
///     so a change of only those ends without a key.
/// Why:
///     A place whose paragraphs only moved within its file
///     and a file rename alone must touch nothing.
#[test]
fn moved_and_renamed_passages_are_not_touched() {
    let first: String = passage_text("first");
    let second: String = passage_text("second");
    let renamed: String = passage_text("renamed");
    let fixture: Fixture = fixture_on_main(
        "moved-renamed",
        &[
            ("a.md", format!("{first}\n\n{second}\n").as_str()),
            ("b.md", format!("{renamed}\n").as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{second}\n\n{first}\n").as_str());
    fixture.commit_all("reorder passages in a file", &["a.md"]);
    fixture.git(&["mv", "--", "b.md", "b2.md"]);
    let output: Output = fixture.run_check(&[], None, None);
    expect_success(&output);
    let stdout: String = stdout_text(&output);
    assert!(
        stdout.contains("no place touched by this change"),
        "stdout: {stdout}"
    );
    assert!(
        !fixture.database_path().exists(),
        "an untouched change must not create a database"
    );
}

/// What:
///     Checks an edited passage,
///     a copied passage,
///     a committed edit and an uncommitted edit are all touched.
/// Why:
///     The change runs from the merge base to the working tree and includes uncommitted edits.
#[test]
fn edited_copied_committed_and_uncommitted_passages_are_touched() {
    let alpha_old: String = passage_text("alphaold");
    let alpha_new: String = passage_text("alphanew");
    let beta_old: String = passage_text("betaold");
    let beta_new: String = passage_text("betanew");
    let copied_text: String = passage_text("copied");
    let fixture: Fixture = fixture_on_main(
        "edit-copy-uncommitted",
        &[
            ("a.md", format!("{alpha_old}\n").as_str()),
            ("b.md", format!("{beta_old}\n").as_str()),
            ("source.md", format!("{copied_text}\n").as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{alpha_new}\n").as_str());
    fixture.commit_all("edit a in a commit", &["a.md"]);
    fixture.write("copied.md", format!("{copied_text}\n").as_str());
    fixture.git(&["add", "--", "copied.md"]);
    fixture.write("b.md", format!("{beta_new}\n").as_str());
    let server: TestServer = TestServer::start(|request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        if request.model() == RERANK_LITE_MODEL {
            return uniform_rerank_answer(request, 0.7);
        }
        return uniform_rerank_answer(request, 0.8);
    });
    let output: Output = fixture.run_check(
        &["--json", "--requests-at-once", "1", "--base", "main"],
        Some(STAND_IN_KEY),
        Some(server.rerank_endpoint().as_str()),
    );
    expect_success(&output);
    let lines: Vec<Value> = pair_lines(&output);
    let mut saw_alpha_new: bool = false;
    let mut saw_beta_new: bool = false;
    let mut copied_pair: Option<&Value> = None;
    for pair in lines.iter() {
        let places: &Vec<Value> = pair["places"].as_array().expect("pair has places");
        let texts: Vec<&str> = places
            .iter()
            .map(|place| return place["text"].as_str().unwrap_or_default())
            .collect();
        if texts.contains(&alpha_new.as_str()) {
            saw_alpha_new = true;
        }
        if texts.contains(&beta_new.as_str()) {
            saw_beta_new = true;
        }
        if texts[0] == copied_text.as_str() && texts[1] == copied_text.as_str() {
            copied_pair = Some(pair);
        }
    }
    assert!(
        saw_alpha_new,
        "committed edit must be touched:\n{}",
        stdout_text(&output)
    );
    assert!(
        saw_beta_new,
        "uncommitted edit must be touched:\n{}",
        stdout_text(&output)
    );
    let copied: &Value = copied_pair.expect("copied equal pair must be shown");
    assert_eq!(copied["score"], 1.0);
    let places: &Vec<Value> = copied["places"].as_array().expect("pair has places");
    assert_eq!(places[0]["path"], "copied.md");
    assert_eq!(places[1]["path"], "source.md");
}

/// What:
///     Checks the three steps use the shared place rule cut-offs,
///     fail pairs only for their own step's cut-off,
///     and show only pairs from the shared rule result cut-off up.
/// Why:
///     A pair under step 3's cut-off reaches neither later model,
///     a pair under step 4's cut-off reaches no statement question,
///     and a pair that passes all steps still waits until its result reaches the rule cut-off.
#[test]
fn check_steps_use_the_shared_place_rule_cutoffs() {
    let touched_text: String = passage_text("touched");
    let one: String = passage_text("otherone");
    let two: String = passage_text("othertwo");
    let three: String = passage_text("otherthree");
    let four: String = passage_text("otherfour");
    let fixture: Fixture = fixture_on_main(
        "thresholds",
        &[
            (
                "other.md",
                format!(
                    "# One\n\n{one}\n\n# Two\n\n{two}\n\n# Three\n\n{three}\n\n# Four\n\n{four}\n"
                )
                .as_str(),
            ),
            ("t.md", format!("{}\n", passage_text("oldtouch")).as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("t.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change touched passage", &["t.md"]);
    fixture.create_database();
    for text in [&touched_text, &one, &two, &three, &four] {
        fixture.insert_vector(text.as_str());
    }
    let lite_at: f64 = PLACE_RULE_FIRST_PASS_LITE_AT_LEAST;
    let lite_below: f64 = PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - 0.01;
    let lite_high: f64 = PLACE_RULE_FIRST_PASS_LITE_AT_LEAST + 0.28;
    let second_at: f64 = PLACE_RULE_SECOND_PASS_AT_LEAST;
    let second_below: f64 = PLACE_RULE_SECOND_PASS_AT_LEAST - 0.01;
    let second_high: f64 = PLACE_RULE_SECOND_PASS_AT_LEAST + 0.36;
    let statement_high: f64 = PLACE_RULE_SECOND_PASS_AT_LEAST + 0.36;
    let statement_low: f64 = PLACE_RULE_SECOND_PASS_AT_LEAST;
    let lite_touched: String = touched_text.clone();
    let lite_one: String = one.clone();
    let lite_two: String = two.clone();
    let lite_three: String = three.clone();
    let lite_four: String = four.clone();
    let pair_lite = move |query: &str, document: &str| -> f64 {
        let matches = |candidate: &str| -> bool {
            return query == lite_touched.as_str() && document == candidate
                || query == candidate && document == lite_touched.as_str();
        };
        if matches(lite_one.as_str()) {
            return lite_high;
        }
        if matches(lite_two.as_str()) {
            return lite_below;
        }
        if matches(lite_three.as_str()) {
            return lite_high;
        }
        if matches(lite_four.as_str()) {
            return lite_high;
        }
        return lite_at - 0.5;
    };
    let instructed_touched: String = touched_text.clone();
    let instructed_one: String = one.clone();
    let instructed_three: String = three.clone();
    let instructed_four: String = four.clone();
    let pair_instructed = move |query: &str, document: &str| -> f64 {
        let matches = |candidate: &str| -> bool {
            return query == instructed_touched.as_str() && document == candidate
                || query == candidate && document == instructed_touched.as_str();
        };
        if matches(instructed_one.as_str()) {
            return second_high;
        }
        if matches(instructed_three.as_str()) {
            return second_below;
        }
        if matches(instructed_four.as_str()) {
            return second_at;
        }
        return 0.1;
    };
    let statement_touched: String = touched_text.clone();
    let statement_one: String = one.clone();
    let statement_three: String = three.clone();
    let statement_four: String = four.clone();
    let pair_statement = move |query: &str, document: &str| -> f64 {
        let involves_four = statement_four.contains(query) || document == statement_four.as_str();
        if involves_four {
            return statement_low;
        }
        let satisfies_one = statement_one.contains(query) || document == statement_one.as_str();
        if satisfies_one {
            return statement_high;
        }
        if statement_three.contains(query) || document == statement_three.as_str() {
            return 0.1;
        }
        if statement_touched.contains(query) || document == statement_touched.as_str() {
            return statement_high;
        }
        return 0.1;
    };
    let server: TestServer = TestServer::start(move |request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        let model: String = request.model();
        let query: String = request.query_text();
        let documents: Vec<String> = request.document_texts();
        if model == RERANK_LITE_MODEL
            && let Some(plain_query) = query.strip_prefix(RERANK_INSTRUCTION_SAYS)
        {
            let entries: Vec<(usize, f64)> = documents
                .iter()
                .enumerate()
                .map(|(index, document)| {
                    return (index, pair_statement(plain_query, document.as_str()));
                })
                .collect();
            return rerank_answer(entries.as_slice());
        }
        if model == RERANK_LITE_MODEL {
            let plain_query: &str = query
                .strip_prefix(RERANK_INSTRUCTION_ONCE)
                .unwrap_or(query.as_str());
            let entries: Vec<(usize, f64)> = documents
                .iter()
                .enumerate()
                .map(|(index, document)| {
                    return (index, pair_lite(plain_query, document.as_str()));
                })
                .collect();
            return rerank_answer(entries.as_slice());
        }
        let plain_query: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        let entries: Vec<(usize, f64)> = documents
            .iter()
            .enumerate()
            .map(|(index, document)| {
                return (index, pair_instructed(plain_query, document.as_str()));
            })
            .collect();
        return rerank_answer(entries.as_slice());
    });
    let output: Output = fixture.run_check(
        &["--json", "--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.rerank_endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let instructed_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| return request.model() == RERANK_INSTRUCTED_MODEL)
        .collect();
    assert!(!instructed_requests.is_empty());
    for request in instructed_requests.iter() {
        let query_text_value: String = request.query_text();
        let query: &str = query_text_value
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query_text_value.as_str());
        let documents: Vec<String> = request.document_texts();
        assert!(
            !(query == touched_text.as_str() && documents.contains(&two))
                && !(documents.contains(&touched_text) && documents.contains(&two)),
            "the pair below {PLACE_RULE_FIRST_PASS_LITE_AT_LEAST} must not reach rerank-2.5: {request:?}"
        );
    }
    let statement_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .collect();
    assert!(!statement_requests.is_empty());
    for request in statement_requests.iter() {
        let query_text_value: String = request.query_text();
        let query: &str = query_text_value
            .strip_prefix(RERANK_INSTRUCTION_SAYS)
            .unwrap_or(query_text_value.as_str());
        let documents: Vec<String> = request.document_texts();
        let involves_three =
            three.contains(query) || documents.iter().any(|document| return document == &three);
        assert!(
            !involves_three,
            "the pair below {PLACE_RULE_SECOND_PASS_AT_LEAST} must not reach the statement step: {request:?}"
        );
    }
    let lines: Vec<Value> = pair_lines(&output);
    assert_eq!(
        lines.len(),
        1,
        "only the pair above the shared result cut-off is shown"
    );
    let places: &Vec<Value> = lines[0]["places"].as_array().expect("pair has places");
    assert_eq!(places[0]["path"], "t.md");
    assert_eq!(places[1]["path"], "other.md");
    assert_eq!(places[1]["text"], one);
    let answer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        touched_text.as_str(),
        one.as_str(),
        "score",
    )
    .expect("read the stored pair");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("the shown pair must be scored");
    };
    assert!(evaluation.result >= PLACE_RULE_SHOW_CUTOFF.result);
    assert_eq!(lines[0]["score"], evaluation.score);
}

/// What:
///     Checks a shown pair prints its identifier and score,
///     then for the touched place first and the other place second
///     a `path:line` line with the innermost heading and an indented quoted statement,
///     and that JSON gives path,
///     line,
///     titles,
///     statement and whole text.
/// Why:
///     A reader must see which statement of each place the other repeats,
///     and the line must be the paragraph that statement stands in.
#[test]
fn a_shown_pair_prints_each_place_heading_and_repeated_statement() {
    let first_paragraph: &str = "Alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi.";
    let second_paragraph: &str = "Psi omega alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon.";
    let other_first: &str = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty twentyone twentytwo.";
    let other_second: &str = "Twentythree twentyfour twentyfive twentysix twentyseven twentyeight twentynine thirty thirtyone thirtytwo thirtythree thirtyfour thirtyfive thirtysix thirtyseven thirtyeight thirtynine forty fortyone fortytwo.";
    let touched_text: String = format!(
        "{first_paragraph}
{second_paragraph}"
    );
    let other_text: String = format!(
        "{other_first}
{other_second}"
    );
    let fixture: Fixture = fixture_on_main(
        "shown-place",
        &[
            (
                "other.md",
                format!(
                    "# Outer

## Other heading

{other_first}

{other_second}
"
                )
                .as_str(),
            ),
            (
                "a.md",
                format!(
                    "{}
",
                    passage_text("oldshown")
                )
                .as_str(),
            ),
        ],
    );
    fixture.start_change_branch();
    fixture.write(
        "a.md",
        format!(
            "# Outer

## Inner heading

{first_paragraph}

{second_paragraph}
"
        )
        .as_str(),
    );
    fixture.commit_all("add the two paragraphs", &["a.md"]);
    fixture.create_database();
    for text in [&touched_text, &other_text] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_pair_score(
        touched_text.as_str(),
        other_text.as_str(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
        0.8,
    );
    fixture.insert_pair_score(
        touched_text.as_str(),
        other_text.as_str(),
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
        0.8,
    );
    let touched_statements = statements_of_place(touched_text.as_str());
    let other_statements = statements_of_place(other_text.as_str());
    assert_eq!(touched_statements.len(), 2);
    assert_eq!(other_statements.len(), 2);
    let touched_scores: [f64; 2] = [0.2, 0.9];
    let other_scores: [f64; 2] = [0.9, 0.1];
    for (statement, score) in touched_statements.iter().zip(touched_scores.iter()) {
        fixture.insert_score(
            statement.text.as_str(),
            other_text.as_str(),
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            *score,
        );
    }
    for (statement, score) in other_statements.iter().zip(other_scores.iter()) {
        fixture.insert_score(
            statement.text.as_str(),
            touched_text.as_str(),
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            *score,
        );
    }
    let json_output: Output = fixture.run_check(&["--json"], None, None);
    expect_success(&json_output);
    let json_lines_out: Vec<Value> = pair_lines(&json_output);
    assert_eq!(json_lines_out.len(), 1);
    let pair: &Value = &json_lines_out[0];
    let places: &Vec<Value> = pair["places"].as_array().expect("pair has places");
    assert_eq!(places.len(), 2);
    assert_eq!(places[0]["path"], "a.md");
    assert_eq!(places[0]["line"], 7);
    assert_eq!(places[0]["titles"], "Outer > Inner heading");
    assert_eq!(places[0]["statement"], touched_statements[1].text);
    assert_eq!(places[0]["text"], touched_text);
    assert_eq!(places[1]["path"], "other.md");
    assert_eq!(places[1]["line"], 5);
    assert_eq!(places[1]["titles"], "Outer > Other heading");
    assert_eq!(places[1]["statement"], other_statements[0].text);
    assert_eq!(places[1]["text"], other_text);
    let plain_output: Output = fixture.run_check(&[], None, None);
    expect_success(&plain_output);
    let plain: String = stdout_text(&plain_output);
    let expected_lines: String = format!(
        "pair {} score {:.4}\n  a.md:7: Inner heading\n    \"{}\"\n  other.md:5: Other heading\n    \"{}\"\n",
        pair["id"].as_str().expect("pair has an id"),
        pair["score"].as_f64().expect("pair has a score"),
        touched_statements[1].text,
        other_statements[0].text,
    );
    assert!(
        plain.ends_with(expected_lines.as_str()),
        "plain output differs:\n{plain}\nexpected tail:\n{expected_lines}"
    );
}

/// What:
///     Checks every paid answer is stored with its cost row
///     and that a second run sends no request and needs no key.
/// Why:
///     Every answer must go into the shared database as embed and score store it,
///     and nothing stored is asked again.
#[test]
fn a_second_run_asks_nothing_and_costs_are_stored() {
    let touched_text: String = passage_text("newchange");
    let other_text: String = passage_text("other");
    let fixture: Fixture = fixture_on_main(
        "second-run",
        &[
            ("other.md", format!("{other_text}\n").as_str()),
            ("a.md", format!("{}\n", passage_text("before")).as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change a", &["a.md"]);
    fixture.create_database();
    fixture.insert_vector(other_text.as_str());
    let first_server: TestServer = TestServer::start(|request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        if request.model() == RERANK_LITE_MODEL {
            return uniform_rerank_answer(request, 0.7);
        }
        return uniform_rerank_answer(request, 0.8);
    });
    let first_output: Output = fixture.run_check(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(first_server.rerank_endpoint().as_str()),
    );
    expect_success(&first_output);
    let first_requests: Vec<RecordedRequest> = first_server.recorded_requests();
    let embedding_requests: usize = first_requests
        .iter()
        .filter(|request| return request.path == "/v1/embeddings")
        .count();
    assert_eq!(embedding_requests, 1, "missing text is embedded once");
    let lite_requests: usize = first_requests
        .iter()
        .filter(|request| return request.model() == RERANK_LITE_MODEL)
        .count();
    let instructed_requests: usize = first_requests
        .iter()
        .filter(|request| return request.model() == RERANK_INSTRUCTED_MODEL)
        .count();
    let statement_requests: usize = first_requests
        .iter()
        .filter(|request| {
            return request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .count();
    assert_eq!(
        lite_requests, 4,
        "two once directions and two statement directions: {first_requests:?}"
    );
    assert_eq!(instructed_requests, 2);
    assert_eq!(statement_requests, 2);
    let database: Connection = fixture.open_database();
    let all_cost_rows: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM requests WHERE us_dollars > 0 AND tokens > 0",
            [],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count cost rows");
    assert_eq!(all_cost_rows, 7);
    let cost_models: i64 = database
        .query_row("SELECT COUNT(DISTINCT model) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count cost models");
    assert_eq!(cost_models, 3);
    let second_server: TestServer = TestServer::start(|request, _index| {
        if request.path == "/v1/embeddings" {
            return uniform_embedding_answer(request);
        }
        return uniform_rerank_answer(request, 0.8);
    });
    let second_output: Output = fixture.run_check(
        &["--json", "--requests-at-once", "1"],
        None,
        Some(second_server.rerank_endpoint().as_str()),
    );
    expect_success(&second_output);
    assert!(
        second_server.recorded_requests().is_empty(),
        "a second run must ask nothing"
    );
    let lines: Vec<Value> = pair_lines(&second_output);
    assert_eq!(lines.len(), 1);
    let answer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        touched_text.as_str(),
        other_text.as_str(),
        "score",
    )
    .expect("read the stored pair");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("the shown pair must be scored");
    };
    assert_eq!(lines[0]["score"], evaluation.score);
    let plain: Output = fixture.run_check(&[], None, None);
    expect_success(&plain);
    let text: String = stdout_text(&plain);
    assert!(
        text.starts_with("touched places: 1, pairs: 1, US dollars spent: 0.00000000\n"),
        "first line differs:\n{text}"
    );
}

/// What:
///     Checks a dismissed pair is hidden in check
///     and report does not call a dismissal stale when only check would show the pair.
/// Why:
///     Dismissals are shared,
///     and a pair below the report cut-off still belongs to a pair check shows.
#[test]
fn a_dismissed_pair_is_hidden_and_report_keeps_quiet_about_it() {
    let touched_text: String = passage_text("touchedpair");
    let other_text: String = passage_text("otherpair");
    let fixture: Fixture = fixture_on_main(
        "dismiss-pair",
        &[
            ("other.md", format!("{other_text}\n").as_str()),
            ("a.md", format!("{}\n", passage_text("oldpair")).as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change a", &["a.md"]);
    fixture.create_database();
    fixture.insert_vector(touched_text.as_str());
    fixture.insert_vector(other_text.as_str());
    fixture.insert_scored_pair(touched_text.as_str(), other_text.as_str(), 0.65);
    let first: Output = fixture.run_check(&["--json"], None, None);
    expect_success(&first);
    let first_lines: Vec<Value> = pair_lines(&first);
    assert_eq!(
        first_lines.len(),
        1,
        "first output: {}",
        stdout_text(&first)
    );
    let identifier: String = first_lines[0]["id"]
        .as_str()
        .expect("pair has an id")
        .to_string();
    fixture.write(
        IGNORE_FILE_NAME,
        format!("{identifier} # deliberate copy shown by check\n").as_str(),
    );
    let dismissed: Output = fixture.run_check(&["--json"], None, None);
    expect_success(&dismissed);
    assert!(
        !stdout_text(&dismissed).contains(identifier.as_str()),
        "dismissed pair must be hidden:\n{}",
        stdout_text(&dismissed)
    );
    let report: Output = fixture.run_report(&[]);
    expect_success(&report);
    let report_text: String = stdout_text(&report);
    assert!(
        report_text.starts_with("groups: 0, places: 0, files: 0, dismissed: 1\n"),
        "report shares the cut-off of check and dismisses the pair too:\n{report_text}"
    );
    assert!(
        !report_text.contains("matches no group"),
        "report must not call the check pair dismissal stale:\n{report_text}"
    );
    assert!(
        !report_text.contains(identifier.as_str()),
        "report must keep quiet about a dismissed pair:\n{report_text}"
    );
    // A stricter report no longer finds the pair,
    // and `check` still shows it without the dismissal.
    let strict: Output = fixture.run_report(&["--from", "1"]);
    expect_success(&strict);
    let strict_text: String = stdout_text(&strict);
    assert!(
        strict_text.starts_with("groups: 0, places: 0, files: 0, dismissed: 0\n"),
        "no pair is as strong as equal text:\n{strict_text}"
    );
    assert!(
        !strict_text.contains("matches no group"),
        "a dismissal check uses is not stale in a stricter report:\n{strict_text}"
    );
}

/// What:
///     Checks a check pair whose two passages stand in a dismissed report group is hidden.
/// Why:
///     One dismissed line for a report group hides every check pair inside it.
#[test]
fn a_pair_inside_a_dismissed_report_group_is_hidden() {
    let touched_text: String = passage_text("grouptouched");
    let beta_text: String = passage_text("groupbeta");
    let gamma_text: String = passage_text("groupgamma");
    let fixture: Fixture = fixture_on_main(
        "dismiss-group",
        &[
            ("b.md", format!("{beta_text}\n").as_str()),
            ("c.md", format!("{gamma_text}\n").as_str()),
            ("a.md", format!("{}\n", passage_text("groupold")).as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change a", &["a.md"]);
    fixture.create_database();
    for text in [&touched_text, &beta_text, &gamma_text] {
        fixture.insert_vector(text.as_str());
    }
    fixture.insert_scored_pair(touched_text.as_str(), beta_text.as_str(), 0.85);
    fixture.insert_scored_pair(touched_text.as_str(), gamma_text.as_str(), 0.85);
    fixture.insert_scored_pair(beta_text.as_str(), gamma_text.as_str(), 0.85);
    let report: Output = fixture.run_report(&["--json", "--all"]);
    expect_success(&report);
    let report_lines: Vec<Value> = json_lines(&report);
    assert_eq!(report_lines.len(), 2, "one summary line and one group line");
    let group_id: String = report_lines[1]["id"]
        .as_str()
        .expect("group has an id")
        .to_string();
    fixture.write(
        IGNORE_FILE_NAME,
        format!("{group_id} # dismissed report group\n").as_str(),
    );
    let checked: Output = fixture.run_check(&["--json"], None, None);
    expect_success(&checked);
    let check_lines: Vec<Value> = pair_lines(&checked);
    assert!(
        check_lines.is_empty(),
        "pairs inside the dismissed group must be hidden:\n{}",
        stdout_text(&checked)
    );
}

/// What:
///     Checks a change with no touched passage ends with one line,
///     no key and no database.
/// Why:
///     A change touching no passage must end at once without reading vectors or a key.
#[test]
fn a_change_without_passages_ends_without_a_key_or_database() {
    let kept_text: String = passage_text("kept");
    let fixture: Fixture = fixture_on_main(
        "empty-change",
        &[("doc.md", format!("{kept_text}\n").as_str())],
    );
    fixture.start_change_branch();
    fixture.write("doc.md", format!("# Heading\n\n{kept_text}\n").as_str());
    fixture.write("notes.md", "# Notes\n\nToo short to be a place.\n");
    fixture.commit_all("add heading and short note", &["doc.md", "notes.md"]);
    let output: Output = fixture.run_check(&[], None, None);
    expect_success(&output);
    let stdout: String = stdout_text(&output);
    assert!(
        stdout.contains("no place touched by this change"),
        "stdout: {stdout}"
    );
    assert!(
        !fixture.database_path().exists(),
        "a change without passages must not read or create a database"
    );
}

/// What:
///     Checks `--estimate` prints touched places,
///     missing texts and missing pairs with their costs,
///     without a key and without writing.
/// Why:
///     The owner must see the upper cost before spending and without a credential.
#[test]
fn estimate_prints_counts_without_a_key_or_writing() {
    let other_text: String = passage_text("estimateother");
    let touched_text: String = passage_text("estimatetouched");
    let fixture: Fixture = fixture_on_main(
        "estimate",
        &[
            ("other.md", format!("{other_text}\n").as_str()),
            (
                "a.md",
                format!("{}\n", passage_text("estimateold")).as_str(),
            ),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change a", &["a.md"]);
    let no_database: Output = fixture.run_check(&["--estimate"], None, None);
    expect_success(&no_database);
    let text: String = stdout_text(&no_database);
    assert!(text.contains("touched places: 1"), "stdout: {text}");
    assert!(text.contains("texts without a vector: 2"), "stdout: {text}");
    assert!(text.contains("estimated tokens:"), "stdout: {text}");
    assert!(text.contains("estimated US dollars:"), "stdout: {text}");
    assert!(
        !fixture.database_path().exists(),
        "an estimate must not create a database"
    );
    fixture.create_database();
    fixture.insert_vector(touched_text.as_str());
    fixture.insert_vector(other_text.as_str());
    let before: Vec<u8> = fs::read(fixture.database_path()).expect("read the fixture database");
    let with_database: Output = fixture.run_check(&["--estimate"], None, None);
    expect_success(&with_database);
    let second_text: String = stdout_text(&with_database);
    assert!(
        second_text.contains("touched places: 1"),
        "stdout: {second_text}"
    );
    assert!(
        second_text.contains("texts without a vector: 0"),
        "stdout: {second_text}"
    );
    assert!(
        second_text.contains("pairs to compare: 1"),
        "stdout: {second_text}"
    );
    assert!(
        second_text.contains("step 1 (rerank-3-lite, once instruction): pairs missing a score: 1"),
        "stdout: {second_text}"
    );
    assert!(
        second_text
            .contains("step 2 (rerank-2.5, once instruction): pairs missing a score at most:"),
        "stdout: {second_text}"
    );
    assert!(
        second_text
            .contains("step 3 (rerank-3-lite, says instruction): pairs missing a score at most:"),
        "stdout: {second_text}"
    );
    let after: Vec<u8> = fs::read(fixture.database_path()).expect("read the fixture database");
    assert_eq!(before, after, "an estimate must not write the database");
}

/// What:
///     Checks a check waits and goes on when another process holds the database busy.
/// Why:
///     Several worktrees share the main checkout's database and two runs can meet.
#[test]
fn check_waits_for_a_database_another_process_is_writing() {
    let other_text: String = passage_text("busyother");
    let touched_text: String = passage_text("busytouched");
    let fixture: Fixture = fixture_on_main(
        "busy",
        &[
            ("other.md", format!("{other_text}\n").as_str()),
            ("a.md", format!("{}\n", passage_text("busyold")).as_str()),
        ],
    );
    fixture.start_change_branch();
    fixture.write("a.md", format!("{touched_text}\n").as_str());
    fixture.commit_all("change a", &["a.md"]);
    fixture.create_database();
    fixture.insert_vector(touched_text.as_str());
    fixture.insert_vector(other_text.as_str());
    let server: TestServer = TestServer::start(|request, _index| {
        if request.model() == RERANK_LITE_MODEL {
            return uniform_rerank_answer(request, 0.7);
        }
        return uniform_rerank_answer(request, 0.8);
    });
    let holder: Connection = fixture.open_database();
    holder
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("hold the fixture database write lock");
    let child = fixture
        .check_command(
            &["--json", "--requests-at-once", "1"],
            Some(STAND_IN_KEY),
            Some(server.rerank_endpoint().as_str()),
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start duplicate-prose check");
    thread::sleep(Duration::from_secs(1));
    holder
        .execute_batch("COMMIT;")
        .expect("release the fixture database write lock");
    drop(holder);
    let output: Output = child
        .wait_with_output()
        .expect("wait for duplicate-prose check");
    expect_success(&output);
    let lines: Vec<Value> = pair_lines(&output);
    assert_eq!(lines.len(), 1);
    let answer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        touched_text.as_str(),
        other_text.as_str(),
        "score",
    )
    .expect("read the stored pair");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("the stored pair must be scored");
    };
    assert_eq!(lines[0]["score"], evaluation.score);
    assert!(
        !server.recorded_requests().is_empty(),
        "the check must go on after the lock is released"
    );
}

/// What:
///     Lists the processes whose `XDG_RUNTIME_DIR` is the given folder.
/// Why:
///     A commit service carries the runtime folder it was started with,
///     which tells a fixture's service from those of every other repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync('/proc').filter((pid) => readFileSync(`/proc/${pid}/environ`, 'utf8').split('\0').includes(wanted));
/// ```
#[cfg(target_os = "linux")]
fn processes_with_runtime_folder(runtime: &std::path::Path) -> Vec<String> {
    let wanted: String = format!("XDG_RUNTIME_DIR={}", runtime.display());
    let mut found: Vec<String> = Vec::new();
    for entry in fs::read_dir("/proc").expect("list the processes").flatten() {
        // Other people's processes and those that just ended cannot be read and are none of the fixture's.
        let Ok(environment) = fs::read(entry.path().join("environ")) else {
            continue;
        };
        if String::from_utf8_lossy(environment.as_slice())
            .split('\0')
            .any(|variable| return variable == wanted)
        {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    return found;
}

/// What:
///     How many incompressible files the maintenance control gives a landing,
///     and how many bytes each holds.
/// Why:
///     Automatic maintenance repacks them after the landing;
///     detached,
///     its repack outlives the service when the fixture does not turn maintenance off.
///     The size matches `BLOB_BYTES` of `package/git-policy/cli`'s maintenance control
///     (`binary_commit_tests.rs`),
///     below the content checks' 32 MiB read limit.
const MAINTENANCE_FILLER_FILES: usize = 4;
const MAINTENANCE_FILLER_BYTES: usize = 16 * 1024 * 1024;

/// What:
///     The linear generator the maintenance filler bytes come from.
/// Why:
///     Bytes that repeat compress in a moment,
///     while these keep a repack busy long enough to see.
///     The constants are copied from `STREAM_MULTIPLIER`,
///     `STREAM_ADDEND` and `STREAM_SEED`
///     of `package/git-policy/cli`'s maintenance control (`binary_commit_tests.rs`).
const STREAM_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const STREAM_ADDEND: u64 = 1_442_695_040_888_963_407;
const STREAM_SEED: u64 = 0x2545_f491_4f6c_dd1d;

/// What:
///     How long the maintenance control waits for the detached maintenance to appear,
///     and how often it looks.
/// Why:
///     A bounded wait makes the failure certain before the service is stopped
///     without being a repair of the fixture.
const MAINTENANCE_START_WAIT: Duration = Duration::from_secs(2);
const MAINTENANCE_START_POLL: Duration = Duration::from_millis(10);

/// What:
///     Checks the automatic maintenance a fixture's commit starts is gone once the fixture is.
/// Why:
///     A landing hands Git's automatic maintenance to the service;
///     that run detaches itself,
///     so its repack and pack-objects children carry the fixture's runtime folder
///     after `service stop` has ended the service.
#[cfg(target_os = "linux")]
#[test]
fn a_fixture_ends_the_automatic_maintenance_its_commit_started() {
    let text: String = passage_text("maintenance");
    let fixture: Fixture = fixture_on_main("maintenance", &[("a.md", text.as_str())]);
    let version: Output = fixture
        .git_command(&["--version"])
        .output()
        .expect("ask git for its version");
    // Plain Git lands a commit itself, so no commit service starts the maintenance.
    if !version.stderr.starts_with(GIT_WRAPPER.as_bytes()) {
        return;
    }
    fixture.git(&["config", "gc.auto", "1"]);
    fixture.git(&["config", "maintenance.geometric-repack.auto", "1"]);
    let mut names: Vec<String> = Vec::with_capacity(MAINTENANCE_FILLER_FILES);
    for index in 0..MAINTENANCE_FILLER_FILES {
        let name: String = format!("maintenance-{index}.bin");
        let mut state: u64 = STREAM_SEED.wrapping_add(index as u64);
        let mut bytes: Vec<u8> = Vec::with_capacity(MAINTENANCE_FILLER_BYTES);
        while bytes.len() < MAINTENANCE_FILLER_BYTES {
            state = state.wrapping_mul(STREAM_MULTIPLIER).wrapping_add(STREAM_ADDEND);
            bytes.extend_from_slice(&state.to_le_bytes());
        }
        bytes.truncate(MAINTENANCE_FILLER_BYTES);
        fs::write(fixture.repo.join(name.as_str()), bytes.as_slice()).expect("write a filler file");
        names.push(name);
    }
    let paths: Vec<&str> = names.iter().map(String::as_str).collect();
    let runtime: PathBuf = fixture.runtime.clone();
    let before_the_commit: usize = processes_with_runtime_folder(runtime.as_path()).len();
    fixture.commit_all("maintenance", paths.as_slice());
    let began: std::time::Instant = std::time::Instant::now();
    while processes_with_runtime_folder(runtime.as_path()).len() <= before_the_commit
        && began.elapsed() < MAINTENANCE_START_WAIT
    {
        thread::sleep(MAINTENANCE_START_POLL);
    }
    drop(fixture);
    assert_eq!(
        processes_with_runtime_folder(runtime.as_path()),
        Vec::<String>::new(),
        "no automatic maintenance may outlive its fixture"
    );
}

/// What:
///     Checks the service that landed a fixture's commit runs in the fixture's runtime folder
///     and is gone once the fixture is.
/// Why:
///     Services in the login's runtime folder outlived earlier test runs by three hours,
///     with more than a gigabyte of memory between them.
#[cfg(target_os = "linux")]
#[test]
fn a_fixture_ends_the_commit_service_it_started() {
    let text: String = passage_text("service");
    let fixture: Fixture = fixture_on_main("service", &[("a.md", text.as_str())]);
    let version: Output = fixture
        .git_command(&["--version"])
        .output()
        .expect("ask git for its version");
    // Plain Git lands a commit itself, so there is no service to look for.
    if !version.stderr.starts_with(GIT_WRAPPER.as_bytes()) {
        return;
    }
    let runtime: PathBuf = fixture.runtime.clone();
    assert!(
        !processes_with_runtime_folder(runtime.as_path()).is_empty(),
        "the commit service must run in the fixture's own runtime folder"
    );
    drop(fixture);
    assert_eq!(
        processes_with_runtime_folder(runtime.as_path()),
        Vec::<String>::new(),
        "no commit service may outlive its fixture"
    );
}
