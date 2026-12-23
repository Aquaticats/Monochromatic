//! What:
//!  Captured-fixture controls for absent-code checks and socket connection probes.
//! Why:
//!  The connection fixture pins accepted,
//!  refused and rejected socket paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // service-connection-fixture cases
//! ```

/// Import the parent module helpers under test.
/// What:
///     `super::*` brings `is_absent`,
/// `listening` and the private error formatter into scope.
/// Why:
///     Both the accepted results and the rejected too-long path are covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsent, listening } from './service-connection-fixture.ts';
/// ```
use super::*;

/// Import the Rust error-number type for building captured errno cases.
/// What:
///     `Errno` names the Linux error numbers `ENOENT`,
/// `ECONNREFUSED` and `ENOTSOCK`.
/// Why:
///     Each captured code row becomes one standard I/O error with that raw number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.assign(new Error('refused'), { code: 'ECONNREFUSED' });
/// ```
use rustix::io::Errno;

/// Import the fixture JSON value type.
/// What:
///     `serde_json::Value` is a dynamic JSON tree (siblings typed structs and raw JSON text).
/// Why:
///     Every captured row is read by name from one JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;

/// Import filesystem setup and cleanup helpers.
/// What:
///     `create_dir_all` makes the short scratch parent,
/// and `write` creates the regular-file case.
/// Why:
///     Each socket case needs one disposable path and no host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(path, { recursive: true }); writeFileSync(file, '');
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read the committed service connection reference fixture.
/// Why:
///  Accepted and rejected connection observations are compared against the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('service_connection_cases.json', 'utf8'))
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-service/service_connection_cases.json"
    ))
    .expect("the service connection fixture is JSON");
}

/// What:
///  Create one disposable root directly under the short scratch parent.
/// Why:
///  The runtime parent is chosen so a later socket path stays under the Unix socket length limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(home, 'temp/agent', 'cs-conn-'));
/// ```
fn short_root() -> tempfile::TempDir {
    let home: PathBuf = PathBuf::from(
        std::env::var_os("HOME").expect("HOME names the short fixture parent"),
    );
    let parent: PathBuf = home.join("temp").join("agent");
    fs::create_dir_all(parent.as_path()).expect("the short fixture parent is created");
    return tempfile::Builder::new()
        .prefix("cs-conn-")
        .tempdir_in(parent)
        .expect("the short fixture root is created");
}

/// What:
///  Every captured error code row maps to the same absent decision.
/// Why:
///  Only `ENOENT` and `ECONNREFUSED` are absent;
///  `ENOTSOCK` and absent codes are not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.isAbsentCases) expect(isAbsent({ code: row.code })).toBe(row.absent);
/// ```
#[test]
fn absent_cases_match_captured_reference() {
    let reference: Value = fixture();
    let cases: &Vec<Value> = reference["isAbsentCases"]
        .as_array()
        .expect("isAbsentCases is an array");
    for case in cases {
        let name: &str = case["name"]
            .as_str()
            .expect("an absent case has a name");
        let expected: bool = case["absent"]
            .as_bool()
            .expect("an absent case has its answer");
        let error: Error = match case["code"].as_str() {
            Some("ENOENT") => Error::from_raw_os_error(Errno::NOENT.raw_os_error()),
            Some("ECONNREFUSED") => {
                Error::from_raw_os_error(Errno::CONNREFUSED.raw_os_error())
            }
            Some("ENOTSOCK") => Error::from_raw_os_error(Errno::NOTSOCK.raw_os_error()),
            _ => Error::other("a failure with no operating-system code"),
        };
        assert_eq!(is_absent(&error), expected, "absent case {name}");
    }
}

/// What:
///  Every captured listening probe matches the live,
///  absent or rejected path.
/// Why:
///  Launch polling depends on the accepted values and the too-long path must preserve its EINVAL text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.listeningCases) ...;
/// ```
#[tokio::test]
async fn listening_cases_match_captured_reference() {
    let reference: Value = fixture();
    let cases: &Vec<Value> = reference["listeningCases"]
        .as_array()
        .expect("listeningCases is an array");
    let root: tempfile::TempDir = short_root();
    let root_path: &Path = root.path();
    for case in cases {
        let name: &str = case["name"]
            .as_str()
            .expect("a listening case has a name");
        let expected_ok: bool = case["ok"]
            .as_bool()
            .expect("a listening case says whether it was accepted");
        let socket: PathBuf = match name {
            "missing" => root_path.join("missing.sock"),
            "live" => root_path.join("live.sock"),
            "regular-file" => root_path.join("regular.sock"),
            "directory" => root_path.join("directory.sock"),
            "stale-socket" => root_path.join("stale.sock"),
            "long-path" => root_path.join("x".repeat(120)),
            other => panic!("unknown listening fixture case {other}"),
        };
        let mut kept_listener: Option<tokio::net::UnixListener> = None;
        match name {
            "live" => {
                let listener = tokio::net::UnixListener::bind(socket.as_path())
                    .expect("the live socket binds");
                kept_listener = Some(listener);
            }
            "regular-file" => {
                fs::write(socket.as_path(), "").expect("the regular file is written");
            }
            "directory" => {
                fs::create_dir(socket.as_path()).expect("the directory is created");
            }
            "stale-socket" => {
                let listener = tokio::net::UnixListener::bind(socket.as_path())
                    .expect("the socket file is made");
                drop(listener);
                let stale_exists: bool = socket.exists();
                let expected_exists: bool = case["staleExists"]
                    .as_bool()
                    .expect("the stale case says the file remains");
                assert_eq!(stale_exists, expected_exists);
            }
            _ => {}
        }
        let result: Result<bool, String> = listening(socket.as_path()).await;
        drop(kept_listener.take());
        if expected_ok {
            assert_eq!(
                result,
                Ok(case["value"]
                    .as_bool()
                    .expect("an accepted case has its boolean")),
                "listening case {name}"
            );
        } else {
            let message: String = result.expect_err("the rejected case returns an error");
            let expected_error: &Value = &case["error"];
            let expected_code: &str = expected_error["code"]
                .as_str()
                .expect("the rejected case has a code");
            let expected_message: &str = expected_error["message"]
                .as_str()
                .expect("the rejected case has a message");
            let root_text: String = root_path.to_string_lossy().into_owned();
            assert_eq!(message.replace(root_text.as_str(), "<root>"), expected_message);
            assert!(
                message.starts_with(format!("connect {expected_code} ").as_str()),
                "rejected message names its code: {message}"
            );
        }
    }
}
