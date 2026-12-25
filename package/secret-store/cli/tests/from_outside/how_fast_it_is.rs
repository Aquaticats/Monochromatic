//! What:
//! How much time the command and the service take.
//! Why:
//! The owner said at the start that a tool with 20 ms or more of delay that cannot be avoided is no option.
//! These tests hold on to that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('how fast it is', () => {});
//! ```

/// What:
/// A site and a program.
/// Why:
/// The same request goes to the site with and without the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Trial } from './a_program_and_a_site.ts';
/// ```
use crate::a_program_and_a_site::{
    Trial,
    client_settings,
};

/// What:
/// Files.
/// Why:
/// Linux keeps the used processor time of a program in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Starting another program.
/// Why:
/// The command is started many times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// A value that several owners share.
/// Why:
/// The settings of a connection are shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Moments and lengths of time.
/// Why:
/// Requests are timed one by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// Collecting the text of an answer.
/// Why:
/// A request is over when all of it is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `await response.bytes()`.
/// ```
use http_body_util::{
    BodyExt,
    Empty,
};

/// What:
/// Parts of `hyper`.
/// Why:
/// Each way has a connection that stays open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request.
/// ```
use hyper::{
    Request,
    body::Bytes,
    client::conn::http1::{
        SendRequest,
        handshake,
    },
};

/// What:
/// What fits `hyper` to `tokio`.
/// Why:
/// The connections of the tests are those of `tokio`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js has only one kind.
/// ```
use hyper_util::rt::TokioIo;

/// What:
/// The name of a site and the client side of a secure connection.
/// Why:
/// The direct way needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:tls';
/// ```
use rustls::pki_types::ServerName;

/// The limit that the owner set.
const TOO_SLOW: Duration = Duration::from_millis(20);

/// How often each thing is measured.
/// One slow moment of the computer must not decide.
const ROUNDS: u32 = 40;

/// What:
/// The processor time that all ended child processes of this test have used.
/// It is the sum of two fields of `proc_pid_stat(5)`,
/// 16 and 17,
/// and the first field behind the name is number 3.
/// Why:
/// Unlike the time on the clock it does not grow while the computer is busy with something else.
fn time_of_the_children() -> Duration {
    let text: String = fs::read_to_string("/proc/self/stat").expect("is there");
    let (_, behind_the_name) = text.rsplit_once(") ").expect("has a name");
    let fields: Vec<&str> = behind_the_name.split_ascii_whitespace().collect();
    let mut ticks: u64 = 0;
    for field in [16, 17] {
        ticks += fields[field - 3].parse::<u64>().expect("is a number");
    }
    let ticks_in_a_second: u64 = rustix::param::clock_ticks_per_second();
    return Duration::from_millis(ticks * 1000 / ticks_in_a_second);
}

/// What:
/// Sends one request and gives back how long it took.
/// Why:
/// Both ways are measured with the same function.
async fn timed(
    sender: &mut SendRequest<Empty<Bytes>>,
    authority: &str,
    key: &str,
) -> Duration {
    let request = Request::get("/x")
        .header("host", authority)
        .header("authorization", format!("Bearer {key}"))
        .body(Empty::<Bytes>::new())
        .expect("is a request");
    // The end of the last answer can still be on its way through this side of the connection.
    sender.ready().await.expect("the connection becomes free");
    let begun: Instant = Instant::now();
    let answer = sender.send_request(request).await.expect("an answer comes");
    answer.into_body().collect().await.expect("is complete");
    return begun.elapsed();
}

/// What:
/// The one in the middle.
/// Why:
/// A few very slow ones say something about the computer and not about the service.
fn middle(mut times: Vec<Duration>) -> Duration {
    times.sort();
    return times[times.len() / 2];
}

/// The command itself uses less processor time than the limit,
/// from its start to its end.
#[test]
fn the_command_starts_fast() {
    let before: Duration = time_of_the_children();
    for _ in 0..ROUNDS {
        let status = Command::new(env!("CARGO_BIN_EXE_secret"))
            .arg("--version")
            .stdout(Stdio::null())
            .status()
            .expect("starts");
        assert!(status.success());
    }
    let each: Duration = (time_of_the_children() - before) / ROUNDS;
    println!("each start took {each:?} of processor time");
    assert!(each < TOO_SLOW, "{each:?}");
}

/// A request through the service takes less than the limit longer than the same one without it.
/// The two take turns,
/// so both meet the same moments of the computer.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_is_not_held_up() {
    let rules: &str =
        r#"{ "secrets": { "KEY": { "goesTo": ["localhost"], "sentIn": ["authorization"] } } }"#;
    let trial = Trial::start(rules).await;
    let authority: &str = &trial.listed.authority;
    let through = trial
        .connect(authority, &trial.ours, b"http/1.1")
        .await
        .expect("can connect");
    let (mut with_service, first_driver) =
        handshake(TokioIo::new(through)).await.expect("can begin");
    tokio::spawn(first_driver);
    let plain = tokio::net::TcpStream::connect(authority.replace("localhost", "127.0.0.1"))
        .await
        .expect("is there");
    let mut settings = client_settings(&trial.theirs);
    settings.alpn_protocols.push(b"http/1.1".to_vec());
    let site = ServerName::try_from("localhost").expect("is a name");
    let direct = tokio_rustls::TlsConnector::from(Arc::new(settings))
        .connect(site, plain)
        .await
        .expect("is the site");
    let (mut without_service, second_driver) =
        handshake(TokioIo::new(direct)).await.expect("can begin");
    tokio::spawn(second_driver);
    let mut slow_way: Vec<Duration> = Vec::new();
    let mut fast_way: Vec<Duration> = Vec::new();
    for _ in 0..ROUNDS {
        slow_way.push(timed(&mut with_service, authority, &trial.stand_in).await);
        fast_way.push(timed(&mut without_service, authority, "own-key").await);
    }
    let added: Duration = middle(slow_way).saturating_sub(middle(fast_way));
    println!("the service adds {added:?} to a request");
    assert!(added < TOO_SLOW, "{added:?}");
}
