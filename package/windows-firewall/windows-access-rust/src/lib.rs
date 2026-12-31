//! What:
//!     The Windows access of wfwc:
//!     firewall rules,
//!     program files in a folder,
//!     a file's product name and signature company,
//!     refused connections from the Security log,
//!     listening and running programs,
//!     App Paths,
//!     Start menu shortcuts,
//!     the BootId and the clock.
//! Why:
//!     Everything that can be a plain value or a plain function is tested on Linux,
//!     and the Windows calls are thin wrappers around them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `error.rs`:
//!   the one error value that keeps Windows' own message.
//! - `path_text.rs`:
//!   converting ordinary and `\\?\` verbatim Windows path text.
//! - `path_case.rs`:
//!   correcting a path's letter case to the case stored on disk and caching each answer.
//! - `device_map.rs`:
//!   mapping kernel device paths to drive-letter paths.
//! - `app_path_value.rs`:
//!   reading a program path out of one App Paths value.
//! - `version_value.rs`:
//!   version resource translations,
//!   queries and wide text decoding.
//! - `catalog_tag.rs`:
//!   uppercase hex member tags for catalog signature lookups.
//! - `registry_bytes.rs`:
//!   raw registry value bytes to a DWORD or text.
//! - `clock.rs`:
//!   wall clock time as signed Unix seconds.
//! - `listening_table.rs`:
//!   parsing the TCP and UDP owner tables into listeners.
//! - `listening_programs.rs`:
//!   turning raw socket rows into waiting programs,
//!   keeping rows whose program Windows will not name.
//! - `event_xml.rs`:
//!   reading event number,
//!   time and named data from event XML.
//! - `refused_connection.rs`:
//!   one refused connection from Security event 5157.
//! - `found_files.rs`:
//!   what a folder search gives back.
//! - `walk_through_folders.rs`:
//!   the steps of a search,
//!   and which links it follows.
//! - `folder_walk.rs`:
//!   program files in a folder and its subfolders,
//!   or at some places in it,
//!   with found and real paths.
//! - `firewall_rule.rs`:
//!   the plain firewall rule and its translation with the rule core's exact Windows rule.
//! - `firewall_protocol.rs`:
//!   mapping between the rule core's protocol enum and Windows' protocol number.
//! - `com.rs`:
//!   initializing the thread's COM apartment and turning COM errors into `AccessError`.
//! - `firewall_interfaces_com.rs`:
//!   reading and writing named adapter interfaces and account restrictions on one rule object.
//! - `firewall_windows.rs`:
//!   reading,
//!   adding,
//!   deleting and batch-changing Windows Firewall rules through COM.
//! - `firewall_policy_windows.rs`:
//!   reading whether Windows Firewall is on for each network and switching it on.
//! - `file_versions_windows.rs`:
//!   reading a file's product name from its version resource.
//! - `signature_windows.rs`:
//!   reading the company of a valid signature,
//!   embedded or through a catalog.
//! - `drive_mapping_windows.rs`:
//!   reading this PC's mounted device paths.
//! - `event_log_windows.rs`:
//!   reading recent refused connections and watching for new ones.
//! - `audit_windows.rs`:
//!   whether Windows records refused connections and switching that on or off.
//! - `process_windows.rs`:
//!   running programs and the image path of a process number.
//! - `listening_ports_windows.rs`:
//!   programs waiting on TCP and UDP ports.
//! - `app_paths_windows.rs`:
//!   programs Windows' App Paths list names.
//! - `start_menu_windows.rs`:
//!   programs Start menu shortcuts point at.
//! - `boot_id_windows.rs`:
//!   the number Windows gives each start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { AccessError } from './error.ts';
//! export { FirewallRule, RuleNotExpressible, WFWC_GROUP, firewallRuleFromWindowsRule, windowsRuleFromFirewallRule, firewallRuleMatchesWindowsRule, isWfwcRule, networksProfileMask, networksFromProfileMask } from './firewall_rule.ts';
//! export { programFilesInFolder, filesWithExtensionInFolder, PROGRAM_FILE_EXTENSION } from './folder_walk.ts';
//! export { parseEventXml, WindowsEvent } from './event_xml.ts';
//! export { RefusedConnection, ConnectionProtocol, REFUSED_CONNECTION_EVENT_ID, refusedConnectionFromEvent, recentRefusedQuery } from './refused_connection.ts';
//! export { ListeningProtocol, RawListener, parseTcp4Listeners, parseTcp6Listeners, parseUdp4Listeners, parseUdp6Listeners } from './listening_table.ts';
//! export { nowUnixSeconds, unixSecondsFromSystemTime } from './clock.ts';
//! export { DeviceMapping, driveLetterPath } from './device_map.ts';
//! export { appPathProgram } from './app_path_value.ts';
//! export { chooseTranslation, productNameQuery, stringFromWideUnits } from './version_value.ts';
//! export { catalogMemberTag } from './catalog_tag.ts';
//! export { dwordFromBytes, wideTextFromBytes } from './registry_bytes.ts';
//! // Windows only:
//! export { firewallRules, addFirewallRule, deleteFirewallRule, applyFirewallChanges } from './firewall_windows.ts';
//! export { productName } from './file_versions_windows.ts';
//! export { signatureCompany } from './signature_windows.ts';
//! export { recentRefusedConnections, RefusedConnectionWatch } from './event_log_windows.ts';
//! export { refusedConnectionsRecorded, setRefusedConnectionsRecorded } from './audit_windows.ts';
//! export { runningPrograms } from './process_windows.ts';
//! export { listeningPorts, ListeningPort } from './listening_ports_windows.ts';
//! export { appPathPrograms } from './app_paths_windows.ts';
//! export { startMenuPrograms } from './start_menu_windows.ts';
//! export { bootId } from './boot_id_windows.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `mod app_path_value` declares the file `src/app_path_value.rs`,
///     which reads a program path out of one App Paths value.
/// Why:
///     The quote stripping has no Windows call and is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as app_path_value from './app_path_value.ts';
/// ```
pub mod app_path_value;
/// What:
///     `mod blocking_rule_for_refusal` declares the file `src/blocking_rule_for_refusal.rs`,
///     which decides from the Windows rules and the event whether a rule stopped a refusal.
/// Why:
///     The decision has no Windows call,
///     so the service uses it on every refusal and the tests run on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as blocking_rule_for_refusal from './blocking_rule_for_refusal.ts';
/// ```
pub mod blocking_rule_for_refusal;
/// What:
///     `mod blocking_rule_matches` declares the file `src/blocking_rule_matches.rs`,
///     which compares one firewall rule's limits with one refused connection.
/// Why:
///     The comparison is pure,
///     so its port,
///     address and network branches are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as blocking_rule_matches from './blocking_rule_matches.ts';
/// ```
pub mod blocking_rule_matches;
/// What:
///     `mod catalog_tag` declares the file `src/catalog_tag.rs`,
///     which forms the uppercase hex member tag of a catalog signature lookup.
/// Why:
///     The formatting has no Windows call and is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as catalog_tag from './catalog_tag.ts';
/// ```
pub mod catalog_tag;
/// What:
///     `mod clock` declares the file `src/clock.rs`,
///     which gives the wall clock time as signed Unix seconds.
/// Why:
///     The service passes the same time value into rule-core's expiry checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as clock from './clock.ts';
/// ```
pub mod clock;
/// What:
///     `mod device_map` declares the file `src/device_map.rs`,
///     which maps kernel device paths to drive-letter paths.
/// Why:
///     Refused connections name programs by device path and the mapping is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as device_map from './device_map.ts';
/// ```
pub mod device_map;
/// What:
///     `mod error` declares the file `src/error.rs`,
///     which holds the crate's one error value.
/// Why:
///     Every module returns the same error value that keeps the operation and Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as error from './error.ts';
/// ```
pub mod error;
/// What:
///     `mod event_xml` declares the file `src/event_xml.rs`,
///     which reads event number,
///     time and named data from event XML.
/// Why:
///     Both the refusal reader and its Linux tests parse the same event XML text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as event_xml from './event_xml.ts';
/// ```
pub mod event_xml;
/// What:
///     `mod firewall_registry_rule` declares the file `src/firewall_registry_rule.rs`,
///     which parses one firewall rule value from the registry's pipe-separated text.
/// Why:
///     Policy rules are absent from COM and their text parsing is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as firewall_registry_rule from './firewall_registry_rule.ts';
/// ```
pub mod firewall_registry_rule;
/// What:
///     `mod firewall_rule` declares the file `src/firewall_rule.rs`,
///     which translates between the plain firewall rule and the rule core's exact `WindowsRule`.
/// Why:
///     It contains no Windows call,
///     so the translation and its refusals are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as firewall_rule from './firewall_rule.ts';
/// ```
pub mod firewall_rule;
/// What:
///     `mod folder_rights` declares the file `src/folder_rights.rs`,
///     which decides from one folder's owner and access entries who may change it.
/// Why:
///     The service and the commands share this one decision,
///     and it is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_rights from './folder_rights.ts';
/// ```
pub mod folder_rights;
/// What:
///     `mod folder_walk` declares the file `src/folder_walk.rs`,
///     which lists program files under a folder without looping on links.
/// Why:
///     Folder rules need every program under a folder and the walk is testable on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_walk from './folder_walk.ts';
/// ```
pub mod folder_walk;
/// What:
///     `mod found_files` declares the file `src/found_files.rs` with the result of a folder search.
/// Why:
///     The search and its steps both speak of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./found_files.ts`
/// ```
mod found_files;
/// What:
///     `mod links_a_folder_search_follows` declares the file `src/links_a_folder_search_follows.rs`,
///     which decides whether the search goes on behind a link.
/// Why:
///     A link in a decided folder must not pull Windows' own programs or a whole drive into the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./links_a_folder_search_follows`
/// ```
mod links_a_folder_search_follows;
/// What:
///     `mod listening_programs` declares the file `src/listening_programs.rs`,
///     which maps raw socket rows to programs waiting on ports.
/// Why:
///     Keeping an unnamed listener is plain logic tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as listening_programs from './listening_programs.ts';
/// ```
pub mod listening_programs;
/// What:
///     `mod listening_table` declares the file `src/listening_table.rs`,
///     which parses Windows TCP and UDP owner tables.
/// Why:
///     Its byte parsing is plain arithmetic and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as listening_table from './listening_table.ts';
/// ```
pub mod listening_table;
/// What:
///     `mod netsh_result` declares the file `src/netsh_result.rs`,
///     which decides a netsh delete run from its exit code and not its language.
/// Why:
///     The decision has no Windows call and is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./netsh_result`
/// ```
#[cfg(any(windows, test))]
mod netsh_result;
/// What:
///     `mod path_case` declares the file `src/path_case.rs`,
///     which corrects a path's letter case to the case stored on disk and remembers each answer.
/// Why:
///     The lists,
///     questions,
///     pop-up and stored rules show every path as Windows writes it on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as path_case from './path_case.ts';
/// ```
pub mod path_case;
/// What:
///     `mod path_text` declares the file `src/path_text.rs`,
///     which converts Windows path text between ordinary and verbatim forms.
/// Why:
///     Folder walking needs verbatim paths for long paths and plain paths for rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as path_text from './path_text.ts';
/// ```
pub mod path_text;
/// What:
///     `mod real_path` declares the file `src/real_path.rs`,
///     which finds the place a path leads to when links are followed.
/// Why:
///     The rules of Windows need the real path,
///     and a person wants to know where a linked folder leads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./real_path`
/// ```
mod real_path;
/// What:
///     `mod refused_connection` declares the file `src/refused_connection.rs`,
///     which turns Security event 5157 into a refused connection.
/// Why:
///     Its parsing needs no Windows call and is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as refused_connection from './refused_connection.ts';
/// ```
pub mod refused_connection;
/// What:
///     `mod registry_bytes` declares the file `src/registry_bytes.rs`,
///     which turns raw registry value bytes into a number or text.
/// Why:
///     BootId and App Paths share these conversions,
///     which are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as registry_bytes from './registry_bytes.ts';
/// ```
pub mod registry_bytes;
/// What:
///     `mod version_value` declares the file `src/version_value.rs`,
///     which holds version resource and wide-text helpers.
/// Why:
///     Version translation choices are plain logic tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as version_value from './version_value.ts';
/// ```
pub mod version_value;
/// What:
///     `mod walk_through_folders` declares the file `src/walk_through_folders.rs` with the steps of a folder search.
/// Why:
///     A search of a whole folder and a look at single places take the same steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./walk_through_folders.ts`
/// ```
mod walk_through_folders;

/// What:
///     `pub use app_path_value::app_path_program` passes the App Paths value reader.
/// Why:
///     Callers normalize one App Paths value through this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { appPathProgram } from './app_path_value.ts';
/// ```
pub use app_path_value::app_path_program;
/// What:
///     `pub use blocking_rule_for_refusal::{ ... }` passes the refusal rule-cause types and functions.
/// Why:
///     The service records and asks about refusals through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BlockCause, BlockingRule, BlockingRuleName, RefusedTraffic, blockCauseForRefusal, blockCauseForRefusalWithNames, stopsTraffic } from './blocking_rule_for_refusal.ts';
/// ```
pub use blocking_rule_for_refusal::{
    BlockCause,
    BlockingRule,
    BlockingRuleName,
    RefusedTraffic,
    block_cause_for_refusal,
    block_cause_for_refusal_with_names,
    is_default_block_filter_origin,
};
/// What:
///     `pub use blocking_rule_matches::stops_traffic` passes the rule-versus-connection comparison.
/// Why:
///     The decision code checks one rule's limits through this export.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { stopsTraffic } from './blocking_rule_matches.ts';
/// ```
pub use blocking_rule_matches::stops_traffic;
/// What:
///     `pub use catalog_tag::catalog_member_tag` passes the catalog member tag builder.
/// Why:
///     Tests and callers reach it through the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { catalogMemberTag } from './catalog_tag.ts';
/// ```
pub use catalog_tag::catalog_member_tag;
/// What:
///     `pub use clock::{ now_unix_seconds, unix_seconds_from_system_time }` passes the clock functions.
/// Why:
///     Callers read Unix seconds through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { nowUnixSeconds, unixSecondsFromSystemTime } from './clock.ts';
/// ```
pub use clock::{
    now_unix_seconds,
    unix_seconds_from_system_time,
};
/// What:
///     `pub use device_map::{ DeviceMapping, drive_letter_path }` passes the device mapping type and function.
/// Why:
///     Event log parsing and tests map device paths through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DeviceMapping, driveLetterPath } from './device_map.ts';
/// ```
pub use device_map::{
    DeviceMapping,
    drive_letter_path,
};
/// What:
///     `pub use error::AccessError` passes the crate's error value to callers at the crate root.
/// Why:
///     Callers import the short name once from the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AccessError } from './error.ts';
/// ```
pub use error::AccessError;
/// What:
///     `pub use event_xml::{ WindowsEvent, parse_event_xml }` passes the parsed event type and parser.
/// Why:
///     Callers read event XML through this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WindowsEvent, parseEventXml } from './event_xml.ts';
/// ```
pub use event_xml::{
    WindowsEvent,
    parse_event_xml,
};
/// What:
///     `pub use firewall_rule::{ ... }` passes the firewall rule type,
///     its refusal and translation functions to callers at the crate root.
/// Why:
///     Callers translate exact rules and compare firewall rules through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FirewallRule, RuleNotExpressible, WFWC_GROUP, firewallRuleFromWindowsRule, windowsRuleFromFirewallRule, firewallRuleMatchesWindowsRule, isWfwcRule, networksProfileMask, networksFromProfileMask } from './firewall_rule.ts';
/// ```
pub use firewall_rule::{
    FirewallRule,
    RuleNotExpressible,
    WFWC_GROUP,
    firewall_rule_from_windows_rule,
    firewall_rule_matches_windows_rule,
    is_wfwc_rule,
    networks_from_profile_mask,
    networks_profile_mask,
    windows_rule_from_firewall_rule,
};
/// What:
///     `pub use folder_rights::{ ... }` passes the one folder rights decision to callers.
/// Why:
///     Both the service and the commands judge a folder through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AccessEntry, FolderRights, TRUSTED_ACCOUNT_SIDS, accessIsTrustedOnly, ancestorFolderIsSafe, classifyFolderRights, folderIsAdminOnlyWritable, programFolderIsSafe, topFolderForeignWriter } from './folder_rights.ts';
/// ```
pub use folder_rights::{
    ACE_TYPE_ALLOW,
    ACE_TYPE_DENY,
    ANCESTOR_REPLACE_RIGHTS_MASK,
    AccessEntry,
    CREATOR_OWNER_SID,
    FolderRights,
    INHERIT_ONLY_ACE_FLAG,
    PROGRAM_READER_SIDS,
    REPLACE_RIGHTS_MASK,
    TRUSTED_ACCOUNT_SIDS,
    WRITE_RIGHTS_MASK,
    access_is_trusted_only,
    ancestor_folder_is_safe,
    classify_folder_rights,
    folder_is_admin_only_writable,
    is_trusted_account,
    program_folder_is_safe,
    top_folder_foreign_writer,
};
/// What:
///     `pub use folder_walk::{ ... }` passes the folder walk functions to callers at the crate root.
/// Why:
///     Callers list program files with the short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PROGRAM_FILE_EXTENSION, filesWithExtensionInFolder, programFilesAtPlaces, programFilesInFolder } from './folder_walk.ts';
/// ```
pub use folder_walk::{
    PROGRAM_FILE_EXTENSION,
    files_with_extension_in_folder,
    program_files_at_places,
    program_files_in_folder,
    program_files_in_folder_report,
    walk_files_with_extension,
};
/// What:
///     `pub use found_files::{ FolderWalk, FoundFile }` passes on the result of a folder search.
/// Why:
///     Callers hold it in a variable and name its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { FolderWalk, FoundFile } from './found_files.ts';
/// ```
pub use found_files::{
    FolderWalk,
    FoundFile,
};
/// What:
///     `pub use links_a_folder_search_follows::windows_folder` passes on where Windows itself is.
/// Why:
///     Before a folder with Windows in it is blocked,
///     the person reads that it is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { windowsFolder } from './links_a_folder_search_follows.ts';
/// ```
pub use links_a_folder_search_follows::windows_folder;
/// What:
///     `pub use listening_table::{ ... }` passes the listener row parser and its types.
/// Why:
///     Callers parse port tables through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ListeningProtocol, RawListener, parseTcp4Listeners, parseTcp6Listeners, parseUdp4Listeners, parseUdp6Listeners } from './listening_table.ts';
/// ```
pub use listening_table::{
    ListeningProtocol,
    RawListener,
    parse_tcp4_listeners,
    parse_tcp6_listeners,
    parse_udp4_listeners,
    parse_udp6_listeners,
};
/// What:
///     `pub use path_case::disk_case_path` passes the disk-case path corrector.
/// Why:
///     Callers reach the one cached path correction through this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { diskCasePath } from './path_case.ts';
/// ```
pub use path_case::disk_case_path;
/// What:
///     `pub use real_path::real_path_text` passes on the function that follows links.
/// Why:
///     The service and the commands ask the same question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { realPathText } from './real_path.ts';
/// ```
pub use real_path::real_path_text;
/// What:
///     `pub use refused_connection::{ ... }` passes the refused connection type and parser.
/// Why:
///     Callers read refused connections through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ConnectionProtocol, REFUSED_CONNECTION_EVENT_ID, RefusedConnection, recentRefusedQuery, refusedConnectionFromEvent } from './refused_connection.ts';
/// ```
pub use refused_connection::{
    ConnectionProtocol,
    REFUSED_CONNECTION_EVENT_ID,
    RefusedConnection,
    recent_refused_query,
    refused_connection_from_event,
};
/// What:
///     `pub use registry_bytes::{ dword_from_bytes, wide_text_from_bytes }` passes the registry byte readers.
/// Why:
///     BootId and App Paths share these conversions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { dwordFromBytes, wideTextFromBytes } from './registry_bytes.ts';
/// ```
pub use registry_bytes::{
    dword_from_bytes,
    wide_text_from_bytes,
};
/// What:
///     `pub use version_value::{ ... }` passes the version resource and wide-text helpers.
/// Why:
///     Callers and tests reach these helpers through the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { chooseTranslation, productNameQuery, stringFromWideUnits } from './version_value.ts';
/// ```
pub use version_value::{
    choose_translation,
    product_name_query,
    string_from_wide_units,
};

/// What:
///     `mod app_paths_windows` declares the file `src/app_paths_windows.rs`,
///     which lists the programs Windows' App Paths names.
/// Why:
///     Registry calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as app_paths_windows from './app_paths_windows.ts';
/// ```
#[cfg(windows)]
pub mod app_paths_windows;
/// What:
///     `mod audit_windows` declares the file `src/audit_windows.rs`,
///     which reads and changes whether Windows records refused connections.
/// Why:
///     The audit policy calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as audit_windows from './audit_windows.ts';
/// ```
#[cfg(windows)]
pub mod audit_windows;
/// What:
///     `mod boot_id_windows` declares the file `src/boot_id_windows.rs`,
///     which reads Windows' BootId registry value.
/// Why:
///     The registry call is Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as boot_id_windows from './boot_id_windows.ts';
/// ```
#[cfg(windows)]
pub mod boot_id_windows;
/// What:
///     `mod com` declares the internal file `src/com.rs`,
///     which initializes this thread's COM apartment and turns COM and Win32 error codes into `AccessError`.
/// Why:
///     Every Windows module that calls COM or a Win32 function asks this one file for the apartment and the error mapping,
///     and it compiles only on Windows because it calls the Win32 API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./com`, loaded only when process.platform === 'win32'.
/// ```
#[cfg(windows)]
mod com;
/// What:
///     `mod drive_mapping_windows` declares the file `src/drive_mapping_windows.rs`,
///     which reads this PC's mounted device paths.
/// Why:
///     Event 5157's device paths are mapped with Windows' own device list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as drive_mapping_windows from './drive_mapping_windows.ts';
/// ```
#[cfg(windows)]
mod drive_mapping_windows;
/// What:
///     `mod event_log_windows` declares the file `src/event_log_windows.rs`,
///     which reads and watches refused connections from the Security log.
/// Why:
///     Event log calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as event_log_windows from './event_log_windows.ts';
/// ```
#[cfg(windows)]
pub mod event_log_windows;
/// What:
///     `mod file_versions_windows` declares the file `src/file_versions_windows.rs`,
///     which reads a file's product name from its version resource.
/// Why:
///     Reading version resources calls Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as file_versions_windows from './file_versions_windows.ts';
/// ```
#[cfg(windows)]
pub mod file_versions_windows;
/// What:
///     `mod firewall_address` declares the file `src/firewall_address.rs`,
///     which canonicalizes Windows Firewall remote address text.
/// Why:
///     Windows rewrites address forms when a rule is added,
///     and reading must give the WindowsRule that was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_address`
/// ```
mod firewall_address;
/// What:
///     `mod firewall_apply_windows` declares the file `src/firewall_apply_windows.rs`,
///     which applies batch changes,
///     verifies only touched rules and takes back only its own steps.
/// Why:
///     Foreign rule changes meanwhile must never be undone or treated as errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_apply_windows`
/// ```
#[cfg(windows)]
mod firewall_apply_windows;
/// What:
///     `mod firewall_change_check_windows` declares the file `src/firewall_change_check_windows.rs`,
///     which checks only touched rules and takes back only this call's steps.
/// Why:
///     Verification and rollback stay separate from the batch orchestration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_change_check_windows`
/// ```
#[cfg(windows)]
mod firewall_change_check_windows;
/// What:
///     `mod firewall_interfaces_com` declares the file `src/firewall_interfaces_com.rs`,
///     which reads and writes named adapter interfaces and account restrictions on one rule object.
/// Why:
///     It keeps the rule property file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_interfaces_com`
/// ```
#[cfg(windows)]
mod firewall_interfaces_com;
/// What:
///     `mod firewall_netsh_windows` declares the file `src/firewall_netsh_windows.rs`,
///     which runs one netsh delete script with its full path and no window.
/// Why:
///     Fast removal through netsh keeps its process and script handling in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_netsh_windows`
/// ```
#[cfg(windows)]
mod firewall_netsh_windows;
/// What:
///     `mod firewall_policy_windows` declares the file `src/firewall_policy_windows.rs`,
///     which reads firewall profile state and switches the firewall on.
/// Why:
///     Commands say when the firewall is off and setup offers switching it on after consent.
#[cfg(windows)]
mod firewall_policy_windows;
/// What:
///     `mod firewall_properties_com` declares the file `src/firewall_properties_com.rs`,
///     which reads and writes every property of one COM firewall rule object.
/// Why:
///     The firewall functions share one property reader and writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_properties_com`
/// ```
#[cfg(windows)]
mod firewall_properties_com;
/// What:
///     `mod firewall_protocol` declares the file `src/firewall_protocol.rs`,
///     which maps between the rule core's protocol enum and Windows' protocol number.
/// Why:
///     It keeps the firewall rule file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_protocol`
/// ```
mod firewall_protocol;
/// What:
///     `mod firewall_registry_windows` declares the file `src/firewall_registry_windows.rs`,
///     which reads local and policy firewall rule values from the registry.
/// Why:
///     The event's origin and the policy rules come from those two registry keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_registry_windows`
/// ```
#[cfg(windows)]
mod firewall_registry_windows;
/// What:
///     `mod firewall_removal_criteria` declares the internal file `src/firewall_removal_criteria.rs`,
///     which builds the exact netsh criteria text of one rule and decides when that text is safe.
/// Why:
///     Planning exact netsh deletion needs criteria text that matches only the selected rule,
///     and the decision is pure and tested on Linux without Windows calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_removal_criteria`
/// ```
#[cfg(any(windows, test))]
mod firewall_removal_criteria;
/// What:
///     `mod firewall_removal_plan` declares the file `src/firewall_removal_plan.rs`,
///     which chooses name,
///     exact netsh or exact COM removal for each rule.
/// Why:
///     The choice is pure and tested on Linux without Windows calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_removal_plan`
/// ```
#[cfg(any(windows, test))]
mod firewall_removal_plan;
/// What:
///     `mod firewall_rollback` declares the file `src/firewall_rollback.rs`,
///     which builds the error a failed firewall batch returns when taking back fails.
/// Why:
///     The error must keep the first Windows message and name any rule left changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./firewall_rollback`
/// ```
#[cfg(any(windows, test))]
mod firewall_rollback;
/// What:
///     `mod firewall_windows` declares the file `src/firewall_windows.rs`,
///     which reads,
///     adds,
///     deletes and batch-changes firewall rules through COM.
/// Why:
///     Firewall changes call Windows only and are tested on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as firewall_windows from './firewall_windows.ts';
/// ```
#[cfg(windows)]
pub mod firewall_windows;
/// What:
///     `mod folder_access_windows` declares the file `src/folder_access_windows.rs`,
///     which reads a path's owner and entries and decides its folder trust on Windows.
/// Why:
///     The service and the commands use this one Windows read and shared decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_access_windows from './folder_access_windows.ts';
/// ```
#[cfg(windows)]
pub mod folder_access_windows;
/// What:
///     `pub mod folder_identity_windows` tells one folder from another at the same path.
/// Why:
///     The service watches folders,
///     and one can be replaced by another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_identity_windows from './folder_identity_windows.ts';
/// ```
#[cfg(windows)]
pub mod folder_identity_windows;
/// What:
///     `mod known_folder_windows` declares the file `src/known_folder_windows.rs`,
///     which asks Windows for ProgramData,
///     Program Files and LocalAppData.
/// Why:
///     Raised programs and the service must not take these folders from user environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as known_folder_windows from './known_folder_windows.ts';
/// ```
#[cfg(windows)]
pub mod known_folder_windows;
/// What:
///     `mod listening_ports_windows` declares the file `src/listening_ports_windows.rs`,
///     which lists programs waiting on TCP and UDP ports.
/// Why:
///     The IP Helper calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as listening_ports_windows from './listening_ports_windows.ts';
/// ```
#[cfg(windows)]
pub mod listening_ports_windows;
/// What:
///     `mod process_windows` declares the file `src/process_windows.rs`,
///     which lists running programs and reads one process's image path.
/// Why:
///     The process calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as process_windows from './process_windows.ts';
/// ```
#[cfg(windows)]
pub mod process_windows;
/// What:
///     `mod services_windows` declares the file `src/services_windows.rs`,
///     which names the Windows services running in each process.
/// Why:
///     The service control manager calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as services_windows from './services_windows.ts';
/// ```
#[cfg(windows)]
mod services_windows;
/// What:
///     `mod signature_name_windows` declares the file `src/signature_name_windows.rs`,
///     which reads one name attribute of a signer certificate.
/// Why:
///     Organization and common name lookups share the certificate name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./signature_name_windows`
/// ```
#[cfg(windows)]
mod signature_name_windows;
/// What:
///     `mod signature_windows` declares the file `src/signature_windows.rs`,
///     which reads the company of a valid signature,
///     embedded or through a catalog.
/// Why:
///     Signature checks call Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as signature_windows from './signature_windows.ts';
/// ```
#[cfg(windows)]
pub mod signature_windows;
/// What:
///     `mod start_menu_windows` declares the file `src/start_menu_windows.rs`,
///     which lists the programs Start menu shortcuts point at.
/// Why:
///     Shell link calls are Windows only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as start_menu_windows from './start_menu_windows.ts';
/// ```
#[cfg(windows)]
pub mod start_menu_windows;

/// What:
///     `pub use app_paths_windows::app_path_programs` passes the App Paths reader.
/// Why:
///     Callers list App Paths programs through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { appPathPrograms } from './app_paths_windows.ts';
/// ```
#[cfg(windows)]
pub use app_paths_windows::app_path_programs;
/// What:
///     `pub use audit_windows::{ refused_connections_recorded, set_refused_connections_recorded }`
///     passes the audit setting functions.
/// Why:
///     Callers check and switch recording through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { refusedConnectionsRecorded, setRefusedConnectionsRecorded } from './audit_windows.ts';
/// ```
#[cfg(windows)]
pub use audit_windows::{
    refused_connections_recorded,
    set_refused_connections_recorded,
};
/// What:
///     `pub use boot_id_windows::boot_id` passes the BootId reader.
/// Why:
///     Callers get Windows' current boot number through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bootId } from './boot_id_windows.ts';
/// ```
#[cfg(windows)]
pub use boot_id_windows::boot_id;
/// What:
///     `pub use event_log_windows::{ RefusedConnectionWatch, recent_refused_connections }`
///     passes the recent refusal reader and the watch type.
/// Why:
///     Callers read recent refusals and receive new ones through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RefusedConnectionWatch, recentRefusedConnections } from './event_log_windows.ts';
/// ```
#[cfg(windows)]
pub use event_log_windows::{
    RefusedConnectionWatch,
    recent_refused_connections,
};
/// What:
///     `pub use file_versions_windows::product_name` passes the product name reader.
/// Why:
///     Callers read a file's product name through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { productName } from './file_versions_windows.ts';
/// ```
#[cfg(windows)]
pub use file_versions_windows::product_name;
/// What:
///     `pub use firewall_policy_windows::{ FirewallPolicyState, FirewallSwitchOutcome, firewall_policy_state, switch_firewall_on }`
///     passes the firewall profile state,
///     switch outcome and switch-on call at the crate root.
/// Why:
///     Commands and setup call these names directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FirewallPolicyState, FirewallSwitchOutcome, firewallPolicyState, switchFirewallOn } from './firewall_policy_windows.ts';
/// ```
#[cfg(windows)]
pub use firewall_policy_windows::{
    FirewallPolicyState,
    FirewallSwitchOutcome,
    firewall_policy_state,
    switch_firewall_on,
};
/// What:
///     `pub use firewall_registry_windows::{ FirewallRegistry, firewall_rules_with_policy, read_firewall_registry }`
///     passes the registry rule reader,
///     the combined local-and-policy reader and its result type on Windows.
/// Why:
///     The service refreshes its rule cache through the registry reader,
///     and commands read policy rules beside local rules for allow and rule changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FirewallRegistry, firewallRulesWithPolicy, readFirewallRegistry } from './firewall_registry_windows.ts';
/// ```
#[cfg(windows)]
pub use firewall_registry_windows::{
    FirewallRegistry,
    firewall_rules_with_policy,
    read_firewall_registry,
};
/// What:
///     `pub use firewall_windows::{ ... }` passes the Windows firewall functions to the crate root.
/// Why:
///     Callers add,
///     delete and batch-change rules through these names on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { addFirewallRule, applyFirewallChanges, applyFirewallChangesWithProgress, deleteFirewallRule, firewallRules } from './firewall_windows.ts';
/// ```
#[cfg(windows)]
pub use firewall_windows::{
    add_firewall_rule,
    apply_firewall_changes,
    apply_firewall_changes_with_progress,
    delete_firewall_rule,
    firewall_rules,
};
/// What:
///     `pub use folder_access_windows::{ FolderState, inspect_dacl, inspect_folder_state, path_is_admin_only_folder }`
///     passes the one Windows folder read and admin-only check.
/// Why:
///     Callers read owner and rights and ask the admin-only question with these short names on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FolderState, inspectDacl, inspectFolderState, pathIsAdminOnlyFolder } from './folder_access_windows.ts';
/// ```
#[cfg(windows)]
pub use folder_access_windows::{
    FolderState,
    inspect_dacl,
    inspect_folder_state,
    path_is_admin_only_folder,
};
/// What:
///     `pub use known_folder_windows::{ local_app_data_folder, program_data_folder, program_files_folder }`
///     passes the Windows known-folder lookups.
/// Why:
///     Callers ask Windows for these folders through these names on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { localAppDataFolder, programDataFolder, programFilesFolder } from './known_folder_windows.ts';
/// ```
#[cfg(windows)]
pub use known_folder_windows::{
    local_app_data_folder,
    program_data_folder,
    program_files_folder,
};
/// What:
///     `pub use listening_ports_windows::listening_ports` passes the Windows listening port reader.
/// Why:
///     Callers list programs waiting on ports through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { listeningPorts } from './listening_ports_windows.ts';
/// ```
#[cfg(windows)]
pub use listening_ports_windows::listening_ports;
/// What:
///     `pub use listening_programs::{ ListeningPort, ListeningProgram }` passes the listener rows and program kind.
/// Why:
///     These types are available on every platform because the row mapping is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ListeningPort, ListeningProgram } from './listening_programs.ts';
/// ```
pub use listening_programs::{
    ListeningPort,
    ListeningProgram,
};
/// What:
///     `pub use process_windows::running_programs` passes the running programs reader.
/// Why:
///     Callers list running programs through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runningPrograms } from './process_windows.ts';
/// ```
#[cfg(windows)]
pub use process_windows::running_programs;
/// What:
///     `pub use signature_windows::signature_company` passes the signature company reader.
/// Why:
///     Callers read a valid signature's company through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { signatureCompany } from './signature_windows.ts';
/// ```
#[cfg(windows)]
pub use signature_windows::signature_company;
/// What:
///     `pub use start_menu_windows::start_menu_programs` passes the Start menu programs reader.
/// Why:
///     Callers list Start menu shortcut targets through this name on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { startMenuPrograms } from './start_menu_windows.ts';
/// ```
#[cfg(windows)]
pub use start_menu_windows::start_menu_programs;

/// What:
///     `SYSTEM_TEST_LOCK` serializes Windows tests that change firewall or audit state.
/// Why:
///     Two tests toggling the system audit setting at once would see each other's change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const systemTestLock = new Mutex();
/// ```
#[cfg(all(test, windows))]
pub(crate) static SYSTEM_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
