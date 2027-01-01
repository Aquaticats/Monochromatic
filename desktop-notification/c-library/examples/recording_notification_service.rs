//! What:
//!     A private bus with a notification service that records each call,
//!     for the tests of a program in another language.
//!     It prints the address of the bus,
//!     then one JSON list for each line it reads:
//!     of the ids it was asked to take away for the line `closed`,
//!     and of the recorded calls for any other.
//!     It ends when its standard input ends.
//!     `--no-service` leaves the bus without a service,
//!     `--plasma` makes the service say it is Plasma,
//!     `--delay-milliseconds <number>` makes the service answer late,
//!     `--refuse-first <number>` makes it refuse that many calls.
//! Why:
//!     A test reads what was posted,
//!     and nothing reaches the person's screen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.log(bus.address);
//! for await (const line of lines(process.stdin)) console.log(JSON.stringify(line === 'closed' ? closed : calls));
//! ```

/// What:
///     `Behavior` says how the service misbehaves,
///     `Call` is one recorded call,
///     `Closed` is the list of the ids it was asked to take away,
///     and `PrivateBus` a `dbus-daemon` of its own.
/// Why:
///     This program only puts them behind standard input and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Behavior, type Call, type Closed, PrivateBus } from 'monochromatic-desktop-notification';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_desktop_notification::linux::recording_server::{
    Behavior,
    Call,
    Closed,
    PrivateBus,
};
/// What:
///     `Value` is any JSON value,
///     and `Map` the fields of a JSON object.
///     The library's `json!` form is not used,
///     because it expands to a call this repository's lints refuse.
/// Why:
///     The calls are printed in a form the test reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.stringify`.
/// ```
#[cfg(target_os = "linux")]
use serde_json::{
    Map,
    Value,
};
/// What:
///     `BufRead` gives a reader its `lines`.
/// Why:
///     Each line read asks for the calls so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
#[cfg(target_os = "linux")]
use std::io::BufRead;
/// What:
///     `PathBuf` is an owned path.
/// Why:
///     A stand-in for Plasma is given one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
#[cfg(target_os = "linux")]
use std::path::PathBuf;
/// What:
///     A length of time.
/// Why:
///     The delay of an answer is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
#[cfg(target_os = "linux")]
use std::time::Duration;

/// What:
///     One recorded call as a JSON object with the names TypeScript uses.
///     `&Call` borrows the call.
/// Why:
///     The crate's `Call` cannot be written as JSON by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callAsJson = (call: Call) => ({ ...call });
/// ```
#[cfg(target_os = "linux")]
fn call_as_json(call: &Call) -> Value {
    // What:     `vec![(name, value), ..]` is a growable list of pairs, and `Value::from` wraps a field as JSON.
    //           `.clone()` copies an owned value, because the call is only borrowed.
    // Why:      A JSON object is made of exactly such pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = [['appName', call.appName], ['summary', call.summary]];
    // ```
    let mut fields: Vec<(&str, Value)> = vec![
        ("appName", Value::from(call.app_name.clone())),
        ("replacesId", Value::from(call.replaces_id)),
        ("appIcon", Value::from(call.app_icon.clone())),
        ("summary", Value::from(call.summary.clone())),
        ("body", Value::from(call.body.clone())),
        ("actions", Value::from(call.actions.clone())),
        ("hintNames", Value::from(call.hint_names.clone())),
        ("urgency", Value::from(call.urgency)),
        ("expireTimeout", Value::from(call.expire_timeout)),
    ];
    // `if let Some(channel)` adds the field only for a call that has one, as an optional field of TypeScript.
    if let Some(channel) = &call.channel {
        fields.push(("channel", Value::from(channel.clone())));
    }
    // What:     `.into_iter().map(..).collect()` turns each pair into an owned one and gathers a `Map`.
    //           `|(name, value)|` is a function that takes one pair apart.
    // Why:      The object wants owned names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(fields);
    // ```
    let object: Map<String, Value> = fields
        .into_iter()
        .map(|(name, value)| return (name.to_string(), value))
        .collect();
    return Value::Object(object);
}

/// The whole program,
/// on Linux.
#[cfg(target_os = "linux")]
fn main() {
    // `Behavior::default()` answers at once and refuses nothing; `mut` allows changing it.
    let mut behavior: Behavior = Behavior::default();
    let mut serves: bool = true;
    let mut plasma: bool = false;
    // What:     `std::env::args()` walks the words the program was started with, and
    //           `.skip(1)` passes over the program's own name.
    // Why:      A test chooses how the service behaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2)[Symbol.iterator]();
    // ```
    let mut words = std::env::args().skip(1);
    // `while let Some(word)` runs as long as there is a next word.
    while let Some(word) = words.next() {
        if word == "--no-service" {
            serves = false;
            continue;
        }
        if word == "--plasma" {
            plasma = true;
            continue;
        }
        // What:     `.and_then(..)` reads the next word as a number, and `.parse::<u64>().ok()`
        //           gives nothing for a word that is none. `.expect(..)` ends the program then.
        // Why:      Both other choices take a whole number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = Number(words.next().value);
        // ```
        let number: u64 = words
            .next()
            .and_then(|next| return next.parse::<u64>().ok())
            .expect("a whole number after the option");
        if word == "--delay-milliseconds" {
            behavior.delay = Duration::from_millis(number);
        } else if word == "--refuse-first" {
            // `usize::try_from` turns the number into the size type the field has.
            behavior.refuse_first = usize::try_from(number).expect("a count that fits");
        } else {
            // `{word}` is filled into the text.
            panic!("unknown option: {word}");
        }
    }
    let bus: PrivateBus = PrivateBus::start();
    // What:     `then(..)` calls the closure only when the flag is true, giving `Some` with its result
    //           or `None`. `if`/`else` here is a value: the connection and the calls of the chosen
    //           service. `PathBuf::new()` is an empty path, which names no file.
    // Why:      The connection has to stay alive for the service to answer.
    //           A stand-in for Plasma can watch a file, which these tests do not use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = serves ? (plasma ? serveAsPlasma(bus) : serve(bus, behavior)) : undefined;
    // ```
    let service = serves.then(|| {
        if plasma {
            let (connection, calls, _arrivals) = bus.serve_as_plasma(PathBuf::new());
            // `Closed::default()` is an empty list: this stand-in does not say what it was asked to take away.
            return (connection, calls, Closed::default());
        }
        return bus.serve_recording_closes(behavior, &["actions"]);
    });
    // `println!` writes a line; the test connects to this address.
    println!("{}", bus.address);
    // `std::io::stdin().lock().lines()` gives each line as it arrives, until the input ends.
    for line in std::io::stdin().lock().lines() {
        let asked: String = line.expect("a readable line");
        // What:     `match &service` looks at whether there is one without taking it.
        //           `.iter().map(..).collect()` turns each recorded call into JSON and gathers the list.
        // Why:      The test reads what arrived up to now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recorded = service === undefined ? [] : service.calls.map(callAsJson);
        // ```
        let recorded: Vec<Value> = match &service {
            // `if` after a pattern narrows it: a service there is, asked for the ids it was told to take away.
            // `Value::from(*id)` makes a JSON number of the borrowed id.
            Some((_, _, closed)) if asked == "closed" => closed
                .lock()
                .expect("the closed ids lock")
                .iter()
                .map(|id| return Value::from(*id))
                .collect(),
            // `.lock()` waits for the service's thread to let go of the list.
            Some((_, calls, _)) => calls
                .lock()
                .expect("the recorded calls lock")
                .iter()
                .map(call_as_json)
                .collect(),
            // `Vec::new()` is an empty list.
            None => Vec::new(),
        };
        println!("{}", Value::Array(recorded));
    }
}

/// The private bus is Linux only.
#[cfg(not(target_os = "linux"))]
fn main() {
    panic!("the recording notification service runs on Linux only");
}
