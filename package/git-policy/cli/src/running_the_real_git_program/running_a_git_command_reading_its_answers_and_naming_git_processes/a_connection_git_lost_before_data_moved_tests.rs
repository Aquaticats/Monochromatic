//! What:
//!  Controls for which Git failure texts name a lost connection before any data moved,
//!  the host such a line names,
//!  the retry bound and pauses,
//!  and the line a retry prints.
//! Why:
//!  2026-12-18 measured `Failed to connect to github.com:443 after N ms: Could not connect to server`,
//!  `Recv failure: Connection reset by peer` and `Unexpected TLS EOF`;
//!  a local reset fixture measured the same `fatal: unable to access '...': Recv failure: Connection reset by peer`.
//!  The controls hold those texts to the reading and hold every server's answer out of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(connectionLostBeforeDataMoved('fatal: unable to access ...': ...)).toBe(true);
//! ```

use super::{
    CONNECTION_RETRY_TRIES,
    connection_lost_before_data_moved,
    connection_retry_line,
    connection_retry_wait,
    host_in_connection_failure,
    wait_after_failed_connection,
};
use std::time::Duration;

/// What:
///  The connection failure texts the 2026-12-18 capture and the local reset fixture printed.
/// Why:
///  Each is a phrase from the measured failure,
///  and every one must count as a lost connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_FAILURES = [/* ... */];
/// ```
const CONNECTION_FAILURES: &[&str] = &[
    "fatal: unable to access 'https://github.com/Aquaticats/Monochromatic.git/': Failed to connect to github.com:443 after 30000 ms: Could not connect to server\n",
    "fatal: unable to access 'https://github.com/Aquaticats/Monochromatic.git/': Recv failure: Connection reset by peer\n",
    "fatal: unable to access 'https://github.com/Aquaticats/Monochromatic.git/': Unexpected TLS EOF\n",
    "connect to 140.82.112.3 port 443 via 192.168.1.1 port 0 failed: Connection refused\n",
];

/// What:
///  The failures the server itself answered,
///  which no retry may repeat.
/// Why:
///  Authentication,
///  a rejected push and a missing repository are the server's answers,
///  and the wrapper must not treat any of them as a lost connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_ANSWERS = [/* ... */];
/// ```
const SERVER_ANSWERS: &[&str] = &[
    "fatal: Authentication failed for 'https://github.com/Aquaticats/Monochromatic.git/'\n",
    "remote: Repository not found.\nfatal: repository 'https://github.com/x/y.git/' not found\n",
    "ERROR: Permission to x/y.git denied\nfatal: Could not read from remote repository.\n",
    "remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.\nremote: pre-receive hook declined\n ! [remote rejected] 0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)\n",
    "remote: error: GH006: Protected branch update failed for refs/heads/main.\nremote: pre-receive hook declined\n ! [remote rejected] 0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)\n",
    "fatal: unable to access 'https://github.com/x/y.git/': The requested URL returned error: 404\n",
    "fatal: unable to access 'https://github.com/x/y.git/': The requested URL returned error: 403\n",
    "remote: this server refuses for no reason: Connection reset by peer\n ! [remote rejected] main -> main (pre-receive hook declined)\n",
    "To https://github.com/x/y.git\n * [new branch] main -> main\n",
    "",
];

/// What:
///  Every measured lost connection counts.
/// Why:
///  The retry must cover the failure that broke pushes to GitHub on 2026-12-18.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of CONNECTION_FAILURES) expect(connectionLostBeforeDataMoved(text)).toBe(true);
/// ```
#[test]
fn every_measured_lost_connection_counts() {
    for text in CONNECTION_FAILURES {
        assert!(
            connection_lost_before_data_moved(text),
            "{text:?} names a lost connection"
        );
    }
}

/// What:
///  No failure the server answered counts,
///  and no successful output counts.
/// Why:
///  A retry of an authentication failure,
///  a rejected push or a missing repository wastes time and hides the real answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of SERVER_ANSWERS) expect(connectionLostBeforeDataMoved(text)).toBe(false);
/// ```
#[test]
fn no_server_answer_is_a_lost_connection() {
    for text in SERVER_ANSWERS {
        assert!(
            !connection_lost_before_data_moved(text),
            "{text:?} must not be retried as a lost connection"
        );
    }
}

/// What:
///  The host is read from the URL Git printed,
///  without a user or a password.
/// Why:
///  The retry line must name the host,
///  and a URL's credentials must never be printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(hostInConnectionFailure(urlLine)).toBe('github.com');
/// ```
#[test]
fn the_host_is_read_from_the_url_without_credentials() {
    assert_eq!(
        host_in_connection_failure(CONNECTION_FAILURES[0]),
        Some(String::from("github.com"))
    );
    assert_eq!(
        host_in_connection_failure(
            "fatal: unable to access 'http://user:secret@127.0.0.1:42057/repo.git/': Recv failure: Connection reset by peer\n"
        ),
        Some(String::from("127.0.0.1"))
    );
    assert_eq!(
        host_in_connection_failure(
            "fatal: unable to access 'https://[2001:db8::1]:443/repo.git/': Unexpected TLS EOF\n"
        ),
        Some(String::from("2001:db8::1"))
    );
    assert_eq!(host_in_connection_failure("fatal: nothing here\n"), None);
}

/// What:
///  The waits double from one second to sixteen and stop after the last try.
/// Why:
///  The bound and the waits come from the measured refusal rate of four in ten at 15:05,
///  so all six tries are refused with about 0.4 percent probability and each wait stays seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([1,2,3,4,5].map(waitAfterFailedConnection)).toEqual([1000,2000,4000,8000,16000]);
/// ```
#[test]
fn the_waits_double_to_sixteen_seconds_and_stop_at_the_bound() {
    let expected: [Duration; 5] = [
        Duration::from_secs(1),
        Duration::from_secs(2),
        Duration::from_secs(4),
        Duration::from_secs(8),
        Duration::from_secs(16),
    ];
    for (index, wait) in expected.iter().enumerate() {
        assert_eq!(
            wait_after_failed_connection(u32::try_from(index + 1).expect("a number")),
            Some(*wait)
        );
    }
    assert_eq!(
        wait_after_failed_connection(CONNECTION_RETRY_TRIES),
        None,
        "the last failure gets no further wait"
    );
    assert_eq!(
        connection_retry_wait(100),
        Duration::from_secs(16),
        "a long schedule is capped at sixteen seconds"
    );
}

/// What:
///  One retry line names the host,
///  the try,
///  the bound and the wait.
/// Why:
///  A person reading the command's error sees why it is trying again and how long it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(connectionRetryLine('github.com', 1, 1000)).toContain('github.com');
/// ```
#[test]
fn the_retry_line_names_the_host_try_and_wait() {
    let line: String = connection_retry_line("github.com", 1, Duration::from_secs(1));
    assert!(
        line.contains("github.com")
            && line.contains("try 1 of 6")
            && line.contains("1 second\n")
            && line.starts_with("monochromatic-git-policy-cli: "),
        "{line:?}"
    );
    let later: String = connection_retry_line("github.com", 5, Duration::from_secs(16));
    assert!(
        later.contains("try 5 of 6") && later.contains("16 seconds"),
        "{later:?}"
    );
}
