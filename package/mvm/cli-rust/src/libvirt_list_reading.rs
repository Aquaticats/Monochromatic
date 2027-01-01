//! What:
//!     Reads one successful `virsh list --all` answer into the machines mvm owns,
//!     and reads each machine's recorded size out of its `meta.json`.
//! Why:
//!     libvirt's table names every machine on the host and only the `mvm-` rows belong to mvm,
//!     while the size numbers come from the record mvm wrote for that machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list.ts: parseVirshRow and list
//! // package/mvm/cli/src/vm-sizes.ts: readVmSizes
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends,
///     including U+FEFF and excluding U+0085.
///     Its sibling `str::trim` follows Unicode White_Space and differs at those two code points.
/// Why:
///     Today's listing trims virsh's output and each state the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = output.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type that parses `meta.json`.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which would refuse every unknown shape with its own error.
/// Why:
///     Today's metadata reader checks each field by hand and a failure only removes the size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the environment reader for this user's home folder.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Today's machine records live under the home folder's `.local/share/mvm/vms`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: os.homedir().
/// ```
use std::env;

/// Import the filesystem reader for one machine's metadata file.
/// What:
///     `std::fs::read_to_string` reads a whole file as UTF-8 text.
///     Its sibling `read` returns raw bytes.
/// Why:
///     A machine's recorded sizes come from its `meta.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.promises.readFile(path, 'utf8').
/// ```
use std::fs;

/// Import the path type that joins the record folder parts.
/// What:
///     `Path` is a borrowed filesystem path.
///     Its sibling `PathBuf` owns a path that can be changed.
/// Why:
///     Each machine's metadata path is built from the home folder and its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.join.
/// ```
use std::path::Path;

/// Import one virsh answer.
/// What:
///     `ProgramAnswer` holds virsh's exit status,
/// streams and deadline flag.
///     Its sibling is the parsed machine list this module builds.
/// Why:
///     The reader parses the successful output and names no error of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VirshAnswer } from './virsh.ts';
/// ```
use crate::running_a_program_with_a_deadline::ProgramAnswer;

/// Import one displayed machine.
/// What:
///     `Machine` holds the full name,
/// state and optional sizes the shared row printer reads.
///     Its sibling is today's `VmInfo`,
///which libvirt fills with name,
/// state and the recorded sizes.
/// Why:
///     libvirt rows print through the same prefix and column logic as every listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VmInfo } from './list.ts';
/// ```
use crate::beam_list_reading::Machine;

/// Prefix mvm gives every machine name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
use crate::beam_list_reading::VM_PREFIX;

/// Whether a character is the ASCII whitespace `splitOnWhitespace` splits on.
/// What:
///     `fn is_whitespace_character` accepts space,
/// tab,
/// newline,
/// carriage return,
/// form feed and vertical tab.
///     Its sibling is Unicode whitespace,
///which JavaScript's regex `\s` and `str::split_whitespace` also match.
/// Why:
///     Today's `splitOnWhitespace` splits only on these six ASCII characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWhitespaceChar = (c) => c === ' ' || c === '\t' || c === '\n' || c === '\r' || c === '\f' || c === '\v';
/// ```
fn is_whitespace_character(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t' | '\n' | '\r' | '\u{000c}' | '\u{000b}'
    );
}

/// Split a virsh row on runs of ASCII whitespace.
/// What:
///     `fn split_on_whitespace` collects the non-empty runs of characters between the six ASCII whitespace characters.
///     Its sibling is today's `splitOnWhitespace`.
/// Why:
///     The row's id,
/// name and state words come from this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const splitOnWhitespace = (s) => s.split(/[ \t\n\r\f\v]+/).filter((token) => token !== '');
/// ```
fn split_on_whitespace(text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current: String = String::new();
    for character in text.chars() {
        if is_whitespace_character(character) {
            if !current.is_empty() {
                tokens.push(current);
                current = String::new();
            }
        } else {
            current.push(character);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    return tokens;
}

/// Whether a token is a non-empty string of ASCII digits.
/// What:
///     `fn is_digit_string` checks each character is between `0` and `9`.
///     Its sibling is a token that is the literal `-` for a machine with no id.
/// Why:
///     virsh prints a machine's id as digits or a dash in the first column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigitString = (s) => s.length > 0 && [...s].every((c) => c >= '0' && c <= '9');
/// ```
fn is_digit_string(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Parse one line of `virsh list --all` into its name and state.
/// What:
///     `fn parse_virsh_row` answers the second token as name and the remaining tokens joined by single spaces as state,
///     or nothing for header,
/// separator and other non-data rows.
///     Its sibling is today's `parseVirshRow`.
/// Why:
///     The table has header and separator lines that must not become machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseVirshRow(line) { const tokens = splitOnWhitespace(line); if (tokens.length < 3) return undefined; const [id, name, ...state] = tokens; if (id !== '-' && !isDigitString(id)) return undefined; return { name, state: state.join(' ') }; }
/// ```
fn parse_virsh_row(line: &str) -> Option<(String, String)> {
    let tokens: Vec<String> = split_on_whitespace(line);
    if tokens.len() < 3 {
        return None;
    }
    let id: &String = &tokens[0];
    if id != "-" && !is_digit_string(id.as_str()) {
        return None;
    }
    let name: String = tokens[1].clone();
    let state: String = tokens[2..].join(" ");
    return Some((name, state));
}

/// Read one optional whole positive number from a metadata object.
/// What:
///     `fn optional_whole_number` answers nothing when the field is absent,
/// the positive whole number when it is one,
/// and an error for any other present value.
///     Its sibling is today's `optionalWholeNumber` in `meta-record.ts`.
/// Why:
///     A record written before mvm recorded sizes has no field,
/// while a present non-number is a broken record that reports no size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalWholeNumber(object, field) { if (!(field in object)) return undefined; const value = object[field]; if (typeof value !== 'number' || !Number.isInteger(value) || value < 1) throw new Error(); return value; }
/// ```
fn optional_whole_number(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Result<Option<f64>, ()> {
    let Some(value) = object.get(field) else {
        return Ok(None);
    };
    let Some(number) = value.as_f64() else {
        return Err(());
    };
    if !number.is_finite() || number.fract() != 0.0 || number < 1.0 {
        return Err(());
    }
    return Ok(Some(number));
}

/// Whether a parsed `meta.json` is a usable metadata record.
/// What:
///     `fn is_valid_vm_meta` checks the five required non-empty text fields,
/// the OS family's three words,
/// and the optional screen and file-transfer words.
///     Its sibling is today's `vmMetaRecord` in `meta-record.ts`.
/// Why:
///     Today's size reader discards the size of a record that fails any metadata check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isValidVmMeta(object) { ... }
/// ```
fn is_valid_vm_meta(object: &serde_json::Map<String, Value>) -> bool {
    for field in ["createdAt", "defaultUser", "image", "shell"] {
        match object.get(field).and_then(Value::as_str) {
            Some(text) if !text.is_empty() => {}
            _ => return false,
        }
    }
    let os_family: &str = match object.get("osFamily").and_then(Value::as_str) {
        Some(text) => text,
        None => return false,
    };
    if os_family != "linux" && os_family != "reactos" && os_family != "windows" {
        return false;
    }
    if let Some(screen) = object.get("screen") {
        let valid: bool = matches!(screen.as_str(), Some("on" | "off"));
        if !valid {
            return false;
        }
    }
    if let Some(file_transfer) = object.get("fileTransfer") {
        let valid: bool = matches!(file_transfer.as_str(), Some("guest-agent" | "virtiofs"));
        if !valid {
            return false;
        }
    }
    if optional_whole_number(object, "memoryGiB").is_err() {
        return false;
    }
    if optional_whole_number(object, "vcpus").is_err() {
        return false;
    }
    return true;
}

/// Read one machine's recorded sizes from its metadata file.
/// What:
///     `fn sizes_of_machine` reads `<home>/.local/share/mvm/vms/<name>/meta.json`,
///     parses and validates it,
///     and answers its vCPUs and memory in GiB when the record carries them.
///     Its sibling is today's `readVmSizes`.
/// Why:
///     A missing or broken record reports no size and never fails the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sizesOfMachine(name) { try { const meta = await readVmMeta(join(VMS_DIR, name)); return { vcpus: meta.vcpus, memoryGiB: meta.memoryGiB }; } catch { return {}; } }
/// ```
fn sizes_of_machine(machine_name: &str) -> (Option<f64>, Option<f64>) {
    let Some(home) = env::var("HOME").ok() else {
        return (None, None);
    };
    if home.is_empty() {
        return (None, None);
    }
    let meta_path = Path::new(home.as_str())
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(machine_name)
        .join("meta.json");
    let Ok(text) = fs::read_to_string(meta_path.as_path()) else {
        return (None, None);
    };
    let Ok(parsed) = serde_json::from_str::<Value>(text.as_str()) else {
        return (None, None);
    };
    let Some(object) = parsed.as_object() else {
        return (None, None);
    };
    if !is_valid_vm_meta(object) {
        return (None, None);
    }
    let vcpus: Option<f64> = optional_whole_number(object, "vcpus").ok().flatten();
    let memory_gib: Option<f64> = optional_whole_number(object, "memoryGiB").ok().flatten();
    return (vcpus, memory_gib);
}

/// Read one successful virsh listing answer into the machines mvm owns.
/// What:
///     `pub(crate) fn libvirt_list` trims the table,
///     keeps rows whose name begins `mvm-`,
///     drops that prefix for the displayed name and fills the machine's recorded sizes.
///     Its sibling is today's `list` in `list.ts`.
/// Why:
///     The listing prints exactly these owned machines in virsh's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libvirtList(answer) { const lines = answer.stdout.trim().split('\n'); return lines.flatMap((line) => { const row = parseVirshRow(line); if (!row || !row.name.startsWith('mvm-')) return []; return [{ name: row.name.slice(4), state: row.state.trim(), ...sizesOfMachine(row.name.slice(4)) }]; }); }
/// ```
pub(crate) fn libvirt_list(answer: &ProgramAnswer) -> Vec<Machine> {
    let trimmed: String = trim_javascript(answer.stdout.as_str()).to_owned();
    let mut machines: Vec<Machine> = Vec::new();
    for line in trimmed.split('\n') {
        let Some((full_name, state)) = parse_virsh_row(line) else {
            continue;
        };
        let Some(display_name) = full_name.strip_prefix(VM_PREFIX) else {
            continue;
        };
        let (vcpus, memory_gib) = sizes_of_machine(display_name);
        machines.push(Machine {
            full_name,
            status: trim_javascript(state.as_str()).to_owned(),
            vcpus,
            memory_gib,
        });
    }
    return machines;
}
