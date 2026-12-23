//! Controls for listing programs waiting on TCP and UDP ports.

/// Everything in the file under test,
/// its private names included.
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
    let executable = std::env::current_exe().expect("this test's executable path");
    let expected = executable.to_string_lossy().to_string().to_lowercase();
    let tcp = std::net::TcpListener::bind("127.0.0.1:0").expect("binding a TCP listener");
    let tcp_port = tcp.local_addr().expect("TCP listener address").port();
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").expect("binding a UDP socket");
    let udp_port = udp.local_addr().expect("UDP socket address").port();
    let ports = listening_ports().expect("listing listening ports");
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
    drop(tcp);
    drop(udp);
}

/// A listener owned by a Windows service such as the RPC endpoint mapper stays in the list
/// even when an ordinary person may not open its process,
/// and carries the Windows service names when Windows tells them.
#[test]
fn listening_ports_keeps_a_windows_service_listener() {
    let ports = listening_ports().expect("listing listening ports");
    let rpc = ports.iter().find(|entry| {
        return entry.port == 135 && entry.protocol == ListeningProtocol::Tcp;
    });
    assert!(
        rpc.is_some(),
        "port 135 is waiting and must not be dropped when its process cannot be opened"
    );
    let entry = rpc.expect("port 135 row");
    // `match` checks a named path names svchost.exe and leaves an unnamed row as the accepted refusal.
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
