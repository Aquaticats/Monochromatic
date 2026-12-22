//! What:
//!  Scope names,
//!  run identities and the `systemd-run` argument array of one bounded check scope.
//! Why:
//!  Two runs of one check in the same second must ask the manager for different units,
//!  and every argument reaches `systemd-run` whole with environment expansion off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checkScopeName, runTokenOfScopes, scopeArguments } from './native-capped-scope-command.ts';
//! ```

/// Import the check-slice constant shared with the cgroup reader.
///
/// What:
///     `CHECK_SCOPE_SLICE` is `app.slice`.
/// Why:
///     the start argument and the accounting path must name the same slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkScopeSlice } from './native-check-scope-accounting.ts';
/// ```
use crate::scope_accounting_cgroup_path::CHECK_SCOPE_SLICE;
/// Import the JavaScript number text renderer.
///
/// What:
///     `javascript_number_to_string` prints the numeric cap values as JavaScript does.
/// Why:
///     `TasksMax` and `IOWeight` are numbers in the cap record and words in the argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use crate::rented_options_javascript_text::javascript_number_to_string;
/// Import the scope cap record.
///
/// What:
///     `ScopeCaps` supplies the four property values of the scope.
/// Why:
///     the argument builder reads one checked cap record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScopeCaps } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_caps::ScopeCaps;
/// Import atomic counter for the rare random fallback.
///
/// What:
///     `AtomicU64` and `Ordering` give a thread-safe counter.
/// Why:
///     two fallback tokens drawn in one process must never match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let counter = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import input/output reading for `/dev/urandom`.
///
/// What:
///     `Read` provides `read_exact` on the random device file.
/// Why:
///     the run token is drawn from the operating system's random source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use std::io::Read;
/// Import filesystem opening for `/dev/urandom`.
///
/// What:
///     `File::open` opens the random device.
/// Why:
///     Node's `randomUUID` draws 122 random bits from the operating system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomUUID();
/// ```
use std::fs::File;
/// Import the process id and clock for the random fallback.
///
/// What:
///     `process::id` and `SystemTime` seed the fallback when the device cannot be read.
/// Why:
///     the token still differs between runs and between calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.pid; Date.now();
/// ```
use std::process;
/// Import the monotonic epoch clock for the fallback seed.
///
/// What:
///     `SystemTime` and `UNIX_EPOCH` read nanoseconds since the epoch.
/// Why:
///     two fallback calls in one process differ by time and counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Prefix of every scope name a check carries.
///
/// What:
///     `CHECK_SCOPE_NAME_PREFIX` is `gpc-check`.
/// Why:
///     listing `gpc-check-*` units finds what a run left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checkScopeNamePrefix = 'gpc-check';
/// ```
pub const CHECK_SCOPE_NAME_PREFIX: &str = "gpc-check";

/// The program that ends a scope by name.
///
/// What:
///     `SYSTEMCTL_PROGRAM` is `systemctl`.
/// Why:
///     killing the client alone leaves the check running under systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const systemctlProgram = 'systemctl';
/// ```
pub const SYSTEMCTL_PROGRAM: &str = "systemctl";

/// Exit status of a run whose checks did not all pass.
///
/// What:
///     `CHECK_FAILED_EXIT_CODE` is two,
///     kept apart from the refusal status one.
/// Why:
///     a coordinator tells a failing check from a mistyped command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checkFailedExitCode = 2;
/// ```
pub const CHECK_FAILED_EXIT_CODE: i32 = 2;

/// Counter that makes fallback tokens differ within one process.
///
/// What:
///     `FALLBACK_TOKEN_COUNTER` starts at zero and increments per fallback draw.
/// Why:
///     the fallback still has to give two runs different names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let fallbackCounter = 0;
/// ```
static FALLBACK_TOKEN_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Draw sixteen random bytes from `/dev/urandom`,
/// or seed a fallback.
///
/// What:
///     reads exactly sixteen bytes from the device and returns them,
///     or fills the bytes from the clock,
///     process number and counter when the read fails.
/// Why:
///     a run token needs enough entropy that two runs never share a unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomBytes(16);
/// ```
fn random_token_bytes() -> [u8; 16] {
    // What: `[0u8; 16]` is a mutable stack buffer of sixteen zero bytes.
    // Why:  the device fills it in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(16);
    // ```
    let mut bytes: [u8; 16] = [0; 16];
    // What: `File::open(...)` tries the operating system's random device.
    // Why:  Node's `randomUUID` uses the same kind of source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync('/dev/urandom', 'r');
    // ```
    match File::open("/dev/urandom") {
        Ok(mut device) => {
            // What: `device.read_exact(...)` fills the whole buffer or fails.
            // Why:  a short random read is no token.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // readSync(fd, bytes, 0, 16, null);
            // ```
            match device.read_exact(&mut bytes) {
                Ok(()) => {
                    // What: `return bytes` hands the random bytes to the token formatter.
                    // Why:  the token's random bits came from the device.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return bytes;
                    // ```
                    return bytes;
                }
                Err(_error) => {
                    // What: falls through to the fallback on a short or failed read.
                    // Why:  the token must still be produced.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // // fall through
                    // ```
                }
            }
        }
        Err(_error) => {
            // What: falls through to the fallback when the device cannot be opened.
            // Why:  the token must still be produced.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // fall through
            // ```
        }
    }
    // What: `SystemTime::now()...` reads nanoseconds since the epoch, or zero.
    // Why:  the fallback seed differs between runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const time = Date.now();
    // ```
    let time_part: u128 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_nanos(),
        Err(_error) => 0,
    };
    // What: `fetch_add` returns the previous counter value for this fallback draw.
    // Why:  two drawers in one process never share the seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counter = fallbackCounter += 1;
    // ```
    let counter: u64 = FALLBACK_TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed);
    // What: `seed` mixes time, process number and counter into a 128-bit value.
    // Why:  the fallback bytes vary with each of the three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seed = BigInt(time) ^ (BigInt(counter) << 64n) ^ (BigInt(process.pid) << 32n);
    // ```
    let seed: u128 = time_part
        ^ (u128::from(counter) << 64)
        ^ (u128::from(process::id()) << 32);
    // What: `for` fills the buffer byte by byte from shifting copies of the seed.
    // Why:  every byte of the fallback token varies with the seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 16; index += 1) bytes[index] = Number((seed >> BigInt(index * 8)) & 0xffn);
    // ```
    for (index, slot) in bytes.iter_mut().enumerate() {
        // What: `*slot = ...` writes one byte of the mixed seed.
        // Why:  the buffer owns sixteen fallback bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes[index] = ...;
        // ```
        *slot = ((seed >> (index * 8)) & 0xff) as u8;
    }
    // What: `return bytes` hands the fallback bytes to the token formatter.
    // Why:  the token is still a 32-character lower-hex word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return bytes;
}

/// The identity one run gives its scope names,
/// keeping it apart from other runs.
///
/// What:
///     draws a UUID version 4 value and prints its sixteen bytes as 32 lower-hex characters,
///     matching `randomUUID().replaceAll('-', '')`.
/// Why:
///     two runs of one check started in the same second must not ask for one unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runTokenOfScopes(): string { return randomUUID().replaceAll('-', ''); }
/// ```
pub fn run_token_of_scopes() -> String {
    // What: `random_token_bytes()` draws the sixteen random bytes.
    // Why:  UUID version 4 carries 122 random bits in those bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = randomBytes(16);
    // ```
    let mut bytes: [u8; 16] = random_token_bytes();
    // What: clears and sets the version nibble to four.
    // Why:  RFC 4122 version 4 is what Node's `randomUUID` stamps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes[6] = (bytes[6] & 0x0f) | 0x40;
    // ```
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    // What: sets the variant bits to the RFC 4122 form.
    // Why:  the token matches the UUID shape Node produces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes[8] = (bytes[8] & 0x3f) | 0x80;
    // ```
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    // What: `String::new()` starts the owned hex word.
    // Why:  the returned token is owned past this stack frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let token = '';
    // ```
    let mut token: String = String::new();
    // What: `for` formats each byte as two lowercase hex digits.
    // Why:  the token has length 32 and no hyphens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of bytes) token += byte.toString(16).padStart(2, '0');
    // ```
    for byte in bytes {
        // What: `push_str(format!(...).as_str())` appends one two-digit hex byte.
        // Why:  the joined word is the token every scope name carries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // token += byte.toString(16).padStart(2, '0');
        // ```
        token.push_str(format!("{byte:02x}").as_str());
    }
    // What: `return token` hands the 32-character token back.
    // Why:  callers put it in every scope name of one run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return token;
    // ```
    return token;
}

/// The name of one check's scope.
///
/// What:
///     joins the prefix,
///     label,
///     stamp and run token with hyphens and no `.scope` suffix.
/// Why:
///     the unit argument and the stop argument derive from this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkScopeName({ label, stamp, runToken }): string
/// ```
pub fn check_scope_name(
    label: &str,
    stamp: &str,
    run_token: &str,
) -> String {
    // What: `format!` joins the four parts with hyphens.
    // Why:  every scope name holds the label, moment and run identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${checkScopeNamePrefix}-${label}-${stamp}-${runToken}`;
    // ```
    return format!("{CHECK_SCOPE_NAME_PREFIX}-{label}-{stamp}-{run_token}");
}

/// One scope's name,
/// caps,
/// command and arguments.
///
/// What:
///     `ScopeArgumentsInput` borrows each value the argument builder reads;
///     its sibling positional arguments would let a caller swap program and name.
/// Why:
///     the runner and tests build one named input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { name: string; caps: ScopeCaps; program: string; args: readonly string[] };
/// ```
pub struct ScopeArgumentsInput<'a> {
    /// The scope's name without its `.scope` suffix.
    pub name: &'a str,
    /// The four caps the scope carries.
    pub caps: &'a ScopeCaps,
    /// The program to run inside the scope.
    pub program: &'a str,
    /// The program's complete argument array after its name.
    pub args: &'a [String],
}

/// The arguments after `systemd-run` that start one capped scope.
///
/// What:
///     keeps systemd's own line quiet,
///     switches environment expansion off,
///     names the slice and unit,
///     sets all four properties and puts the command after `--`.
/// Why:
///     the manager must read the exact unit name and arguments the runner accounts for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scopeArguments({ name, caps, program, args }): readonly string[]
/// ```
pub fn scope_arguments(input: ScopeArgumentsInput<'_>) -> Vec<String> {
    // What: `javascript_number_to_string` formats the task limit as systemd reads it.
    // Why:  the cap holds a JavaScript number like the TypeScript record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // String(caps.unitTasksMax)
    // ```
    let tasks: String = javascript_number_to_string(input.caps.unit_tasks_max);
    // What: `javascript_number_to_string` formats the disk weight.
    // Why:  the property text keeps JavaScript spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // String(caps.unitIoWeight)
    // ```
    let io_weight: String = javascript_number_to_string(input.caps.unit_io_weight);
    // What: `vec![...]` builds the complete argument array in captured order.
    // Why:  systemd reads options before `--` and the command after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--user', '--scope', ..., '--', program, ...args];
    // ```
    let mut words: Vec<String> = vec![
        String::from("--user"),
        String::from("--scope"),
        String::from("--quiet"),
        String::from("--expand-environment=no"),
        format!("--slice={CHECK_SCOPE_SLICE}"),
        format!("--unit={}", input.name),
        format!("--property=CPUQuota={}", input.caps.unit_cpu_quota),
        format!("--property=MemoryMax={}", input.caps.unit_memory_max),
        format!("--property=TasksMax={tasks}"),
        format!("--property=IOWeight={io_weight}"),
        String::from("--"),
        input.program.to_string(),
    ];
    // What: `for` appends each command argument as its own word.
    // Why:  no shell or manager word splitting changes an argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ...args
    // ```
    for argument in input.args {
        // What: `.push` appends one owned copy after the program.
        // Why:  the returned array owns every word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.push(argument);
        // ```
        words.push(argument.clone());
    }
    // What: `return words` hands the complete array to the caller.
    // Why:  the process start takes the argument list whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words;
    // ```
    return words;
}

/// Sidecar tests for scope names and run tokens.
#[cfg(test)]
#[path = "bounded_check_command_scope_names_tests.rs"]
mod tests;
