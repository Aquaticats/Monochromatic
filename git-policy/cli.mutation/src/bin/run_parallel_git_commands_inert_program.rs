//! What:
//!  A native inert stand-in executable for the parallel Git worker launch tests.
//! Why:
//!  One Rust program serves as `podman`,
//!  `systemd-run` and `systemctl` through the name it is invoked under,
//!  reads only a disposable fixture folder and never starts a real unit or container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const role = path.basename(process.argv[1]);
//! // fs.appendFileSync(callsFile, JSON.stringify({ program: role, args, environment }) + '\n');
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser trait and derive macro.
///
/// What:
///  `Parser` captures the argument words without the crate reading process arguments directly.
/// Why:
///  The crate's Clippy configuration bans direct environment argument reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use clap::Parser;
/// Import the JSON value tree.
///
/// What:
///  `Value` holds the parsed fixture configuration,
///  image registry and call record.
/// Why:
///  The fixture files use the same JSON documents the TypeScript stand-ins used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(fs.readFileSync(...))
/// ```
use serde_json::Value;
/// Import filesystem read,
/// write and append calls.
///
/// What:
///  `fs` reads the fixture configuration and image registry and writes the call log.
/// Why:
///  Inert stand-ins may write only inside their `FAKE_DIR` fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import fs from 'node:fs';
/// ```
use std::fs;
/// Import `OpenOptions` for appending one JSON line per call.
///
/// What:
///  `OpenOptions` opens the shared call log for append and creates it when absent.
/// Why:
///  Every role appends to the same fixture log in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path, line + '\n');
/// ```
use std::fs::OpenOptions;
/// Import the write trait for standard output,
/// standard error and the call log.
///
/// What:
///  `Write` provides `writeln!` for every sink the stand-in answers through.
/// Why:
///  Every answer and diagnostic is written directly without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(...); process.stderr.write(...);
/// ```
use std::io::Write;
/// Import borrowed and owned path types.
///
/// What:
///  `Path` borrows fixture paths and `PathBuf` owns joined paths.
/// Why:
///  The stand-in resolves its role and fixture files through these path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import process exit status.
///
/// What:
///  `ExitCode` returns the chosen status after streams flush.
/// Why:
///  The product reads the exact exit status of every stand-in call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status);
/// ```
use std::process::ExitCode;

/// What:
///  The raw words passed to the stand-in program.
/// Why:
///  Clap captures hyphen-leading systemd and Podman arguments without interpreting them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args: string[] = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "run_parallel_git_commands_inert_program",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct InertProgramCli {
    /// All argument words after the invoked program name.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// What:
///  Read the invoked executable name from the kernel command line.
/// Why:
///  The same native binary is symlinked under three role names without Node or shell scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(process.argv[1])
/// ```
fn invoked_role() -> Result<String, String> {
    // What: Read the NUL-separated kernel command line of this process.
    // Why:  The first field is the invoked symlink path used as the role name.
    let bytes: Vec<u8> = fs::read("/proc/self/cmdline")
        .map_err(|error| return format!("reading /proc/self/cmdline: {error}"))?;
    // What: Find the first NUL that ends the invoked path.
    // Why:  Later fields hold the argument words already captured by clap.
    let mut end: usize = bytes.len();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == 0 {
            end = index;
            break;
        }
        index += 1;
    }
    // What: Decode the first field as the invoked path text.
    // Why:  The role is the final path component of that name.
    let invoked_text: String = String::from_utf8_lossy(&bytes[..end]).into_owned();
    // What: Take the final component of the invoked path.
    // Why:  The fixture symlinks are named podman,
    //  systemd-run and systemctl.
    let invoked_path: &Path = Path::new(invoked_text.as_str());
    let role: String = match invoked_path
        .file_name()
        .and_then(|name| return name.to_str())
    {
        Some(text) => String::from(text),
        None => return Err(String::from("the invoked path has no UTF-8 file name")),
    };
    return Ok(role);
}

/// What:
///  Read one JSON object from a fixture file,
///  or an empty object when the file is absent.
/// Why:
///  Missing optional configuration keeps the default behavior of the TypeScript stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.existsSync(path) ? JSON.parse(fs.readFileSync(path, 'utf8')) : {}
/// ```
fn read_object(path: &Path) -> Result<serde_json::Map<String, Value>, String> {
    // What: Return an empty object when the optional file does not exist.
    // Why:  Missing configuration means default stand-in answers.
    if !path.exists() {
        return Ok(serde_json::Map::new());
    }
    // What: Read the fixture file text.
    // Why:  The JSON parser needs the complete document.
    let text: String = fs::read_to_string(path)
        .map_err(|error| return format!("reading {}: {error}", path.display()))?;
    // What: Parse the document as one JSON value.
    // Why:  A malformed fixture must fail loudly rather than answer silently.
    let value: Value = serde_json::from_str(text.as_str())
        .map_err(|error| return format!("parsing {}: {error}", path.display()))?;
    // What: Match only JSON objects.
    // Why:  Fixture configuration and image registry are objects.
    return match value {
        Value::Object(object) => Ok(object),
        _other => Err(format!("{} does not hold a JSON object", path.display())),
    };
}

/// What:
///  Append one call record to the fixture call log.
/// Why:
///  The fixture compares every spawned program,
///  its arguments and its complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path.join(FAKE_DIR, 'calls.jsonl'), JSON.stringify(record) + '\n');
/// ```
fn append_call(
    fake_directory: &Path,
    role: &str,
    words: &[String],
) -> Result<(), String> {
    // What: Collect the complete environment into sorted name order.
    // Why:  The captured call record stores a deterministic environment map.
    let mut environment: serde_json::Map<String, Value> = serde_json::Map::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, Value::String(value));
    }
    // What: Convert the argument words into JSON strings.
    // Why:  The call record keeps argument order exactly.
    let mut arguments: Vec<Value> = Vec::with_capacity(words.len());
    for word in words {
        arguments.push(Value::String(word.clone()));
    }
    // What: Build the call record in program,
    //  arguments,
    //  environment order.
    // Why:  The record shape matches the Node stand-in call log.
    let mut record: serde_json::Map<String, Value> = serde_json::Map::new();
    record.insert(String::from("program"), Value::String(String::from(role)));
    record.insert(String::from("args"), Value::Array(arguments));
    record.insert(String::from("environment"), Value::Object(environment));
    // What: Serialize the call record compactly.
    // Why:  One JSON line holds one complete call.
    let text: String = serde_json::to_string(&Value::Object(record))
        .map_err(|error| return format!("serializing call record: {error}"))?;
    // What: Open the call log for append,
    //  creating it when needed.
    // Why:  All roles append to the same fixture file.
    let calls_path: PathBuf = fake_directory.join("calls.jsonl");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
        .map_err(|error| return format!("opening {}: {error}", calls_path.display()))?;
    // What: Write the line with one trailing newline.
    // Why:  Tests split the log by newline into records.
    writeln!(file, "{text}")
        .map_err(|error| return format!("writing {}: {error}", calls_path.display()))?;
    return Ok(());
}

/// What:
///  Write one diagnostic line to standard error.
/// Why:
///  Refusals match the inert TypeScript stand-in's exact error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line + '\n');
/// ```
fn write_stderr_line(line: &str) -> Result<(), String> {
    let stderr_handle = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    writeln!(stderr, "{line}")
        .map_err(|error| return format!("writing standard error: {error}"))?;
    return Ok(());
}

/// What:
///  Write one value to standard output followed by one newline.
/// Why:
///  The product trims Podman and systemctl stdout into the captured records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(value + '\n');
/// ```
fn write_stdout_line(value: &str) -> Result<(), String> {
    let stdout_handle = std::io::stdout();
    let mut stdout = stdout_handle.lock();
    writeln!(stdout, "{value}")
        .map_err(|error| return format!("writing standard output: {error}"))?;
    return Ok(());
}

/// What:
///  Read one string field from a JSON object as optional text.
/// Why:
///  The stand-in reads failure switches and configured unit answers without coercing other JSON kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[key]?.toString()
/// ```
fn optional_object_text(
    object: &serde_json::Map<String, Value>,
    name: &str,
) -> Option<String> {
    return match object.get(name) {
        Some(Value::String(text)) => Some(text.clone()),
        _other => None,
    };
}

/// What:
///  Answer one Podman inspection or tag call from the fixture registry.
/// Why:
///  The product exercises image preparation and planted image resolution without Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] === 'image' && args[1] === 'inspect') ... else if (args[0] === 'tag') ...
/// ```
fn run_podman(
    fake_directory: &Path,
    config: &serde_json::Map<String, Value>,
    words: &[String],
) -> Result<u8, String> {
    // What: Read the image registry file path.
    // Why:  Inspections and tag writes share the mutable fixture registry.
    let registry_path: PathBuf = fake_directory.join("images.json");
    // What: Match inspection calls first.
    // Why:  Inspection answers a full ID or Podman's image-not-known refusal.
    if words.first().map(String::as_str) == Some("image")
        && words.get(1).map(String::as_str) == Some("inspect")
    {
        // What: Borrow the inspected reference argument.
        // Why:  Podman names the reference in its refusal.
        let reference: &str = match words.get(2) {
            Some(text) => text.as_str(),
            None => return Err(String::from("podman inspect call holds no reference")),
        };
        // What: Read the image registry object.
        // Why:  A missing reference is answered with status 125.
        let registry = read_object(registry_path.as_path())?;
        let found: Option<String> = match registry.get(reference) {
            Some(Value::String(image)) => Some(image.clone()),
            _other => None,
        };
        let image: String = match found {
            Some(text) => text,
            None => {
                write_stderr_line(format!("Error: {reference}: image not known").as_str())?;
                return Ok(125);
            }
        };
        // What: Check whether this reference must answer a deliberately short ID.
        // Why:  The short-ID switch exercises the unresolved tag path.
        if optional_object_text(config, "podmanShortImageId").as_deref() == Some(reference) {
            write_stdout_line("abc")?;
            return Ok(0);
        }
        // What: Answer the full content-addressed image ID.
        // Why:  The product checks this answer before tagging.
        write_stdout_line(image.as_str())?;
        return Ok(0);
    }
    // What: Match tag calls next.
    // Why:  A tag failure or landed-elsewhere target is configured here.
    if words.first().map(String::as_str) == Some("tag") {
        // What: Check the configured tag refusal switch.
        // Why:  A refusal keeps status 125 and Podman's denied sentence.
        if config.get("podmanTagFails") == Some(&Value::Bool(true)) {
            write_stderr_line("Error: tag denied")?;
            return Ok(125);
        }
        // What: Borrow the source image and target reference arguments.
        // Why:  The tag maps one source ID onto one reference.
        let source: &str = match words.get(1) {
            Some(text) => text.as_str(),
            None => return Err(String::from("podman tag call holds no source")),
        };
        let target_reference: &str = match words.get(2) {
            Some(text) => text.as_str(),
            None => return Err(String::from("podman tag call holds no target reference")),
        };
        // What: Read the mutable registry before resolving the source.
        // Why:  The source may be a full ID already held as a value or a known reference.
        let mut registry = read_object(registry_path.as_path())?;
        let mut source_image: Option<String> = None;
        for value in registry.values() {
            if let Value::String(text) = value
                && text.as_str() == source
            {
                source_image = Some(String::from(source));
                break;
            }
        }
        if source_image.is_none() {
            source_image = match registry.get(source) {
                Some(Value::String(text)) => Some(text.clone()),
                _other => None,
            };
        }
        let resolved_source: String = match source_image {
            Some(text) => text,
            None => {
                write_stderr_line(format!("Error: {source}: image not known").as_str())?;
                return Ok(125);
            }
        };
        // What: Choose the configured wrong target or the source image ID.
        // Why:  The read-back check must see the actual registry after the write.
        let stored_target: String =
            optional_object_text(config, "podmanTagLandsOn").unwrap_or(resolved_source);
        // What: Store the target reference in the registry.
        // Why:  The later inspect reads this update.
        registry.insert(String::from(target_reference), Value::String(stored_target));
        let serialized: String = serde_json::to_string(&Value::Object(registry))
            .map_err(|error| return format!("serializing image registry: {error}"))?;
        fs::write(registry_path.as_path(), serialized.as_bytes())
            .map_err(|error| return format!("writing {}: {error}", registry_path.display()))?;
        return Ok(0);
    }
    write_stderr_line("Error: unsupported stand-in podman call")?;
    return Ok(125);
}

/// What:
///  Answer one systemd-run start attempt from the fixture configuration.
/// Why:
///  The product exercises planted and campaign start refusals without a service manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = args.find((a) => a.startsWith('--unit=')).slice(7);
/// ```
fn run_systemd_run(
    config: &serde_json::Map<String, Value>,
    words: &[String],
) -> Result<u8, String> {
    // What: Find the unit name argument in the systemd-run words.
    // Why:  The refusal decision distinguishes planted units from campaign units by name.
    let mut unit_name: String = String::new();
    for word in words {
        if let Some(value) = word.strip_prefix("--unit=") {
            unit_name = String::from(value);
            break;
        }
    }
    // What: Mark whether this unit is a planted controls unit.
    // Why:  The planted name carries the `-planted-` segment.
    let is_planted: bool = unit_name.contains("-planted-");
    // What: Read the configured refusal class.
    // Why:  Stand-ins refuse a planted unit,
    //  a campaign unit or all units.
    let refusal: Option<String> = optional_object_text(config, "systemdRunFailure");
    let refused: bool = match refusal.as_deref() {
        Some("planted") => is_planted,
        Some("campaign") => !is_planted,
        Some("all") => true,
        _other => false,
    };
    if refused {
        // What: Write the systemd-style failure line naming the unit.
        // Why:  The product prints the trimmed line for a refused start.
        write_stderr_line(
            format!(
                "Failed to start transient service unit: fake systemd-run failure for {unit_name}"
            )
            .as_str(),
        )?;
        return Ok(1);
    }
    return Ok(0);
}

/// What:
///  Answer one systemctl show query with the configured unit state.
/// Why:
///  The product prints readiness from the two requested properties without touching systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(`ActiveState=${state}\nInvocationID=${invocation}\n`);
/// ```
fn run_systemctl(config: &serde_json::Map<String, Value>) -> Result<u8, String> {
    // What: Read the configured unit state object.
    // Why:  Absent fields default to the active started invocation.
    let state_object: Option<&serde_json::Map<String, Value>> = match config.get("unitState") {
        Some(Value::Object(inner)) => Some(inner),
        _other => None,
    };
    // What: Pick the state and invocation text from the configured object.
    // Why:  Empty strings are explicit answers and must survive as empty.
    let state: String =
        match state_object.and_then(|inner| return optional_object_text(inner, "state")) {
            Some(text) => text,
            None => String::from("active"),
        };
    let invocation: String =
        match state_object.and_then(|inner| return optional_object_text(inner, "invocation")) {
            Some(text) => text,
            None => String::from("invocation-started"),
        };
    // What: Print both systemctl property lines.
    // Why:  The product reads the first matching Name=value line of each property.
    write_stdout_line(format!("ActiveState={state}").as_str())?;
    write_stdout_line(format!("InvocationID={invocation}").as_str())?;
    return Ok(0);
}

/// What:
///  Dispatch one inert program invocation by its role name.
/// Why:
///  Tests symlink this one binary as the three program names the launcher starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (role) { case 'podman': return runPodman(); ... }
/// ```
fn dispatch() -> Result<u8, String> {
    // What: Capture the argument words through clap.
    // Why:  No direct process argument read is allowed by the crate lint configuration.
    let cli: InertProgramCli = InertProgramCli::parse();
    // What: Learn the role from the invoked executable name.
    // Why:  One binary serves all three stand-in names through symlinks.
    let role: String = invoked_role()?;
    // What: Read the fixture directory path from the environment.
    // Why:  Every role reads configuration and appends its call record there.
    let fake_directory_text: String = match std::env::var("FAKE_DIR") {
        Ok(value) => value,
        Err(_) => {
            write_stderr_line("FAKE_DIR missing")?;
            return Ok(99);
        }
    };
    let fake_directory: PathBuf = PathBuf::from(fake_directory_text);
    // What: Read the shared stand-in configuration object once.
    // Why:  All roles answer from the same fixture configuration file.
    let config_path: PathBuf = fake_directory.join("config.json");
    let config = read_object(config_path.as_path())?;
    // What: Append this call record before answering.
    // Why:  The fixture compares every call even when the role refuses it.
    append_call(
        fake_directory.as_path(),
        role.as_str(),
        cli.words.as_slice(),
    )?;
    // What: Dispatch to the Podman roles.
    // Why:  Inspect and tag answer from the fixture image registry.
    if role == "podman" {
        return run_podman(fake_directory.as_path(), &config, cli.words.as_slice());
    }
    // What: Dispatch to the systemd-run role.
    // Why:  It answers start refusals without starting any unit.
    if role == "systemd-run" {
        return run_systemd_run(&config, cli.words.as_slice());
    }
    // What: Dispatch to the systemctl role.
    // Why:  It answers unit state inspections from configuration.
    if role == "systemctl" {
        return run_systemctl(&config);
    }
    write_stderr_line(format!("unknown stand-in role {role}").as_str())?;
    return Ok(99);
}

/// What:
///  Start the inert stand-in and return its exit status.
/// Why:
///  The product reads the exact status of each fake program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(runMode());
/// ```
fn main() -> ExitCode {
    let status: u8 = match dispatch() {
        Ok(code) => code,
        Err(message) => {
            let _written = write_stderr_line(format!("stand-in error: {message}").as_str());
            99
        }
    };
    return ExitCode::from(status);
}
