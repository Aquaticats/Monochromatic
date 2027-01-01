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

/// Parse one line of `virsh list --all` into its name and state.
/// What:
///     `fn parse_virsh_row` splits on whitespace,
///     answers the second word as name and the remaining words joined by single spaces as state,
///     and answers nothing for header,
/// separator and other non-data rows.
///     Its sibling is today's `parseVirshRow`.
/// Why:
///     virsh's table is plain whitespace-separated text,
///     and its header and separator lines must not become machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseVirshRow(line) { const tokens = splitOnWhitespace(line); if (tokens.length < 3) return undefined; const [id, name, ...state] = tokens; if (id !== '-' && !isDigitString(id)) return undefined; return { name, state: state.join(' ') }; }
/// ```
fn parse_virsh_row(line: &str) -> Option<(String, String)> {
    // What: the row's whitespace-separated words.
    // Why:  the id, name and state words are read in order from them.
    let mut words = line.split_whitespace();
    let id: &str = words.next()?;
    let name: &str = words.next()?;
    // What: every remaining word of the state column.
    // Why:  a header or separator row has fewer than three words.
    let state: Vec<&str> = words.collect();
    if state.is_empty() {
        return None;
    }
    // What: a data row's id is a dash or every byte is an ASCII digit.
    // Why:  the header's `Id` and a separator's dashes are not machine rows.
    if id != "-" && !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    return Some((name.to_owned(), state.join(" ")));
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
    // What: every required field holds non-empty text.
    // Why:  today's metadata reader refuses a record missing any one of them.
    let required_present: bool = ["createdAt", "defaultUser", "image", "shell"]
        .iter()
        .all(|field| {
            matches!(object.get(*field).and_then(Value::as_str), Some(text) if !text.is_empty())
        });
    if !required_present {
        return false;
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
    for line in trimmed.lines() {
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
