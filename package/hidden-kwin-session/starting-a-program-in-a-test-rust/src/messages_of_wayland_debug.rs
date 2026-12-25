//! The lines libwayland writes on standard error when a program runs with `WAYLAND_DEBUG=1`,
//! one per message between the program and its compositor,
//! read back into records.
//!
//! Two layouts exist.
//! libwayland 1.22 (Ubuntu 24.04) writes the time as milliseconds of the wall clock,
//! cut to 32 bits of microseconds,
//! and writes an object as `wl_surface@3`
//! (`wl_closure_print` in `src/connection.c` of libwayland 1.22.0).
//! libwayland 1.26 writes the time of the day in UTC and `wl_surface#3`,
//! with the name of the event queue in braces in front of an event.
//! The tests beside this file hold lines captured from both.

/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The time between a program's start and one of its messages is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of microseconds.
/// ```
use std::time::Duration;
/// A moment on the wall clock.
/// What:
///     `SystemTime` is the computer's date and time,
///     the sibling of `Instant`,
///     a clock that only goes forward and has no date.
/// Why:
///     libwayland stamps its lines with the wall clock,
///     so a start is compared on the same clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()`.
/// ```
use std::time::SystemTime;
/// The beginning of the wall clock's count.
/// What:
///     `UNIX_EPOCH` is midnight UTC on 1 January 1970.
/// Why:
///     A `SystemTime` is turned into a number by asking how long after it the moment is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` already counts from it.
/// ```
use std::time::UNIX_EPOCH;

/// What:
///     How many microseconds libwayland 1.22 counts before its stamp starts again at zero.
///     `u64` is an unsigned 64 bit number,
///     the sibling of `u32`,
///     which cannot hold this one.
///     `1 << 32` shifts a one 32 places,
///     which is two to the power of 32.
/// Why:
///     Its stamp is the microseconds of the wall clock cut to 32 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECOND_STAMP_WRAPS_AFTER = 2 ** 32;
/// ```
const MILLISECOND_STAMP_WRAPS_AFTER: u64 = 1 << 32;
/// How many microseconds a day has,
/// after which the stamp of libwayland 1.26 starts again.
const TIME_OF_DAY_WRAPS_AFTER: u64 = 24 * 60 * 60 * 1_000_000;

/// What:
///     A line's time stamp:
///     a count of microseconds that starts again after `wraps_after`.
///     `#[derive(Clone, Copy, Debug)]` has the compiler write copying and printing;
///     `Copy` means the value is copied where it is passed on.
/// Why:
///     Neither layout says which day it is,
///     so a stamp has a meaning only against a moment known to be close before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Moment = { micros: number; wrapsAfter: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// The count the line shows.
    micros: u64,
    /// The count after which it is zero again.
    wraps_after: u64,
}

/// What:
///     `impl Moment { ... }` adds functions to the record.
/// Why:
///     Reading a stamp against a start belongs to the stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Moment { since(start: Date): number | undefined }
/// ```
impl Moment {
    /// What:
    ///     How long after `start` this stamp is,
    ///     or nothing (`None`) when it is before.
    ///     `&self` lends the record itself,
    ///     as `this`.
    ///     `Option<Duration>` is "a span or nothing".
    /// Why:
    ///     A test wants the time from a program's start to a message.
    ///     A stamp more than half a turn ahead counts as before the start,
    ///     which is right for anything a test can wait for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// since(start: Date): number | undefined
    /// ```
    pub fn since(
        &self,
        start: SystemTime,
    ) -> Option<Duration> {
        // What:     `.duration_since(UNIX_EPOCH)` answers a `Result`; `.ok()?` leaves with nothing when the
        //           clock stands before 1970. `.as_micros()` is the span in microseconds, a 128 bit number.
        //           `%` is the remainder, `u128::from(x)` widens a number and `as u64` narrows the result,
        //           which fits: it is smaller than `wraps_after`.
        // Why:      The start is put on the stamp's own count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startOnTheCount = (start.getTime() * 1000) % this.wrapsAfter;
        // ```
        let start_micros = start.duration_since(UNIX_EPOCH).ok()?.as_micros();
        let start_on_the_count = (start_micros % u128::from(self.wraps_after)) as u64;
        let ahead = (self.micros + self.wraps_after - start_on_the_count) % self.wraps_after;
        // What:     `None` is the "nothing" case of `Option`; `Some(...)` the case with a value.
        //           `Duration::from_micros` makes a span from a count of microseconds.
        // Why:      See the function's own words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ahead > this.wrapsAfter / 2 ? undefined : ahead;
        // ```
        if ahead > self.wraps_after / 2 {
            return None;
        }
        return Some(Duration::from_micros(ahead));
    }
}

/// What:
///     One message of the protocol.
///     `Vec<String>` is an owned list of owned texts.
/// Why:
///     A test follows one window through these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Message = { moment: Moment; sent: boolean; interface: string; object: number; name: string; arguments: string[] };
/// ```
#[derive(Clone, Debug)]
pub struct Message {
    /// When the program wrote the line:
    /// for a sent message when it was queued,
    /// for a received one when the program handled it.
    pub moment: Moment,
    /// Whether the program sent it,
    /// a request;
    /// otherwise it received it,
    /// an event.
    pub sent: bool,
    /// The object's kind,
    /// such as `wl_surface`.
    /// `r#interface` would be the way to name a field `interface`;
    /// this one is spelled out.
    pub kind: String,
    /// The object's number.
    pub object: u32,
    /// The request's or event's name,
    /// such as `commit`.
    pub name: String,
    /// The arguments as written,
    /// a text argument with its quotes.
    pub arguments: Vec<String>,
}

/// What:
///     The number at the end of an argument that names an object,
///     such as `wl_surface#3` or `new id wl_callback@7`.
///     `&str` is text lent to read.
/// Why:
///     Messages point at each other's objects by these numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectNamedBy(argument: string): number | undefined;
/// ```
pub fn object_named_by(argument: &str) -> Option<u32> {
    // What:     `.rfind(['#', '@'])` answers the place of the last of either character, or nothing, which `?`
    //           leaves the function with. `&argument[at + 1..]` is the text from the next byte to the end.
    // Why:      The number stands behind the last mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = Math.max(argument.lastIndexOf('#'), argument.lastIndexOf('@')); return Number(argument.slice(at + 1));
    // ```
    let at = argument.rfind(['#', '@'])?;
    return argument[at + 1..].parse::<u32>().ok();
}

/// What:
///     The time stamp of a line,
///     in either layout,
///     from the text between the square brackets.
/// Why:
///     The two layouts count differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function momentOf(stamp: string): Moment | undefined;
/// ```
fn moment_of(stamp: &str) -> Option<Moment> {
    // What:     `.split_once('.')` cuts at the first full stop into the text before and after, or answers
    //           nothing. `let (a, b) = ...` takes the two apart.
    // Why:      Both layouts end in a fraction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [whole, fraction] = stamp.split('.');
    // ```
    let (whole, fraction) = stamp.trim().split_once('.')?;
    let fraction_value = fraction.parse::<u64>().ok()?;
    // What:     `.contains(':')` asks whether there is a colon.
    // Why:      Only the layout of the day's time has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!whole.includes(':')) return { micros: Number(whole) * 1000 + fraction, wrapsAfter: 2 ** 32 };
    // ```
    if !whole.contains(':') {
        let milliseconds = whole.parse::<u64>().ok()?;
        return Some(Moment {
            micros: milliseconds * 1_000 + fraction_value,
            wraps_after: MILLISECOND_STAMP_WRAPS_AFTER,
        });
    }
    // What:     `for part in whole.split(':')` walks the hours, minutes and seconds; each step multiplies what
    //           is there by sixty and adds the next. `?` leaves with nothing when a part is not a number.
    // Why:      That is the number of seconds since midnight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = whole.split(':').reduce((total, part) => total * 60 + Number(part), 0);
    // ```
    let mut seconds: u64 = 0;
    for part in whole.split(':') {
        seconds = seconds * 60 + part.parse::<u64>().ok()?;
    }
    return Some(Moment {
        micros: seconds * 1_000_000 + fraction_value,
        wraps_after: TIME_OF_DAY_WRAPS_AFTER,
    });
}

/// What:
///     The arguments of a message,
///     cut at the commas that stand outside quotes.
/// Why:
///     A text argument,
///     a window's title above all,
///     may hold a comma.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function argumentsOf(list: string): string[];
/// ```
fn arguments_of(list: &str) -> Vec<String> {
    // What:     `Vec::new()` and `String::new()` are an empty list and an empty text, both changed by the loop.
    //           `for one in list.chars()` walks the characters, not the bytes.
    // Why:      One pass, with a note of whether a quote is open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of list) { ... }
    // ```
    let mut found = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for one in list.chars() {
        if one == '"' {
            quoted = !quoted;
        }
        if one == ',' && !quoted {
            // What:     `.trim().to_owned()` cuts the spaces around and copies the text; `.push` appends it.
            //           `.clear()` empties the text for the next argument.
            // Why:      A comma outside quotes ends an argument.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push(current.trim()); current = '';
            // ```
            found.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(one);
        }
    }
    if !current.trim().is_empty() {
        found.push(current.trim().to_owned());
    }
    return found;
}

/// What:
///     The message one line says,
///     or nothing for a line that is no message.
/// Why:
///     The program's own lines and other libraries' lines stand between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageOf(line: string): Message | undefined;
/// ```
pub fn message_of(line: &str) -> Option<Message> {
    // What:     `.strip_prefix('[')` answers the text after the bracket, or nothing. `.split_once(']')` cuts
    //           after the stamp. Each `?` leaves with nothing for a line of another shape.
    // Why:      Every message line starts with its stamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!line.startsWith('[')) return undefined; const [stamp, rest] = line.slice(1).split(']');
    // ```
    let (stamp, after_the_stamp) = line.strip_prefix('[')?.split_once(']')?;
    let moment = moment_of(stamp)?;
    let mut rest = after_the_stamp.trim_start();
    // What:     `if let Some(x) = value` runs the block when there is a value. The queue's name stands in braces.
    // Why:      Newer libwayland names the queue in front of an event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rest.startsWith('{')) rest = rest.slice(rest.indexOf('}') + 1).trimStart();
    // ```
    if let Some(queued) = rest.strip_prefix('{') {
        rest = queued.split_once('}')?.1.trim_start();
    }
    if let Some(dropped) = rest.strip_prefix("discarded ") {
        rest = dropped.trim_start();
    }
    let sent = rest.starts_with("->");
    if sent {
        rest = rest[2..].trim_start();
    }
    // What:     The rest is `kind#number.name(arguments)`. `.find(['#', '@'])` is where the number starts.
    // Why:      The four parts are what a reader of the messages asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = /^(\w+)[#@](\d+)\.(\w+)\((.*)\)$/.exec(rest);
    // ```
    let mark = rest.find(['#', '@'])?;
    let kind = &rest[..mark];
    let (number, call) = rest[mark + 1..].split_once('.')?;
    let (name, list) = call.split_once('(')?;
    let inside = list.trim_end().strip_suffix(')')?;
    // What:     `Some(Message { ... })` is "here is one"; `.to_owned()` copies lent text into owned text.
    // Why:      The record outlives the line it was read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { moment, sent, kind, object: Number(number), name, arguments: argumentsOf(inside) };
    // ```
    return Some(Message {
        moment,
        sent,
        kind: kind.to_owned(),
        object: number.parse::<u32>().ok()?,
        name: name.to_owned(),
        arguments: arguments_of(inside),
    });
}

/// The tests of the reading of lines,
/// in the file beside this one.
#[cfg(test)]
#[path = "messages_of_wayland_debug_tests.rs"]
mod messages_of_wayland_debug_tests;
