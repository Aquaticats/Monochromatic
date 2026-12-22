//! Controls for listing programs waiting on TCP and UDP ports.

/// Everything in the file under test,
/// its private names included.
use super::*;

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
            && entry.program.to_lowercase() == expected;
    }));
    assert!(ports.iter().any(|entry| {
        return entry.protocol == ListeningProtocol::Udp
            && entry.port == udp_port
            && entry.program.to_lowercase() == expected;
    }));
    drop(tcp);
    drop(udp);
}
