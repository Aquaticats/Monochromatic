//! The real client's window and process ending:
//! cancelling,
//! and a killed client.

/// The client's desk.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Every test uses one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Desk } from './running_client.ts';
/// ```
use crate::running_client::Desk;

/// What:
///     A cancelled window ends the client with success.
/// Why:
///     Cancelling is not a failure to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('cancel', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn cancelling_ends_the_client_with_success() {
    let mut desk = Desk::new("client-cancelled");
    let mut client = desk.client("https://example.test/cancelled");
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    desk.hosting.key("esc");
    client.succeeded();
    assert_eq!(client.said(), "");
    desk.hosting.wait_for_windows(0);
    desk.end_the_servers();
}

/// What:
///     A killed client's window closes,
///     and the server serves the next link.
/// Why:
///     The connection ends with the client's process,
///     and nothing else holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a killed client', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_killed_client_s_window_closes() {
    let mut desk = Desk::new("client-killed");
    let mut killed = desk.client("https://example.test/killed");
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("https://example.test/killed");
    let server = desk.listening_server();
    killed.child.kill().expect("kill the client");
    desk.hosting.wait_for_windows(0);
    let mut after = desk.client("https://example.test/after-the-killed");
    desk.hosting.wait_for_windows(1);
    assert_eq!(desk.listening_server(), server);
    desk.hosting.key("esc");
    after.succeeded();
    desk.end_the_servers();
}
