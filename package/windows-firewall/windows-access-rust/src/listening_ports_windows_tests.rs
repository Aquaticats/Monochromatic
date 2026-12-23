//! Controls for listing programs waiting on TCP and UDP ports.

/// What:
///     `use super::*;` pulls every name of `listening_ports_windows.rs` into this test module,
///     including the function `listening_ports`,
///     the enum `ListeningProgram`,
///     the service names it returns and any private helper.
/// Why:
///     The test binds real sockets and lists the listeners Windows reports for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listeningPortsWindows from './listening_ports_windows.ts';
/// ```
use super::*;
/// What:
///     `crate::listening_table::ListeningProtocol` says whether a row is TCP or UDP.
/// Why:
///     The test finds this process's listener by port and protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningProtocol } from './listening_table.ts';
/// ```
use crate::listening_table::ListeningProtocol;

/// A TCP and a UDP socket bound to a local port both appear under this process.
#[test]
fn listening_ports_contains_this_process() {
    // What:     `std::env::current_exe()` finds this test program's own path in a `Result`,
    //           `.expect("...")` unwraps it,
    //           and `.to_string_lossy().to_string().to_lowercase()` copies the path into lower-case text.
    // Why:      Windows may report the path with different letter case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = process.execPath.toLowerCase();
    // ```
    let executable = std::env::current_exe().expect("this test's executable path");
    let expected = executable.to_string_lossy().to_string().to_lowercase();
    // What:     `TcpListener::bind("127.0.0.1:0")` binds a TCP socket on localhost;
    //           port `0` asks the system to pick any free port.
    // Why:      A bound socket makes this process a listener the listing must show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tcp = net.createServer().listen(0, '127.0.0.1');
    // ```
    let tcp = std::net::TcpListener::bind("127.0.0.1:0").expect("binding a TCP listener");
    // `.local_addr()` returns the bound address, and `.port()` reads the port number out of it.
    let tcp_port = tcp.local_addr().expect("TCP listener address").port();
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").expect("binding a UDP socket");
    let udp_port = udp.local_addr().expect("UDP socket address").port();
    let ports = listening_ports().expect("listing listening ports");
    // What:     `.iter().any(|entry| { ... })` walks the listed ports;
    //           the closure returns whether one has the wanted protocol and port
    //           and a `ListeningProgram::Named` path that matches this executable.
    //           `matches!(&entry.program, ListeningProgram::Named(path) if ...)` binds `path` and tests the guard.
    // Why:      Windows must report this test's own bound sockets under this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(ports.some((entry) => entry.protocol === ListeningProtocol.Tcp && entry.port === tcpPort && entry.program.kind === 'named' && entry.program.path.toLowerCase() === expected));
    // ```
    assert!(ports.iter().any(|entry| {
        return entry.protocol == ListeningProtocol::Tcp
            && entry.port == tcp_port
            && matches!(&entry.program, ListeningProgram::Named(path) if path.to_lowercase() == expected);
    }));
    assert!(ports.iter().any(|entry| {
        return entry.protocol == ListeningProtocol::Udp
            && entry.port == udp_port
            && matches!(&entry.program, ListeningProgram::Named(path) if path.to_lowercase() == expected);
    }));
    // `drop(tcp)` closes the listener at the end of the test;
    // Rust would also drop it here when the scope ends.
    drop(tcp);
    drop(udp);
}

/// A listener owned by a Windows service such as the RPC endpoint mapper stays in the list
/// even when an ordinary person may not open its process,
/// and carries the Windows service names when Windows tells them.
#[test]
fn listening_ports_keeps_a_windows_service_listener() {
    let ports = listening_ports().expect("listing listening ports");
    // `.iter().find(|entry| { ... })` returns the first matching entry as an `Option`;
    // the closure checks port 135 over TCP, the port the RPC endpoint mapper listens on.
    let rpc = ports.iter().find(|entry| {
        return entry.port == 135 && entry.protocol == ListeningProtocol::Tcp;
    });
    // `.is_some()` checks the lookup found something.
    assert!(
        rpc.is_some(),
        "port 135 is waiting and must not be dropped when its process cannot be opened"
    );
    // `.expect("...")` unwraps the found row, panicking with the message if it were `None`.
    let entry = rpc.expect("port 135 row");
    // `match` checks a named path names svchost.exe and leaves an unnamed row as the accepted refusal.
    // `&entry.program` lends the program value to the match so `entry` stays whole for the checks.
    match &entry.program {
        ListeningProgram::Named(path) => {
            assert!(
                path.to_lowercase().ends_with(r"\system32\svchost.exe"),
                "port 135 is held by svchost.exe, got {path}"
            );
            // A user who may open svchost.exe can also ask Windows for its service names.
            assert!(
                !entry.services.is_empty(),
                "Windows should name the services in the port 135 process"
            );
        }
        ListeningProgram::Unnamed => {
            // An ordinary person may be refused both the program path and the service names.
            assert!(
                entry.services.is_empty(),
                "an unnamed process cannot name its services here"
            );
        }
        ListeningProgram::System => panic!("port 135 is not the kernel process"),
    }
}
