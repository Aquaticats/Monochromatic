//! A stand-in for the session bus a service manager answers on,
//! which plays the manager's half of one commit.
//!
//! What:
//!  The D-Bus member answers a manager gives a client that asks it to start,
//!  stop, reset or describe a unit,
//!  and the one call that runs a starter when a unit is started.
//! Why:
//!  A control whose subject is not the manager
//!  (`binary_long_runtime_directory_tests.rs`)
//!  still needs a service started for it,
//!  and no control of this crate reaches a real manager:
//!  a real one would be this machine's session bus,
//!  which belongs to the person at the desk.
//!  The stand-in is written by hand and says so:
//!  no claim about a real manager's behaviour rests on it.
//! Gotcha:
//!  the wire format here is the subset `zbus` sends and reads for these six members,
//!  and it is not a general D-Bus implementation;
//!  a client that asked anything else would read a plain method return.

use super::binary_support_the_answers_a_session_bus_stand_in_gives::{
    inactive_state_return,
    no_address_made_return,
    no_such_unit,
    return_for,
    unique_name_return,
    unit_path_return,
};
use std::io::{
    Read,
    Write,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
use std::path::Path;
use std::thread::JoinHandle;

/// A stand-in for the session bus that serves one wrapper connection,
/// as a manager's bus serves the commit a control makes.
/// The starter runs at the first start of a unit,
/// as a manager's socket activation would,
/// and the answer is the members the connection asked for, in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeBus(runtime: string, starter: () => void): string[]; // ['Hello', 'StartUnit', ...]
/// ```
pub(super) fn fake_bus(
    runtime: &Path,
    starter: Box<dyn Fn() + Send>,
) -> JoinHandle<Vec<String>> {
    // What: the listening socket the wrapper's client connects to, at the address a bus is given.
    // Why:  the address is the control's own folder, so no session of the machine is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = UnixListener.bind(join(runtime, 'bus'));
    // ```
    let listener: UnixListener = UnixListener::bind(runtime.join("bus")).expect("the bus socket");
    return std::thread::spawn(move || {
        // What: the units this stand-in holds: a name is added by a start and dropped by a stop.
        // Why:  the wrapper asks whether the manager holds a unit before it starts one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = new Set<string>();
        // ```
        let mut held: std::collections::HashSet<String> = std::collections::HashSet::new();
        // `accept()` is the one connection this bus serves; a refusal to accept is no member asked.
        let Ok((stream, _address)) = listener.accept() else {
            return Vec::new();
        };
        return serve_connection(stream, starter.as_ref(), &mut held);
    });
}

/// What:
///  The unit name in a call's arguments:
/// the first string,
/// which is the unit of `GetUnit`,
/// `StartUnit`,
/// `StopUnit` and `ResetFailedUnit`.
/// Why:
///  The stand-in answers whether it holds a unit and drops what it stops,
/// so it has to read the name the way a manager does.
fn unit_named_in(arguments: &[u8]) -> Option<String> {
    let length: usize = u32::from_le_bytes(arguments.get(0..4)?.try_into().ok()?) as usize;
    return String::from_utf8(arguments.get(4..4 + length)?.to_vec()).ok();
}

/// One connection to the stand-in bus:
/// it authenticates and answers every call,
/// and when it is asked to start a unit it runs the starter.
/// It returns the names of the members it was asked for, in the order they came.
fn serve_connection(
    mut stream: UnixStream,
    starter: &(dyn Fn() + Send),
    held: &mut std::collections::HashSet<String>,
) -> Vec<String> {
    let mut asked: Vec<String> = Vec::new();
    let mut one: [u8; 1] = [0];
    let mut line: Vec<u8> = Vec::new();
    while !line.ends_with(b"\r\n") {
        if stream.read_exact(&mut one).is_err() {
            return asked;
        }
        line.push(one[0]);
    }
    let _agreed = stream.write_all(b"OK 00112233445566778899aabbccddeeff\r\n");
    // `zbus` pipelines `NEGOTIATE_UNIX_FD` and `BEGIN` after the answer: the stand-in agrees to the first and stops at the second.
    loop {
        let mut begin: Vec<u8> = Vec::new();
        while !begin.ends_with(b"\r\n") {
            if stream.read_exact(&mut one).is_err() {
                return asked;
            }
            begin.push(one[0]);
        }
        if begin == b"NEGOTIATE_UNIX_FD\r\n" {
            // What: the answer that agrees to file descriptors, whose refusal is nothing this stand-in reads.
            // Why:  `zbus` sends this negotiation before `BEGIN`, and a bus that stayed silent would hold the client.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stream.write('AGREE_UNIX_FD\r\n');
            // ```
            let _agreed_to_descriptors = stream.write_all(b"AGREE_UNIX_FD\r\n");
        } else {
            break;
        }
    }
    loop {
        let mut header: Vec<u8> = vec![0; 16];
        if stream.read_exact(&mut header).is_err() {
            return asked;
        }
        let body: usize = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        let fields: usize =
            u32::from_le_bytes([header[12], header[13], header[14], header[15]]) as usize;
        let serial: u32 = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
        let mut rest: Vec<u8> = vec![0; (16 + fields).div_ceil(8) * 8 + body - 16];
        if stream.read_exact(&mut rest).is_err() {
            return asked;
        }
        header.extend(rest);
        // `GetUnit` comes before `Get`: the first name found is the member, and the longer one contains the shorter.
        let member: &str = [
            "Hello",
            "ResetFailedUnit",
            "StartUnit",
            "StopUnit",
            "GetUnit",
            "Get",
        ]
        .into_iter()
        .find(|name| {
            return header.windows(name.len()).any(|window| {
                return window == name.as_bytes();
            });
        })
        .unwrap_or("Unknown");
        asked.push(member.to_string());
        // The unit a call names, for the calls that name one: the first argument is the unit's name.
        let named: Option<String> = match member {
            "GetUnit" | "StopUnit" | "StartUnit" | "ResetFailedUnit" => {
                unit_named_in(&header[(16 + fields).div_ceil(8) * 8..])
            }
            _ => None,
        };
        if member == "StartUnit" {
            starter();
        }
        // What the manager does with what it is asked: a started unit is held, a stopped one is dropped with the unit that
        //  requires it (the socket's stop takes the service and the service's stop takes no unit of its own), and a unit
        //  the manager does not hold is one `GetUnit` refuses.
        if let Some(name) = &named {
            match member {
                "StartUnit" => {
                    let _held = held.insert(name.clone());
                }
                "StopUnit" => {
                    for counterpart in [
                        name.clone(),
                        name.replace(".socket", ".service"),
                        name.replace(".service", ".socket"),
                    ] {
                        let _dropped = held.remove(&counterpart);
                    }
                }
                _ => {}
            }
        }
        let answer: Vec<u8> = match member {
            // `zbus` reads the unique name that `Hello` returns, so the reply to it carries one.
            "Hello" => unique_name_return(serial),
            "GetUnit"
                if named.as_ref().is_some_and(|name| {
                    return held.contains(name);
                }) =>
            {
                unit_path_return(serial)
            }
            "GetUnit" => no_such_unit(serial),
            // The property the wrapper reads decides the answer: where a unit listens, or the state it is in.
            "Get"
                if header.windows(6).any(|window| {
                    return window == b"Listen";
                }) =>
            {
                no_address_made_return(serial)
            }
            "Get" => inactive_state_return(serial),
            _ => return_for(serial),
        };
        if stream.write_all(&answer).is_err() {
            return asked;
        }
    }
}
