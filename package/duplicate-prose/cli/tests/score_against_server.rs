#![cfg(unix)]

//! What:
//!     Binary-boundary tests for `duplicate-prose score` against a loopback server the tests start.
//! Why:
//!     The command must ask both rerank models only for missing directions,
//!     leave out same-file and configured pairs,
//!     keep answers across a cut-off run,
//!     and leave both models' scores and costs in SQLite without reaching real Voyage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoreAgainstServer.test.ts: fixture repo, loopback HTTP server, built duplicate-prose binary
//! ```

use monochromatic_empty_home as _;

/// Import the statement cutter for the statement-step tests.
/// What:
///     `statements_of_place` cuts one place text into the statements step 5 asks;
///     its sibling is the shared statement index inside the crate.
/// Why:
///     Tests build the expected statement keys from the same cut the score command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace } from '../src/statements.ts';
/// ```
use monochromatic_duplicate_prose::statements::statements_of_place;
/// Import the public constants and entry points the tests use.
/// What:
///     The schema version,
///     database names,
///     model names,
///     vector width,
///     reranker instructions,
///     endpoint variable,
///     commit batch wait,
///     cut-offs,
///     minimum passage words,
///     the longest query,
///     pair evaluator and prices come from the library.
/// Why:
///     Tests derive every expected value from the named constants instead of repeating literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DATABASE_DIRECTORY, DATABASE_FILE_NAME, MAX_RERANK_QUERY_TOKENS, MINIMUM_PASSAGE_WORDS, PLACE_RULE_FIRST_PASS_LITE_AT_LEAST, PLACE_RULE_SECOND_PASS_AT_LEAST, PLACE_RULE_SHOW_CUTOFF, PlacePairAnswer, RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE, RERANK_INSTRUCTION_SAYS, RERANK_LITE_MODEL, SCHEMA_VERSION, SCORE_COMMIT_BATCH_WAIT, VOYAGE_API_KEY_ENV, VOYAGE_ENDPOINT_ENV, VOYAGE_FIRST_RETRY_WAIT, VOYAGE_MAX_ATTEMPTS, VOYAGE_MODEL, VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_VECTOR_WIDTH, evaluate_stored_place_pair, people_score_from_result, price_for } from '../src/index.ts';
/// ```
use monochromatic_duplicate_prose::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    MAX_RERANK_QUERY_TOKENS,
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
    SCORE_COMMIT_BATCH_WAIT,
    VOYAGE_API_KEY_ENV,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_FIRST_RETRY_WAIT,
    VOYAGE_MAX_ATTEMPTS,
    VOYAGE_MODEL,
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_VECTOR_WIDTH,
    evaluate_stored_place_pair,
    people_score_from_result,
    price_for,
};
/// Import the shared vector collection to derive expected stored bytes.
/// What:
///     `Vectors::add_f32` and `bytes_of` quantize a float vector to signed bytes.
/// Why:
///     The fixture stores vectors in the same byte form the real embed command stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the SQLite connection to create a version 1 database and inspect stored rows.
/// What:
///     `rusqlite::Connection` opens the fixture database directly from the test.
/// Why:
///     Tests set up version 1 files and check vectors,
///     scores and cost rows after the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::Connection;
/// Import the JSON value reader and serializer derive.
/// What:
///     `Value` reads request bodies and `Serialize` writes stand-in answers without `serde_json::json!`.
/// Why:
///     The server checks what the binary sent and answers with Voyage-shaped JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse and JSON.stringify.
/// ```
use serde::Serialize;
use serde_json::Value;
/// Import the SHA-256 hasher for computing stored keys in assertions.
/// What:
///     `Sha256::digest` hashes a passage's UTF-8 bytes into the 32-byte key the database uses.
/// Why:
///     Tests look up stored scores and verify which texts are already paid for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// Import the set that remembers which questions were asked.
/// What:
///     `HashSet` from the standard library keeps each value once and has no order;
///     `insert` answers whether the value is new.
/// Why:
///     The equal-text test must notice a pair of texts that is asked,
///     and paid for,
///     a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// const asked = new Set<string>();
/// ```
use std::collections::HashSet;
/// Import the owned OS string type for PATH values.
/// What:
///     `OsString` owns a `PATH` value without forcing UTF-8.
/// Why:
///     `PATH` is built from the fixture bin folder and the inherited `PATH`.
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
/// import { mkdirSync, writeFileSync, chmodSync } from 'node:fs';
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
/// import { createReadStream } from 'node:fs';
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
use std::path::PathBuf;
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
/// // Built in: Promise plus AbortController.
/// ```
use std::sync::mpsc;
/// Import the synchronization types shared between the server thread and the test.
/// What:
///     `Mutex` guards the request list and release flag and `Condvar` wakes blocked handlers;
///     their sibling `AtomicBool` is the server's stop flag.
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
/// Import the time types for timed waits.
/// What:
///     `Instant` is a monotonic clock reading and `Duration` is a length of time.
/// Why:
///     The cut-off test waits past the named commit batch wait before killing the process.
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
///     Most score tests need the plain settings shape without pattern rules.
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
///     The stand-in token count one lite rerank answer reports.
/// Why:
///     A made-up boundary value lets the cost test compute expected dollars;
///     it is not a Voyage capture and no real token behaviour rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_REQUEST_TOKENS = 31;
/// ```
const LITE_REQUEST_TOKENS: u64 = 31;

/// What:
///     The stand-in token count one instructed rerank answer reports.
/// Why:
///     A different made-up boundary value tells the two models' cost rows apart;
///     it is not a Voyage capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTRUCTED_REQUEST_TOKENS = 47;
/// ```
const INSTRUCTED_REQUEST_TOKENS: u64 = 47;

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
    /// such as `/v1/rerank`.
    path: String,
    /// The `authorization` header exactly as received.
    authorization: Option<String>,
    /// The parsed JSON request body.
    body: Value,
}

/// What:
///     Reads the request fields the score tests compare.
/// Why:
///     Tests check the query text,
///     document list and model without repeating JSON field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordedRequest { queryText(); documentTexts(); model(); }
/// ```
impl RecordedRequest {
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

    /// Tells whether the request lets Voyage read only the first part of its texts.
    fn may_be_shortened(&self) -> bool {
        return self
            .body
            .get("truncation")
            .and_then(Value::as_bool)
            .expect("every rerank request says whether Voyage may shorten");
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
}

/// What:
///     The shared stop flag and release condition of one test server.
/// Why:
///     The server thread can be awakened on drop,
///     and a handler can wait for the cut-off test to finish.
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
///     Each test scripts the response for each request and can signal the test thread.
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

    /// Returns the rerank endpoint URL for this server.
    fn endpoint(&self) -> String {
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
    let reason: &str = match reply.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Status",
    };
    // A rate limit asks for no wait at all, so the test waits only the tool's own shortest one each time.
    let asked_wait: &str = if reply.status == 429 {
        "Retry-After: 0\r\n"
    } else {
        ""
    };
    let head: String = format!(
        "HTTP/1.1 {} {reason}\r\n{asked_wait}Content-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.body.len()
    );
    stream.write_all(head.as_bytes())?;
    return stream.write_all(reply.body.as_bytes());
}

/// What:
///     One score entry of a stand-in Voyage rerank answer.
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
///     The usage section of a stand-in Voyage rerank answer.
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
///     One complete stand-in Voyage rerank answer.
/// Why:
///     The fields match the documented `data` and `usage` shape the tool deserializes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankAnswerBody = { data: RerankItem[]; usage: AnswerUsage };
/// ```
#[derive(Serialize)]
struct RerankAnswerBody {
    /// The answer items in the handler's chosen order.
    data: Vec<RerankItem>,
    /// The token usage of this stand-in answer.
    usage: AnswerUsage,
}

/// What:
///     Builds a Voyage-shaped rerank answer body from index and score entries.
/// Why:
///     A handler can return entries in any order and tests check the tool pairs them by index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rerankAnswerBody(entries: [number, number][], totalTokens: number): string {
///   return JSON.stringify({ data: entries.map(([index, relevance_score]) => ({ index, relevance_score })), usage: { total_tokens: totalTokens } });
/// }
/// ```
fn rerank_answer_body(
    entries: &[(usize, f64)],
    total_tokens: u64,
) -> String {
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
            total_tokens,
        },
    };
    return serde_json::to_string(&body).expect("a stand-in answer serializes");
}

/// What:
///     Builds an answer giving every requested document the same score.
/// Why:
///     Most tests only care which requests were sent,
///     not per-document differences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniformAnswer(request: RecordedRequest, score: number, tokens: number): ServerReply {
///   const entries = request.documentTexts().map((_, index) => [index, score]);
///   return ServerReply.ok(rerankAnswerBody(entries, tokens));
/// }
/// ```
fn uniform_answer(
    request: &RecordedRequest,
    score: f64,
    tokens: u64,
) -> ServerReply {
    let count: usize = request.document_texts().len();
    let entries: Vec<(usize, f64)> = (0..count).map(|index| return (index, score)).collect();
    return ServerReply::ok(rerank_answer_body(entries.as_slice(), tokens));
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
/// class Fixture { write(...); git(...); standIn(...); runScore(...); }
/// ```
impl Fixture {
    /// Makes an empty fixture repository and bin folder under Cargo's build directory.
    fn new(label: &str) -> Fixture {
        let prefix: String = format!("duplicate-prose-score-{label}-");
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

    /// Builds the command that runs `duplicate-prose score` in this fixture.
    fn score_command(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
    ) -> Command {
        let path: OsString = self.path_with_stand_in();
        let mut command = Command::new(env!("CARGO_BIN_EXE_duplicate-prose"));
        command
            .arg("score")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.repo);
        if let Some(key_value) = key {
            command.env(VOYAGE_API_KEY_ENV, key_value);
        }
        if let Some(endpoint_value) = endpoint {
            command.env(VOYAGE_RERANK_ENDPOINT_ENV, endpoint_value);
            // `replace` makes the address of the embeddings on the same stand-in server.
            command.env(
                VOYAGE_ENDPOINT_ENV,
                endpoint_value.replace("/v1/rerank", "/v1/embeddings"),
            );
        }
        return command;
    }

    /// Runs `duplicate-prose score` to completion and returns its captured streams.
    fn run_score(
        &self,
        args: &[&str],
        key: Option<&str>,
        endpoint: Option<&str>,
    ) -> Output {
        return self
            .score_command(args, key, endpoint)
            .output()
            .expect("run duplicate-prose score in the fixture repository");
    }

    /// Returns the database path at the repository root.
    fn database_path(&self) -> PathBuf {
        return self.repo.join(DATABASE_DIRECTORY).join(DATABASE_FILE_NAME);
    }

    /// Opens the fixture database for assertions.
    fn open_database(&self) -> Connection {
        return Connection::open(self.database_path()).expect("open the fixture database");
    }

    /// Creates a version 1 database with the given vector rows and one optional old cost row.
    fn create_version_one_database(
        &self,
        vectors: &[(&str, Vec<f32>)],
        old_request: Option<(&str, &str, i64, i64, f64)>,
    ) {
        let database_path: PathBuf = self.database_path();
        fs::create_dir_all(
            database_path
                .parent()
                .expect("the database path has a parent folder"),
        )
        .expect("make the database folder");
        let connection: Connection =
            Connection::open(&database_path).expect("create the version 1 database");
        connection
            .execute_batch(
                "CREATE TABLE vectors (
                    model TEXT NOT NULL,
                    text_sha256 BLOB NOT NULL,
                    vector BLOB NOT NULL,
                    PRIMARY KEY (model, text_sha256)
                ) WITHOUT ROWID;
                CREATE TABLE requests (
                    id INTEGER PRIMARY KEY,
                    requested_at TEXT NOT NULL,
                    model TEXT NOT NULL,
                    text_count INTEGER NOT NULL,
                    tokens INTEGER NOT NULL,
                    us_dollars REAL NOT NULL
                );
                PRAGMA user_version = 1;",
            )
            .expect("create the version 1 schema");
        for (text, vector) in vectors {
            let bytes: Vec<u8> = quantized_vector_bytes(vector.as_slice());
            connection
                .execute(
                    "INSERT INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
                    rusqlite::params![VOYAGE_MODEL, text_hash(text), bytes],
                )
                .expect("insert one fixture vector");
        }
        if let Some((requested_at, model, text_count, tokens, dollars)) = old_request {
            connection
                .execute(
                    "INSERT INTO requests (requested_at, model, text_count, tokens, us_dollars) VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![requested_at, model, text_count, tokens, dollars],
                )
                .expect("insert the old cost row");
        }
    }
}

/// What:
///     Turns stderr bytes into text for assertion messages.
/// Why:
///     A failed assertion shows the command's exact diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrText(output: Output): string { return output.stderr.toString('utf8'); }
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
/// function stdoutText(output: Output): string { return output.stdout.toString('utf8'); }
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
/// function fixtureWith(label: string, files: [string, string][], settings: string): Fixture { ... }
/// ```
fn fixture_with(
    label: &str,
    files: &[(&str, &str)],
    settings: &str,
) -> Fixture {
    let fixture: Fixture = Fixture::new(label);
    fixture.write("duplicate-prose.config.jsonc", settings);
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
///     Computes the 32-byte SHA-256 of one text for database lookups.
/// Why:
///     The database keys vectors and scores by model,
///     instruction and these digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textHash(text: string): Uint8Array { return createHash('sha256').update(text, 'utf8').digest(); }
/// ```
fn text_hash(text: &str) -> [u8; 32] {
    return Sha256::digest(text.as_bytes()).into();
}

/// What:
///     Builds a vector of the model width whose first numbers are the given weights and the rest are zero.
/// Why:
///     Tests need deterministic vectors without paying Voyage for embeddings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vectorWith(weights: number[]): number[] {
///   const values = Array(VOYAGE_VECTOR_WIDTH).fill(0);
///   weights.forEach((value, index) => { values[index] = value; });
///   return values;
/// }
/// ```
fn vector_with(weights: &[f32]) -> Vec<f32> {
    let mut values: Vec<f32> = vec![0.0; VOYAGE_VECTOR_WIDTH];
    for (index, value) in weights.iter().enumerate() {
        values[index] = *value;
    }
    return values;
}

/// What:
///     Quantizes one float vector to the signed bytes the store holds.
/// Why:
///     Fixture vectors must match what the real embed command would store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quantizedVectorBytes(vector: number[]): Uint8Array { ... }
/// ```
fn quantized_vector_bytes(vector: &[f32]) -> Vec<u8> {
    let mut vectors: Vectors =
        Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 1).expect("the model width is nonzero");
    vectors
        .add_f32(vector)
        .expect("the fixture vector quantizes");
    return vectors
        .bytes_of(0)
        .expect("index zero exists")
        .iter()
        .map(|value| return *value as u8)
        .collect();
}

/// What:
///     Runs the built score command and asserts it succeeded with empty stderr.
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
///     Checks both directions are asked for a pair and averaged,
///     with the second model asked only after the average reaches the threshold.
/// Why:
///     The plan's first and second rerankers work on directions of one unordered pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('both directions are asked and averaged', () => { ... });
/// ```
#[test]
fn both_directions_are_asked_and_averaged() {
    let text_a: String = passage_text("alpha");
    let text_b: String = passage_text("beta");
    let fixture: Fixture = fixture_with(
        "both-directions",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&text_a, vector.clone()), (&text_b, vector)], None);
    // The higher first-model score passes 0.62 while the lower one lies under it.
    let lite_from_a: f64 = PLACE_RULE_FIRST_PASS_LITE_AT_LEAST + 0.08;
    let lite_from_b: f64 = PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - 0.07;
    let lite_a: String = text_a.clone();
    let server: TestServer = TestServer::start(move |request, _index, _control| {
        let model: String = request.model();
        let query: String = request.query_text();
        if model == RERANK_LITE_MODEL && query.starts_with(RERANK_INSTRUCTION_SAYS) {
            let text: &str = &query[RERANK_INSTRUCTION_SAYS.len()..];
            let score: f64 = if text == lite_a { 0.8 } else { 0.4 };
            return uniform_answer(request, score, LITE_REQUEST_TOKENS);
        }
        if model == RERANK_LITE_MODEL {
            assert!(
                query.starts_with(RERANK_INSTRUCTION_ONCE),
                "query: {query:?}"
            );
            let text: &str = &query[RERANK_INSTRUCTION_ONCE.len()..];
            let score: f64 = if text == lite_a {
                lite_from_a
            } else {
                lite_from_b
            };
            return uniform_answer(request, score, LITE_REQUEST_TOKENS);
        }
        assert!(
            query.starts_with(RERANK_INSTRUCTION_ONCE),
            "query: {query:?}"
        );
        let text: &str = &query[RERANK_INSTRUCTION_ONCE.len()..];
        let score: f64 = if text == lite_a { 0.6 } else { 0.5 };
        return uniform_answer(request, score, INSTRUCTED_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let lite_once_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_ONCE);
        })
        .collect();
    let instructed_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| return request.model() == RERANK_INSTRUCTED_MODEL)
        .collect();
    let lite_says_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .collect();
    assert_eq!(lite_once_requests.len(), 2, "lite requests: {requests:?}");
    assert_eq!(instructed_requests.len(), 2);
    assert_eq!(lite_says_requests.len(), 2);
    for request in requests.iter() {
        assert_eq!(request.path, "/v1/rerank");
        assert_eq!(
            request.authorization.as_deref(),
            Some(format!("Bearer {STAND_IN_KEY}").as_str())
        );
        assert_eq!(request.body["truncation"], false);
    }
    let lite_queries: Vec<String> = lite_once_requests
        .iter()
        .map(|request| return request.query_text()[RERANK_INSTRUCTION_ONCE.len()..].to_string())
        .collect();
    assert!(lite_queries.contains(&text_a), "queries: {lite_queries:?}");
    assert!(lite_queries.contains(&text_b), "queries: {lite_queries:?}");
    for request in lite_once_requests.iter() {
        assert!(request.query_text() != request.document_texts()[0]);
    }
    for request in instructed_requests.iter() {
        let query: String = request.query_text();
        assert!(
            query.starts_with(RERANK_INSTRUCTION_ONCE),
            "query: {query:?}"
        );
        let text: &str = &query[RERANK_INSTRUCTION_ONCE.len()..];
        assert!(text == text_a || text == text_b, "text: {text:?}");
    }
    for request in lite_says_requests.iter() {
        let query: String = request.query_text();
        assert!(
            query.starts_with(RERANK_INSTRUCTION_SAYS),
            "query: {query:?}"
        );
        let text: &str = &query[RERANK_INSTRUCTION_SAYS.len()..];
        assert!(text == text_a || text == text_b, "text: {text:?}");
    }
    let database: Connection = fixture.open_database();
    let score_of = |query: &str, document: &str, model: &str, instruction: &str| -> f64 {
        return database
            .query_row(
                "SELECT score FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2) AND query_sha256 = ?3 AND document_sha256 = ?4",
                rusqlite::params![model, instruction, text_hash(query), text_hash(document)],
                |row| return row.get::<_, f64>(0),
            )
            .expect("the directional score is stored");
    };
    assert_eq!(
        score_of(&text_a, &text_b, RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE),
        lite_from_a
    );
    assert_eq!(
        score_of(&text_b, &text_a, RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE),
        lite_from_b
    );
    assert_eq!(
        score_of(
            &text_a,
            &text_b,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE
        ),
        0.6
    );
    assert_eq!(
        score_of(
            &text_b,
            &text_a,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE
        ),
        0.5
    );
    assert_eq!(
        score_of(&text_a, &text_b, RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS),
        0.8
    );
    assert_eq!(
        score_of(&text_b, &text_a, RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS),
        0.4
    );
    let evaluated: PlacePairAnswer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        text_a.as_str(),
        text_b.as_str(),
        "score",
    )
    .expect("the stored scores evaluate");
    let PlacePairAnswer::Scored(evaluation) = evaluated else {
        panic!("all three steps stored scores for the pair");
    };
    assert!((0.0..=1.0).contains(&evaluation.score));
    assert_eq!(
        evaluation
            .first_statement
            .as_ref()
            .map(|hit| return hit.score),
        Some(0.8)
    );
    let stdout: String = stdout_text(&output);
    assert!(stdout.contains("tokens spent: "), "stdout: {stdout}");
    assert!(stdout.contains("US dollars spent: "), "stdout: {stdout}");
}

/// What:
///     Checks a stored score is not asked again after a file moves,
///     and a changed text is asked again.
/// Why:
///     Scores are keyed by the hashes of both texts,
///     so moving a file keeps every answer and changing a text gets a new key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stored score is not asked again and a changed text is', () => { ... });
/// ```
#[test]
fn a_stored_score_is_not_asked_again_and_a_changed_text_is() {
    let text_a: String = passage_text("stable");
    let text_b: String = passage_text("moving");
    let fixture: Fixture = fixture_with(
        "stored-score",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&text_a, vector.clone()), (&text_b, vector)], None);
    let first_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.2, LITE_REQUEST_TOKENS);
    });
    let first_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(first_server.endpoint().as_str()),
    );
    expect_success(&first_output);
    assert_eq!(first_server.recorded_requests().len(), 2);
    drop(first_server);
    fixture.git(&["mv", "b.md", "c.md"]);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.2, LITE_REQUEST_TOKENS);
    });
    let second_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
    );
    expect_success(&second_output);
    assert!(
        second_server.recorded_requests().is_empty(),
        "a moved file must keep its stored scores"
    );
    let stored_after_move: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores");
    assert_eq!(stored_after_move, 2);
    drop(second_server);
    let changed_text: String = passage_text("changed");
    fixture.write("c.md", &format!("{changed_text}\n"));
    fixture.git(&["add", "--", "c.md"]);
    {
        let database: Connection = fixture.open_database();
        database
            .execute(
                "INSERT INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
                rusqlite::params![
                    VOYAGE_MODEL,
                    text_hash(changed_text.as_str()),
                    quantized_vector_bytes(vector_with(&[1.0]).as_slice())
                ],
            )
            .expect("store the changed text's vector");
    }
    let third_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.2, LITE_REQUEST_TOKENS);
    });
    let third_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(third_server.endpoint().as_str()),
    );
    expect_success(&third_output);
    let third_requests: Vec<RecordedRequest> = third_server.recorded_requests();
    assert_eq!(third_requests.len(), 2);
    for request in third_requests.iter() {
        let query: String = request.query_text();
        let documents: Vec<String> = request.document_texts();
        assert!(
            query.ends_with(changed_text.as_str()) || documents.contains(&changed_text),
            "request: {request:?}"
        );
    }
    let stored_after_change: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores");
    assert_eq!(stored_after_change, 4);
}

/// What:
///     Checks passages of the same file and of a never-compared file pair are left out.
/// Why:
///     The search rule must skip same-file comparisons and every configured pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the same file and a forbidden pair are left out', () => { ... });
/// ```
#[test]
fn the_same_file_and_a_forbidden_pair_are_left_out() {
    let a1: String = passage_text("oneparagraph");
    let a2: String = passage_text("twoparagraph");
    let b1: String = passage_text("bee");
    let c1: String = passage_text("cee");
    let settings: &str =
        "{\n  \"excludedPatterns\": [],\n  \"neverComparedPairs\": [[\"a.md\", \"b.md\"]]\n}\n";
    let fixture: Fixture = fixture_with(
        "forbidden-pairs",
        &[
            ("a.md", &format!("# One\n\n{a1}\n\n# Two\n\n{a2}\n")),
            ("b.md", &format!("{b1}\n")),
            ("c.md", &format!("{c1}\n")),
        ],
        settings,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&a1, vector.clone()),
            (&a2, vector.clone()),
            (&b1, vector.clone()),
            (&c1, vector),
        ],
        None,
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let labels: Vec<(&str, &str, &str)> = vec![
        ("a", a1.as_str(), "a.md"),
        ("a", a2.as_str(), "a.md"),
        ("b", b1.as_str(), "b.md"),
        ("c", c1.as_str(), "c.md"),
    ];
    let file_of = |text: &str| -> &str {
        for (_, place, file) in labels.iter() {
            if *place == text {
                return file;
            }
        }
        return "unknown";
    };
    let mut seen_pairs: Vec<(String, String)> = Vec::new();
    for request in server.recorded_requests() {
        let query: String = request.query_text();
        let plain_query: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        let query_file: &str = file_of(plain_query);
        for document in request.document_texts() {
            let document_file: &str = file_of(document.as_str());
            assert_ne!(query_file, document_file, "same file compared: {request:?}");
            let ordered: (String, String) = if query_file < document_file {
                (query_file.to_string(), document_file.to_string())
            } else {
                (document_file.to_string(), query_file.to_string())
            };
            assert_ne!(ordered, ("a.md".to_string(), "b.md".to_string()));
            seen_pairs.push(ordered);
        }
    }
    assert!(!seen_pairs.is_empty());
    for pair in seen_pairs {
        assert!(
            pair.0 == "c.md" || pair.1 == "c.md",
            "unexpected pair: {pair:?}"
        );
    }
}

/// What:
///     Checks equal texts in different files cost no request and leave score 1 for both models.
/// Why:
///     The brief fixes score 1 for equal texts without asking Voyage,
///     and a text that stands in two files is asked against a third text once,
///     not once for each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal texts cost nothing', () => { ... });
/// ```
#[test]
fn equal_texts_cost_nothing() {
    let shared: String = passage_text("sharedcopy");
    let other: String = passage_text("othertext");
    let fixture: Fixture = fixture_with(
        "equal-texts",
        &[
            ("dup-one.md", &format!("{shared}\n")),
            ("dup-two.md", &format!("{shared}\n")),
            ("other.md", &format!("{other}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&shared, vector.clone()), (&other, vector)], None);
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    // `HashSet` keeps every question that was paid for, so a second time shows up.
    let mut asked: HashSet<(String, String)> = HashSet::new();
    for request in requests.iter() {
        let query: String = request.query_text();
        for document in request.document_texts() {
            assert!(
                asked.insert((query.clone(), document.clone())),
                "asked and paid twice: {query} against {document}"
            );
            assert!(
                !(query == shared && document == shared),
                "equal texts were asked: {request:?}"
            );
        }
    }
    let database: Connection = fixture.open_database();
    let equal_rows: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM rerank_scores WHERE query_sha256 = ?1 AND document_sha256 = ?1 AND score = 1",
            rusqlite::params![text_hash(shared.as_str())],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count equal-text score rows");
    assert_eq!(equal_rows, 2);
    let cost_rows: i64 = database
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count request rows");
    // One request asks the shared text against the other one, and one asks the other way round.
    assert_eq!(cost_rows, 2);
}

/// What:
///     Checks a place without a near neighbour costs no request and still counts as compared.
/// Why:
///     The report calls a place without any score "not compared yet",
///     and 279 places of the first full run stayed there although nothing was left to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a place without a neighbour counts as compared', () => { ... });
/// ```
#[test]
fn a_place_without_a_neighbour_counts_as_compared() {
    let first: String = passage_text("neighbourone");
    let second: String = passage_text("neighbourtwo");
    let lone: String = passage_text("lonetext");
    let fixture: Fixture = fixture_with(
        "lone-place",
        &[
            ("first.md", &format!("{first}\n")),
            ("second.md", &format!("{second}\n")),
            ("lone.md", &format!("{lone}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let shared: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&first, shared.clone()),
            (&second, shared),
            // This vector points in a direction no other place has.
            (&lone, vector_with(&[0.0, 1.0])),
        ],
        None,
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    for request in server.recorded_requests() {
        assert!(!request.query_text().contains(lone.as_str()), "{request:?}");
        assert!(!request.document_texts().contains(&lone), "{request:?}");
    }
    let lone_rows: i64 = fixture
        .open_database()
        .query_row(
            "SELECT COUNT(*) FROM rerank_scores WHERE query_sha256 = ?1 AND document_sha256 = ?1 AND score = 1",
            rusqlite::params![text_hash(lone.as_str())],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count the rows of the lone place");
    assert_eq!(lone_rows, 2);
}

/// What:
///     Checks passages longer than Voyage reads of a query are scored by their first part and end nothing.
/// Why:
///     Two paragraphs of more than 37000 characters ended the first run over this repository,
///     after a third of its pairs.
///     The refusal is Voyage's own text from that day.
///     One passage here is known to be too long from its estimate;
///     the estimate of the other is too low,
///     so only the refusal shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a passage longer than Voyage reads is shortened and ends nothing', () => { ... });
/// ```
#[test]
fn a_passage_longer_than_voyage_reads_is_shortened_and_ends_nothing() {
    // The most characters of a query this server reads, below what the tool expects.
    const READ_BY_THE_SERVER: usize = 20_000;
    let words = |label: &str, count: usize| -> String {
        let made: Vec<String> = (0..count)
            .map(|number| return format!("{label}{number}"))
            .collect();
        return made.join(" ");
    };
    let known: String = words("known", 6000);
    let underestimated: String = words("under", 2700);
    let short: String = passage_text("short");
    // The tool counts four characters for a token, so these two lie on either side of its limit.
    assert!(known.len() / 4 > MAX_RERANK_QUERY_TOKENS);
    assert!(underestimated.len() / 4 < MAX_RERANK_QUERY_TOKENS);
    assert!(underestimated.len() > READ_BY_THE_SERVER);
    let fixture: Fixture = fixture_with(
        "long-passage",
        &[
            ("known.md", &format!("{known}\n")),
            ("short.md", &format!("{short}\n")),
            ("under.md", &format!("{underestimated}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&known, vector.clone()),
            (&short, vector.clone()),
            (&underestimated, vector),
        ],
        None,
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        if request.query_text().len() > READ_BY_THE_SERVER && !request.may_be_shortened() {
            return ServerReply {
                status: 400,
                body: "{\"detail\":\"Request to model 'rerank-3-lite' failed. The example at index 0 in your batch has too many tokens and does not fit into the model's context window of 8000 tokens. Please lower the number of tokens in the listed example(s) or use truncation.\"}".to_string(),
            };
        }
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let mut shortened_after_a_refusal: bool = false;
    for request in server.recorded_requests().iter() {
        let query: String = request.query_text();
        let plain_query: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        if plain_query == short {
            assert!(!request.may_be_shortened(), "a short passage was shortened");
        }
        if plain_query == known {
            assert!(request.may_be_shortened(), "a refusal was asked for");
        }
        if plain_query == underestimated && request.may_be_shortened() {
            shortened_after_a_refusal = true;
        }
    }
    assert!(shortened_after_a_refusal);
    let rows: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count score rows");
    // Three passages in three files make three pairs, each asked in both directions.
    assert_eq!(rows, 6);
}

/// What:
///     Checks a run waits through more rate-limit answers than it gives a broken connection.
/// Why:
///     The second full run over this repository ended over five of them within three seconds,
///     although Voyage counts per minute and only time was needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a rate limit slows the run and does not end it', () => { ... });
/// ```
#[test]
fn a_rate_limit_slows_the_run_and_does_not_end_it() {
    let refusals: usize = VOYAGE_MAX_ATTEMPTS + 2;
    let first: String = passage_text("limitedfirst");
    let second: String = passage_text("limitedsecond");
    let fixture: Fixture = fixture_with(
        "rate-limit",
        &[
            ("first.md", &format!("{first}\n")),
            ("second.md", &format!("{second}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&first, vector.clone()), (&second, vector)], None);
    let server: TestServer = TestServer::start(move |request, index, _control| {
        if index < refusals {
            return ServerReply {
                status: 429,
                body: "{\"detail\":\"Rate limit exceeded\"}".to_string(),
            };
        }
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let started: Instant = Instant::now();
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    let elapsed: Duration = started.elapsed();
    expect_success(&output);
    // Each refused request is sent again, and one pair takes one answer in each direction.
    assert_eq!(server.recorded_requests().len(), refusals + 2);
    let shortest: Duration = VOYAGE_FIRST_RETRY_WAIT * u32::try_from(refusals).expect("a few");
    assert!(
        elapsed >= shortest,
        "{refusals} rate limits took only {elapsed:?}"
    );
}

/// What:
///     Checks a file that is edited while scores are being asked does not stop the run.
/// Why:
///     Other sessions edit documents in the same checkout all the time,
///     and a run over the whole repository takes minutes.
///     It scores the texts it listed at its start,
///     and the next run finds the edited text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a file edited during the run does not stop it', () => { ... });
/// ```
#[test]
fn a_file_edited_during_the_run_does_not_stop_it() {
    let first: String = passage_text("editedfirst");
    let second: String = passage_text("editedsecond");
    let fixture: Fixture = fixture_with(
        "edited-during-run",
        &[
            ("first.md", &format!("{first}\n")),
            ("second.md", &format!("{second}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&first, vector.clone()), (&second, vector)], None);
    let edited: [PathBuf; 2] = [
        fixture.repo.join("first.md"),
        fixture.repo.join("second.md"),
    ];
    // The server changes one file and deletes the other before it answers the first request.
    let server: TestServer = TestServer::start(move |request, index, _control| {
        if index == 0 {
            fs::write(&edited[0], "Somebody else wrote this in the meantime.\n")
                .expect("edit a file");
            fs::remove_file(&edited[1]).expect("delete a file");
        }
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    assert_eq!(requests.len(), 2);
    for request in requests.iter() {
        let query: String = request.query_text();
        let plain_query: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        assert!(
            plain_query == first || plain_query == second,
            "unexpected text: {query}"
        );
    }
}

/// What:
///     Checks only pairs whose higher step 3 score is from 0.62 up reach rerank-2.5 with the once instruction.
/// Why:
///     Step 3 of "The method for places" keeps a pair on its higher score and step 4 asks the same instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only pairs from the step 3 threshold reach the second model with the once instruction', () => { ... });
/// ```
#[test]
fn only_pairs_from_the_threshold_reach_the_second_model_with_the_instruction() {
    let text_a: String = passage_text("aaa");
    let text_b: String = passage_text("bbb");
    let text_c: String = passage_text("ccc");
    let fixture: Fixture = fixture_with(
        "threshold",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
            ("c.md", &format!("{text_c}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&text_a, vector.clone()),
            (&text_b, vector.clone()),
            (&text_c, vector),
        ],
        None,
    );
    let score_for = |query: &str, document: &str, a: &str, b: &str, c: &str| -> f64 {
        let pair = |x: &str, y: &str| -> (String, String) {
            if x < y {
                return (x.to_string(), y.to_string());
            }
            return (y.to_string(), x.to_string());
        };
        let ab = pair(a, b);
        let current = pair(query, document);
        if current == ab {
            // One direction lies under the cut-off and the average under it, so only the higher score passes.
            if query == a {
                return PLACE_RULE_FIRST_PASS_LITE_AT_LEAST + 0.08;
            }
            return PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - 0.12;
        }
        if current == pair(a, c) {
            return PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - 0.02;
        }
        if query == b {
            return 0.4;
        }
        return 0.2;
    };
    let a: String = text_a.clone();
    let b: String = text_b.clone();
    let c: String = text_c.clone();
    let server: TestServer = TestServer::start(move |request, _index, _control| {
        let query: String = request.query_text();
        let documents: Vec<String> = request.document_texts();
        if request.model() == RERANK_INSTRUCTED_MODEL {
            return uniform_answer(request, 0.9, INSTRUCTED_REQUEST_TOKENS);
        }
        if query.starts_with(RERANK_INSTRUCTION_SAYS) {
            return uniform_answer(request, 0.5, LITE_REQUEST_TOKENS);
        }
        let plain_query: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        let mut entries: Vec<(usize, f64)> = Vec::new();
        for (index, document) in documents.iter().enumerate() {
            entries.push((
                index,
                score_for(
                    plain_query,
                    document.as_str(),
                    a.as_str(),
                    b.as_str(),
                    c.as_str(),
                ),
            ));
        }
        return ServerReply::ok(rerank_answer_body(entries.as_slice(), LITE_REQUEST_TOKENS));
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let lite_count: usize = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_ONCE);
        })
        .count();
    assert_eq!(lite_count, 3);
    let says_count: usize = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .count();
    assert_eq!(says_count, 2);
    let instructed: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| return request.model() == RERANK_INSTRUCTED_MODEL)
        .collect();
    assert_eq!(instructed.len(), 2);
    for request in instructed.iter() {
        let query: String = request.query_text();
        assert!(query.starts_with(RERANK_INSTRUCTION_ONCE));
        let text: &str = &query[RERANK_INSTRUCTION_ONCE.len()..];
        let documents: Vec<String> = request.document_texts();
        let pair_texts: Vec<&str> = vec![text, documents[0].as_str()];
        assert!(pair_texts.contains(&text_a.as_str()));
        assert!(pair_texts.contains(&text_b.as_str()));
    }
    let instructed_rows: i64 = fixture
        .open_database()
        .query_row(
            "SELECT COUNT(*) FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2)",
            rusqlite::params![RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count instructed score rows");
    assert_eq!(instructed_rows, 2);
    let says_rows: i64 = fixture
        .open_database()
        .query_row(
            "SELECT COUNT(*) FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2)",
            rusqlite::params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count statement score rows");
    assert_eq!(says_rows, 2);
}

/// What:
///     Checks a process ended in the middle keeps its committed answers and resumes only the rest.
/// Why:
///     A cut-off paid run must not lose answers or pay for them twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the process ended in the middle keeps stored answers and resumes', () => { ... });
/// ```
#[test]
fn the_process_ended_in_the_middle_keeps_stored_answers_and_resumes() {
    let text_a: String = passage_text("cutone");
    let text_b: String = passage_text("cuttwo");
    let text_c: String = passage_text("cutthree");
    let fixture: Fixture = fixture_with(
        "cut-off",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
            ("c.md", &format!("{text_c}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&text_a, vector.clone()),
            (&text_b, vector.clone()),
            (&text_c, vector),
        ],
        None,
    );
    let (sender, receiver) = mpsc::channel::<()>();
    let first_server: TestServer = TestServer::start(move |request, index, control| {
        if index == 0 {
            return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
        }
        if index == 1 {
            let _ = sender.send(());
            control.wait_for_release();
        }
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let endpoint: String = first_server.endpoint();
    let mut child: Child = fixture
        .score_command(
            &["--requests-at-once", "1"],
            Some(STAND_IN_KEY),
            Some(endpoint.as_str()),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start duplicate-prose score");
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the server saw the second request");
    // Wait past one commit batch so the first answer is committed before the kill.
    let wait: Duration = SCORE_COMMIT_BATCH_WAIT + Duration::from_millis(400);
    thread::sleep(wait);
    child.kill().expect("kill the cut-off score process");
    let _status = child.wait().expect("wait for the killed process");
    let stored_after_kill: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores after kill");
    assert_eq!(stored_after_kill, 2);
    let cost_after_kill: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count cost rows after kill");
    assert_eq!(cost_after_kill, 1);
    drop(first_server);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let second_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
    );
    expect_success(&second_output);
    assert_eq!(second_server.recorded_requests().len(), 2);
    let stored_after_resume: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores after resume");
    assert_eq!(stored_after_resume, 6);
}

/// What:
///     Checks scores returned in another order than asked are stored for the right document hashes.
/// Why:
///     Voyage returns results sorted by score and each carries its request index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('scores returned in another order are paired by index', () => { ... });
/// ```
#[test]
fn scores_returned_in_another_order_are_stored_by_index() {
    let text_a: String = passage_text("ordera");
    let text_b: String = passage_text("orderb");
    let text_c: String = passage_text("orderc");
    let fixture: Fixture = fixture_with(
        "reordered",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
            ("c.md", &format!("{text_c}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&text_a, vector.clone()),
            (&text_b, vector.clone()),
            (&text_c, vector),
        ],
        None,
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        let count: usize = request.document_texts().len();
        let mut entries: Vec<(usize, f64)> = Vec::new();
        for index in 0..count {
            let score: f64 = if index == 0 { 0.3 } else { 0.1 };
            entries.push((index, score));
        }
        entries.reverse();
        return ServerReply::ok(rerank_answer_body(entries.as_slice(), LITE_REQUEST_TOKENS));
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let database: Connection = fixture.open_database();
    let score_row = |query: &str, document: &str| -> f64 {
        return database
            .query_row(
                "SELECT score FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2) AND query_sha256 = ?3 AND document_sha256 = ?4",
                rusqlite::params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE, text_hash(query), text_hash(document)],
                |row| return row.get::<_, f64>(0),
            )
            .expect("the directional score is stored");
    };
    assert_eq!(score_row(&text_a, &text_b), 0.3);
    assert_eq!(score_row(&text_a, &text_c), 0.1);
}

/// What:
///     Checks the cost of both models is recorded in the request table with their own prices.
/// Why:
///     Each paid request row must name its model,
///     tokens and US dollars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the cost of both models is recorded', () => { ... });
/// ```
#[test]
fn the_cost_of_both_models_is_recorded() {
    let text_a: String = passage_text("costa");
    let text_b: String = passage_text("costb");
    let fixture: Fixture = fixture_with(
        "costs",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&text_a, vector.clone()), (&text_b, vector)], None);
    let server: TestServer = TestServer::start(|request, _index, _control| {
        if request.model() == RERANK_LITE_MODEL {
            return uniform_answer(request, 0.9, LITE_REQUEST_TOKENS);
        }
        return uniform_answer(request, 0.9, INSTRUCTED_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let database: Connection = fixture.open_database();
    let lite_price = price_for(RERANK_LITE_MODEL, "score").expect("lite price exists");
    let instructed_price =
        price_for(RERANK_INSTRUCTED_MODEL, "score").expect("instructed price exists");
    let rows: Vec<(String, i64, i64, f64)> = {
        let mut statement = database
            .prepare("SELECT model, text_count, tokens, us_dollars FROM requests ORDER BY id")
            .expect("prepare request query");
        let mapped = statement
            .query_map([], |row| {
                return Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, f64>(3)?,
                ));
            })
            .expect("query request rows");
        mapped
            .collect::<Result<Vec<_>, _>>()
            .expect("collect request rows")
    };
    // Two whole-place directions for step 3, two for step 4 and two statement directions for step 5.
    assert_eq!(rows.len(), 6);
    let lite_rows: Vec<&(String, i64, i64, f64)> = rows
        .iter()
        .filter(|row| return row.0 == RERANK_LITE_MODEL)
        .collect();
    let instructed_rows: Vec<&(String, i64, i64, f64)> = rows
        .iter()
        .filter(|row| return row.0 == RERANK_INSTRUCTED_MODEL)
        .collect();
    assert_eq!(lite_rows.len(), 4);
    assert_eq!(instructed_rows.len(), 2);
    for row in lite_rows {
        assert_eq!(row.1, 1);
        assert_eq!(row.2, LITE_REQUEST_TOKENS as i64);
        let expected: f64 =
            (LITE_REQUEST_TOKENS as f64) * lite_price.us_dollars_per_million_tokens / 1_000_000.0;
        assert!((row.3 - expected).abs() < 1e-12, "row: {row:?}");
    }
    for row in instructed_rows {
        assert_eq!(row.1, 1);
        assert_eq!(row.2, INSTRUCTED_REQUEST_TOKENS as i64);
        let expected: f64 = (INSTRUCTED_REQUEST_TOKENS as f64)
            * instructed_price.us_dollars_per_million_tokens
            / 1_000_000.0;
        assert!((row.3 - expected).abs() < 1e-12, "row: {row:?}");
    }
    let stdout: String = stdout_text(&output);
    let expected_tokens: u64 = LITE_REQUEST_TOKENS * 4 + INSTRUCTED_REQUEST_TOKENS * 2;
    assert!(
        stdout.contains(&format!("tokens spent: {expected_tokens}")),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 1 (rerank-3-lite, once instruction): 1 pairs,"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 2 (rerank-2.5, once instruction): 1 pairs,"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 3 (rerank-3-lite, says instruction): 1 pairs,"),
        "stdout: {stdout}"
    );
}

/// What:
///     Checks score embeds a text without a vector itself,
///     and that an estimate only says what that would cost.
/// Why:
///     Other sessions edit documents between an `embed` run and a `score` run,
///     and the first real run ended over one changed paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a passage without a vector is embedded by the same run', () => { ... });
/// ```
#[test]
fn a_passage_without_a_vector_is_embedded_by_the_same_run() {
    // The tokens the stand-in server counts for the one embedding request.
    const EMBEDDING_TOKENS: u64 = 17;
    let text_a: String = passage_text("embeda");
    let text_b: String = passage_text("embedb");
    let fixture: Fixture = fixture_with(
        "missing-vector",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    fixture.create_version_one_database(&[(&text_a, vector_with(&[1.0]))], None);
    let estimate: Output = fixture.run_score(&["--estimate"], None, None);
    expect_success(&estimate);
    let estimated: String = stdout_text(&estimate);
    assert!(
        estimated.contains("texts without a vector: 1"),
        "stdout: {estimated}"
    );
    assert!(
        estimated.contains("pairs to compare: 0"),
        "stdout: {estimated}"
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        if request.path == "/v1/embeddings" {
            let vector: String =
                serde_json::to_string(&vector_with(&[1.0])).expect("a vector serializes");
            // `{{` and `}}` stand for one brace each, because a single one starts a value.
            return ServerReply::ok(format!(
                "{{\"data\":[{{\"index\":0,\"embedding\":{vector}}}],\"usage\":{{\"total_tokens\":{EMBEDDING_TOKENS}}}}}"
            ));
        }
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let embedded: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| return request.path == "/v1/embeddings")
        .collect();
    assert_eq!(embedded.len(), 1);
    let inputs: &Vec<Value> = embedded[0].body["input"]
        .as_array()
        .expect("the request lists its texts");
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].as_str(), Some(text_b.as_str()));
    // One pair, asked in both directions.
    assert_eq!(requests.len() - embedded.len(), 2);
    let printed: String = stdout_text(&output);
    let all_tokens: u64 = EMBEDDING_TOKENS + 2 * LITE_REQUEST_TOKENS;
    assert!(
        printed.contains(format!("tokens spent: {all_tokens}").as_str()),
        "stdout: {printed}"
    );
}

/// What:
///     Checks a version 1 database is upgraded in place and keeps its vectors and cost rows.
/// Why:
///     The schema grows to version 3 and must not lose anything already paid for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a version one database is upgraded and keeps its rows', () => { ... });
/// ```
#[test]
fn a_version_one_database_is_upgraded_and_keeps_its_rows() {
    let text_a: String = passage_text("upgradea");
    let text_b: String = passage_text("upgradeb");
    let fixture: Fixture = fixture_with(
        "upgrade",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    let expected_vec_a: Vec<u8> = quantized_vector_bytes(vector.as_slice());
    fixture.create_version_one_database(
        &[(&text_a, vector.clone()), (&text_b, vector)],
        Some(("2026-12-26T00:00:00Z", VOYAGE_MODEL, 2, 123, 0.5)),
    );
    let server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.1, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let database: Connection = fixture.open_database();
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .expect("read schema version");
    assert_eq!(version, SCHEMA_VERSION);
    let vector_count: i64 = database
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vector_count, 2);
    let stored_a: Vec<u8> = database
        .query_row(
            "SELECT vector FROM vectors WHERE model = ?1 AND text_sha256 = ?2",
            rusqlite::params![VOYAGE_MODEL, text_hash(text_a.as_str())],
            |row| return row.get::<_, Vec<u8>>(0),
        )
        .expect("the old vector is kept");
    assert_eq!(stored_a, expected_vec_a);
    let old_request: (String, String, i64, i64, f64) = database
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
        .expect("the old cost row is kept");
    assert_eq!(old_request.0, "2026-12-26T00:00:00Z");
    assert_eq!(old_request.1, VOYAGE_MODEL);
    assert_eq!(old_request.2, 2);
    assert_eq!(old_request.3, 123);
    assert_eq!(old_request.4, 0.5);
    let vectors_sql: String = database
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'vectors'",
            [],
            |row| return row.get::<_, String>(0),
        )
        .expect("read the vectors table definition");
    assert!(!vectors_sql.contains("WITHOUT ROWID"), "sql: {vectors_sql}");
    assert!(
        vectors_sql.contains("id INTEGER PRIMARY KEY"),
        "sql: {vectors_sql}"
    );
    let score_count: i64 = database
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count rerank scores");
    assert_eq!(score_count, 2);
}

/// What:
///     Checks `--estimate` prints both models' estimates without a key or a request or a schema change.
/// Why:
///     The owner can see the cost before paying and the estimate must not need credentials.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('estimate prints both model costs without a key', () => { ... });
/// ```
#[test]
fn estimate_prints_both_model_costs_without_a_key() {
    let text_a: String = passage_text("estimatea");
    let text_b: String = passage_text("estimateb");
    let fixture: Fixture = fixture_with(
        "estimate",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&text_a, vector.clone()), (&text_b, vector)], None);
    let output: Output = fixture.run_score(&["--estimate"], None, None);
    expect_success(&output);
    let stdout: String = stdout_text(&output);
    assert!(stdout.contains("pairs to compare: 1"), "stdout: {stdout}");
    assert!(
        stdout.contains("step 1 (rerank-3-lite, once instruction)"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 1 (rerank-3-lite, once instruction): pairs missing a score: 1"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 2 (rerank-2.5, once instruction)"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("step 3 (rerank-3-lite, says instruction)"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("upper limit"), "stdout: {stdout}");
    assert!(stdout.contains("estimated tokens"), "stdout: {stdout}");
    assert!(stdout.contains("estimated US dollars"), "stdout: {stdout}");
    assert!(!stdout.contains("tokens spent:"), "stdout: {stdout}");
    let database: Connection = fixture.open_database();
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .expect("read schema version");
    assert_eq!(version, 1);
}

/// What:
///     Checks each step cut-off keeps a pair at the boundary and drops one just below it.
/// Why:
///     Step 3 keeps pairs whose higher score reaches 0.62,
///     step 4 keeps pairs whose higher score reaches 0.54,
///     and step 5 runs only for pairs that passed both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each step cut-off keeps or drops a pair at the boundary', () => { ... });
/// ```
#[test]
fn each_step_cutoff_keeps_or_drops_a_pair_at_the_boundary() {
    let text_a: String = passage_text("cutoffa");
    let text_b: String = passage_text("cutoffb");
    let text_c: String = passage_text("cutoffc");
    let text_d: String = passage_text("cutoffd");
    let fixture: Fixture = fixture_with(
        "step-cutoffs",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
            ("c.md", &format!("{text_c}\n")),
            ("d.md", &format!("{text_d}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&text_a, vector.clone()),
            (&text_b, vector.clone()),
            (&text_c, vector.clone()),
            (&text_d, vector),
        ],
        None,
    );
    let a: String = text_a.clone();
    let b: String = text_b.clone();
    let c: String = text_c.clone();
    let d: String = text_d.clone();
    let server: TestServer = TestServer::start(move |request, _index, _control| {
        let model: String = request.model();
        let query: String = request.query_text();
        if model == RERANK_LITE_MODEL && query.starts_with(RERANK_INSTRUCTION_SAYS) {
            return uniform_answer(request, 0.6, LITE_REQUEST_TOKENS);
        }
        let plain: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        let documents: Vec<String> = request.document_texts();
        let pair_of = |document: &str| -> (String, String) {
            if plain < document {
                return (plain.to_string(), document.to_string());
            }
            return (document.to_string(), plain.to_string());
        };
        let mut entries: Vec<(usize, f64)> = Vec::new();
        for (index, document) in documents.iter().enumerate() {
            let ordered: (String, String) = pair_of(document.as_str());
            let score: f64 = if model == RERANK_LITE_MODEL {
                if ordered == (a.clone(), b.clone()) {
                    if plain == a.as_str() {
                        PLACE_RULE_FIRST_PASS_LITE_AT_LEAST
                    } else {
                        0.10
                    }
                } else if ordered == (c.clone(), d.clone()) {
                    if plain == c.as_str() {
                        PLACE_RULE_FIRST_PASS_LITE_AT_LEAST + 0.05
                    } else {
                        0.20
                    }
                } else {
                    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST - 0.01
                }
            } else if ordered == (a.clone(), b.clone()) {
                if plain == a.as_str() {
                    PLACE_RULE_SECOND_PASS_AT_LEAST
                } else {
                    0.10
                }
            } else if ordered == (c.clone(), d.clone()) {
                PLACE_RULE_SECOND_PASS_AT_LEAST - 0.01
            } else {
                0.9
            };
            entries.push((index, score));
        }
        return ServerReply::ok(rerank_answer_body(entries.as_slice(), LITE_REQUEST_TOKENS));
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let instructed_pairs: Vec<(String, String, String)> = requests
        .iter()
        .filter(|request| return request.model() == RERANK_INSTRUCTED_MODEL)
        .flat_map(|request| {
            let query: String = request.query_text();
            let plain: String = query
                .strip_prefix(RERANK_INSTRUCTION_ONCE)
                .unwrap_or(query.as_str())
                .to_string();
            let documents: Vec<String> = request.document_texts();
            return documents.into_iter().map(move |document| {
                let ordered: (String, String) = if plain < document {
                    (plain.clone(), document)
                } else {
                    (document, plain.clone())
                };
                return (ordered.0, ordered.1, plain.clone());
            });
        })
        .collect();
    assert_eq!(instructed_pairs.len(), 4);
    let ab: (String, String) = if text_a < text_b {
        (text_a.clone(), text_b.clone())
    } else {
        (text_b.clone(), text_a.clone())
    };
    let cd: (String, String) = if text_c < text_d {
        (text_c.clone(), text_d.clone())
    } else {
        (text_d.clone(), text_c.clone())
    };
    for (first, second, _) in instructed_pairs.iter() {
        let pair: (String, String) = (first.clone(), second.clone());
        assert!(
            pair == ab || pair == cd,
            "unexpected instructed pair: {pair:?}"
        );
    }
    let says_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .collect();
    assert_eq!(
        says_requests.len(),
        2,
        "only the pair at both cut-offs reaches step 5"
    );
    for request in says_requests.iter() {
        let query: String = request.query_text();
        let plain: &str = &query[RERANK_INSTRUCTION_SAYS.len()..];
        let documents: Vec<String> = request.document_texts();
        assert_eq!(documents.len(), 1);
        assert!(
            (plain == text_a && documents[0] == text_b)
                || (plain == text_b && documents[0] == text_a),
            "unexpected statement request: {request:?}"
        );
    }
    let ab_answer: PlacePairAnswer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        text_a.as_str(),
        text_b.as_str(),
        "score",
    )
    .expect("the pair at both cut-offs evaluates");
    let PlacePairAnswer::Scored(evaluation) = ab_answer else {
        panic!("the pair at both cut-offs must be scored");
    };
    assert_eq!(
        evaluation.score,
        people_score_from_result(evaluation.result)
    );
    assert_eq!(
        PLACE_RULE_SHOW_CUTOFF.people_score,
        people_score_from_result(PLACE_RULE_SHOW_CUTOFF.result)
    );
    assert_eq!(PLACE_RULE_SHOW_CUTOFF.result, -0.25);
    let cd_answer: PlacePairAnswer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        text_c.as_str(),
        text_d.as_str(),
        "score",
    )
    .expect("the pair under the step 4 cut-off is read without error");
    assert!(matches!(cd_answer, PlacePairAnswer::RuledOut));
}

/// What:
///     Checks each statement of each place is asked against the whole other place and stored by both hashes.
/// Why:
///     Step 5 puts every statement of the shorter place to rerank-3-lite with the whole longer place,
///     and every statement of the longer place with the whole shorter place,
///     under the hash of the statement and the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each statement is asked against the other whole place and stored by its hashes', () => { ... });
/// ```
#[test]
fn each_statement_is_asked_against_the_whole_other_place_and_stored_by_hashes() {
    let first_text: String = [
        "Alpha statement one has enough words to stay a statement of its own here today.",
        "Alpha statement two also carries enough words to remain its own statement here today.",
        "Alpha statement three finishes the shorter place with enough words here today.",
    ]
    .join(" ");
    let second_text: String = [
        "Beta statement one has enough words to stay a statement of its own here today.",
        "Beta statement two also carries enough words to remain its own statement here today.",
        "Beta statement three continues the longer place with enough words here today.",
        "Beta statement four adds another statement with enough words of its own here today.",
        "Beta statement five closes the longer place with enough words of its own here today.",
    ]
    .join(" ");
    let first_statements = statements_of_place(first_text.as_str());
    let second_statements = statements_of_place(second_text.as_str());
    assert_eq!(first_statements.len(), 3);
    assert_eq!(second_statements.len(), 5);
    let fixture: Fixture = fixture_with(
        "statement-scores",
        &[
            ("a.md", &format!("{first_text}\n")),
            ("b.md", &format!("{second_text}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[(&first_text, vector.clone()), (&second_text, vector)],
        None,
    );
    let first_scores: Vec<f64> = vec![0.2, 0.3, 0.4];
    let second_scores: Vec<f64> = vec![0.5, 0.6, 0.7, 0.8, 0.9];
    let mut score_by_text: std::collections::HashMap<String, f64> =
        std::collections::HashMap::new();
    for (statement, score) in first_statements.iter().zip(first_scores.iter()) {
        score_by_text.insert(statement.text.clone(), *score);
    }
    for (statement, score) in second_statements.iter().zip(second_scores.iter()) {
        score_by_text.insert(statement.text.clone(), *score);
    }
    let server: TestServer = TestServer::start(move |request, _index, _control| {
        let model: String = request.model();
        let query: String = request.query_text();
        if model == RERANK_LITE_MODEL && query.starts_with(RERANK_INSTRUCTION_SAYS) {
            let statement_text: &str = &query[RERANK_INSTRUCTION_SAYS.len()..];
            let score: f64 = *score_by_text
                .get(statement_text)
                .expect("every step 5 query is one of the statements");
            return uniform_answer(request, score, LITE_REQUEST_TOKENS);
        }
        return uniform_answer(request, 0.9, LITE_REQUEST_TOKENS);
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let says_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.model() == RERANK_LITE_MODEL
                && request.query_text().starts_with(RERANK_INSTRUCTION_SAYS);
        })
        .collect();
    assert_eq!(
        says_requests.len(),
        first_statements.len() + second_statements.len()
    );
    let mut queried_statements: HashSet<String> = HashSet::new();
    for request in says_requests.iter() {
        let query: String = request.query_text();
        let statement_text: String = query[RERANK_INSTRUCTION_SAYS.len()..].to_string();
        assert!(
            queried_statements.insert(statement_text.clone()),
            "statement asked twice: {statement_text}"
        );
        let documents: Vec<String> = request.document_texts();
        assert_eq!(documents.len(), 1);
        let first_has: bool = first_statements
            .iter()
            .any(|statement| return statement.text == statement_text);
        if first_has {
            assert_eq!(documents[0], second_text);
        } else {
            assert_eq!(documents[0], first_text);
        }
    }
    let database: Connection = fixture.open_database();
    for (statement, score) in first_statements.iter().zip(first_scores.iter()) {
        let stored: f64 = database
            .query_row(
                "SELECT score FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2) AND query_sha256 = ?3 AND document_sha256 = ?4",
                rusqlite::params![
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    text_hash(statement.text.as_str()),
                    text_hash(second_text.as_str())
                ],
                |row| return row.get::<_, f64>(0),
            )
            .expect("the statement score against the longer place is stored");
        assert_eq!(stored, *score);
    }
    for (statement, score) in second_statements.iter().zip(second_scores.iter()) {
        let stored: f64 = database
            .query_row(
                "SELECT score FROM rerank_scores WHERE score_key_id = (SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2) AND query_sha256 = ?3 AND document_sha256 = ?4",
                rusqlite::params![
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_SAYS,
                    text_hash(statement.text.as_str()),
                    text_hash(first_text.as_str())
                ],
                |row| return row.get::<_, f64>(0),
            )
            .expect("the statement score against the shorter place is stored");
        assert_eq!(stored, *score);
    }
    let answer: PlacePairAnswer = evaluate_stored_place_pair(
        fixture.database_path().as_path(),
        first_text.as_str(),
        second_text.as_str(),
        "score",
    )
    .expect("the pair evaluates after step 5");
    let PlacePairAnswer::Scored(evaluation) = answer else {
        panic!("every statement score is stored");
    };
    let first_hit = evaluation
        .first_statement
        .expect("the first place has a highest statement");
    let second_hit = evaluation
        .second_statement
        .expect("the second place has a highest statement");
    assert_eq!(first_hit.text, first_statements[2].text);
    assert_eq!(first_hit.score, 0.4);
    assert_eq!(second_hit.text, second_statements[4].text);
    assert_eq!(second_hit.score, 0.9);
    drop(server);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.9, LITE_REQUEST_TOKENS);
    });
    let second_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
    );
    expect_success(&second_output);
    assert!(
        second_server.recorded_requests().is_empty(),
        "a second run must ask nothing once every step is stored"
    );
}

/// What:
///     Checks one statement asked against two places goes in one request with both documents.
/// Why:
///     Step 5 groups missing directions by statement as build_phase_tasks groups them by place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one statement asks all places in one request', () => { ... });
/// ```
#[test]
fn one_statement_asks_all_places_it_is_compared_with_in_one_request() {
    let words = |label: &str, count: usize| -> String {
        return (0..count)
            .map(|index| return format!("{label}{index}"))
            .collect::<Vec<String>>()
            .join(" ");
    };
    let text_a: String = words("short", MINIMUM_PASSAGE_WORDS);
    let text_b: String = words("longb", MINIMUM_PASSAGE_WORDS + 10);
    let text_c: String = words("longc", MINIMUM_PASSAGE_WORDS + 10);
    let fixture: Fixture = fixture_with(
        "statement-grouping",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
            ("c.md", &format!("{text_c}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(
        &[
            (&text_a, vector.clone()),
            (&text_b, vector.clone()),
            (&text_c, vector),
        ],
        None,
    );
    let a: String = text_a.clone();
    let b: String = text_b.clone();
    let c: String = text_c.clone();
    let server: TestServer = TestServer::start(move |request, _index, _control| {
        let model: String = request.model();
        let query: String = request.query_text();
        if model == RERANK_LITE_MODEL && query.starts_with(RERANK_INSTRUCTION_SAYS) {
            return uniform_answer(request, 0.5, LITE_REQUEST_TOKENS);
        }
        let plain: &str = query
            .strip_prefix(RERANK_INSTRUCTION_ONCE)
            .unwrap_or(query.as_str());
        let documents: Vec<String> = request.document_texts();
        let mut entries: Vec<(usize, f64)> = Vec::new();
        for (index, document) in documents.iter().enumerate() {
            let involves_a: bool = plain == a.as_str()
                && (document == b.as_str() || document == c.as_str())
                || document == a.as_str() && (plain == b.as_str() || plain == c.as_str());
            let score: f64 = if involves_a { 0.9 } else { 0.1 };
            entries.push((index, score));
        }
        return ServerReply::ok(rerank_answer_body(entries.as_slice(), LITE_REQUEST_TOKENS));
    });
    let output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(server.endpoint().as_str()),
    );
    expect_success(&output);
    let requests: Vec<RecordedRequest> = server.recorded_requests();
    let a_statement_requests: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            if request.model() != RERANK_LITE_MODEL {
                return false;
            }
            let query: String = request.query_text();
            return query
                .strip_prefix(RERANK_INSTRUCTION_SAYS)
                .is_some_and(|plain| return plain == text_a);
        })
        .collect();
    assert_eq!(
        a_statement_requests.len(),
        1,
        "the short place's one statement must ask both longer places in one request"
    );
    let documents: Vec<String> = a_statement_requests[0].document_texts();
    assert_eq!(documents.len(), 2);
    assert!(documents.contains(&text_b), "documents: {documents:?}");
    assert!(documents.contains(&text_c), "documents: {documents:?}");
}

/// What:
///     Checks a process ended during step 5 keeps its answered statement scores and resumes only the rest.
/// Why:
///     Statement scores are stored by statement and place hashes,
///     so a cut-off paid run must ask only the statement directions still missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a process ended during step 5 resumes only the missing statement score', () => { ... });
/// ```
#[test]
fn the_process_ended_in_the_middle_of_step_five_resumes_only_the_rest() {
    let text_a: String = passage_text("resumea");
    let text_b: String = passage_text("resumeb");
    let fixture: Fixture = fixture_with(
        "step-five-cut-off",
        &[
            ("a.md", &format!("{text_a}\n")),
            ("b.md", &format!("{text_b}\n")),
        ],
        EMPTY_SETTINGS,
    );
    let vector: Vec<f32> = vector_with(&[1.0]);
    fixture.create_version_one_database(&[(&text_a, vector.clone()), (&text_b, vector)], None);
    let (sender, receiver) = mpsc::channel::<()>();
    // Requests arrive one at a time: two step 3 directions, two step 4 directions, then two step 5 directions.
    let first_server: TestServer = TestServer::start(move |request, index, control| {
        if index == 5 {
            let _ = sender.send(());
            control.wait_for_release();
        }
        return uniform_answer(request, 0.9, LITE_REQUEST_TOKENS);
    });
    let endpoint: String = first_server.endpoint();
    let mut child: Child = fixture
        .score_command(
            &["--requests-at-once", "1"],
            Some(STAND_IN_KEY),
            Some(endpoint.as_str()),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start duplicate-prose score");
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the server saw the sixth request");
    let wait: Duration = SCORE_COMMIT_BATCH_WAIT + Duration::from_millis(400);
    thread::sleep(wait);
    child.kill().expect("kill the cut-off score process");
    let _status = child.wait().expect("wait for the killed process");
    let stored_after_kill: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores after kill");
    assert_eq!(stored_after_kill, 5);
    drop(first_server);
    let second_server: TestServer = TestServer::start(|request, _index, _control| {
        return uniform_answer(request, 0.9, LITE_REQUEST_TOKENS);
    });
    let second_output: Output = fixture.run_score(
        &["--requests-at-once", "1"],
        Some(STAND_IN_KEY),
        Some(second_server.endpoint().as_str()),
    );
    expect_success(&second_output);
    assert_eq!(second_server.recorded_requests().len(), 1);
    let stored_after_resume: i64 = fixture
        .open_database()
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores after resume");
    assert_eq!(stored_after_resume, 6);
}
