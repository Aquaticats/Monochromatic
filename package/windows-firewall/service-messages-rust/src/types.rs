//! What:
//!     The value types carried by the service's read and changing channels:
//!     state,
//!     stopped programs,
//!     answers,
//!     lookup results,
//!     requests and replies.
//! Why:
//!     Both the service and every program that calls it share these shapes as plain serializable values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ClientMessage = { version: number; request: Request };
//! export type ServerMessage = { version: number; reply: Reply };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn every message value into JSON and build it back.
/// Why:
///     A message crosses a named pipe as JSON text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::left_alone::LeftAloneReason` names why one older rule or folder stayed unchanged.
/// Why:
///     The read reply carries the plain reason kind and the command's screens write its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::left_alone::LeftAloneReason;
/// What:
///     `wfwc_rule_core::{ Direction, PortProtocol, ResolvedWord, Rule, WindowsPath }`
///     are the stored answer and the lookup result values every message carries.
/// Why:
///     The service and its callers already share these rule values from the rule core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction, PortProtocol, ResolvedWord, Rule, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Direction,
    PortProtocol,
    ResolvedWord,
    Rule,
    WindowsPath,
};

/// What:
///     `ClientMessage` is one request sent to the service with the protocol version it speaks.
/// Why:
///     A service from another build can refuse a message before reading its request body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientMessage = { version: number; request: Request };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClientMessage {
    /// The protocol version the client wrote;
    /// `u32` holds a small whole version without a sign.
    pub version: u32,
    /// The one request this client sends.
    pub request: Request,
}

/// What:
///     `ServerMessage` is one reply with the protocol version the service speaks.
/// Why:
///     A client from another build can refuse a reply before reading its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerMessage = { version: number; reply: Reply };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServerMessage {
    /// The protocol version the service wrote.
    pub version: u32,
    /// The one reply the service sends.
    pub reply: Reply,
}

/// What:
///     `Request` is every question or change a program may send to the service.
///     Its sibling is several message types,
///     which would not say in one enum which channel serves which request.
/// Why:
///     One enum lets both channels share one versioned envelope and one reply shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request =
///   | { kind: 'read_state' } | { kind: 'read_stopped' } | { kind: 'read_answers' }
///   | { kind: 'resolve_word'; word: string; last_shown: RefusedProgram[] }
///   | { kind: 'wait_undecided'; timeout_millis: number }
///   | { kind: 'put_answer'; seen: SeenTarget; answer: Rule }
///   | { kind: 'delete_answer'; seen: Rule }
///   | { kind: 'change_answer'; seen: Rule; replacement: Rule }
///   | { kind: 'open_port'; seen: SeenTarget; answer: Rule }
///   | { kind: 'delete_other_rule'; seen: OtherRule }
///   | { kind: 'change_other_rule'; seen: OtherRule; replacement: OtherRule }
///   | { kind: 'undo' } | { kind: 'switch_recording_on' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    /// Read the service state and whether refusals are recorded.
    ReadState,
    /// Read today's refused programs counted per program,
    /// direction and port.
    ReadStopped,
    /// Read the stored answers with remaining time and folder program counts.
    ReadAnswers,
    /// Read the rules and folders the take-over left alone from its trusted report.
    ReadTakeoverKept,
    /// Turn one typed word into programs or a folder.
    ResolveWord {
        /// The word the person typed.
        word: String,
        /// The refused list last shown to the person,
        /// so a typed number picks the line they saw.
        last_shown: Vec<wfwc_rule_core::RefusedProgram>,
    },
    /// Read the programs waiting for visitors on one local port.
    ReadWaitingProgram {
        /// The local port number the person asked about;
        /// `u16` is the width Windows Firewall stores.
        port: u16,
        /// TCP or UDP for that port.
        protocol: PortProtocol,
    },
    /// Put a program,
    /// folder or port answer after rechecking what the person saw.
    PutAnswer {
        /// The target fact the person saw before choosing the answer.
        seen: SeenTarget,
        /// The answer to store.
        answer: Rule,
    },
    /// Delete one stored answer after rechecking its full value.
    DeleteAnswer {
        /// The exact stored answer the person saw.
        seen: Rule,
    },
    /// Change one stored answer after rechecking its full value.
    ChangeAnswer {
        /// The exact stored answer the person saw.
        seen: Rule,
        /// The answer that replaces it.
        replacement: Rule,
    },
    /// Open a visitors port after rechecking the port the person saw.
    OpenPort {
        /// The port fact the person saw.
        seen: SeenTarget,
        /// The visitors answer to store.
        answer: Rule,
    },
    /// Open a visitors port and remove one blocking rule as one person's change.
    OpenPortOverRule {
        /// The port fact the person saw.
        seen: SeenTarget,
        /// The visitors answer to store.
        answer: Rule,
        /// The blocking rule the person saw and agreed to remove.
        blocking_rule: Box<OtherRule>,
    },
    /// Delete one rule made by Windows or another program after rechecking all its properties.
    DeleteOtherRule {
        /// Every property of the rule the person saw.
        seen: Box<OtherRule>,
    },
    /// Change one rule made by Windows or another program after rechecking all its properties.
    ChangeOtherRule {
        /// Every property of the rule the person saw.
        seen: Box<OtherRule>,
        /// Every property of the replacement rule.
        replacement: Box<OtherRule>,
    },
    /// Take back the last person's change when `wfwc undo` was typed within its minute.
    Undo {
        /// The Unix second when the person ran `wfwc undo`;
        /// `i64` matches the service clock.
        asked_at_unix_seconds: i64,
        /// The `undo_made_at_unix_seconds` of the change the person was shown.
        seen_made_at_unix_seconds: i64,
    },
    /// Switch recording of refused connections on.
    SwitchRecordingOn,
    /// Confirm the pending pop-up question with this number after Windows' permission window said yes.
    ConfirmPendingQuestion {
        /// The number the pop-up question was given;
        /// `u64` holds it without a sign because it only grows.
        number: u64,
    },
}

/// What:
///     `impl Request` holds the channel classification every pipe uses.
/// Why:
///     One list in the shared message crate keeps the service's read and changing pipes from disagreeing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Request { function isChanging(request: Request): boolean; }
/// ```
impl Request {
    /// What:
    ///     `is_changing` says whether the request belongs on the changing pipe.
    /// Why:
    ///     Read requests must stay off the changing pipe and changing requests must need raised rights.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isChanging(request: Request): boolean
    /// ```
    pub fn is_changing(&self) -> bool {
        return matches!(
            self,
            Request::PutAnswer { .. }
                | Request::DeleteAnswer { .. }
                | Request::ChangeAnswer { .. }
                | Request::OpenPort { .. }
                | Request::OpenPortOverRule { .. }
                | Request::DeleteOtherRule { .. }
                | Request::ChangeOtherRule { .. }
                | Request::Undo { .. }
                | Request::SwitchRecordingOn
                | Request::ConfirmPendingQuestion { .. }
        );
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the request classification controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `types_tests.rs` beside `types.rs`.
/// ```
#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;

/// What:
///     `SeenTarget` is the file,
///     folder or port fact a person saw before a change.
///     Its sibling is a bare path,
///     which would not say whether a folder or port was seen or which signer was shown.
/// Why:
///     A changing request must prove the thing the person saw still exists and matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenTarget =
///   | { kind: 'program'; path: WindowsPath; signer: string | null }
///   | { kind: 'folder'; path: WindowsPath }
///   | { kind: 'port'; port: number; protocol: PortProtocol };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SeenTarget {
    /// A program file at an exact path with the signer shown.
    Program {
        /// The exact program file path the person saw.
        path: WindowsPath,
        /// The signing company shown for that file,
        /// or `None` when unsigned.
        signer: Option<String>,
    },
    /// A folder at an exact path.
    Folder {
        /// The folder path the person saw.
        path: WindowsPath,
    },
    /// A local port and its protocol.
    Port {
        /// The local port number;
        /// `u16` is the width Windows Firewall stores.
        port: u16,
        /// TCP or UDP for that port.
        protocol: PortProtocol,
    },
}

/// What:
///     `WaitingProgramView` is one program the service found waiting on a port,
///     carrying only the port,
///     the program path when Windows told it and the Windows service names in its process.
///     Its sibling is the Windows access record with a process number,
///     which would tell other people of the PC more than netstat already shows.
/// Why:
///     `wfwc open` and `wfwc rules` read waiting programs from the service,
///     which runs as the system account and can name processes an ordinary person cannot open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingProgramView = { port: number; program: string | null; services: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WaitingProgramView {
    /// The local port the program waits on;
    /// `u16` is the width Windows Firewall stores.
    pub port: u16,
    /// The full program path,
    /// or `None` when Windows does not tell the name.
    pub program: Option<WindowsPath>,
    /// The Windows services running in the program's process,
    /// sorted and distinct,
    /// empty when Windows does not name them.
    pub services: Vec<String>,
}

/// What:
///     `RefusalProtocol` is the protocol of one refused connection,
///     TCP,
///     UDP or another IP protocol number.
/// Why:
///     Windows can refuse protocols outside TCP and UDP and the service passes them on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalProtocol = 'tcp' | 'udp' | { other: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalProtocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
    /// Any other IP protocol number Windows reported.
    Other(
        /// The IP protocol number.
        u8,
    ),
}

/// What:
///     `StoppedEntry` is one program refused today,
///     counted for one direction and port.
/// Why:
///     A program that hammers costs one entry rather than one per refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedEntry = {
///   program: WindowsPath; direction: Direction; port: number;
///   protocol: RefusalProtocol; refused_count: number;
///   last_time: string; remote_address: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoppedEntry {
    /// The refused program file path.
    pub program: WindowsPath,
    /// Whether the refused traffic left or arrived at this PC.
    pub direction: Direction,
    /// The port counted for this entry:
    /// the other side's port for outgoing traffic and this PC's port for incoming.
    pub port: u16,
    /// The transport protocol of the refusal.
    pub protocol: RefusalProtocol,
    /// The distinct ports this entry covers,
    /// up to a small limit.
    pub ports: Vec<u16>,
    /// Whether more distinct ports were refused than `ports` holds.
    pub ports_truncated: bool,
    /// How many refusals this program had for this direction and port.
    pub refused_count: u32,
    /// When the newest refusal happened,
    /// as Windows' ISO 8601 text.
    pub last_time: String,
    /// The other side's address of the newest refusal.
    pub remote_address: String,
}

/// What:
///     `StoppedView` is today's refused list and whether Windows records refusals now.
/// Why:
///     A caller shows the list and needs the recording state beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedView = { recording: boolean; today: string; entries: StoppedEntry[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoppedView {
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// The local date text `YYYY-MM-DD` the list covers.
    pub today: String,
    /// The refused programs,
    /// one entry per program,
    /// direction and port.
    pub entries: Vec<StoppedEntry>,
    /// How many refused programs were left out because the list is full.
    pub left_out_count: u32,
}

/// What:
///     `Remaining` says how long one stored answer still lasts.
///     Its sibling is the stored expiry alone,
///     which would make a caller subtract times itself.
/// Why:
///     The answers list shows how long is left for answers that end at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Remaining = { kind: 'seconds'; seconds: number } | { kind: 'until_restart' } | { kind: 'forever' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Remaining {
    /// The answer ends after this many whole seconds.
    Seconds {
        /// Positive whole seconds remaining;
        /// `u64` holds a long lifetime without a sign.
        seconds: u64,
    },
    /// The answer lasts until Windows restarts.
    UntilRestart,
    /// The answer never ends by itself.
    Forever,
}

/// What:
///     `DecidedBy` says who produced one stored answer:
///     a person,
///     or the pop-up countdown when nobody answered.
///     Its sibling is a bare bool,
///     which would not name the two cases at a call site.
/// Why:
///     The answers list says plainly which answers came from nobody answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecidedBy = 'person' | 'countdown';
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecidedBy {
    /// A person or a command made the answer.
    #[default]
    Person,
    /// The pop-up countdown applied a block because nobody answered.
    Countdown,
}

/// What:
///     `AnswerView` is one stored answer with how long it still lasts
///     and how many programs a folder answer covers.
/// Why:
///     `wfwc rules` shows the answer,
///     its remaining life and a folder's program count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerView = { rule: Rule; remaining: Remaining; folder_program_count: number | null; decided_by: DecidedBy };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswerView {
    /// The stored answer.
    pub rule: Rule,
    /// How long the answer still lasts.
    pub remaining: Remaining,
    /// How many programs a folder answer covers,
    /// or `None` for other answers.
    pub folder_program_count: Option<u32>,
    /// Who produced the answer,
    /// a person or the pop-up countdown.
    #[serde(default)]
    pub decided_by: DecidedBy,
}

/// What:
///     `AnswersView` is every stored answer at one clock moment.
/// Why:
///     The caller sees the remaining times against the time the service used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswersView = { now_unix_seconds: number; current_boot_id: number; answers: AnswerView[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswersView {
    /// The Unix time in seconds the service used for remaining times.
    pub now_unix_seconds: i64,
    /// The BootId the service used for `UntilRestart` answers.
    pub current_boot_id: u32,
    /// Every stored answer in list order.
    pub answers: Vec<AnswerView>,
}

/// What:
///     `UndecidedEvent` is one refused program that no stored answer covers,
///     ready for the pop-up to ask about.
/// Why:
///     The pop-up needs the program,
///     direction,
///     port,
///     protocol and address it asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndecidedEvent = {
///   program: WindowsPath; direction: Direction; port: number;
///   protocol: RefusalProtocol; remote_address: string; time: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct UndecidedEvent {
    /// The refused program file path.
    pub program: WindowsPath,
    /// Whether the refused traffic left or arrived at this PC.
    pub direction: Direction,
    /// The port the person may answer for.
    pub port: u16,
    /// The transport protocol of the refusal.
    pub protocol: RefusalProtocol,
    /// The other side's address.
    pub remote_address: String,
    /// When the refusal happened,
    /// as Windows' ISO 8601 text.
    pub time: String,
}

/// What:
///     `LastChangeView` is the last person's change the service can still undo,
///     when it was made and what taking it back will do.
/// Why:
///     The command shows the one service truth before asking `wfwc undo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastChangeView = {
///   made_at_unix_seconds: number; can_undo: boolean;
///   change: UndoneChange; after: UndoAfter;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LastChangeView {
    /// The Unix second when the change was made.
    pub made_at_unix_seconds: i64,
    /// Whether the one-minute window has not passed at the service's clock.
    pub can_undo: bool,
    /// What the person changed,
    /// as the undo screen names it.
    pub change: wfwc_rule_core::screen::UndoneChange,
    /// What is true about the changed thing after undo,
    /// left at `NotRecorded` for an older service that did not send this part.
    #[serde(default)]
    pub after: wfwc_rule_core::screen::UndoAfter,
}

/// What:
///     `ServiceStateView` is what the service reports about itself and recording.
/// Why:
///     A caller shows whether the service runs,
///     whether refusals are recorded,
///     and how many rules of an older `wfwc` are still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceStateView = {
///   service_running: boolean; protocol_version: number; recording: boolean;
///   boot_id: number; now_unix_seconds: number; answer_count: number;
///   folder_count: number; older_rule_count: number;
///   wanted_rule_count: number; watched_folder_count: number;
///   last_change: LastChangeView | null;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceStateView {
    /// Whether the service is running,
    /// always true in a reply from it.
    pub service_running: bool,
    /// The protocol version the service speaks.
    pub protocol_version: u32,
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// Windows' current start number.
    pub boot_id: u32,
    /// The Unix time in seconds the service read.
    pub now_unix_seconds: i64,
    /// How many stored answers exist.
    pub answer_count: u32,
    /// How many of those answers are folder answers.
    pub folder_count: u32,
    /// How many older `wfwc` rules without an answer id were left alone.
    pub older_rule_count: u32,
    /// How many Windows rules the service wants to exist.
    pub wanted_rule_count: u32,
    /// How many folders the service watches.
    pub watched_folder_count: u32,
    /// The last person's change the service may still undo,
    /// or `None` when there is none.
    #[serde(default)]
    pub last_change: Option<LastChangeView>,
}

/// What:
///     `KeptRuleView` is one older rule the take-over left alone,
///     with the rule as it was then.
/// Why:
///     Matching the exact rule as left means a changed or deleted rule shows no reason,
///     and one with the same name for another program never gets a wrong one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptRuleView = { name: string; program: string; reason: LeftAloneReason; rule: OtherRule | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KeptRuleView {
    /// The rule's display name in Windows.
    pub name: String,
    /// The program path the rule names,
    /// or empty for a rule without one.
    pub program: String,
    /// Why the take-over left the rule alone.
    pub reason: LeftAloneReason,
    /// The rule exactly as the take-over left it,
    /// or `None` for a report written before this field existed.
    #[serde(default)]
    pub rule: Option<OtherRule>,
}

/// What:
///     `KeptFolderView` is one older folder rule the take-over left alone.
/// Why:
///     Searching a folder path shows why the folder stayed,
///     without the folder having a Windows rule to match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptFolderView = { id: string; root: string; reason: LeftAloneReason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KeptFolderView {
    /// The older folder rule's id.
    pub id: String,
    /// The folder path the older rule watched.
    pub root: String,
    /// Why the take-over left the folder alone.
    pub reason: LeftAloneReason,
}

/// What:
///     `TakeoverKeptView` is every rule and folder the take-over left alone that still exists.
/// Why:
///     One read reply feeds both the count sentence at the end of `wfwc rules` and the list of all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverKeptView = { rules: KeptRuleView[]; folders: KeptFolderView[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TakeoverKeptView {
    /// Older rules left alone that still exist in Windows.
    pub rules: Vec<KeptRuleView>,
    /// Older folders left alone.
    pub folders: Vec<KeptFolderView>,
}

/// What:
///     `OtherRule` is every property of one Windows Firewall rule made by Windows or another program,
///     as plain serializable values.
///     Its sibling is the rule's display name alone,
///     which cannot prove the same rule is still there.
/// Why:
///     Changing or deleting someone else's rule must state every property the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRule = { name: string; description: string; grouping: string;
///   application_name: string; service_name: string; protocol: number;
///   local_ports: string; remote_ports: string; local_addresses: string;
///   remote_addresses: string; icmp_types_and_codes: string; interface_types: string;
///   interfaces: string[]; direction: Direction; action: Action; networks: Networks;
///   enabled: boolean; edge_traversal: boolean; edge_traversal_options: number;
///   package_id: string; user_owner: string; user_authorized: string;
///   remote_users_authorized: string; remote_machines_authorized: string;
///   secure_flags: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OtherRule {
    /// The rule's display name.
    pub name: String,
    /// The description shown in Windows' firewall dialogs.
    pub description: String,
    /// The rule's group.
    pub grouping: String,
    /// The exact program file,
    /// or empty for a port-only rule.
    pub application_name: String,
    /// The Windows service name the rule is limited to,
    /// or empty.
    pub service_name: String,
    /// The IP protocol number.
    pub protocol: i32,
    /// This PC's ports as Windows writes them.
    pub local_ports: String,
    /// The other side's ports as Windows writes them.
    pub remote_ports: String,
    /// This PC's addresses as Windows writes them.
    pub local_addresses: String,
    /// The other side's addresses as Windows writes them.
    pub remote_addresses: String,
    /// ICMP types and codes as Windows writes them.
    pub icmp_types_and_codes: String,
    /// The interface kinds as Windows writes them.
    pub interface_types: String,
    /// The named network adapters the rule is limited to.
    pub interfaces: Vec<String>,
    /// Whether traffic leaves or arrives at this PC.
    pub direction: Direction,
    /// Whether the rule allows or blocks.
    pub action: wfwc_rule_core::Action,
    /// The network profiles the rule applies to.
    pub networks: wfwc_rule_core::Networks,
    /// Whether Windows enforces the rule.
    pub enabled: bool,
    /// Whether unsolicited traffic may cross a router.
    pub edge_traversal: bool,
    /// The finer edge traversal setting Windows stores.
    pub edge_traversal_options: i32,
    /// The Store app package the rule is limited to,
    /// or empty.
    pub package_id: String,
    /// The account that owns the rule,
    /// or empty.
    pub user_owner: String,
    /// Accounts the rule applies to,
    /// as a security descriptor.
    pub user_authorized: String,
    /// Remote users the rule applies to.
    pub remote_users_authorized: String,
    /// Remote machines the rule applies to.
    pub remote_machines_authorized: String,
    /// The connection security level the rule requires.
    pub secure_flags: i32,
}

/// What:
///     `RuleConflictNotice` names a block that wins over an allow in Windows.
/// Why:
///     A command can tell the person that the blocked program stays blocked on the opened port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleConflictNotice = { program: WindowsPath; block: Rule; allow: Rule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleConflictNotice {
    /// The blocked program file whose listener was named.
    pub program: WindowsPath,
    /// The block answer that wins in Windows.
    pub block: Rule,
    /// The allow answer that Windows cannot express under that block.
    pub allow: Rule,
}

/// What:
///     `Reply` is every answer the service sends back.
///     Its sibling is a bare `Result` over a request-specific value,
///     which would not share one envelope across all requests.
/// Why:
///     Every request gets one of these values and the caller matches what came back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reply =
///   | { kind: 'service_state'; state: ServiceStateView }
///   | { kind: 'stopped'; list: StoppedView }
///   | { kind: 'answers'; list: AnswersView }
///   | { kind: 'resolved'; resolved: ResolvedWord }
///   | { kind: 'undecided'; event: UndecidedEvent | null }
///   | { kind: 'changed'; undo_remaining_seconds: number }
///   | { kind: 'not_as_seen'; detail: string }
///   | { kind: 'undone' } | { kind: 'nothing_to_undo' } | { kind: 'undo_too_late' }
///   | { kind: 'refused'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reply {
    /// The service state and recording state.
    ServiceState {
        /// The plain state values.
        state: ServiceStateView,
    },
    /// Today's stopped list.
    Stopped {
        /// The stopped list and recording state.
        list: StoppedView,
    },
    /// The programs waiting on the requested port,
    /// with an unnamed program kept as one entry whose program is `None`.
    WaitingProgram {
        /// Every listener row on that port and protocol,
        /// sorted and distinct.
        listeners: Vec<WaitingProgramView>,
    },
    /// The stored answers with remaining lives and folder program counts.
    Answers {
        /// The answer views.
        list: AnswersView,
    },
    /// The rules and folders the take-over left alone.
    TakeoverKept {
        /// The kept rules and folders from the trusted report.
        list: TakeoverKeptView,
    },
    /// The lookup result for one typed word.
    Resolved {
        /// The resolved word value.
        resolved: ResolvedWord,
    },
    /// A change is still searching a folder so the client knows work goes on.
    StillSearching {
        /// How many programs were found so far.
        found: u32,
    },
    /// A person's change was made.
    Changed {
        /// How many seconds remain to undo it;
        /// `u64` holds the one-minute window without a sign.
        undo_remaining_seconds: u64,
        /// When the service recorded this change,
        /// in Unix seconds;
        /// `Request::Undo` names it as the change the person was shown.
        undo_made_at_unix_seconds: i64,
        /// Blocks that win over an allow made or kept by this change.
        conflicts: Vec<RuleConflictNotice>,
    },
    /// The thing the person saw is no longer so and nothing changed.
    NotAsSeen {
        /// Which fact differed.
        detail: String,
    },
    /// The last change was taken back.
    Undone,
    /// There was no change to take back.
    NothingToUndo,
    /// The last change is older than its one-minute undo window.
    UndoTooLate,
    /// The request was refused,
    /// malformed or failed and nothing changed.
    Refused {
        /// What was refused or failed.
        reason: String,
    },
}

/// What:
///     `RECONCILE_INTERVAL_SECONDS` is how often the service compares its wanted rules with Windows.
/// Why:
///     Doctor and the service name the same wait in one place,
///     so the service should read this constant instead of its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_INTERVAL_SECONDS = 300;
/// ```
pub const RECONCILE_INTERVAL_SECONDS: i64 = 300;

/// What:
///     `LAST_START_FAILURE_VALUE` is the registry value under the service's Parameters key
///     that holds the reason its last start failed.
/// Why:
///     The service writes the reason and setup reads it through this one shared name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_START_FAILURE_VALUE = 'LastStartFailure';
/// ```
pub const LAST_START_FAILURE_VALUE: &str = "LastStartFailure";

/// What:
///     `CONFIRM_POPUP_QUESTION_FLAG` is the hidden word the service passes `wfwc.exe` with one pop-up question number.
/// Why:
///     The service starts `wfwc.exe` with this shared word and the command accepts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIRM_POPUP_QUESTION_FLAG = '--confirm-popup-question';
/// ```
pub const CONFIRM_POPUP_QUESTION_FLAG: &str = "--confirm-popup-question";

/// What:
///     `PERMISSION_EXIT_ANSWERED` is `wfwc.exe`'s exit code after it applied a confirmed answer.
/// Why:
///     The service treats this code as an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_ANSWERED = 0;
/// ```
pub const PERMISSION_EXIT_ANSWERED: u32 = 0;

/// What:
///     `PERMISSION_EXIT_DECLINED` is `wfwc.exe`'s exit code when the person said no
///     or closed Windows' permission window.
/// Why:
///     A declined window decides nothing and is not a trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_DECLINED = 2;
/// ```
pub const PERMISSION_EXIT_DECLINED: u32 = 2;

/// What:
///     `PERMISSION_EXIT_FAILED` is `wfwc.exe`'s exit code when it could not ask or apply the answer.
/// Why:
///     The service logs only this code or an unknown one as trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_FAILED = 3;
/// ```
pub const PERMISSION_EXIT_FAILED: u32 = 3;
