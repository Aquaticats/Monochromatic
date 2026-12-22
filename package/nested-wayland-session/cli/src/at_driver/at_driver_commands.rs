//! AT Driver method names,
//! error codes,
//! and validated command value types.
//!
//! These types are shared by message validation and the compositor-thread command runner.

/// The JSON value stored in setting changes.
use super::bounded_json_parsing::JsonValue;

/// The method name that creates a session.
///
/// What:
///      `pub const METHOD_SESSION_NEW: &str = "session.new"`.
/// Why:
///      It is the only static command,
///  allowed before any session exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const METHOD_SESSION_NEW = "session.new";
/// ```
pub const METHOD_SESSION_NEW: &str = "session.new";

/// The method name that changes settings.
pub const METHOD_SET_SETTINGS: &str = "settings.setSettings";

/// The method name that reads requested settings.
pub const METHOD_GET_SETTINGS: &str = "settings.getSettings";

/// The method name that lists supported settings.
pub const METHOD_GET_SUPPORTED_SETTINGS: &str = "settings.getSupportedSettings";

/// The method name that simulates a user interaction.
pub const METHOD_USER_INTENT: &str = "interaction.userIntent";

/// The event name carrying captured screen reader output.
pub const EVENT_CAPTURED_OUTPUT: &str = "interaction.capturedOutput";

/// Error code for a malformed command or parameter.
pub const ERROR_INVALID_ARGUMENT: &str = "invalid argument";

/// Error code for a command that requires an active session on its connection.
pub const ERROR_INVALID_SESSION_ID: &str = "invalid session id";

/// Error code for a method no implementation knows.
pub const ERROR_UNKNOWN_COMMAND: &str = "unknown command";

/// Error code for a refused `session.new`.
pub const ERROR_SESSION_NOT_CREATED: &str = "session not created";

/// Error code for an interaction intent this implementation does not serve.
pub const ERROR_UNKNOWN_USER_INTENT: &str = "unknown user intent";

/// Error code for a keyboard simulation that cannot run.
pub const ERROR_CANNOT_SIMULATE_KEYBOARD: &str = "cannot simulate keyboard interaction";

/// Error code for a key press when no expected application has focus.
pub const ERROR_INVALID_OS_FOCUS_STATE: &str = "invalid OS focus state";

/// Error code for a failure of a helper behind the endpoint.
pub const ERROR_UNKNOWN_ERROR: &str = "unknown error";

/// Every command method this endpoint answers.
///
/// What:
///      `const KNOWN_METHODS: [&str; 5] = [...]`.
/// Why:
///      An unrecognised method must answer `unknown command` rather than `invalid argument`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KNOWN_METHODS = ["session.new", "settings.setSettings", ...];
/// ```
pub(super) const KNOWN_METHODS: [&str; 5] = [
    METHOD_SESSION_NEW,
    METHOD_SET_SETTINGS,
    METHOD_GET_SETTINGS,
    METHOD_GET_SUPPORTED_SETTINGS,
    METHOD_USER_INTENT,
];

/// One requested capability from `alwaysMatch`.
///
/// What:
///      `pub enum RequestedCapability { AtName(..), AtVersion(..), PlatformName(..), Unsupported(..) }`.
///  Standard capabilities carry their string value;
///  extension capabilities carry only their key because this endpoint supports none.
/// Why:
///      Session creation matches each requested capability against Orca and this platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RequestedCapability =
///   | { kind: "atName"; value: string } | { kind: "atVersion"; value: string }
///   | { kind: "platformName"; value: string } | { kind: "unsupported"; key: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestedCapability {
    /// The assistive technology name the client requires.
    AtName(
        /// Requested lower-case name.
        String,
    ),
    /// A requested version constraint on the assistive technology.
    AtVersion(
        /// Requested version or comparison such as `>= 51`.
        String,
    ),
    /// The required platform name.
    PlatformName(
        /// Requested lower-case platform name.
        String,
    ),
    /// An extension capability name this implementation does not match.
    Unsupported(
        /// The extension capability key.
        String,
    ),
}

/// The validated `capabilities.alwaysMatch` request.
///
/// What:
///      `pub struct CapabilitiesRequest { pub always_match: Vec<RequestedCapability> }`.
/// Why:
///      Empty means the client accepts any session capabilities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapabilitiesRequest = { alwaysMatch: RequestedCapability[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilitiesRequest {
    /// Capabilities every session must match.
    pub always_match: Vec<RequestedCapability>,
}

/// One requested change in `settings.setSettings`.
///
/// What:
///      `pub struct SettingChange { pub name: String, pub value: JsonValue }`.
/// Why:
///      The session layer validates the name against its static list and the value against Orca.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettingChange = { name: string; value: unknown };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingChange {
    /// The setting name as the draft defines it.
    pub name: String,
    /// The JSON value the client wants the setting to hold.
    pub value: JsonValue,
}

/// One validated `interaction.userIntent` request.
///
/// What:
///      `pub enum UserIntent { PressKeys { keys: Vec<char> }, Unknown(String) }`.
///  Keys are single Unicode code points before they are resolved to evdev codes.
/// Why:
///      `pressKeys` is the one standard intent;
///  any other name must answer `unknown user intent` after the session check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UserIntent = { name: "pressKeys"; keys: string[] } | { name: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserIntent {
    /// The standard `pressKeys` intent.
    PressKeys {
        /// Raw WebDriver key code points in press order.
        keys: Vec<char>,
    },
    /// An intent name this endpoint does not serve.
    Unknown(
        /// The requested intent name.
        String,
    ),
}

/// A validated command that still needs session state to run.
///
/// What:
///      `pub enum DriverCommand { ... }`.
/// Why:
///      Separating pure shape validation from session state lets unit tests cover malformed input
///  without starting a screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriverCommand =
///   | { method: "session.new"; capabilities: CapabilitiesRequest }
///   | { method: "settings.setSettings"; settings: SettingChange[] }
///   | { method: "settings.getSettings"; names: string[] }
///   | { method: "settings.getSupportedSettings" }
///   | { method: "interaction.userIntent"; intent: UserIntent };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriverCommand {
    /// `session.new` with its requested capabilities.
    SessionNew {
        /// Requested capability matching rules.
        capabilities: CapabilitiesRequest,
    },
    /// `settings.setSettings` with its requested changes.
    SettingsSet {
        /// Requested setting names and values.
        settings: Vec<SettingChange>,
    },
    /// `settings.getSettings` with its requested names.
    SettingsGet {
        /// Requested setting names.
        names: Vec<String>,
    },
    /// `settings.getSupportedSettings` with no parameters.
    SettingsSupported,
    /// `interaction.userIntent` with its parsed intent.
    UserIntent {
        /// The parsed intent.
        intent: UserIntent,
    },
}

/// One validated command and its wire id.
///
/// What:
///      `pub struct ParsedCommand { pub id: u64, pub command: DriverCommand }`.
/// Why:
///      The response echoes the id the client chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedCommand = { id: number; command: DriverCommand };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCommand {
    /// The client's non-negative integer correlation id.
    pub id: u64,
    /// The validated command.
    pub command: DriverCommand,
}

/// An error answer produced while parsing one incoming message.
///
/// What:
///      `pub struct IncomingError { pub id: Option<u64>, pub code: &'static str, pub message: String }`.
/// Why:
///      A parse failure has no command to run but still needs the draft's error response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IncomingError = { id: number | null; code: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingError {
    /// The command id when the message carried a valid unsigned integer id.
    pub id: Option<u64>,
    /// One of the draft's error code strings.
    pub code: &'static str,
    /// A human-readable explanation for the response `message`.
    pub message: String,
}

/// The outcome of parsing one incoming WebSocket text message.
///
/// What:
///      `pub enum IncomingMessage { Command(ParsedCommand), Error(IncomingError) }`.
/// Why:
///      The session layer either runs the command or sends the error response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IncomingMessage = { ok: true; command: ParsedCommand } | { ok: false; error: IncomingError };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncomingMessage {
    /// A complete validated command.
    Command(
        /// The command and its id.
        ParsedCommand,
    ),
    /// A shape or syntax error.
    Error(
        /// The error to answer with.
        IncomingError,
    ),
}
