#![cfg(unix)]

//! What:
//!     Binary-boundary tests for `duplicate-prose embed` against a loopback server the tests start.
//! Why:
//!     The command must leave a vector for every passage,
//!     pay only for texts without one,
//!     and handle refusals,
//!     retries and newer databases without reaching real Voyage or `secret`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embedAgainstServer.test.ts: fixture repo, loopback HTTP server, built duplicate-prose binary
//! ```

use monochromatic_empty_home as _;

/// Import the public constants and entry point value the tests use.
/// What:
///     The API key variable,
/// endpoint override variable,
/// first retry wait,
/// model name,
/// vector width,
///     database names,
/// schema version and minimum passage word count come from the library.
/// Why:
///     Tests derive every expected value from the named constants instead of repeating literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   DATABASE_DIRECTORY, DATABASE_FILE_NAME, MINIMUM_PASSAGE_WORDS, SCHEMA_VERSION,
///   VOYAGE_API_KEY_ENV, VOYAGE_ENDPOINT_ENV, VOYAGE_FIRST_RETRY_WAIT, VOYAGE_MODEL, VOYAGE_VECTOR_WIDTH,
/// } from '../src/index.ts';
/// ```
use monochromatic_duplicate_prose::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    MINIMUM_PASSAGE_WORDS,
    SCHEMA_VERSION,
    VOYAGE_API_KEY_ENV,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_FIRST_RETRY_WAIT,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
};
/// Import the shared vector collection to derive expected stored bytes.
/// What:
///     `Vectors::add_f32` and `bytes_of` are the one place that quantizes a returned vector.
/// Why:
///     The stored blob must equal the bytes this library makes from the server's numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the SQLite connection to create a newer database and inspect stored rows.
/// What:
///     `rusqlite::Connection` opens the database file directly from the test.
/// Why:
///     Tests check stored hashes,
/// vector blobs,
/// request rows and the newer-schema refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::Connection;
/// Import the JSON value reader and serializer derive.
/// What:
///     `Value` reads a request body and `Serialize` writes stand-in answers without the banned `serde_json::json!`.
/// Why:
///     The server checks what the binary sent and answers with Voyage-shaped JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse and JSON.stringify.
/// ```
use serde::Serialize;
use serde_json::Value;
/// Import the SHA-256 hasher for computing stored vector keys in assertions.
/// What:
///     `Sha256::digest` hashes a passage's UTF-8 bytes into the 32-byte key the database uses.
/// Why:
///     Tests look up stored vectors and verify which texts are already paid for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// Import the owned and borrowed OS string types for PATH values.
/// What:
///     `OsString` owns a PATH value and `OsStr` borrows one.
/// Why:
///     PATH is built from the fixture bin folder and the inherited PATH without forcing UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.PATH is a string.
/// ```
use std::ffi::OsString;
/// Import the file system helpers for fixture files and executable permissions.
/// What:
///     `std::fs` writes fixture files and `PermissionsExt::set_mode` marks the stand-in executable.
/// Why:
///     Each test builds a tiny Git checkout,
/// its settings and a stand-in `file-enforcer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync, chmodSync } from 'node:fs';
/// ```
use std::fs;
/// Import the stream traits for the test HTTP server.
/// What:
///     `Read` reads request bytes from a socket and `Write` writes the stand-in answer.
/// Why:
///     The server parses one HTTP/1.1 request and sends one response per connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::{
    Read,
    Write,
};
/// Import the loopback listener and stream types.
/// What:
///     `TcpListener` accepts test connections on 127.0.0.1 and `TcpStream` carries one request.
/// Why:
///     Every test reaches a server it starts itself,
/// never real Voyage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:http';
/// ```
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` for setting the stand-in script executable on Unix.
/// What:
///     `set_mode(0o755)` sets the read,
/// execute and write permission bits a shell script needs.
/// Why:
///     The operating system starts the stand-in script only when its executable bit is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt as _;
/// Import the path types used by fixture and database paths.
/// What:
///     `Path` borrows a file-system path and `PathBuf` owns one.
/// Why:
///     Fixture folders own their repo and bin paths and tests build the database path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process types to spawn,
/// stop and inspect the built command.
/// What:
///     `Command` starts the binary,
/// `Child` is the running process and `Output` holds its streams.
/// Why:
///     The cut-off test kills a running process while the other tests read its output and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// Import the channel used to signal when the server saw a specific request.
/// What:
///     `mpsc::channel` passes one event from the server thread to the test thread.
/// Why:
///     The cut-off test kills the process only after the server sees it enter the second answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise plus AbortController, or a simple resolve callback.
/// ```
use std::sync::mpsc;
/// Import the concurrency types shared between the server thread and the test.
/// What:
///     `Arc` shares ownership across threads,
/// `Mutex` guards the request list and `AtomicBool` holds the stop flag;
///     their siblings are `Rc` and `RefCell`,
/// which are not safe across threads.
/// Why:
///     The server runs on its own thread and the test reads its recorded requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a server callback in the same event loop.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the thread spawn and join handle.
/// What:
///     `thread::spawn` starts the server thread and `JoinHandle::join` waits for it to end.
/// Why:
///     Dropping a server closes its listener and joins its thread so no test leaves a listener behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    JoinHandle,
};
/// Import the time types for the timed retry test.
/// What:
///     `Instant` is a monotonic clock reading and `Duration` is a length of time.
/// Why:
///     The 429 test asserts the measured run took at least the named first retry wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the disposable folder builder.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory,
///     and `TempDir` deletes it when dropped.
/// Why:
///     A failed assertion must not leave a fixture repository behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     The stand-in key a test sends when no specific key value matters.
/// Why:
///     The secret command provides a predictable stand-in;
///     the tool must send it unchanged without checking its form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_KEY = 'stand-in-for-DUPLICATE_PROSE_VOYAGE_API_KEY';
/// ```
const STAND_IN_KEY: &str = "stand-in-for-DUPLICATE_PROSE_VOYAGE_API_KEY";

/// What:
///     A fixture settings file with no exclusions and no never-compared pairs.
/// Why:
///     The embed command reads the same settings as `places`,
///     and these tests need no pattern rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_SETTINGS = '{ "excludedPatterns": [], "neverComparedPairs": [] }';
/// ```
const EMPTY_SETTINGS: &str = "{\n  // No exclusions in this fixture.\n  \"excludedPatterns\": [],\n  // No pairs in this fixture.\n  \"neverComparedPairs\": []\n}\n";

/// What:
///     A stand-in `file-enforcer outputs` body that prints no generated paths.
/// Why:
///     The scan requires the command to succeed even when it generates no whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_OUTPUTS = ':';
/// ```
const EMPTY_OUTPUTS: &str = ":";

/// What:
///     The tokens one test text costs in a stand-in answer.
/// Why:
///     A fixed relation `textCount * tokensPerText` lets tests check stored tokens and dollars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKENS_PER_TEXT = 10;
/// ```
const TOKENS_PER_TEXT: u64 = 10;

/// What:
///     The documented Voyage refusal for a batch that is too large.
/// Why:
///     The text follows the error-code description at <https://docs.voyageai.com/docs/error-codes>,
///     read on 2026-12-26;
///     it is a stand-in for the real refusal body and no claim about its exact live spelling rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOO_LARGE_BODY = '{"detail":"Total number of tokens in the batch exceeds the limit"}';
/// ```
const TOO_LARGE_BODY: &str =
    "{\"detail\":\"Total number of tokens in the batch exceeds the limit\"}";

/// What:
///     One request the stand-in server received.
/// Why:
///     Tests assert the endpoint path,
///     authorization header and JSON body the binary sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedRequest = { path: string; authorization?: string; body: Record<string, unknown> };
/// ```
#[derive(Clone, Debug)]
struct RecordedRequest {
    /// The request path,
    /// such as `/v1/embeddings`.
    path: String,
    /// The `authorization` header exactly as received.
    authorization: Option<String>,
    /// The parsed JSON request body.
    body: Value,
}

impl RecordedRequest {
    /// What:
    ///     Returns the request's `input` texts as owned strings.
    /// Why:
    ///     Tests compare which passage texts were sent and in what order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function inputTexts(request: RecordedRequest): string[] {
    ///   return request.body.input;
    /// }
    /// ```
    fn input_texts(&self) -> Vec<String> {
        let Some(items) = self.body.get("input").and_then(Value::as_array) else {
            return Vec::new();
        };
        return items
            .iter()
            .map(|item| return item.as_str().unwrap_or_default().to_string())
            .collect();
    }
}

/// What:
///     One stand-in HTTP response.
/// Why:
///     The handler decides the status and JSON body for each request by its index.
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
///     Builds stand-in HTTP responses for the test server.
/// Why:
///     The server needs both successful Voyage-shaped answers and chosen refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServerReply { static ok(body: string): ServerReply; static status(code: number, body: string): ServerReply; }
/// ```
impl ServerReply {
    /// Makes a 200 response with the given body.
    fn ok(body: String) -> ServerReply {
        return ServerReply {
            status: 200,
            body,
        };
    }

    /// Makes a refusal response with the chosen status and body.
    fn status(
        status: u16,
        body: String,
    ) -> ServerReply {
        return ServerReply {
            status,
            body,
        };
    }

    /// Makes a reply that closes the connection without sending any bytes.
    /// Why:
    /// the lost-connection retry test needs the first request to fail on the way.
    fn close() -> ServerReply {
        return ServerReply {
            status: 0,
            body: String::new(),
        };
    }
}

/// What:
///     The shared stop flag and release condition of one test server.
/// Why:
///     The server thread can be awakened on drop,
///     and a handler can wait for the kill test to finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerControl = { stop: boolean; release: boolean };
/// ```
struct ServerControl {
    /// Set on drop so the accept loop leaves.
    stop: AtomicBool,
    /// Guards the release flag with its condition variable.
    release: Mutex<bool>,
    /// Wakes a handler blocked in `wait_for_release`.
    release_changed: Condvar,
}

/// What:
///     Lets a blocked handler wait until the server is dropped.
/// Why:
///     The cut-off test needs the second request to stay unanswered while it kills the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRelease(control: ServerControl): void { ... }
/// ```
impl ServerControl {
    /// Waits until `release` is set to true by `Drop`.
    fn wait_for_release(&self) {
        let guard = self.release.lock().expect("lock the release flag");
        let _guard = self
            .release_changed
            .wait_while(guard, |released| return !*released)
            .expect("wait for the release signal");
    }

    /// Sets the release flag and wakes every waiting handler.
    fn release(&self) {
        let mut released = self.release.lock().expect("lock the release flag");
        *released = true;
        self.release_changed.notify_all();
    }
}

/// What:
///     The handler closure type of the test server.
/// Why:
///     Each test scripts the response for each request index and can signal the test thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handler = (request: RecordedRequest, index: number, control: ServerControl) => ServerReply;
/// ```
type Handler = Box<dyn Fn(&RecordedRequest, usize, &ServerControl) -> ServerReply + Send + 'static>;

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
    /// The stop and release control shared with handlers and drop.
    control: Arc<ServerControl>,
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
        handler: impl Fn(&RecordedRequest, usize, &ServerControl) -> ServerReply + Send + 'static
    ) -> TestServer {
        let listener: TcpListener =
            TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback listener");
        let port: u16 = listener
            .local_addr()
            .expect("read the loopback port")
            .port();
        let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
        let control: Arc<ServerControl> = Arc::new(ServerControl {
            stop: AtomicBool::new(false),
            release: Mutex::new(false),
            release_changed: Condvar::new(),
        });
        let thread_control: Arc<ServerControl> = Arc::clone(&control);
        let boxed: Handler = Box::new(handler);
        let handle: JoinHandle<()> = thread::spawn(move || {
            for incoming in listener.incoming() {
                if thread_control.stop.load(Ordering::SeqCst) {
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
                let reply: ServerReply = boxed(&request, index, thread_control.as_ref());
                let _ = write_http_reply(&mut stream, &reply);
            }
        });
        return TestServer {
            port,
            requests,
            control,
            handle: Some(handle),
        };
    }

    /// Returns the endpoint URL for this server.
    fn endpoint(&self) -> String {
        return format!("http://127.0.0.1:{}/v1/embeddings", self.port);
    }

    /// Returns a copy of every recorded request.
    fn recorded_requests(&self) -> Vec<RecordedRequest> {
        return self.requests.lock().expect("lock the request list").clone();
    }
}

/// What:
///     Stops the server thread and closes its listener when the test ends.
/// Why:
///     No test leaves a listener or a blocked server thread behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // afterEach(() => server.close())
/// ```
impl Drop for TestServer {
    /// Stops the accept loop,
    /// releases blocked handlers and joins the thread.
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::SeqCst);
        self.control.release();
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
/// function findHeaderEnd(bytes: Uint8Array): number | undefined {
///   return Buffer.from(bytes).indexOf('\r\n\r\n');
/// }
/// ```
fn find_header_end(bytes: &[u8]) -> Option<usize> {
    return bytes
        .windows(4)
        .position(|window| return window == b"\r\n\r\n");
}

/// What:
///     Reads one HTTP/1.1 request from a test connection.
/// Why:
///     The server records the method path,
///     authorization header and JSON body the binary sent.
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
    let mut authorization: Option<String> = None;
    let mut content_length: usize = 0;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            let lower_name: String = name.trim().to_lowercase();
            let trimmed_value: &str = value.trim();
            if lower_name == "authorization" {
                authorization = Some(trimmed_value.to_string());
            }
            if lower_name == "content-length" {
                content_length = trimmed_value.parse::<usize>().unwrap_or(0);
            }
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
        authorization,
        body,
    });
}

/// What:
///     Writes one HTTP/1.1 response to the test connection.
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
    if reply.status == 0 {
        // A zero status stands for a lost connection: nothing is written and the stream drops.
        return Ok(());
    }
    let reason: &str = match reply.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Status",
    };
    let head: String = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.body.len()
    );
    stream.write_all(head.as_bytes())?;
    return stream.write_all(reply.body.as_bytes());
}

/// What:
///     One item of a stand-in Voyage answer.
/// Why:
///     `Serialize` writes the same `index` and `embedding` fields Voyage returns without using the banned JSON macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerItem = { index: number; embedding: number[] };
/// ```
#[derive(Serialize)]
struct AnswerItem<'a> {
    /// Zero-based position of this vector in the request input list.
    index: usize,
    /// The float vector numbers for this position.
    embedding: &'a [f32],
}

/// What:
///     The usage section of a stand-in Voyage answer.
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
///     One complete stand-in Voyage answer.
/// Why:
///     The fields match the real answer's `data` and `usage` shape the tool deserializes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerBody = { data: AnswerItem[]; usage: AnswerUsage };
/// ```
#[derive(Serialize)]
struct AnswerBody<'a> {
    /// The answer items in request order.
    data: Vec<AnswerItem<'a>>,
    /// The token usage of this stand-in answer.
    usage: AnswerUsage,
}

/// What:
///     Builds one unit embedding vector of the model's width.
/// Why:
///     A nonzero vector starts at the first number and zeros elsewhere,
///     so quantization and storage are deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitVector(): number[] {
///   return Array.from({ length: VOYAGE_VECTOR_WIDTH }, (_, index) => (index === 0 ? 1 : 0));
/// }
/// ```
fn unit_vector() -> Vec<f32> {
    let mut values: Vec<f32> = vec![0.0; VOYAGE_VECTOR_WIDTH];
    values[0] = 1.0;
    return values;
}

/// What:
///     Builds a Voyage-shaped answer body from the given embeddings.
/// Why:
///     A handler returns one vector per input text and the expected token total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer_body(embeddings: number[][], totalTokens: number): string {
///   return JSON.stringify({ data: embeddings.map((embedding, index) => ({ index, embedding })), usage: { total_tokens: totalTokens } });
/// }
/// ```
fn answer_body(
    embeddings: &[Vec<f32>],
    total_tokens: u64,
) -> String {
    let items: Vec<AnswerItem<'_>> = embeddings
        .iter()
        .enumerate()
        .map(|(index, embedding)| {
            return AnswerItem {
                index,
                embedding: embedding.as_slice(),
            };
        })
        .collect();
    let body: AnswerBody<'_> = AnswerBody {
        data: items,
        usage: AnswerUsage {
            total_tokens,
        },
    };
    return serde_json::to_string(&body).expect("a stand-in answer serializes");
}

/// What:
///     Builds a successful stand-in answer for the request's input texts.
/// Why:
///     Most tests need one unit vector per text and a token total derived from the text count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer_request(request: RecordedRequest): ServerReply {
///   const count = inputTexts(request).length;
///   return ServerReply.ok(answer_body(Array.from({ length: count }, unitVector), count * TOKENS_PER_TEXT));
/// }
/// ```
fn answer_request(request: &RecordedRequest) -> ServerReply {
    let texts: Vec<String> = request.input_texts();
    let embeddings: Vec<Vec<f32>> = texts.iter().map(|_text| return unit_vector()).collect();
    let tokens: u64 = (texts.len() as u64) * TOKENS_PER_TEXT;
    return ServerReply::ok(answer_body(embeddings.as_slice(), tokens));
}

/// What:
///     A disposable folder holding one fixture repository and one stand-in bin folder.
/// Why:
///     Each test gets its own repo and PATH so parallel tests cannot see each other's files or scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { repo: string; bin: string };
/// ```
struct Fixture {
    /// The disposable parent folder that deletes both subfolders on drop.
    _folder: TempDir,
    /// The Git checkout the command runs in.
    repo: PathBuf,
    /// The folder placed first on PATH for the stand-in `file-enforcer`.
    bin: PathBuf,
}

/// What:
///     Creates,
///     configures and runs fixture repositories.
/// Why:
///     The setup repeated by every boundary test lives in one named place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { write(...); git(...); standIn(...); runEmbed(...); }
/// ```
impl Fixture {
    /// Makes an empty fixture repository and bin folder under Cargo's build directory.
    fn new(label: &str) -> Fixture {
        let prefix: String = format!("duplicate-prose-embed-{label}-");
        let folder: TempDir = Builder::new()
            .prefix(prefix.as_str())
            .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("make the fixture folder");
        let repo: PathBuf = folder.path().join("repo");
        let bin: PathBuf = folder.path().join("bin");
        fs::create_dir_all(&repo).expect("make the fixture repository folder");
        fs::create_dir_all(&bin).expect("make the stand-in bin folder");
        return Fixture {
            _folder: folder,
            repo,
            bin,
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

    /// Runs one git command inside the fixture repository with isolated git configuration.
    fn git(
        &self,
        args: &[&str],
    ) {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for git");
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", original_path)
            .env("HOME", &self.repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
            )
            .status()
            .expect("start git in the fixture repository");
        assert!(status.success(), "git {args:?} must succeed");
    }

    /// Writes an executable stand-in `file-enforcer` script in the fixture bin folder.
    fn stand_in(
        &self,
        body: &str,
    ) {
        let script: PathBuf = self.bin.join("file-enforcer");
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("write the stand-in script");
        let mut permissions = fs::metadata(&script)
            .expect("read the stand-in script metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).expect("make the stand-in script executable");
    }

    /// Builds a PATH with the fixture bin folder first and the caller's PATH after it.
    fn path_with_stand_in(&self) -> OsString {
        let original_path: OsString = std::env::var_os("PATH").expect("PATH exists for the test");
        let mut path: OsString = OsString::from(self.bin.as_os_str());
        path.push(":");
        path.push(original_path);
        return path;
    }

    /// Builds the command that runs `duplicate-prose embed` in this fixture.
    fn embed_command(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
        current_dir: Option<&Path>,
    ) -> Command {
        let path: OsString = self.path_with_stand_in();
        let mut command = Command::new(env!("CARGO_BIN_EXE_duplicate-prose"));
        command
            .arg("embed")
            .args(args)
            .current_dir(current_dir.unwrap_or(self.repo.as_path()))
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.repo);
        if let Some(key_value) = key {
            command.env(VOYAGE_API_KEY_ENV, key_value);
        }
        if let Some(endpoint_value) = endpoint {
            command.env(VOYAGE_ENDPOINT_ENV, endpoint_value);
        }
        return command;
    }

    /// Runs `duplicate-prose embed` to completion and returns its captured streams.
    fn run_embed(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
        current_dir: Option<&Path>,
    ) -> Output {
        return self
            .embed_command(args, key, endpoint, current_dir)
            .output()
            .expect("run duplicate-prose embed in the fixture repository");
    }

    /// Returns the database path at the repository root.
    fn database_path(&self) -> PathBuf {
        return self.repo.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME);
    }

    /// Opens the fixture database for assertions.
    fn open_database(&self) -> Connection {
        return Connection::open(self.database_path()).expect("open the fixture database");
    }
}

/// What:
///     Turns stderr bytes into text for assertion messages.
/// Why:
///     A failed assertion shows the command's exact diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrText(output: Output): string {
///   return output.stderr.toString('utf8');
/// }
/// ```
fn stderr_text(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).to_string();
}

/// What:
///     Turns stdout bytes into text for assertion messages.
/// Why:
///     Tests check the printed estimate and spent totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdoutText(output: Output): string {
///   return output.stdout.toString('utf8');
/// }
/// ```
fn stdout_text(output: &Output) -> String {
    return String::from_utf8_lossy(output.stdout.as_slice()).to_string();
}

/// What:
///     Builds a passage of enough distinct words for a test file.
/// Why:
///     Tests must pass the word minimum through the public setting rather than a guessed count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passageText(label: string): string {
///   return Array.from({ length: MINIMUM_PASSAGE_WORDS }, (_, index) => `${label}${index}`).join(' ');
/// }
/// ```
fn passage_text(label: &str) -> String {
    return (0..MINIMUM_PASSAGE_WORDS)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Creates a fixture with settings,
///     the stand-in and the listed tracked files.
/// Why:
///     Every test needs the same minimum repository shape and explicit tracked paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureWith(label: string, files: [string, string][]): Fixture { ... }
/// ```
fn fixture_with(
    label: &str,
    files: &[(&str, &str)],
) -> Fixture {
    let fixture: Fixture = Fixture::new(label);
    fixture.write("duplicate-prose.config.jsonc", EMPTY_SETTINGS);
    fixture.stand_in(EMPTY_OUTPUTS);
    let mut added: Vec<&str> = vec!["duplicate-prose.config.jsonc"];
    for (path, text) in files {
        fixture.write(path, text);
        added.push(path);
    }
    fixture.git(&["init", "--quiet"]);
    let mut add_args: Vec<&str> = vec!["add", "--"];
    add_args.extend(added.iter());
    fixture.git(add_args.as_slice());
    return fixture;
}

/// What:
///     Computes the 32-byte SHA-256 of a passage text for database lookups.
/// Why:
///     The database keys each vector by model and this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textHash(text: string): Uint8Array {
///   return createHash('sha256').update(text, 'utf8').digest();
/// }
/// ```
fn text_hash(text: &str) -> [u8; 32] {
    return Sha256::digest(text.as_bytes()).into();
}

/// What:
///     Runs the built command and asserts it succeeded with empty stderr.
/// Why:
///     Every successful case shares the same status and diagnostic check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectSuccess(output: Output): void {
///   expect(output.status).toBe(0);
///   expect(output.stderr).toBe('');
/// }
/// ```
fn expect_success(output: &Output) {
    assert!(output.status.success(), "stderr: {}", stderr_text(output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr_text(output));
}

/// What:
///     Checks that an already stored text is not sent again and request rows record time,
///     model,
///     count,
///     tokens and dollars.
/// Why:
///     This is the core cache rule and the cost ledger of the embed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stored text is not sent again and costs are recorded', () => { ... });
/// ```
#[test]
fn a_stored_text_is_not_sent_again_and_costs_are_recorded() {
    let first_text: String = passage_text("first");
    let second_text: String = passage_text("second");
    let fixture: Fixture = fixture_with("stored", &[("first.md", &format!("{first_text}\n"))]);
    let first_server: TestServer = TestServer::start(|request, _index, _control| {
        return answer_request(request);
    });
    let first_output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(first_server.endpoint().as_str()),
        None,
    );
    expect_success(&first_output);
    let first_requests: Vec<RecordedRequest> = first_server.recorded_requests();
    assert_eq!(first_requests.len(), 1);
    assert_eq!(first_requests[0].path, "/v1/embeddings");
    assert_eq!(
        first_requests[0].authorization.as_deref(),
        Some(format!("Bearer {STAND_IN_KEY}").as_str())
    );
    assert_eq!(first_requests[0].body["model"], VOYAGE_MODEL);
    assert_eq!(first_requests[0].body["truncation"], false);
    assert!(first_requests[0].body.get("input_type").is_none());
    assert_eq!(first_requests[0].input_texts(), vec![first_text.clone()]);
    assert!(stdout_text(&first_output).contains(&format!("tokens spent: {TOKENS_PER_TEXT}")));
    let database: Connection = fixture.open_database();
    let stored_blob: Vec<u8> = database
        .query_row(
            "SELECT vector FROM vectors WHERE model = ?1 AND text_sha256 = ?2",
            rusqlite::params![VOYAGE_MODEL, text_hash(first_text.as_str())],
            |row| return row.get::<_, Vec<u8>>(0),
        )
        .expect("the first vector is stored");
    let mut expected_vectors: Vectors =
        Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 1).expect("the model width is nonzero");
    expected_vectors
        .add_f32(unit_vector().as_slice())
        .expect("the unit vector quantizes");
    let expected_blob: Vec<u8> = expected_vectors
        .bytes_of(0)
        .expect("index zero exists")
        .iter()
        .map(|value| return *value as u8)
        .collect();
    assert_eq!(stored_blob, expected_blob);
    let request_row: (String, String, i64, i64, f64) = database
        .query_row(
            "SELECT requested_at, model, text_count, tokens, us_dollars FROM requests WHERE id = 1",
            [],
            |row| {
                return Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, f64>(4)?,
                ));
            },
        )
        .expect("the first request cost row exists");
    let _: jiff::Timestamp = request_row.0.parse().expect("the request time is ISO 8601");
    assert_eq!(request_row.1, VOYAGE_MODEL);
    assert_eq!(request_row.2, 1);
    assert_eq!(request_row.3, TOKENS_PER_TEXT as i64);
    let expected_dollars: f64 = (TOKENS_PER_TEXT as f64) * 0.12 / 1_000_000.0;
    assert!((request_row.4 - expected_dollars).abs() < 1e-12);
    drop(database);
    drop(first_server);
    fixture.write("second.md", &format!("{second_text}\n"));
    fixture.git(&["add", "--", "second.md"]);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return answer_request(request);
    });
    let second_output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
        None,
    );
    expect_success(&second_output);
    let second_requests: Vec<RecordedRequest> = second_server.recorded_requests();
    assert_eq!(second_requests.len(), 1);
    assert_eq!(second_requests[0].input_texts(), vec![second_text]);
    let count: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(count, 2);
}

/// What:
///     Checks that two places with the same text send one text and store one vector.
/// Why:
///     A duplicate place must not be paid for twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two places with the same text are sent once', () => { ... });
/// ```
#[test]
fn two_places_with_the_same_text_are_sent_once() {
    let shared_text: String = passage_text("shared");
    let fixture: Fixture = fixture_with(
        "duplicate-text",
        &[
            ("one.md", &format!("{shared_text}\n")),
            ("two.md", &format!("{shared_text}\n")),
        ],
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return answer_request(request);
    });
    let output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
        None,
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].input_texts(), vec![shared_text]);
    let count: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(count, 1);
}

/// What:
///     Checks a run cut off between two answers keeps the first answer's vectors and reruns only the rest.
/// Why:
///     A stopped process must not lose what it paid for or pay for the first half again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the process ended between two answers keeps the first and resumes', () => { ... });
/// ```
#[test]
fn the_process_ended_between_two_answers_keeps_the_first_and_resumes() {
    let paragraphs: Vec<String> = (0..4)
        .map(|index| return passage_text(format!("part{index}").as_str()))
        .collect();
    let mut file_text: String = String::new();
    for (index, paragraph) in paragraphs.iter().enumerate() {
        file_text.push_str(format!("# Part {index}\n\n{paragraph}\n\n").as_str());
    }
    let fixture: Fixture = fixture_with("cut-off", &[("notes.md", &file_text)]);
    let (sender, receiver) = mpsc::channel::<()>();
    let first_server: TestServer = TestServer::start(move |request, index, control| match index {
        0 => {
            return ServerReply::status(400, TOO_LARGE_BODY.to_string());
        }
        1 => {
            return answer_request(request);
        }
        _ => {
            let _ = sender.send(());
            control.wait_for_release();
            return answer_request(request);
        }
    });
    let endpoint: String = first_server.endpoint();
    let mut child: Child = fixture
        .embed_command(&[], Some(STAND_IN_KEY), Some(endpoint.as_str()), None)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start duplicate-prose embed");
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the server saw the request for the second half");
    child.kill().expect("kill the cut-off embed process");
    let _status = child.wait().expect("wait for the killed process");
    let first_requests: Vec<RecordedRequest> = first_server.recorded_requests();
    assert_eq!(first_requests.len(), 3);
    assert_eq!(first_requests[0].input_texts().len(), 4);
    assert_eq!(first_requests[1].input_texts().len(), 2);
    assert_eq!(first_requests[2].input_texts().len(), 2);
    let stored_after_kill: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors after kill");
    assert_eq!(stored_after_kill, 2);
    drop(first_server);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return answer_request(request);
    });
    let second_output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
        None,
    );
    expect_success(&second_output);
    let second_requests: Vec<RecordedRequest> = second_server.recorded_requests();
    assert_eq!(second_requests.len(), 1);
    assert_eq!(
        second_requests[0].input_texts(),
        vec![paragraphs[2].clone(), paragraphs[3].clone()]
    );
    let stored_after_resume: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors after resume");
    assert_eq!(stored_after_resume, 4);
}

/// What:
///     Checks an answer with the wrong count stops the run and stores nothing.
/// Why:
///     A short answer cannot be paired with the requested texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an answer with a wrong count is refused', () => { ... });
/// ```
#[test]
fn an_answer_with_a_wrong_count_is_refused() {
    let first_text: String = passage_text("countone");
    let second_text: String = passage_text("counttwo");
    let fixture: Fixture = fixture_with(
        "wrong-count",
        &[
            ("one.md", &format!("{first_text}\n")),
            ("two.md", &format!("{second_text}\n")),
        ],
    );
    let server: TestServer = TestServer::start(|_request, _index, _control| {
        let embeddings: Vec<Vec<f32>> = vec![unit_vector()];
        return ServerReply::ok(answer_body(embeddings.as_slice(), TOKENS_PER_TEXT));
    });
    let output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
        None,
    );
    assert!(!output.status.success());
    let errors: String = stderr_text(&output);
    assert!(
        errors.contains("returned 1 embeddings for 2 texts"),
        "stderr: {errors}"
    );
    let database: Connection = fixture.open_database();
    let vectors: i64 = database
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    let requests: i64 = database
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count requests");
    assert_eq!(vectors, 0);
    assert_eq!(requests, 0);
}

/// What:
///     Checks an answer with the wrong vector width stops the run and stores nothing.
/// Why:
///     A vector of another width cannot be stored as the model's 1024-byte blob.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an answer with a wrong width is refused', () => { ... });
/// ```
#[test]
fn an_answer_with_a_wrong_width_is_refused() {
    let text: String = passage_text("width");
    let fixture: Fixture = fixture_with("wrong-width", &[("note.md", &format!("{text}\n"))]);
    let server: TestServer = TestServer::start(|_request, _index, _control| {
        let mut short: Vec<f32> = unit_vector();
        // `pop().expect(...)` removes the last number, making the width one short of VOYAGE_VECTOR_WIDTH.
        let _removed: f32 = short.pop().expect("the unit vector has a last number");
        let embeddings: Vec<Vec<f32>> = vec![short];
        return ServerReply::ok(answer_body(embeddings.as_slice(), TOKENS_PER_TEXT));
    });
    let output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
        None,
    );
    assert!(!output.status.success());
    let errors: String = stderr_text(&output);
    assert!(
        errors.contains(&format!("returned {} numbers", VOYAGE_VECTOR_WIDTH - 1)),
        "stderr: {errors}"
    );
    assert!(
        errors.contains(&format!("where {VOYAGE_VECTOR_WIDTH} are expected")),
        "stderr: {errors}"
    );
    let vectors: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vectors, 0);
}

/// What:
///     Checks a 401 prints the status and keeps both the key and the answer text out of all output.
/// Why:
///     Voyage's 401 body could repeat the key,
///     and the command must never print it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a 401 prints the status without the key or the answer body', () => { ... });
/// ```
#[test]
fn a_401_prints_the_status_without_the_key_or_answer_body() {
    let text: String = passage_text("unauthorized");
    let fixture: Fixture = fixture_with("401", &[("note.md", &format!("{text}\n"))]);
    let answer_marker: &str = "answer-marker-401";
    let body_text: String = format!("invalid key {STAND_IN_KEY} {answer_marker}");
    let server: TestServer = TestServer::start(move |_request, _index, _control| {
        #[derive(Serialize)]
        struct ErrorBody<'a> {
            detail: &'a str,
        }
        let body: String = serde_json::to_string(&ErrorBody {
            detail: body_text.as_str(),
        })
        .expect("the stand-in refusal serializes");
        return ServerReply::status(401, body);
    });
    let output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
        None,
    );
    assert!(!output.status.success());
    let stdout: String = stdout_text(&output);
    let stderr: String = stderr_text(&output);
    assert!(stderr.contains("401"), "stderr: {stderr}");
    assert!(stderr.contains("closed"), "stderr: {stderr}");
    assert!(stderr.contains("open terminal"), "stderr: {stderr}");
    assert!(
        stderr.contains("nothing is paid for twice"),
        "stderr: {stderr}"
    );
    assert!(!stdout.contains(STAND_IN_KEY));
    assert!(!stderr.contains(STAND_IN_KEY));
    assert!(!stdout.contains(answer_marker));
    assert!(!stderr.contains(answer_marker));
}

/// What:
///     Checks a missing key names both ways to start the tool and makes no request.
/// Why:
///     New terminals hold the stand-in themselves and older ones need `secret run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing key names both ways to start', () => { ... });
/// ```
#[test]
fn a_missing_key_names_both_ways_to_start() {
    let text: String = passage_text("missingkey");
    let fixture: Fixture = fixture_with("missing-key", &[("note.md", &format!("{text}\n"))]);
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return answer_request(request);
    });
    let output: Output = fixture.run_embed(&[], None, Some(server.endpoint().as_str()), None);
    assert!(!output.status.success());
    let errors: String = stderr_text(&output);
    assert!(errors.contains(VOYAGE_API_KEY_ENV), "stderr: {errors}");
    assert!(errors.contains("duplicate-prose embed"), "stderr: {errors}");
    assert!(
        errors.contains("secret run -- duplicate-prose embed"),
        "stderr: {errors}"
    );
    assert!(server.recorded_requests().is_empty());
}

/// What:
///     Checks a lost connection is retried like a 5xx answer and then succeeds.
/// Why:
///     With thousands of requests one dropped connection must not end a paid run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a lost connection is retried', () => { ... });
/// ```
#[test]
fn a_lost_connection_is_retried_like_a_5xx() {
    let text: String = passage_text("lostconnection");
    let fixture: Fixture = fixture_with("lost-connection", &[("note.md", &format!("{text}\n"))]);
    let server: TestServer = TestServer::start(|request, index, _control| {
        if index == 0 {
            return ServerReply::close();
        }
        return answer_request(request);
    });
    let endpoint: String = server.endpoint();
    let started: Instant = Instant::now();
    let output: Output = fixture.run_embed(&[], Some(STAND_IN_KEY), Some(endpoint.as_str()), None);
    let elapsed: Duration = started.elapsed();
    expect_success(&output);
    assert!(
        elapsed >= VOYAGE_FIRST_RETRY_WAIT,
        "elapsed {elapsed:?} is shorter than the first retry wait {VOYAGE_FIRST_RETRY_WAIT:?}"
    );
    assert_eq!(server.recorded_requests().len(), 2);
    let vectors: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vectors, 1);
}

/// What:
///     Checks a 429 is retried after the first wait and then succeeds.
/// Why:
///     The wait must really happen before the retry,
///     not only be named in code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a 429 is retried after the first wait', () => { ... });
/// ```
#[test]
fn a_429_is_retried_after_the_first_wait() {
    let text: String = passage_text("ratelimit");
    let fixture: Fixture = fixture_with("429", &[("note.md", &format!("{text}\n"))]);
    let server: TestServer = TestServer::start(|request, index, _control| {
        if index == 0 {
            return ServerReply::status(429, "{}".to_string());
        }
        return answer_request(request);
    });
    let endpoint: String = server.endpoint();
    let started: Instant = Instant::now();
    let output: Output = fixture.run_embed(&[], Some(STAND_IN_KEY), Some(endpoint.as_str()), None);
    let elapsed: Duration = started.elapsed();
    expect_success(&output);
    assert!(
        elapsed >= VOYAGE_FIRST_RETRY_WAIT,
        "elapsed {elapsed:?} is shorter than the first retry wait {VOYAGE_FIRST_RETRY_WAIT:?}"
    );
    assert_eq!(server.recorded_requests().len(), 2);
    let vectors: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vectors, 1);
}

/// What:
///     Checks a too-large refusal sends the batch again in two halves.
/// Why:
///     A real token count above the estimate must still embed every text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a too-large refusal splits the request in halves', () => { ... });
/// ```
#[test]
fn a_too_large_refusal_splits_the_request_in_halves() {
    let paragraphs: Vec<String> = (0..4)
        .map(|index| return passage_text(format!("split{index}").as_str()))
        .collect();
    let mut file_text: String = String::new();
    for (index, paragraph) in paragraphs.iter().enumerate() {
        file_text.push_str(format!("# Split {index}\n\n{paragraph}\n\n").as_str());
    }
    let fixture: Fixture = fixture_with("too-large", &[("notes.md", &file_text)]);
    let server: TestServer = TestServer::start(|request, _index, _control| {
        if request.input_texts().len() > 2 {
            return ServerReply::status(400, TOO_LARGE_BODY.to_string());
        }
        return answer_request(request);
    });
    let output: Output = fixture.run_embed(
        &[],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
        None,
    );
    expect_success(&output);
    let lens: Vec<usize> = server
        .recorded_requests()
        .iter()
        .map(|request| return request.input_texts().len())
        .collect();
    assert_eq!(lens, vec![4, 2, 2]);
    let database: Connection = fixture.open_database();
    let vectors: i64 = database
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    let requests: i64 = database
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count request rows");
    assert_eq!(vectors, 4);
    assert_eq!(requests, 2);
    assert!(stdout_text(&output).contains(&format!(
        "tokens spent: {}",
        (paragraphs.len() as u64) * TOKENS_PER_TEXT
    )));
}

/// What:
///     Checks `--estimate` prints the missing count,
///     estimated tokens and dollars without a key or database.
/// Why:
///     The owner can see the cost before paying,
///     and the estimate must not need credentials or write files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('estimate prints the cost without a key', () => { ... });
/// ```
#[test]
fn estimate_prints_the_cost_without_a_key() {
    let shared_text: String = passage_text("sharedestimate");
    let other_text: String = passage_text("otherestimate");
    let fixture: Fixture = fixture_with(
        "estimate",
        &[
            ("one.md", &format!("{shared_text}\n")),
            ("two.md", &format!("{shared_text}\n")),
            ("three.md", &format!("{other_text}\n")),
        ],
    );
    let output: Output = fixture.run_embed(&["--estimate"], None, None, None);
    expect_success(&output);
    let stdout: String = stdout_text(&output);
    assert!(
        stdout.contains("texts without a vector: 2"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("estimated tokens: "), "stdout: {stdout}");
    assert!(
        stdout.contains("estimated US dollars: "),
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("tokens spent:"), "stdout: {stdout}");
    assert!(!fixture.repo.join(DATABASE_DIRECTORY).exists());
}

/// What:
///     Checks a database made by a newer version is refused and left byte for byte as it was.
/// Why:
///     A newer schema must not be changed by an older build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a newer database is refused and left alone', () => { ... });
/// ```
#[test]
fn a_newer_database_is_refused_and_left_as_it_was() {
    let text: String = passage_text("newerdb");
    let fixture: Fixture = fixture_with("newer-db", &[("note.md", &format!("{text}\n"))]);
    let database_path: PathBuf = fixture.database_path();
    fs::create_dir_all(
        database_path
            .parent()
            .expect("the database path has a parent folder"),
    )
    .expect("make the database folder");
    {
        let connection: Connection =
            Connection::open(&database_path).expect("create the newer database");
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .expect("mark the newer schema version");
        connection
            .execute_batch(
                "CREATE TABLE future_marker (value TEXT); INSERT INTO future_marker (value) VALUES ('kept');",
            )
            .expect("write the newer database content");
    }
    let before: Vec<u8> = fs::read(&database_path).expect("read the newer database before the run");
    let output: Output = fixture.run_embed(&["--estimate"], None, None, None);
    assert!(!output.status.success());
    let errors: String = stderr_text(&output);
    assert!(
        errors.contains("newer than this duplicate-prose supports"),
        "stderr: {errors}"
    );
    assert!(
        errors.contains(&format!("version {}", SCHEMA_VERSION + 1)),
        "stderr: {errors}"
    );
    let after: Vec<u8> = fs::read(&database_path).expect("read the newer database after the run");
    assert_eq!(before, after);
}
