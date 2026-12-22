//! Resolves and parses the user's speech service address.
//!
//! The session reads the user's `SPEECHD_ADDRESS` when audible voice is opted in,
//! or falls back to speech-dispatcher's default per-user socket path.
//! The canonical text travels in the recording module's configuration,
//! and the module parses the same grammar before connecting.

/// Imports `OsStr` for the environment value that may carry non-UTF-8 bytes.
use std::ffi::OsStr;

/// Imports owned and borrowed path types for the default per-user socket.
use std::path::{
    Path,
    PathBuf,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports lazy error text for failures that build a message only when they happen.
use crate::lazy_error_text::with_message;

/// Environment variable that names the speech service a client connects to.
///
/// What:
///      `pub(crate) const SPEECH_SERVICE_ADDRESS_VARIABLE: &str = "SPEECHD_ADDRESS"`.
/// Why:
///       `libspeechd` and `spd-say` read this variable,
///  so the session resolves the same address the user's other speech clients use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_SERVICE_ADDRESS_VARIABLE = 'SPEECHD_ADDRESS';
/// ```
pub(crate) const SPEECH_SERVICE_ADDRESS_VARIABLE: &str = "SPEECHD_ADDRESS";

/// Name used in errors for the speech service the user already runs.
///
/// What:
///      `pub(crate) const USER_SPEECH_SERVICE_LABEL: &str = "user speech service"`.
/// Why:
///       Every forwarding error must name what could not be reached instead of looking like silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USER_SPEECH_SERVICE_LABEL = 'user speech service';
/// ```
pub(crate) const USER_SPEECH_SERVICE_LABEL: &str = "user speech service";

/// The directory under the runtime directory holding speech-dispatcher's default socket.
///
/// What:
///      `const SPEECH_DISPATCHER_SOCKET_DIRECTORY: &str = "speech-dispatcher"`.
/// Why:
///       speech-dispatcher 0.12.1's default socket is `$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_SOCKET_DIRECTORY = 'speech-dispatcher';
/// ```
const SPEECH_DISPATCHER_SOCKET_DIRECTORY: &str = "speech-dispatcher";

/// The file name of speech-dispatcher's default per-user socket.
///
/// What:
///      `const SPEECH_DISPATCHER_SOCKET_NAME: &str = "speechd.sock"`.
/// Why:
///       Joining it to the directory gives the path `libspeechd` uses when `SPEECHD_ADDRESS` is unset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_SOCKET_NAME = 'speechd.sock';
/// ```
const SPEECH_DISPATCHER_SOCKET_NAME: &str = "speechd.sock";

/// Default host for an `inet_socket` address without an explicit host.
///
/// What:
///      `const SPEECH_DISPATCHER_DEFAULT_HOST: &str = "127.0.0.1"`.
/// Why:
///       Matches `spd_get_default_address` in `libspeechd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_DEFAULT_HOST = '127.0.0.1';
/// ```
const SPEECH_DISPATCHER_DEFAULT_HOST: &str = "127.0.0.1";

/// Default port for an `inet_socket` address without an explicit port.
///
/// What:
///      `const SPEECH_DISPATCHER_DEFAULT_PORT: u16 = 6560`.
///  `u16` is an unsigned 16-bit port number (siblings `u32`,
///      `i32`);
///      a TCP port never exceeds 65535.
/// Why:
///       Matches `SPEECHD_DEFAULT_PORT` in `libspeechd.h` and avoids a magic number in parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_DEFAULT_PORT = 6560;
/// ```
const SPEECH_DISPATCHER_DEFAULT_PORT: u16 = 6560;

/// One parsed address of the user's speech service.
///
/// What:
///      `pub(crate) enum SpeechServiceAddress { UnixSocket(String), InetSocket { host: String, port: u16 } }`.
///  Either a Unix-domain socket path or a TCP host and port.
/// Why:
///       The session writes a canonical address into the recording module configuration and the
///  module connects to exactly that service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechServiceAddress =
///   | { kind: 'unix_socket'; path: string }
///   | { kind: 'inet_socket'; host: string; port: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SpeechServiceAddress {
    /// A Unix-domain socket path.
    UnixSocket(
        /// Socket path text,
        /// checked to fit one configuration line.
        String,
    ),
    /// A TCP endpoint.
    InetSocket {
        /// Host name or address text.
        host: String,
        /// TCP port in `1..=65535`.
        port: u16,
    },
}

/// Checks that a value can occupy one configuration file line.
///
/// What:
///      `fn ensure_single_line(field: &str, value: &str) -> Result<()>`.
/// Why:
///       The recording module configuration is line-oriented;
///  a newline in an address would split or forge a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureSingleLine(field: string, value: string): void {
///   if (value.includes('\n') || value.includes('\r')) throw new Error(`...`);
/// }
/// ```
fn ensure_single_line(
    field: &str,
    value: &str,
) -> Result<()> {
    if value.contains(['\n', '\r']) {
        // What: bail! returns an error from this function immediately.
        // Why:  The config writer must not emit a broken or injected line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${field} contains a line break`);
        // ```
        bail!("{field} contains a line break");
    }
    // What: Ok(()) is the success variant of Result with no payload.
    // Why:  The value passed the line check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Builds speech-dispatcher's default per-user socket path under `runtime_directory`.
///
/// What:
///      `fn default_socket_path(runtime_directory: &Path) -> PathBuf`.
///  `$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`.
/// Why:
///       `SPEECHD_ADDRESS` being unset means this socket in `libspeechd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultSocketPath(runtimeDirectory: string): string {
///   return join(runtimeDirectory, 'speech-dispatcher', 'speechd.sock');
/// }
/// ```
fn default_socket_path(runtime_directory: &Path) -> PathBuf {
    return runtime_directory
        .join(SPEECH_DISPATCHER_SOCKET_DIRECTORY)
        .join(SPEECH_DISPATCHER_SOCKET_NAME);
}

/// Answers whether one byte is an ASCII decimal digit.
///
/// What:
///      `fn is_ascii_digit_byte(byte: u8) -> bool`.
/// Why:
///       A named predicate lets the port parser use `Iterator::all` without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAsciiDigitByte = (byte: number): boolean => byte >= 48 && byte <= 57;
/// ```
fn is_ascii_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// Parses one TCP port with `libspeechd`'s range rule.
///
/// What:
///      `fn parse_port(text: &str) -> Result<u16>`.
/// Why:
///       A malformed port in `SPEECHD_ADDRESS` must fail naming the variable instead of reaching
///  a later connect error that hides the typo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePort(text: string): number {
///   if (!/^[0-9]+$/.test(text)) throw new Error(`...`);
///   const port = Number(text);
///   if (port < 1 || port > 65535) throw new Error(`...`);
///   return port;
/// }
/// ```
fn parse_port(text: &str) -> Result<u16> {
    if text.is_empty() || !text.bytes().all(is_ascii_digit_byte) {
        bail!(
            "{SPEECH_SERVICE_ADDRESS_VARIABLE} port {text:?} is not a decimal port number between 1 and 65535"
        );
    }
    // What: `text.parse::<u16>()` tries to convert the decimal text to an unsigned 16-bit integer.
    // Why:  A port above 65535 cannot be a TCP port and is refused here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const port = Number(text);
    // if (port > 65535) throw new Error(`...`);
    // ```
    let port = with_message(
        text.parse::<u16>(),
        format_args!(
            "{SPEECH_SERVICE_ADDRESS_VARIABLE} port {text:?} is not between 1 and 65535"
        ),
    )?;
    if port == 0 {
        bail!("{SPEECH_SERVICE_ADDRESS_VARIABLE} port must be between 1 and 65535");
    }
    // What: `Ok(port)` wraps the valid port as a successful Result.
    // Why:  The caller stores the parsed number in the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return port;
    // ```
    return Ok(port);
}

/// Parses an address string using an optional default socket path for bare `unix_socket`.
///
/// What:
///      `fn parse_address(text: &str, default_path: Option<&Path>) -> Result<SpeechServiceAddress>`.
///  Accepts `unix_socket[:PATH]` and `inet_socket[:[HOST[:PORT]]]` like `libspeechd`.
/// Why:
///       The environment parser may use the session's runtime directory for the default,
///  while the module parser receives only canonical text with no default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAddress(text: string, defaultPath?: string): SpeechServiceAddress { ... }
/// ```
fn parse_address(
    text: &str,
    default_path: Option<&Path>,
) -> Result<SpeechServiceAddress> {
    if text == "unix_socket" {
        let Some(path) = default_path else {
            bail!(
                "user speech service unix_socket address has no socket path and no default is available"
            );
        };
        let Some(path_text) = path.to_str() else {
            bail!(
                "the default user speech service socket path {} is not valid UTF-8",
                path.display(),
            );
        };
        ensure_single_line("the user speech service socket path", path_text)?;
        // What: `to_owned()` copies the borrowed path text into an owned String.
        // Why:  The parsed address outlives the borrowed path argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unix_socket', path: pathText };
        // ```
        return Ok(SpeechServiceAddress::UnixSocket(path_text.to_owned()));
    }
    if let Some(path_text) = text.strip_prefix("unix_socket:") {
        if path_text.is_empty() {
            bail!(
                "{SPEECH_SERVICE_ADDRESS_VARIABLE} has an empty Unix socket path in {text:?}"
            );
        }
        ensure_single_line("the user speech service socket path", path_text)?;
        // What: `path_text.to_owned()` makes an owned String from the borrowed slice.
        // Why:  The enum owns the address text for config writing and display.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unix_socket', path: pathText };
        // ```
        return Ok(SpeechServiceAddress::UnixSocket(path_text.to_owned()));
    }
    if text == "inet_socket" {
        // What: `SPEECH_DISPATCHER_DEFAULT_HOST.to_owned()` copies the static host default.
        // Why:  The address owns its host text like every parsed value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'inet_socket', host: '127.0.0.1', port: 6560 };
        // ```
        return Ok(SpeechServiceAddress::InetSocket {
            host: SPEECH_DISPATCHER_DEFAULT_HOST.to_owned(),
            port: SPEECH_DISPATCHER_DEFAULT_PORT,
        });
    }
    if let Some(rest) = text.strip_prefix("inet_socket:") {
        let parts: Vec<&str> = rest.split(':').collect();
        let (host, port) = match parts.as_slice() {
            [host] => {
                if host.is_empty() {
                    bail!(
                        "{SPEECH_SERVICE_ADDRESS_VARIABLE} has an empty host in {text:?}"
                    );
                }
                // What: `SPEECH_DISPATCHER_DEFAULT_PORT` is the default TCP port.
                // Why:  `inet_socket:HOST` in `libspeechd` leaves the port at 6560.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const port = 6560;
                // ```
                (*host, SPEECH_DISPATCHER_DEFAULT_PORT)
            }
            [host, port_text] => {
                if host.is_empty() {
                    bail!(
                        "{SPEECH_SERVICE_ADDRESS_VARIABLE} has an empty host in {text:?}"
                    );
                }
                let port = parse_port(port_text)?;
                (*host, port)
            }
            _ => {
                bail!(
                    "{SPEECH_SERVICE_ADDRESS_VARIABLE} has too many ':' in {text:?}; expected inet_socket:HOST:PORT"
                )
            }
        };
        ensure_single_line("the user speech service host", host)?;
        // What: `host.to_owned()` copies the borrowed host slice into an owned String.
        // Why:  The parsed address owns its host for later connection and display.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'inet_socket', host, port };
        // ```
        return Ok(SpeechServiceAddress::InetSocket {
            host: host.to_owned(),
            port,
        });
    }
    bail!(
        "{SPEECH_SERVICE_ADDRESS_VARIABLE} value {text:?} is not a speech-dispatcher address; \
         expected unix_socket[:PATH] or inet_socket[:[HOST[:PORT]]]"
    );
}

/// Writing and describing a parsed speech service address.
impl SpeechServiceAddress {
    /// Parses the value of `SPEECHD_ADDRESS` with `runtime_directory` for the default socket.
    ///
    /// What:
    ///      `pub(crate) fn parse_environment_value(text: &str, runtime_directory: &Path) -> Result<Self>`.
    /// Why:
    ///       The session knows its own runtime directory before the private speech server overrides it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseEnvironmentValue(text: string, runtimeDirectory: string): SpeechServiceAddress { ... }
    /// ```
    pub(crate) fn parse_environment_value(
        text: &str,
        runtime_directory: &Path,
    ) -> Result<Self> {
        let default_path = default_socket_path(runtime_directory);
        return parse_address(text, Some(default_path.as_path()));
    }

    /// Parses the canonical address text written into the module configuration.
    ///
    /// What:
    ///      `pub(crate) fn parse_configuration_text(text: &str) -> Result<Self>`.
    /// Why:
    ///       The module runs under the private runtime directory,
    ///  so its configuration must carry the full path or endpoint.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseConfigurationText(text: string): SpeechServiceAddress { ... }
    /// ```
    pub(crate) fn parse_configuration_text(text: &str) -> Result<Self> {
        return parse_address(text, None);
    }

    /// Formats the canonical text stored in the recording module configuration.
    ///
    /// What:
    ///      `pub(crate) fn configuration_text(&self) -> String`.
    /// Why:
    ///       Both the session writer and the module parser use one spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function configurationText(address: SpeechServiceAddress): string { ... }
    /// ```
    pub(crate) fn configuration_text(&self) -> String {
        return match self {
            SpeechServiceAddress::UnixSocket(path) => format!("unix_socket:{path}"),
            SpeechServiceAddress::InetSocket {
                host,
                port,
            } => format!("inet_socket:{host}:{port}"),
        };
    }

    /// Describes the address in plain words for errors.
    ///
    /// What:
    ///      `pub(crate) fn describe(&self) -> String`.
    /// Why:
    ///       A connect or protocol failure names the exact service the session tried to reach.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function describe(address: SpeechServiceAddress): string {
    ///   return address.kind === 'unix_socket' ? `unix socket ${address.path}` : `inet socket ${address.host}:${address.port}`;
    /// }
    /// ```
    pub(crate) fn describe(&self) -> String {
        return match self {
            SpeechServiceAddress::UnixSocket(path) => format!("unix socket {path}"),
            SpeechServiceAddress::InetSocket {
                host,
                port,
            } => format!("inet socket {host}:{port}"),
        };
    }
}

/// Resolves the canonical user speech service address from an explicit environment value.
///
/// What:
///      `pub(crate) fn resolve_user_speech_service_address(...) -> Result<String>`.
///  Uses the given `SPEECHD_ADDRESS` value when present,
///      otherwise the default per-user socket.
/// Why:
///       Pure inputs let unit tests cover every form without touching the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveUserSpeechServiceAddress(environmentValue: string | undefined, runtimeDirectory: string): string {
///   if (environmentValue === undefined) return `unix_socket:${defaultSocketPath(runtimeDirectory)}`;
///   return parseEnvironmentValue(environmentValue, runtimeDirectory).configurationText();
/// }
/// ```
pub(crate) fn resolve_user_speech_service_address(
    environment_value: Option<&OsStr>,
    runtime_directory: &Path,
) -> Result<String> {
    let Some(value) = environment_value else {
        let path = default_socket_path(runtime_directory);
        let Some(path_text) = path.to_str() else {
            bail!(
                "the default user speech service socket path {} is not valid UTF-8",
                path.display(),
            );
        };
        ensure_single_line("the user speech service socket path", path_text)?;
        // What: `format!(...)` builds an owned String with the default socket path.
        // Why:  The recording module configuration receives canonical `unix_socket:PATH` text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `unix_socket:${pathText}`;
        // ```
        return Ok(format!("unix_socket:{path_text}"));
    };
    let text = value.to_str().context(
        "SPEECHD_ADDRESS is not valid UTF-8; the user speech service address must be UTF-8 text",
    )?;
    let address = with_message(
        SpeechServiceAddress::parse_environment_value(text, runtime_directory),
        format_args!("parsing SPEECHD_ADDRESS {text:?}"),
    )?;
    return Ok(address.configuration_text());
}

/// Resolves the user's speech service address from this process's environment.
///
/// What:
///      `pub(crate) fn user_speech_service_address_from_environment() -> Result<String>`.
/// Why:
///       The session process,
///      not the sandboxed Orca,
///      owns the host `SPEECHD_ADDRESS` and runtime directory.
///
/// # Errors
///
/// Fails when `XDG_RUNTIME_DIR` is missing or `SPEECHD_ADDRESS` is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userSpeechServiceAddressFromEnvironment(): string {
///   const runtime = process.env.XDG_RUNTIME_DIR;
///   if (!runtime) throw new Error('XDG_RUNTIME_DIR is not set');
///   return resolveUserSpeechServiceAddress(process.env.SPEECHD_ADDRESS, runtime);
/// }
/// ```
pub(crate) fn user_speech_service_address_from_environment() -> Result<String> {
    let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .context(
            "XDG_RUNTIME_DIR is not set; resolving the user speech service socket needs the per-user runtime directory",
        )?;
    let environment_value = std::env::var_os(SPEECH_SERVICE_ADDRESS_VARIABLE);
    // What: `.as_deref()` borrows the optional OsString as Option<&OsStr>.
    // Why:  The resolver reads the value without taking ownership.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = process.env.SPEECHD_ADDRESS;
    // ```
    let value = environment_value.as_deref();
    return resolve_user_speech_service_address(value, runtime_directory.as_path());
}

/// Unit tests for address parsing and resolution.
#[cfg(test)]
#[path = "speech_service_address_tests.rs"]
mod tests;
