//! What:
//!     Asks `ssh -G` what a host alias reaches,
//!     probes the name's addresses with plain TCP connections,
//!     and hands the first address that answers to `ssh`.
//! Why:
//!     `ssh` tries a name's addresses one after another,
//!     so a name whose first addresses do not answer would use the whole call bound before a living one is tried.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-address-that-answers.ts
//! ```

/// Import the clock spans the reach deadline uses.
/// What:
///     `Duration` is a length of time and `Instant` a moment on the clock.
///     Their sibling `SystemTime` reads the wall clock and can step.
/// Why:
///     The probe retries every 500 ms until the call's bound runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the TCP connect call that proves an address answers.
/// What:
///     `TcpStream::connect_timeout` tries one socket address for at most a span.
///     Its sibling `TcpStream::connect` waits for the operating system's own timeout.
/// Why:
///     Each address attempt stays within the call's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:net';
/// ```
use std::net::{
    IpAddr,
    SocketAddr,
    TcpStream,
    ToSocketAddrs,
};

/// Import the channel that brings each thread's answer back.
/// What:
///     `mpsc::channel` sends values from one thread to another.
///     Its sibling `Arc<Mutex<...>>` shares state without waiting on a channel.
/// Why:
///     Resolving and connecting run in threads so the deadline stays exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.any and AbortSignal.timeout.
/// ```
use std::sync::mpsc;
/// Import the thread spawner and the short sleep between retries.
use std::thread;

/// Import the shared program runner for the `ssh -G` question.
/// What:
///     `run_program` runs one configured program with a deadline and optional standard input.
///     Its sibling is the ssh call that uses a message file.
/// Why:
///     Reading the alias configuration is one bounded program run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommandKeepingItsOutput } from '../running-a-command-keeping-its-output.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::run_program_for;

/// Import the plan type.
/// What:
///     `HostPlan` holds hostname,
/// port and host key alias.
///     Its sibling is today's `HostAddressPlan`.
/// Why:
///     The probe uses this plan and the ssh options name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type HostAddressPlan = { hostKeyAlias: string; hostname: string; port: number };
/// ```
use super::HostPlan;
/// Import the host caller whose settings and plan cache the reach reads.
/// What:
///     `HostSsh` holds the settings and cached plans and reaches.
///     Its sibling is today's module-level maps.
/// Why:
///     One alias is asked once and its reach reused by every host command of the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const REACH_BY_ALIAS = new Map();
/// ```
use super::HostSsh;

/// The default SSH port when `ssh -G` prints none,
/// copied from `DEFAULT_SSH_PORT` in `package/mvm/cli/src/backend/hosts/host-address-that-answers.ts:56`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SSH_PORT = 22;
/// ```
const DEFAULT_SSH_PORT: u16 = 22;

/// Milliseconds between two questions of a name while no address answers,
/// copied from `LOOKUP_AGAIN_INTERVAL_MS` in `package/mvm/cli/src/backend/hosts/host-address-that-answers.ts:64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKUP_AGAIN_INTERVAL_MS = 500;
/// ```
const LOOKUP_AGAIN_INTERVAL_MS: u64 = 500;

/// What reaching one alias came to.
/// What:
///     `Answered` carries the address and the ssh options for it,
/// `NoneAnswered` means no address answered before the deadline,
///     and `AsBefore` means ssh keeps the alias unchanged.
///     Its sibling is today's `HostReach` type.
/// Why:
///     A direct call names the host as asleep only when no address answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostReach = { kind: 'answered'; address: string; options: string[] } | { kind: 'none-answered' } | { kind: 'as-before' };
/// ```
#[derive(Clone)]
pub(crate) enum HostReach {
    /// An address answered,
    /// with the ssh options that hand it to ssh.
    Answered {
        /// Address that stood.
        address: String,
        /// OpenSSH options naming the address and the host key alias.
        options: Vec<String>,
    },
    /// No address of the name answered before the deadline.
    NoneAnswered,
    /// The alias goes to ssh as it is today.
    AsBefore,
}

/// Whether one resolved IPv6 address is valid only together with a network card.
/// What:
///     `fn is_link_local_ipv6(address: &IpAddr) -> bool` matches the `fe80::/10` prefix.
///     Its sibling is Node's `BlockList` subnet check.
/// Why:
///     Node leaves the network card out of its resolver answer,
/// so ssh refuses such an address with "Invalid argument".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOneCard = (address) => address.includes(':') && ADDRESSES_OF_ONE_CARD.check(address, 'ipv6');
/// ```
fn is_link_local_ipv6(address: &IpAddr) -> bool {
    return match address {
        IpAddr::V4(_ipv4) => false,
        IpAddr::V6(ipv6) => {
            let octets = ipv6.octets();
            return octets[0] == 0xfe && (octets[1] & 0xc0) == 0x80;
        }
    };
}

/// Read one value `ssh -G` printed for a configuration key.
/// What:
///     `fn field_of(configuration: &str, name: &str) -> String` answers the text after the first line starting `name `.
///     Its sibling is today's `field` helper.
/// Why:
///     The plan needs hostname,
/// port,
/// proxy and host key alias from that output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(name) { for (const line of answer.stdout.split('\n')) if (line.startsWith(`${name} `)) return line.slice(name.length + 1); return ''; }
/// ```
fn field_of(
    configuration: &str,
    name: &str,
) -> String {
    let prefix: String = format!("{name} ");
    for line in configuration.split('\n') {
        if line.starts_with(prefix.as_str()) {
            return line[prefix.len()..].to_owned();
        }
    }
    return String::new();
}

/// Ask `ssh -G <alias>` for the alias's plan.
/// What:
///     `fn plan_for_alias(host: &mut HostSsh, alias: &str, deadline_ms: u64) -> Option<HostPlan>` caches the plan,
///     answers none when `ssh -G` failed,
///     named no hostname or named a proxy.
///     Its sibling is today's `planForAlias`.
/// Why:
///     An alias with a proxy or no hostname stays exactly as ssh reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planForAlias() { ... }
/// ```
fn plan_for_alias(
    host: &mut HostSsh,
    alias: &str,
    deadline_ms: u64,
) -> Option<HostPlan> {
    if let Some(remembered) = host.plans.get(alias) {
        return remembered.clone();
    }
    // What: the words after the executable for `ssh -G`.
    // Why:  the configured leading words stay before `-G` and the alias.
    let args: Vec<String> = vec![String::from("-G"), alias.to_owned()];
    let arg_texts: Vec<&str> = args.iter().map(|word| return word.as_str()).collect();
    let answer = run_program_for(
        &host.who,
        host.settings.executable.as_str(),
        host.settings.leading.as_slice(),
        arg_texts.as_slice(),
        &[],
        Option::None,
        Some(deadline_ms),
    );
    let learned: Option<HostPlan> = match answer {
        Ok(finished) => {
            if finished.timed_out || finished.status != Some(0) {
                Option::None
            } else {
                let hostname: String = field_of(finished.stdout.as_str(), "hostname");
                let proxy_jump: String = field_of(finished.stdout.as_str(), "proxyjump");
                let proxy_command: String = field_of(finished.stdout.as_str(), "proxycommand");
                if hostname.is_empty() || !proxy_jump.is_empty() || !proxy_command.is_empty() {
                    Option::None
                } else {
                    let port_text: String = field_of(finished.stdout.as_str(), "port");
                    let port: u16 = if port_text.is_empty() {
                        DEFAULT_SSH_PORT
                    } else {
                        port_text.parse::<u16>().unwrap_or(DEFAULT_SSH_PORT)
                    };
                    Some(HostPlan {
                        host_key_alias: field_of(finished.stdout.as_str(), "hostkeyalias"),
                        hostname,
                        port,
                    })
                }
            }
        }
        Err(_start_error) => Option::None,
    };
    host.plans.insert(alias.to_owned(), learned.clone());
    return learned;
}

/// The name `ssh` looks a host key up under.
/// What:
///     `fn host_key_lookup_name(plan: &HostPlan) -> String` answers the configured alias,
/// the hostname for port 22,
///     or `[hostname]:port` for another port.
///     Its sibling is today's `hostKeyLookupName`.
/// Why:
///     OpenSSH looks the key up under that name when the address replaces the host name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostKeyLookupName(plan) { return plan.hostKeyAlias !== '' ? plan.hostKeyAlias : plan.port === 22 ? plan.hostname : `[${plan.hostname}]:${plan.port}`; }
/// ```
fn host_key_lookup_name(plan: &HostPlan) -> String {
    if !plan.host_key_alias.is_empty() {
        return plan.host_key_alias.clone();
    }
    if plan.port == DEFAULT_SSH_PORT {
        return plan.hostname.clone();
    }
    return format!("[{}]:{}", plan.hostname, plan.port);
}

/// What asking the name's addresses came to.
/// What:
///     `Answered` carries the address that stood,
///     `NoDirect` means the name had no usable address at all,
///     and `NoneAnswered` means every usable address failed until the deadline.
///     Its sibling is today's sentinel values `NO_DIRECT_ADDRESS` and `NO_HOST_ADDRESS_ANSWERED`.
/// Why:
///     A name without usable addresses goes to ssh as before,
/// while one whose addresses all failed is named asleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddressAnswer = { kind: 'answered'; address: string } | { kind: 'no-direct' } | { kind: 'none-answered' };
/// ```
enum AddressAnswer {
    /// One address answered.
    Answered {
        /// Address text handed to ssh.
        address: String,
    },
    /// The name gave no address ssh can use without a card.
    NoDirect,
    /// No address answered before the deadline.
    NoneAnswered,
}

/// Ask the name's usable addresses together for a TCP connection.
/// What:
///     `fn answering_address` resolves the name again every 500 ms until one address answers or the deadline ends.
///     Its sibling is today's `answeringAddressOfName`.
/// Why:
///     A name can give dead addresses on one look and a living one on the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answeringAddressOfName({ deadlineMs, plan }) { ... }
/// ```
fn answering_address(
    hostname: &str,
    port: u16,
    deadline_ms: u64,
) -> AddressAnswer {
    let deadline_at: Instant = Instant::now() + Duration::from_millis(deadline_ms);
    while Instant::now() < deadline_at {
        // What: the milliseconds left before the whole call's bound.
        // Why:  both resolving and connecting stay inside it.
        let remaining_ms: u64 = deadline_at
            .saturating_duration_since(Instant::now())
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX);
        // What: the channel resolving sends its addresses on.
        // Why:  a hanging resolver cannot hold this function past the deadline.
        let (resolve_sender, receiver) = mpsc::channel::<Vec<IpAddr>>();
        let name: String = hostname.to_owned();
        thread::spawn(move || {
            let mut found: Vec<IpAddr> = Vec::new();
            if let Ok(addresses) = (name.as_str(), port).to_socket_addrs() {
                for address in addresses {
                    let ip: IpAddr = address.ip();
                    if !found.contains(&ip) {
                        found.push(ip);
                    }
                }
            }
            let _ = resolve_sender.send(found);
        });
        let addresses: Vec<IpAddr> =
            match receiver.recv_timeout(Duration::from_millis(remaining_ms)) {
                Ok(found) => found,
                Err(_wait_error) => return AddressAnswer::NoneAnswered,
            };
        // What: the addresses ssh can use without a network card.
        // Why:  a link-local address handed to ssh ends with "Invalid argument".
        let mut usable: Vec<IpAddr> = Vec::new();
        for address in addresses {
            if !is_link_local_ipv6(&address) {
                usable.push(address);
            }
        }
        if usable.is_empty() {
            return AddressAnswer::NoDirect;
        }
        // What: the channel each address attempt sends its success on.
        // Why:  the first address that connects wins.
        let (found_sender, found_receiver) = mpsc::channel::<Option<String>>();
        let attempts: usize = usable.len();
        for address in usable {
            let attempt_sender = found_sender.clone();
            let timeout_ms: u64 = remaining_ms;
            thread::spawn(move || {
                let socket_address = SocketAddr::new(address, port);
                let result = TcpStream::connect_timeout(
                    &socket_address,
                    Duration::from_millis(timeout_ms.max(1)),
                );
                if result.is_ok() {
                    let _ = attempt_sender.send(Some(address.to_string()));
                } else {
                    let _ = attempt_sender.send(Option::None);
                }
            });
        }
        drop(found_sender);
        for _attempt in 0..attempts {
            let left_ms: u64 = deadline_at
                .saturating_duration_since(Instant::now())
                .as_millis()
                .try_into()
                .unwrap_or(u64::MAX);
            if left_ms == 0 {
                return AddressAnswer::NoneAnswered;
            }
            match found_receiver.recv_timeout(Duration::from_millis(left_ms)) {
                Ok(Some(address)) => {
                    return AddressAnswer::Answered {
                        address,
                    };
                }
                Ok(Option::None) => continue,
                Err(_wait_error) => break,
            }
        }
        // What: the milliseconds until the next look at the name.
        // Why:  a name whose addresses refuse is asked at today's pace, not in a tight loop.
        let left_ms: u64 = deadline_at
            .saturating_duration_since(Instant::now())
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX);
        if left_ms == 0 {
            return AddressAnswer::NoneAnswered;
        }
        thread::sleep(Duration::from_millis(left_ms.min(LOOKUP_AGAIN_INTERVAL_MS)));
    }
    return AddressAnswer::NoneAnswered;
}

/// Reach one host alias over whichever address of its name answers first.
/// What:
///     `pub(crate) fn host_reach` remembers the alias's plan and reach,
///     returns `AsBefore` when no direct address plan exists,
///     and returns the options naming the answering address.
///     Its sibling is today's `hostReach`.
/// Why:
///     The ssh call uses the address and keeps the configured host key lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hostReach({ alias, deadlineMs }) { ... }
/// ```
pub(crate) fn host_reach(
    host: &mut HostSsh,
    alias: &str,
    deadline_ms: u64,
) -> HostReach {
    if let Some(remembered) = host.reaches.get(alias) {
        return remembered.clone();
    }
    let started_at: Instant = Instant::now();
    let Some(plan) = plan_for_alias(host, alias, deadline_ms) else {
        return HostReach::AsBefore;
    };
    let remaining_ms: u64 = deadline_ms.saturating_sub(
        started_at
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX),
    );
    if remaining_ms == 0 {
        return HostReach::NoneAnswered;
    }
    let address: String = match answering_address(plan.hostname.as_str(), plan.port, remaining_ms) {
        AddressAnswer::Answered {
            address,
        } => address,
        AddressAnswer::NoDirect => return HostReach::AsBefore,
        AddressAnswer::NoneAnswered => return HostReach::NoneAnswered,
    };
    let lookup: String = host_key_lookup_name(&plan);
    let options: Vec<String> = vec![
        String::from("-o"),
        format!("HostName={address}"),
        String::from("-o"),
        format!("HostKeyAlias={lookup}"),
    ];
    let reach: HostReach = HostReach::Answered {
        address,
        options,
    };
    host.reaches.insert(alias.to_owned(), reach.clone());
    return reach;
}
