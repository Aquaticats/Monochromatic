//! What:
//!     The runtime event,
//!     pending change and runtime state types.
//! Why:
//!     The runtime loop stays under the repository line limit with these types in a sibling file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RuntimeEvent = ...;
//! export class Runtime { ... }
//! ```

/// What:
///     `PendingChange` is one observed change waiting for the runtime thread to apply it.
/// Why:
///     Slow folder and signature reads finish on a worker and return here with progress already sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingChange = { request: Request; observed: ObservedTarget; folderScan: PresentFile[] | null; signatureCache: SignatureCacheEntry[]; reply: Sender<JobReply>; cancelled: AtomicBool };
/// ```
pub struct PendingChange {
    /// The changing request the person sent.
    pub request: wfwc_service_messages::Request,
    /// What the worker observed for the target.
    pub observed: crate::changes_types::ObservedTarget,
    /// The folder scan when the target is a folder.
    pub folder_scan: Option<Vec<wfwc_rule_core::PresentFile>>,
    /// The signature cache rows the worker read.
    pub signature_cache: Vec<crate::data::SignatureCacheEntry>,
    /// The sender for the client's final reply.
    pub reply: std::sync::mpsc::Sender<crate::win::pipe::JobReply>,
    /// Whether the client left before the change began.
    pub cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The raw connected handle for checking the client is still there.
    pub client_handle: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
/// What:
///     `RuntimeEvent` is every wake-up the runtime loop handles.
/// Why:
///     One event type lets clients,
///     notices,
///     refusals and stop requests share one ordered loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuntimeEvent = { kind: 'pipe'; job: PipeJob } | { kind: 'folder_notice'; path: string }
///   | { kind: 'refusals'; connections: RefusedConnection[] } | { kind: 'refusal_watch_failed'; message: string }
///   | { kind: 'stop' };
/// ```
pub enum RuntimeEvent {
    /// One decoded pipe request with its reply sender.
    Pipe {
        /// The decoded request job waiting for its reply.
        job: Box<crate::win::pipe::PipeJob>,
    },
    /// One folder change notice carrying a path hint.
    FolderNotice {
        /// The path hint Windows reported.
        path: String,
    },
    /// New refused connections read from Windows Security event 5157.
    Refusals {
        /// The refused connections read in one batch.
        connections: Vec<wfwc_windows_access::RefusedConnection>,
    },
    /// The refusal watch could not continue.
    RefusalWatchFailed {
        /// The plain failure text for the event log.
        message: String,
    },
    /// A worker finished observing a change and it is ready to apply on the runtime thread.
    ChangeReady {
        /// The observed change waiting for the runtime thread.
        change: Box<PendingChange>,
    },
    /// A worker finished scanning one watched folder.
    FolderScanDone {
        /// The scanned folder root.
        folder: wfwc_rule_core::WindowsPath,
        /// The scan result or its error text.
        result: Result<
            (
                Vec<wfwc_rule_core::PresentFile>,
                Vec<wfwc_rule_core::WindowsPath>,
            ),
            String,
        >,
        /// The signature cache rows the worker read.
        signature_cache: Vec<crate::data::SignatureCacheEntry>,
        /// The Unix time the scan was started for.
        now_unix_seconds: i64,
    },
    /// The folder watcher reported lost or failed notices and every folder should be checked.
    FoldersRescan,
    /// The service should look at its timers and answers now (power resume or clock change).
    Wake,
    /// The service is stopping.
    Stop,
    /// The pop-up worker finished with one answer line or one plain failure.
    PopupFinished {
        /// The question number the worker was started for.
        number: u64,
        /// The one answer line,
        /// or why no answer exists.
        result: Result<String, String>,
    },
    /// The permission launcher ended without its answer being applied.
    PermissionFinished {
        /// The question number the launcher was started for.
        number: u64,
        /// Whether the launcher started and ended normally;
        /// a closed permission window is still no answer.
        result: Result<(), String>,
    },
    /// A worker finished rechecking the pop-up file's stamp off the runtime thread.
    PopupFileChecked {
        /// The question number the check belongs to.
        number: u64,
        /// The checked stamp and the worker's signature cache rows,
        /// or the plain failure text.
        result: Result<
            (
                crate::popup_types::PopupFileStamp,
                Vec<crate::data::SignatureCacheEntry>,
            ),
            String,
        >,
    },
    /// A worker finished reading today's recent refused connections from the Security log.
    RecentRefusalsLoaded {
        /// The local day word the rows belong to.
        day: String,
        /// Windows' outbound and network state when read,
        /// when it could be read.
        context: Option<crate::refusal_cause::RefusalContext>,
        /// Prepared stopped rows or the event log failure text.
        entries: Result<Vec<wfwc_service_messages::StoppedEntry>, String>,
        /// The Unix time the read finished.
        now: i64,
    },
}
/// What:
///     `Runtime` holds the core,
///     state file path,
///     watcher,
///     waiters and periodic bookkeeping.
/// Why:
///     All service state lives on the one runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Runtime { core: ServiceCore; statePath: string; sender: Sender; ... }
/// ```
pub struct Runtime {
    /// The pure decision state.
    pub core: crate::core::ServiceCore,
    /// The one state file the service owns.
    pub state_path: std::path::PathBuf,
    /// The event sender watcher notices and pipe jobs use.
    pub sender: std::sync::mpsc::Sender<RuntimeEvent>,
    /// The Windows start number read at start.
    pub boot_id: u32,
    /// The active folder watcher over current watch roots,
    /// when one could start.
    pub watcher: Option<crate::win::watch::FolderWatcher>,
    /// The time of the last reconciliation attempt.
    pub last_reconcile_unix: i64,
    /// The time state was last written.
    pub last_save_unix: i64,
    /// Whether the persistent state changed since the last write.
    pub dirty: bool,
    /// Whether a folder scan worker is already running.
    pub scan_in_progress: bool,
    /// The state of the startup recent-refusal worker.
    pub refusal_seed: crate::startup_seed_state::SeedState,
    /// The Unix moment the live refusal watch began,
    /// so the log counts only refusals older than it.
    pub refusal_watch_started_unix: i64,
    /// Active troubles already logged once.
    pub troubles: crate::trouble::Troubles,
    /// The one pop-up window currently standing,
    /// if one is.
    pub active_popup: Option<ActivePopup>,
    /// The permission launcher currently waiting for Windows' permission window.
    pub permission_launcher: Option<PermissionLauncher>,
    /// The question whose file is being checked on a worker before its window starts.
    pub pending_popup_start: Option<PendingPopupStart>,
    /// The finished answer whose file is being checked on a worker before it is applied.
    pub pending_popup_answer: Option<PendingPopupAnswer>,
    /// Rule origins already tried for one registry refresh,
    /// so a third-party filter origin is not refreshed on every refusal batch.
    pub checked_unknown_origins: Vec<String>,
}

/// What:
///     `PendingPopupStart` holds the question and session waiting for the worker's file check.
/// Why:
///     A slow signature read must not block the runtime loop while the window is prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingPopupStart = { number: number; event: UndecidedEvent; sessionId: number };
/// ```
pub struct PendingPopupStart {
    /// The question number assigned when the refusal was queued.
    pub number: u64,
    /// The refused event the question asks about.
    pub event: wfwc_service_messages::UndecidedEvent,
    /// The eligible session that will show the window.
    pub session_id: u32,
}

/// What:
///     `PendingPopupAnswer` holds the parsed answer and its question while the file is checked again.
/// Why:
///     The second look runs on a worker so a large program's first signature read cannot stall the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingPopupAnswer = { number: number; event: UndecidedEvent; signer: string | null;
///   stamp: PopupFileStamp; answer: PopupAnswer; sessionId: number };
/// ```
pub struct PendingPopupAnswer {
    /// The question number the answer belongs to.
    pub number: u64,
    /// The refused event the answer was made for.
    pub event: wfwc_service_messages::UndecidedEvent,
    /// The signer the service checked when it asked.
    pub signer: Option<String>,
    /// The file stamp the service recorded when it asked.
    pub stamp: crate::popup_types::PopupFileStamp,
    /// The answer parsed from the window's one line.
    pub answer: crate::popup_answer::PopupAnswer,
    /// The session that showed the window.
    pub session_id: u32,
}

/// What:
///     `ActivePopup` is the one window standing for a question,
///     with the file stamp and signer the service checked when it asked.
/// Why:
///     The answer is checked against these values and the process is ended when the question ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActivePopup = { number: number; event: UndecidedEvent; signer: string | null;
///   stamp: PopupFileStamp; deadline_unix_seconds: number; process: number; session_id: number };
/// ```
pub struct ActivePopup {
    /// The question number assigned when the refusal was queued.
    pub number: u64,
    /// The refused event the question asks about.
    pub event: wfwc_service_messages::UndecidedEvent,
    /// The signer the service checked for the window.
    pub signer: Option<String>,
    /// The file stamp the service observed when the question was made.
    pub stamp: crate::popup_types::PopupFileStamp,
    /// The Unix time in seconds after which the service ends this window;
    /// `i64` matches the service clock.
    pub deadline_unix_seconds: i64,
    /// The raw Win32 process handle value;
    /// `usize` can cross the runtime fields without another handle wrapper.
    pub process: usize,
    /// The session that shows the window.
    pub session_id: u32,
}

/// What:
///     `PermissionLauncher` is the process asking Windows' permission window for one question.
/// Why:
///     The runtime ends it if the service stops or the person signs out while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PermissionLauncher = { number: number; process: number; deadline_unix_seconds: number; session_id: number };
/// ```
pub struct PermissionLauncher {
    /// The question number the permission command receives.
    pub number: u64,
    /// The raw Win32 process handle value.
    pub process: usize,
    /// The Unix time in seconds after which the launcher is ended.
    pub deadline_unix_seconds: i64,
    /// The session whose active user the launcher asked.
    pub session_id: u32,
}
