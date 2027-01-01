//! Display-independent clap parser for the nested Wayland session.

/// Option grammar and generated help are separate from result conversion.
#[path = "cli_command.rs"]
mod command;
/// Validated configuration retains the library's existing public interface.
#[path = "cli_config.rs"]
mod config;
/// Existing size validation remains the single dimension parser.
#[path = "cli_size.rs"]
mod size;

/// The device choice produced by the `--gpu` value parser.
use crate::gpu_choice::GpuChoice;
/// Validated output scale produced by the `--scale` value parser.
use crate::screen_geometry::OutputScale;
/// The `--screen-reader` value parser.
use crate::screen_reader_choice::ScreenReaderChoice;
/// Existing private-portal values are unchanged.
use crate::{
    accent_color::AccentColor,
    appearance_portal::ColorSchemePreference,
    notification_mode::NotificationMode,
};
/// Preserve the public anyhow error interface while retaining clap's error type.
use anyhow::{
    Context,
    Result,
};
/// Reexport the same configuration record consumed by the compositor.
pub use config::Config;
/// Own optional socket paths beyond the parser call.
use std::path::PathBuf;

/// Whether a character may appear in a systemd size such as `4G`,
/// `512M`,
/// `50%` or `infinity`.
///
/// What:
///      `fn is_size_character(character: char) -> bool`.
///  `true` for a letter,
///  a digit,
///  `.` or `%`.
/// Why:
///       `str::chars().all` takes it by path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSizeCharacter = (c: string): boolean => /[A-Za-z0-9.%]/.test(c);
/// ```
fn is_size_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '.' || character == '%';
}

/// Parse arguments excluding the executable name without starting application work.
///
/// What:
///  The borrowed string slice stays owned by the caller.
///  Clap errors are retained inside anyhow,
///  so main can honor help's success exit status.
/// Why:
///  Library tests can inspect help without terminating their own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseArgs(args: readonly string[]): Config { return parser.parse(args); }
/// ```
pub fn parse_args(args: &[String]) -> Result<Config> {
    // What: Vec owns the argument list; &str entries borrow the caller's strings.
    // Why: clap expects argv[0], but the existing library interface omits it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['monochromatic-nested-wayland-session', ...args];
    // ```
    let mut argv = Vec::with_capacity(args.len() + 1);
    argv.push("monochromatic-nested-wayland-session");
    for arg in args {
        argv.push(arg.as_str());
    }

    // What: ? propagates a clap error without losing its typed exit semantics.
    // Why: DisplayHelp is not an application failure or a request to start Wayland.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const matches = parser.tryParse(argv);
    // ```
    let matches = command::command().try_get_matches_from(argv)?;
    let dimensions = matches
        .get_one::<(i32, i32)>("size")
        .context("validated size is missing")?;
    // copied takes the small Copy value out of clap's matches; the option has a default.
    let scale = matches
        .get_one::<OutputScale>("scale")
        .copied()
        .context("validated scale is missing")?;
    // What: --list-gpus replaces the client command, so the command may be absent only then.
    // Why: A listing needs no client; every other start still requires one.
    let list_gpus = matches.get_flag("list-gpus");
    let mut child_command = Vec::new();
    if let Some(child_values) = matches.get_many::<String>("command") {
        for value in child_values {
            // clone creates owned argv values that outlive clap's matches.
            child_command.push(value.clone());
        }
    } else if !list_gpus {
        anyhow::bail!("validated client command is missing");
    }

    // What: --gpu is read as given; absence means auto, the behavior headless had before the option.
    // Why: The nested window renders on its parent's GPU, so naming a GPU there could only be ignored.
    //      Rejecting it says so instead.
    let gpu_given = matches.get_one::<GpuChoice>("gpu").cloned();
    let headless = matches.get_flag("headless");
    if gpu_given.is_some() && !headless {
        anyhow::bail!(
            "--gpu is only valid together with --headless: the nested window renders on the GPU of its parent \
             compositor, which this tool cannot choose. Add --headless to render without a display on a GPU you \
             pick (run --list-gpus to see them), or drop --gpu to use the parent's GPU"
        );
    }
    let gpu = gpu_given.unwrap_or_default();

    // What: None denotes an omitted optional setting; Some owns a present value.
    // Why: Absence must keep the previous inherited-session behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let controlSocket: string | undefined;
    // ```
    let mut control_socket = None;
    if let Some(value) = matches.get_one::<String>("socket") {
        control_socket = Some(PathBuf::from(value));
    }
    let mut color_scheme = None;
    if let Some(value) = matches.get_one::<String>("color-scheme") {
        color_scheme = Some(ColorSchemePreference::parse(value)?);
    }

    let mut accent_color = None;
    if let Some(value) = matches.get_one::<String>("accent-color") {
        match AccentColor::parse(value) {
            Ok(color) => accent_color = Some(color),
            Err(message) => anyhow::bail!("--accent-color {message}"),
        }
    }
    let notifications = match matches.get_one::<String>("notifications") {
        Some(value) => NotificationMode::parse(value)?,
        None => NotificationMode::None,
    };

    // copied extracts owned integer options rather than references into matches.
    let app_cpu_quota = matches.get_one::<u32>("app-cpu-quota").copied();
    let app_cpu_weight = matches.get_one::<u32>("app-cpu-weight").copied();
    // What:     `matches.get_one::<String>("app-memory-max").cloned()`. The memory cap text when given.
    // Why:      An owned copy, so the configuration does not borrow from the parsed matches.
    let app_memory_max = matches.get_one::<String>("app-memory-max").cloned();
    let app_tasks_max = matches.get_one::<u32>("app-tasks-max").copied();
    // What:     `if let Some(text) = &app_memory_max { ... bail!(...) }`. Runs only when a cap was given;
    //           `&` lends the text read-only; `anyhow::bail!` returns early with an error (like `throw`).
    //           The check accepts only letters, digits, `.` and `%`, the characters of a systemd size.
    // Why:      A bad value would otherwise reach systemd-run and fail the spawn with its own message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (appMemoryMax !== undefined && !/^[A-Za-z0-9.%]+$/.test(appMemoryMax)) throw new Error(`--app-memory-max ...`);
    // ```
    if let Some(text) = &app_memory_max
        && !text.chars().all(is_size_character)
    {
        anyhow::bail!(
            "--app-memory-max {text:?} is not a systemd size such as 4G, 512M, 50% or infinity"
        );
    }
    let repeat_rate = matches
        .get_one::<i32>("repeat-rate")
        .copied()
        .context("validated repeat rate is missing")?;
    let repeat_delay = matches
        .get_one::<i32>("repeat-delay")
        .copied()
        .context("validated repeat delay is missing")?;
    // What: `matches.get_one::<String>("screen-reader")` is the optional value clap validated.
    // Why:  The typed screen reader choice lets startup pick the isolation recipe without re-parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let screenReader = matches.getOne("screen-reader");
    // ```
    let mut screen_reader = None;
    if let Some(value) = matches.get_one::<String>("screen-reader") {
        screen_reader = Some(ScreenReaderChoice::parse(value).map_err(anyhow::Error::msg)?);
    }
    // What: `matches.get_one::<String>("screen-reader-settings").map(PathBuf::from)` owns the path.
    // Why:  The settings file is read only at startup, after clap has checked the arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const screenReaderSettings = matches.getOne("screen-reader-settings");
    // ```
    let screen_reader_settings = matches
        .get_one::<String>("screen-reader-settings")
        .map(PathBuf::from);
    if screen_reader_settings.is_some() && screen_reader.is_none() {
        anyhow::bail!(
            "--screen-reader-settings requires --screen-reader orca: the settings file is loaded into that \
             session's Orca settings"
        );
    }
    // What: `matches.get_one::<InputMethodChoice>("input-method").copied()` takes the optional choice.
    // Why:  The whole option is off unless the argument was given, so other sessions stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputMethod = matches.getOne("input-method");
    // ```
    let input_method = matches
        .get_one::<crate::input_method_choice::InputMethodChoice>("input-method")
        .copied();
    // copied takes the validated u16 port out of clap's matches; absence keeps AT Driver off.
    let at_driver_port = matches.get_one::<u16>("at-driver").copied();
    if at_driver_port.is_some() && screen_reader.is_none() {
        anyhow::bail!(
            "--at-driver requires --screen-reader orca: the AT Driver endpoint serves that session's screen \
             reader"
        );
    }
    let screen_reader_audible_voice = matches.get_flag("screen-reader-audible-voice");
    if screen_reader_audible_voice && screen_reader.is_none() {
        anyhow::bail!(
            "--screen-reader-audible-voice requires --screen-reader orca: audible voice forwards a screen \
             reader session's recorded speech to the user's speech service"
        );
    }
    // What: Ok wraps the validated configuration as the successful Result.
    // Why: The caller gets no partially parsed or display-dependent state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { childCommand, controlSocket, ... };
    // ```
    return Ok(Config {
        child_command,
        control_socket,
        width: dimensions.0,
        height: dimensions.1,
        scale,
        color_scheme,
        accent_color,
        notifications,
        isolate: matches.get_flag("isolate"),
        launcher_log: matches.get_flag("launcher-log"),
        app_cpu_quota,
        app_cpu_weight,
        app_memory_max,
        app_tasks_max,
        input_method,
        accessibility: matches.get_flag("accessibility"),
        screen_reader,
        screen_reader_settings,
        at_driver_port,
        screen_reader_audible_voice,
        repeat_rate,
        repeat_delay,
        headless,
        gpu,
        list_gpus,
    });
}

/// Parser behavior is tested without an available compositor.
#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
