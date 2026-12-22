//! What:
//!  The words one guest's reboot and boot-id read are asked with,
//!  the kernel boot-id shape and the refusal when a guest answered on the boot
//!  before it.
//! Why:
//!  The TypeScript module `mvm-guest-reboot-request.ts` keeps those answers
//!  apart from the step that sends the request.
//!  The pure port lets a control
//!  read every word and boot id without a machine or a backend named at
//!  module load.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rebootRequestLine({ name, backend }): string;
//! export function bootIdIn({ answer }: { answer: string }): string;
//! ```

/// Import the guest command line builder for the reboot and boot-id lines.
/// What:
///     `guest_command_line` joins the hostname check,
/// root words,
/// timeout and quoted script (sibling functions build detached scripts and read
///     status lines).
/// Why:
///     Both reboot and boot-id commands are ordinary guest command lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// ```
use crate::guest_options_command_line::guest_command_line;

/// Import the backend record that decides hostname and root words.
/// What:
///     `GuestBackend` carries the backend's hostname rule and root words
///     (sibling modules resolve and tabulate backends).
/// Why:
///     A rented guest's reboot asks for root through the backend's own
///     words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use crate::guest_options_backend::GuestBackend;

/// Import the one guest driver refusal type.
/// What:
///     `GuestDriverError` owns the message and stable class name (sibling
///     module wraps non-error caught values).
/// Why:
///     An answer with no boot id and a same-boot answer both refuse with
///     that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use crate::guest_options_error::GuestDriverError;

/// What:
///  The kernel file that names the boot the guest answering a command is in,
///  which changes every time a machine starts.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation for one constant).
/// Why:
///  The boot-id read line and its script name this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const bootIdPath = '/proc/sys/kernel/random/boot_id';
/// ```
pub const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// What:
///  How many characters of a boot id a printed line or a refusal carries:
///  its first eight,
///  which tell two boots apart without writing the whole
///  value into a repository log.
///  `usize` is the take count and slicing width (sibling `u8` would need a
///  cast before `chars().take(...)`).
/// Why:
///  A whole boot id names the machine it came from,
///  so no refusal prints one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const shownBootIdCharacters = 8;
/// ```
pub const SHOWN_BOOT_ID_CHARACTERS: usize = 8;

/// What:
///  Milliseconds the host gives the guest to answer with its boot id,
///  which is one read of one kernel file.
///  `i64` matches the command-line timeout arithmetic (sibling `u32` would
///  need a cast before calling `guest_command_line`).
/// Why:
///  One boot-id read gets a shorter bound than a reboot request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdReadMilliseconds = 60_000;
/// ```
const BOOT_ID_READ_MILLISECONDS: i64 = 60_000;

/// What:
///  Milliseconds the host gives the reboot request,
///  which the guest answers
///  as soon as its manager has taken the job.
///  `i64` matches the command-line timeout arithmetic.
/// Why:
///  A reboot request may wait briefly for the manager to accept the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rebootRequestMilliseconds = 120_000;
/// ```
const REBOOT_REQUEST_MILLISECONDS: i64 = 120_000;

/// What:
///  The command a guest runs to reboot its own machine,
///  which needs its
///  manager's authorization on a machine whose commands run as the image's
///  own account.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation for one constant).
/// Why:
///  The reboot line quotes this script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rebootScript = 'systemctl reboot';
/// ```
const REBOOT_SCRIPT: &str = "systemctl reboot";

/// What:
///  The command a guest runs to print the boot it is in.
///  `&'static str` is baked into the executable and names the kernel file.
/// Why:
///  The boot-id read line quotes `cat` plus the kernel file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdScript = `cat ${bootIdPath}`;
/// ```
const BOOT_ID_SCRIPT: &str = "cat /proc/sys/kernel/random/boot_id";

/// What:
///  The characters a boot id's groups are written with,
///  the lowercase half
///  of hexadecimal and nothing else.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation).
/// Why:
///  The shape check accepts only lowercase hexadecimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdDigits = '0123456789abcdef';
/// ```
const BOOT_ID_DIGITS: &str = "0123456789abcdef";

/// What:
///  The character between two groups of a boot id.
///  `char` is one Unicode scalar value (sibling `&str` would require a string
///  comparison).
/// Why:
///  Four separators split the kernel's five groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdSeparator = '-';
/// ```
const BOOT_ID_SEPARATOR: char = '-';

/// What:
///  The shape of a whole boot id:
///  one mask character per place,
///  with `h` where a lowercase hexadecimal digit stands and `-` at the four
///  separators.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation for one constant).
/// Why:
///  An index scan over this mask reads the shape with no backtracking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdMask = 'hhhhhhhh-hhhh-hhhh-hhhh-hhhhhhhhhhhh';
/// ```
const BOOT_ID_MASK: &str = "hhhhhhhh-hhhh-hhhh-hhhh-hhhhhhhhhhhh";

/// What:
///  The one word `mvm exec` is handed that asks the guest at `name` to
///  reboot its machine.
///  `name` and `backend` are borrowed for this build pass (sibling owned
///  values would copy the backend);
///  the result is an owned command String.
/// Why:
///  The guest's name is checked first and root is asked for with the
///  backend's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rebootRequestLine({ name, backend }: { name: string; backend: GuestBackend }): string {
///   return guestCommandLine({ name, timeoutMilliseconds: rebootRequestMilliseconds, script: rebootScript, backend });
/// }
/// ```
pub fn reboot_request_line(name: &str, backend: &GuestBackend) -> String {
    // What: `guest_command_line` builds the hostname check and root request
    // around `systemctl reboot`.
    // Why: A rented guest's manager accepts the request instead of refusing
    // it for the account's authorization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestCommandLine({ name, timeoutMilliseconds: 120_000, script: 'systemctl reboot', backend });
    // ```
    return guest_command_line(name, REBOOT_REQUEST_MILLISECONDS, REBOOT_SCRIPT, backend);
}

/// What:
///  The one word `mvm exec` is handed that prints the boot the guest at
///  `name` is in.
///  `name` and `backend` are borrowed and the result is an owned command
///  String.
/// Why:
///  The boot id decides whether the machine really rebooted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootIdReadLine({ name, backend }: { name: string; backend: GuestBackend }): string {
///   return guestCommandLine({ name, timeoutMilliseconds: bootIdReadMilliseconds, script: keepBootIdScript, backend });
/// }
/// ```
pub fn boot_id_read_line(name: &str, backend: &GuestBackend) -> String {
    // What: `guest_command_line` builds the hostname check and root request
    // around `cat <BOOT_ID_PATH>`.
    // Why: The answer is the guest's current boot id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestCommandLine({ name, timeoutMilliseconds: 60_000, script: 'cat /proc/sys/kernel/random/boot_id', backend });
    // ```
    return guest_command_line(name, BOOT_ID_READ_MILLISECONDS, BOOT_ID_SCRIPT, backend);
}

/// What:
///  Whether one line of a guest's answer is a whole boot id and nothing else.
///  `line` is borrowed for this index scan (sibling `String` would copy the
///  line) and the answer is a plain `bool`.
/// Why:
///  An answer's line is accepted as a boot id only when its length,
///  four separators and lowercase hexadecimal digits match the kernel's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasTheBootIdsShape({ line }: { line: string }): boolean { ... }
/// ```
fn has_the_boot_ids_shape(line: &str) -> bool {
    // What: `line.chars()` reads the line's Unicode scalar values.
    // Why: The shape is fixed-width characters, not bytes; a non-ASCII
    // character must not count as one byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // line.length and line.charAt work per UTF-16 unit.
    // ```
    let characters: Vec<char> = line.chars().collect();
    // What: `.len()` is the character count and `BOOT_ID_MASK.len()` is the
    // mask's ASCII length in bytes, equal to its character count.
    // Why: A line of another length cannot be a whole boot id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.length !== bootIdMask.length) return false;
    // ```
    if characters.len() != BOOT_ID_MASK.len() {
        // What: `false` is the wrong-length answer.
        // Why: No shorter or longer text fits the kernel shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: `.chars().enumerate()` walks each character of the mask with its
    // index; `zip` pairs mask and line characters.
    // Why: Each place in the mask tells whether a separator or digit is
    // required.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let place = 0; place < bootIdMask.length; place += 1) { ... }
    // ```
    for (place, mask_character) in BOOT_ID_MASK.chars().enumerate() {
        // What: `characters.get(place)` borrows the optional line character
        // at this place.
        // Why: The line was already measured to the same length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = line.charAt(place);
        // ```
        let line_character: Option<&char> = characters.get(place);
        // What: `let Some(character) = line_character` binds the character.
        // Why: The already verified length guarantees a character here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = line.charAt(place);
        // ```
        let Some(character) = line_character else {
            // What: `false` answers a missing character defensively.
            // Why: A short line cannot have a boot id's shape.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        };
        // What: `if mask_character == BOOT_ID_SEPARATOR` checks for a
        // separator place.
        // Why: Separator places must hold `-` and digit places a hex digit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bootIdMask.charAt(place) === bootIdSeparator) { ... }
        // ```
        if mask_character == BOOT_ID_SEPARATOR {
            // What: `*character != BOOT_ID_SEPARATOR` compares the line
            // character with the separator.
            // Why: A separator place must hold `-`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (character !== '-') return false;
            // ```
            if *character != BOOT_ID_SEPARATOR {
                // What: `false` answers a misplaced character.
                // Why: The kernel writes `-` exactly at group boundaries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false;
                // ```
                return false;
            }
            // What: `continue` skips the digit check for this separator.
            // Why: A separator is not a hex digit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What: `BOOT_ID_DIGITS.contains(*character)` tests lowercase hex.
        // Why: Uppercase and non-hex characters means the line is no boot id.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!bootIdDigits.includes(character)) return false;
        // ```
        if !BOOT_ID_DIGITS.contains(*character) {
            // What: `false` answers a non-hex digit place.
            // Why: The kernel writes only lowercase hexadecimal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
    }
    // What: `true` answers a line of the kernel's shape.
    // Why: Every mask place matched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///  The JSON-quoted form of a text the way `JSON.stringify(string)` writes
///  it;
///  `text` is borrowed and the result is an owned quoted `String`.
/// Why:
///  A boot-id refusal names what it read with quotes,
///  escapes and newlines
///  as a person can copy it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(answer);
/// ```
fn json_quoted_text(text: &str) -> String {
    // What: `serde_json::to_string(text)` returns the JSON string encoding
    // or a serialization error; match copies the encoded text or a fallback.
    // Why: A string serialization carries the exact quotes and escapes the
    // refusal needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = JSON.stringify(text);
    // ```
    return match serde_json::to_string(text) {
        // What: `Ok(quoted)` binds the successful JSON string text.
        // Why: The refusal includes that quoted text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return quoted;
        // ```
        Ok(quoted) => quoted,
        // What: `Err(_)` is an unreachable serialization failure for a
        // borrowed string, discarded with `_`.
        // Why: The function still returns a safe quoted value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '""';
        // ```
        Err(_) => String::from("\"\""),
    };
}

/// What:
///  The boot id one answer holds,
///  which is the first line of it the
///  kernel's own shape fits.
///  `answer` borrows everything the command printed (sibling `String` would
///  copy the guest answer);
///  the result is an owned boot-id `String` or a
///  `GuestDriverError` refusal naming the answer.
/// Why:
///  Two boot-id answers are compared by their whole kernel-shaped line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootIdIn({ answer }: { answer: string }): string {
///   const found = answer.split('\n').map((line) => line.trim()).find((line) => hasTheBootIdsShape({ line }));
///   if (found === undefined) throw new GuestDriverError(`the guest's answer holds no boot id: ${JSON.stringify(answer)}`);
///   return found;
/// }
/// ```
pub fn boot_id_in(answer: &str) -> Result<String, GuestDriverError> {
    // What: `answer.split('\n')` walks each line of the guest's answer.
    // Why: Backend output may precede the boot id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of answer.split('\n')) { ... }
    // ```
    for line in answer.split('\n') {
        // What: `line.trim()` borrows the line without surrounding
        // whitespace.
        // Why: The kernel's boot id may be indented in the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = line.trim();
        // What: `if has_the_boot_ids_shape(trimmed)` tests the line's shape.
        // Why: Only a whole boot id is accepted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!hasTheBootIdsShape({ line: trimmed })) continue;
        // ```
        if has_the_boot_ids_shape(trimmed) {
            // What: `trimmed.to_owned()` copies the boot id into an owned
            // String.
            // Why: The caller compares boot ids after the answer is gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return trimmed;
            // ```
            return Ok(trimmed.to_owned());
        }
    }
    // What: `json_quoted_text(answer)` quotes the whole answer for the
    // refusal.
    // Why: A person reads what the guest actually printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = JSON.stringify(answer);
    // ```
    let quoted: String = json_quoted_text(answer);
    // What: `format!` builds the refusal sentence with the quoted answer.
    // Why: The refusal names what it read and the missing boot id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `the guest's answer holds no boot id: ${quoted}`;
    // ```
    let message: String = format!("the guest's answer holds no boot id: {quoted}");
    // What: `GuestDriverError::new(message)` returns the named refusal.
    // Why: The caller receives a sentence a person can act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new GuestDriverError(message);
    // ```
    return Err(GuestDriverError::new(message));
}

/// What:
///  The whole of a boot id a line or a refusal carries:
///  its first eight
///  characters.
///  `boot_id` is borrowed and the result is an owned `String` because the
///  shown prefix outlives the input.
/// Why:
///  A whole boot id names the machine it came from,
///  so logs carry only
///  enough characters to tell two boots apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownBootId({ bootId }: { bootId: string }): string {
///   return bootId.slice(0, shownBootIdCharacters);
/// }
/// ```
pub fn shown_boot_id(boot_id: &str) -> String {
    // What: `.chars().take(SHOWN_BOOT_ID_CHARACTERS).collect()` copies up to
    // eight characters into an owned String.
    // Why: The refusal names the first eight characters and never the whole
    // boot id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bootId.slice(0, 8);
    // ```
    return boot_id.chars().take(SHOWN_BOOT_ID_CHARACTERS).collect();
}

/// What:
///  Whether the guest that answered again is in a different boot than the
///  one the request was sent in.
///  Both boot ids are borrowed and the answer is a plain `bool`.
/// Why:
///  The comparison decides whether the machine really rebooted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootIdChanged({ before, after }: { before: string; after: string }): boolean {
///   return before !== after;
/// }
/// ```
pub fn boot_id_changed(before: &str, after: &str) -> bool {
    // What: `before != after` compares the two borrowed boot id texts.
    // Why: A changed boot id means the machine rebooted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return before !== after;
    // ```
    return before != after;
}

/// What:
///  The refusal a guest that answers again on the same boot is read as,
///  naming both boots by their first eight characters.
///  `name`,
///  `before` and `after` are borrowed for this message build
///  (sibling owned values would copy the boot ids);
///  the returned `GuestDriverError` owns the sentence.
/// Why:
///  A same-boot answer must end the step instead of letting every later
///  reading use the boot before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameBootRefusal({ name, before, after }): GuestDriverError {
///   return new GuestDriverError(`guest '${name}' answered on boot ${shownBootId({ bootId: after })} after the reboot was asked for in boot ${shownBootId({ bootId: before })}, so the machine did not reboot: every reading after it would read the boot before it`);
/// }
/// ```
pub fn same_boot_refusal(name: &str, before: &str, after: &str) -> GuestDriverError {
    // What: `shown_boot_id(after)` returns the first eight characters of the
    // boot the guest answered in.
    // Why: The refusal names the answer's boot without printing all of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterShown = shownBootId({ bootId: after });
    // ```
    let after_shown: String = shown_boot_id(after);
    // What: `shown_boot_id(before)` returns the first eight characters of the
    // boot the request was sent in.
    // Why: The refusal names both boots as a log prints them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeShown = shownBootId({ bootId: before });
    // ```
    let before_shown: String = shown_boot_id(before);
    // What: `format!` builds the refusal sentence with the guest name and
    // both shown boots.
    // Why: The sentence says the machine did not reboot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `guest '${name}' answered on boot ${afterShown} after the reboot was asked for in boot ${beforeShown}, so the machine did not reboot: every reading after it would read the boot before it`;
    // ```
    let message: String = format!(
        "guest '{name}' answered on boot {after_shown} after the reboot was asked for in boot {before_shown}, so the machine did not reboot: every reading after it would read the boot before it"
    );
    // What: `GuestDriverError::new(message)` returns the named refusal.
    // Why: The step ends with a refusal a person can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new GuestDriverError(message);
    // ```
    return GuestDriverError::new(message);
}
