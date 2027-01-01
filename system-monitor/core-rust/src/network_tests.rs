//! What:
//!     The controls of `network.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Network', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './network.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::{
    AKernel,
    titles_of,
    value_of,
};

/// The kernel's network counters,
/// where every counter of every connection has this value.
fn table(
    names: &[&str],
    count: u64,
) -> String {
    let mut text: String =
        "Inter-|   Receive  |  Transmit\n face |bytes packets |bytes packets\n".to_string();
    for name in names {
        // `repeat` writes the same text many times.
        text += &format!("{name}:{}\n", format!(" {count}").repeat(16));
    }
    return text;
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_connection_has_a_speed_and_errors_and_this_computer_itself_comes_last() {
    let kernel: AKernel = AKernel::new();
    let mut network: Network = Network::default();
    let mut sheet: Sheet = Sheet::default();
    let names: [&str; 3] = ["lo", "eth10", "eth2"];
    kernel.write("proc/net/dev", &table(&names, 100));
    network.read(&kernel.folders, 0.0, &mut sheet);
    kernel.write("proc/net/dev", &table(&names, 300));
    network.read(&kernel.folders, 2.0, &mut sheet);
    assert_eq!(value_of(&sheet, "network/eth2/down"), Some(100.0));
    assert_eq!(value_of(&sheet, "network/eth2/errors-up"), Some(100.0));
    // Both directions can drop.
    assert_eq!(value_of(&sheet, "network/eth2/dropped"), Some(200.0));
    assert_eq!(
        titles_of(&sheet),
        [
            "eth2",
            "eth2 errors",
            "eth10",
            "eth10 errors",
            "Loopback",
            "Loopback errors"
        ]
    );
    let of_itself = sheet
        .lines()
        .iter()
        .find(|line| return line.key == "network/lo/down")
        .expect("the computer itself");
    assert!(of_itself.first_graph.place > sheet.lines()[0].first_graph.place);
    assert!(!of_itself.about.is_empty());
}

#[test]
fn a_connection_that_is_down_and_the_ends_of_containers_are_left_out() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/class/net/eth0/operstate", "down\n");
    kernel.write("sys/class/net/wg0/operstate", "unknown\n");
    assert!(!is_shown(&kernel.folders, "eth0"));
    assert!(!is_shown(&kernel.folders, "veth12ab"));
    assert!(is_shown(&kernel.folders, "wg0"));
    assert!(is_shown(&kernel.folders, "eth1"));
}

#[test]
fn a_missing_file_leaves_the_sheet_empty() {
    let mut sheet: Sheet = Sheet::default();
    Network::default().read(&AKernel::new().folders, 1.0, &mut sheet);
    assert!(sheet.lines().is_empty());
}

/// A person who does not know `wgivpn` reads what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a connection says what kind it is', () => ...);
/// ```
#[test]
fn a_connection_says_what_kind_it_is() {
    let kernel: AKernel = AKernel::new();
    kernel.write(
        "sys/class/net/wlan0/uevent",
        "DEVTYPE=wlan\nINTERFACE=wlan0\n",
    );
    kernel.write("sys/class/net/wlan0/device/uevent", "");
    kernel.write("sys/class/net/wgivpn/uevent", "DEVTYPE=wireguard\n");
    kernel.write("sys/class/net/br0/uevent", "DEVTYPE=bridge\n");
    kernel.write("sys/class/net/enp8s0/uevent", "INTERFACE=enp8s0\n");
    kernel.write("sys/class/net/enp8s0/device/uevent", "");
    kernel.write("sys/class/net/tun0/uevent", "INTERFACE=tun0\n");
    for (name, kind) in [
        ("lo", "This computer talking to itself"),
        ("wlan0", "Wi-Fi"),
        ("wgivpn", "WireGuard tunnel"),
        ("br0", "Bridge between other connections"),
        ("enp8s0", "Wired network"),
        ("tun0", ""),
    ] {
        assert_eq!(kind_of(&kernel.folders, name), kind);
    }
}
