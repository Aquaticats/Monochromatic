//! What:
//!     The speed and the errors of each network connection.
//! Why:
//!     A connection that is down has nothing to show,
//!     and each container adds a pair of connections that carry what another one already counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Network { read({ folders, seconds, sheet }): void }
//! ```

/// The description of a line and the place of its first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, FirstPlace, type Line, Part, Shows, type Unit } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstGraph,
    FirstPlace,
    Line,
    Part,
    Shows,
    Unit,
};
/// Where the kernel's files are,
/// the reader of a small file and the order of names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asAPersonCounts, type KernelFolders, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    as_a_person_counts,
    text_in,
};
/// The sheet the readings go to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Reading, type Sheet } from './sheet_of_readings.ts';
/// ```
use crate::sheet_of_readings::{
    Reading,
    Sheet,
};
/// Counters into speeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Counters } from './speed_from_a_counter.ts';
/// ```
use crate::speed_from_a_counter::Counters;
/// What:
///     `InterfaceDeviceStatus` is `/proc/net/dev`,
///     and `DeviceStatus` one of its lines.
///     `FromRead` is the interface `from_file` belongs to.
/// Why:
///     The file has sixteen columns under two heading rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No such package on npm; you would split the lines of `/proc/net/dev` yourself.
/// ```
use procfs::{
    FromRead,
    net::{
        DeviceStatus,
        InterfaceDeviceStatus,
    },
};

/// The start of the names of a container's pair of connections.
const CONTAINER_PAIR: &str = "veth";

/// The name of the connection of the computer with itself.
const LOOPBACK: &str = "lo";

/// What adding up network speeds gives.
const BYTES_MOVED: &str = "bytes moved over the network";

/// What adding up network errors gives.
const ERRORS: &str = "network errors";

/// The counters of the connections.
#[derive(Debug, Default)]
pub struct Network {
    /// The counters,
    /// by the key of their line.
    counters: Counters,
}

/// What:
///     Whether a connection is worth a graph:
///     not a container's half of a pair,
///     and not down.
/// Why:
///     A tunnel or the loopback says `unknown` and still carries traffic,
///     so only the word `down` counts.
fn is_shown(
    folders: &KernelFolders,
    name: &str,
) -> bool {
    if name.starts_with(CONTAINER_PAIR) {
        return false;
    }
    let state: Option<String> =
        text_in(&folders.sys.join("class/net").join(name).join("operstate"));
    return state.as_deref() != Some("down");
}

/// What:
///     What kind of connection this is,
///     for a person who does not know it by its name.
///     Empty text means that the kernel does not tell.
/// Why:
///     Names like `wgivpn` or `enp8s0` are made up by programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kindOf = ({ folders, name }: Args): string => ...;
/// ```
fn kind_of(
    folders: &KernelFolders,
    name: &str,
) -> &'static str {
    if name == LOOPBACK {
        return "This computer talking to itself";
    }
    let folder: std::path::PathBuf = folders.sys.join("class/net").join(name);
    // `uevent` holds lines like `DEVTYPE=wlan`.
    let facts: String = text_in(&folder.join("uevent")).unwrap_or_default();
    let mut kind: &str = "";
    for line in facts.lines() {
        if let Some(value) = line.strip_prefix("DEVTYPE=") {
            kind = value;
        }
    }
    return match kind {
        "wlan" => "Wi-Fi",
        "wireguard" => "WireGuard tunnel",
        "bridge" => "Bridge between other connections",
        // Only a real device has a `device` beside it.
        "" if folder.join("device").exists() => "Wired network",
        _ => "",
    };
}

/// The methods of the reader.
impl Network {
    /// What:
    ///     Reads every connection.
    ///     `seconds` is the time since the last call.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let status: InterfaceDeviceStatus =
            match InterfaceDeviceStatus::from_file(folders.proc.join("net/dev")) {
                Ok(read) => read,
                Err(error) => {
                    tracing::debug!(%error, "the network could not be read");
                    return;
                }
            };
        // The crate hands out a map without an order.
        let mut names: Vec<&String> = status.0.keys().collect();
        names.sort_by(as_a_person_counts);
        for name in names {
            if is_shown(folders, name) {
                self.put(folders, name, &status.0[name], seconds, sheet);
            }
        }
    }

    /// The lines of one connection.
    fn put(
        &mut self,
        folders: &KernelFolders,
        name: &str,
        status: &DeviceStatus,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let is_loopback: bool = name == LOOPBACK;
        let title: &str = if is_loopback { "Loopback" } else { name };
        let part: Part = if is_loopback {
            Part::Loopback
        } else {
            Part::Network
        };
        let speed = FirstGraph {
            key: format!("network/{name}/speed"),
            title: title.to_string(),
            stacked: false,
            place: FirstPlace::of(part, name, Shows::Speed),
        };
        let errors = FirstGraph {
            key: format!("network/{name}/errors"),
            title: format!("{title} errors"),
            stacked: false,
            place: FirstPlace::of(part, name, Shows::Errors),
        };
        let about: &str = kind_of(folders, name);
        for (what, label, count, unit, sum, graph) in [
            (
                "down",
                "Down",
                status.recv_bytes,
                Unit::BytesPerSecond,
                BYTES_MOVED,
                &speed,
            ),
            (
                "up",
                "Up",
                status.sent_bytes,
                Unit::BytesPerSecond,
                BYTES_MOVED,
                &speed,
            ),
            (
                "errors-down",
                "Down",
                status.recv_errs,
                Unit::TimesPerSecond,
                ERRORS,
                &errors,
            ),
            (
                "errors-up",
                "Up",
                status.sent_errs,
                Unit::TimesPerSecond,
                ERRORS,
                &errors,
            ),
            (
                "dropped",
                "Dropped",
                status.recv_drop + status.sent_drop,
                Unit::TimesPerSecond,
                ERRORS,
                &errors,
            ),
        ] {
            let key: String = format!("network/{name}/{what}");
            let Some(value) = self.counters.per_second(&key, count, seconds) else {
                continue;
            };
            sheet.put(
                Line {
                    key,
                    name: label.to_string(),
                    about: about.to_string(),
                    unit,
                    adds_up_to: Some(sum),
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    is_headline: false,
                    first_graph: graph.clone(),
                },
                Reading {
                    value,
                    top: None,
                },
            );
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "network_tests.rs"]
mod tests;
