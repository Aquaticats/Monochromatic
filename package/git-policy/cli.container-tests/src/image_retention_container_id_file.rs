//! What:
//!  The ID file one gate container's client writes,
//!  the bounded wait for that ID and the lines that put it in front of the container's output.
//! Why:
//!  `podman run --cidfile` writes the file once the container exists and before its command runs,
//!  while a client that fails creates no container and a client that ends early must not hold the wait.
//!  The wait stops at its deadline or when the client settles,
//!  and an unreadable ID file is a refusal rather than an unnamed container.
//!  Captured from `package/git-policy/cli/bin/native-gate-container-id-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waited = await containerIdWhenWritten({ cidFile, ended: running });
//! await announceContainerId({ identity, cidFile, running, onStarted });
//! ```

/// Import the ID-file refusal and its branch records.
///
/// What:
///     `ImageRetentionRefusal::IdFileUnreadable` is the refusal an unreadable ID file raises.
/// Why:
///     a gate that cannot read its own evidence must not report an unnamed container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(`The ID file ${cidFile} ... could not be read ...`);
/// ```
use crate::image_retention_refusal::ImageRetentionRefusal;
/// Import the identity record and the three lines the announcement can print.
///
/// What:
///     `GateContainerIdentity` carries the role,
///     name and label;
///     the three line builders render the written,
///     client-ended and deadline messages.
/// Why:
///     these lines name the container and what remains to stop it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateContainerIdLineOf, gateContainerNoIdLineOf, gateContainerNotCreatedLineOf } from './native-gate-container-identity.ts';
/// ```
use crate::image_retention_gate_identity::{
    GateContainerIdentity,
    gate_container_id_line_of,
    gate_container_no_id_line_of,
    gate_container_not_created_line_of,
};
/// Import the existing ECMAScript whitespace trimmer for the ID file text.
///
/// What:
///     `javascript_trimmed` removes JavaScript whitespace from both ends;
///     its sibling `str::trim` differs on U+FEFF and U+0085.
/// Why:
///     the captured source trims the ID file with JavaScript rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readFile(cidFile, 'utf8')).trim()
/// ```
use crate::installation_javascript_text::javascript_trimmed;
/// Import the standard future trait for the injectable interval seam and callbacks.
///
/// What:
///     `Future` is the value a closure or async block returns when awaited.
/// Why:
///     the wait race selects between the client settlement and one interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.race([ended, interval]);
/// ```
use std::future::Future;
/// Import the operating-system error kind and result types.
///
/// What:
///     `io::ErrorKind::NotFound` is the missing-file answer,
///     and `std::fs::read` returns bytes or an operating-system error.
/// Why:
///     an absent ID file is not a failure while any other read error is a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await readFile(cidFile, 'utf8'); } catch (error) { if (isMissing(error)) return []; throw ...; }
/// ```
use std::io;
/// Import path types for the ID file.
///
/// What:
///     `Path` borrows the ID file path;
///     its sibling `&str` would lose platform path handling.
/// Why:
///     callers pass an evidence-directory path without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CidFile = string;
/// ```
use std::path::Path;
/// Import duration and monotonic clock types for the default interval.
///
/// What:
///     `Duration` holds one interval length;
///     `Instant` holds a monotonic clock reading.
/// Why:
///     the default wait sleeps through tokio and computes remaining milliseconds from one start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + deadlineMilliseconds;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Milliseconds the gate waits for a container's ID to reach its ID file.
///
/// What:
///     carries the TypeScript `containerIdDeadlineMilliseconds` value of 120,000 ms.
/// Why:
///     podman writes the ID before the container's command starts,
///     so this long a wait means podman stopped answering,
///     after which the name and label remain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerIdDeadlineMilliseconds = 120_000;
/// ```
pub const CONTAINER_ID_DEADLINE_MILLISECONDS: u64 = 120_000;

/// Milliseconds between two looks at a container's ID file.
///
/// What:
///     the captured poll interval of 25 ms.
/// Why:
///     the wait checks the file before each interval and never sleeps past the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerIdPollMilliseconds = 25;
/// ```
const CONTAINER_ID_POLL_MILLISECONDS: u64 = 25;

/// What one wait for a container's ID found.
///
/// What:
///     `ContainerIdWait` has the variants `Written`,
///     `ClientEnded` and `Deadline`;
///     its sibling a string kind with an optional ID would allow impossible pairs.
/// Why:
///     the announcement and its callers act differently on each outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerIdWait =
///   | { kind: 'written'; id: string }
///   | { kind: 'client-ended' }
///   | { kind: 'deadline' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainerIdWait {
    /// The client wrote an ID,
    /// without the trailing newline.
    Written {
        /// The trimmed container ID text.
        id: String,
    },
    /// The client settled before writing an ID,
    /// so it created no container.
    ClientEnded,
    /// The wait used its whole bound without an ID.
    Deadline,
}

/// Reads the captured kind word of this wait outcome for a fixture comparison.
impl ContainerIdWait {
    /// The captured kind word of this wait outcome.
    ///
    /// What:
    ///     returns `written`,
    ///     `client-ended` or `deadline`.
    /// Why:
    ///     fixture replay compares the outcome kind with the captured JSON.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waited.kind
    /// ```
    pub fn kind(&self) -> &'static str {
        // What: Match each outcome to its TypeScript kind spelling.
        // Why:  the fixture stores this word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind;
        // ```
        match self {
            ContainerIdWait::Written {
                id: _,
            } => {
                return "written";
            }
            ContainerIdWait::ClientEnded => {
                return "client-ended";
            }
            ContainerIdWait::Deadline => {
                return "deadline";
            }
        }
    }

    /// The container ID when the outcome is `Written`.
    ///
    /// What:
    ///     lends the trimmed ID for a written outcome and nothing otherwise.
    /// Why:
    ///     callers record the ID without re-matching the enum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waited.kind === 'written' ? waited.id : undefined
    /// ```
    pub fn id(&self) -> Option<&str> {
        // What: Match only the written variant to its owned ID.
        // Why:  the other outcomes carry no ID.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.kind !== 'written') return undefined;
        // return this.id;
        // ```
        match self {
            ContainerIdWait::Written {
                id,
            } => {
                return Some(id.as_str());
            }
            ContainerIdWait::ClientEnded | ContainerIdWait::Deadline => {
                return None;
            }
        }
    }
}

/// Read the ID one client wrote to its ID file.
///
/// What:
///     returns `Ok(None)` for a missing or whitespace-only file,
///     `Ok(Some(id))` for trimmed text,
///     and the ID-file refusal for any other read error.
/// Why:
///     an absent file is a client that has not created its container yet,
///     while a directory or unreadable file must fail the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readContainerId(cidFile) {
///   try {
///     const id = (await readFile(cidFile, 'utf8')).trim();
///     return id === '' ? [] : [id];
///   } catch (error) {
///     if (isMissing(error)) return [];
///     throw new NativeVerificationError(`The ID file ${cidFile} ...: ${String(error)}`);
///   }
/// }
/// ```
fn read_container_id(cid_file: &Path) -> Result<Option<String>, ImageRetentionRefusal> {
    // What: `bytes` is the file content or the read error.
    // Why:  reading bytes then decoding lossily matches Node's UTF-8 replacement on malformed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await readFile(cidFile);
    // ```
    let bytes: Vec<u8> = match std::fs::read(cid_file) {
        Ok(content) => content,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(None);
            }
            return Err(ImageRetentionRefusal::IdFileUnreadable {
                cid_file: cid_file.to_string_lossy().into_owned(),
                detail: error.to_string(),
            });
        }
    };
    // What: `text` owns the decoded content with replacement for invalid bytes.
    // Why:  the trim helper borrows a string that outlives the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = bytes.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    // What: `id` borrows the text without JavaScript whitespace.
    // Why:  Podman's trailing newline and surrounding whitespace are not part of the ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = text.trim();
    // ```
    let id: &str = javascript_trimmed(text.as_str());
    if id.is_empty() {
        return Ok(None);
    }
    return Ok(Some(id.to_owned()));
}

/// Which side ended one turn of the wait.
///
/// What:
///     `WaitRace` has variants `ClientSettled` and `IntervalElapsed`;
///     its sibling a boolean would hide which branch won.
/// Why:
///     the client winning the race takes one last look before reporting no container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'client-settled' | 'waited'
/// ```
enum WaitRace {
    /// The client's future finished.
    ClientSettled,
    /// One interval finished first.
    IntervalElapsed,
}

/// Wait,
/// bounded,
/// for a container's client to write its ID,
/// and stop waiting the moment the client settles.
///
/// What:
///     reads the file before each wait,
///     computes the remaining milliseconds from the monotonic start,
///     races one interval against the client future with the client first,
///     and takes one last look when the client settles.
/// Why:
///     a fast client's ID is never lost and a client that ended early never holds the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function containerIdWhenWritten({ cidFile, ended, deadlineMilliseconds = 120_000, wait = waitUntil }) { ... }
/// ```
pub async fn container_id_when_written(
    cid_file: &Path,
    ended: impl Future<Output = ()>,
    deadline_milliseconds: u64,
) -> Result<ContainerIdWait, ImageRetentionRefusal> {
    // What: `started` is the monotonic instant this wait began.
    // Why:  remaining time is measured from here rather than a wall clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = performance.now();
    // ```
    let started: Instant = Instant::now();
    // What: `now` reads elapsed whole milliseconds from `started`.
    // Why:  the injectable wait helper takes a clock closure alongside the interval closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = () => Date.now() - start;
    // ```
    let mut now = || -> u64 {
        return u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    };
    return container_id_when_written_with(
        cid_file,
        ended,
        deadline_milliseconds,
        |milliseconds: u64| return async move {
            tokio::time::sleep(Duration::from_millis(milliseconds)).await;
        },
        &mut now,
    )
    .await;
}

/// Wait for one container ID with injectable interval and clock seams.
///
/// What:
///     implements the captured wait loop over a caller-supplied interval future and milliseconds clock.
///     Its sibling only the timed version would make deterministic replay depend on real sleep.
/// Why:
///     tests replay the captured cases and prove cancellation without changing the production clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function containerIdWhenWrittenWith({ cidFile, ended, deadlineMilliseconds, wait, now }) { ... }
/// ```
pub async fn container_id_when_written_with<Wait, WaitFuture, Now>(
    cid_file: &Path,
    ended: impl Future<Output = ()>,
    deadline_milliseconds: u64,
    mut wait: Wait,
    now: &mut Now,
) -> Result<ContainerIdWait, ImageRetentionRefusal>
where
    Wait: FnMut(u64) -> WaitFuture,
    WaitFuture: Future<Output = ()>,
    Now: FnMut() -> u64,
{
    // What: `ended_pinned` pins the client future so the loop can select on it repeatedly.
    // Why:  select borrows the same future each turn instead of moving it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clientSettled = Promise.allSettled([ended]);
    // ```
    tokio::pin!(ended);
    // What: `deadline` is the clock reading at which this wait must be over.
    // Why:  saturating addition cannot wrap past an absurd bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = now() + deadlineMilliseconds;
    // ```
    let deadline: u64 = now().saturating_add(deadline_milliseconds);
    loop {
        // What: `written` is the ID as the file stands now, or none.
        // Why:  a client that wrote before this look is never missed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [written] = await readContainerId(cidFile);
        // ```
        let written: Option<String> = read_container_id(cid_file)?;
        if let Some(id) = written {
            return Ok(ContainerIdWait::Written {
                id,
            });
        }
        // What: `current` is one clock reading inside this turn.
        // Why:  the remaining interval is shortened so the wait never sleeps past its deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = deadline - now();
        // ```
        let current: u64 = now();
        if current >= deadline {
            return Ok(ContainerIdWait::Deadline);
        }
        // What: `left` is the whole milliseconds remaining before the deadline.
        // Why:  the next interval is at most the poll cap and at most this remainder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = deadline - current;
        // ```
        let left: u64 = deadline - current;
        // What: `delay` is the shortened interval in milliseconds.
        // Why:  both the injectable wait and the default sleep receive the same value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const delay = Math.min(containerIdPollMilliseconds, left);
        // ```
        let delay: u64 = CONTAINER_ID_POLL_MILLISECONDS.min(left);
        // What: `interval` is this turn's interval future.
        // Why:  it races against the pinned client future.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const interval = (async () => { await wait(delay); return 'waited'; })();
        // ```
        let interval = wait(delay);
        tokio::pin!(interval);
        // What: `first` is whichever side wins the race.
        // Why:  a biased select gives an already settled client the same first-place priority as Promise.race.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = await Promise.race([clientSettled, interval]);
        // ```
        let first: WaitRace = tokio::select! {
            biased;
            _ = &mut ended => WaitRace::ClientSettled,
            _ = &mut interval => WaitRace::IntervalElapsed,
        };
        match first {
            WaitRace::IntervalElapsed => {
                continue;
            }
            WaitRace::ClientSettled => {
                // What: `last_written` sees an ID written just before the client settled.
                // Why:  the last look keeps a fast client's ID from being lost.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [lastWritten] = await readContainerId(cidFile);
                // ```
                let last_written: Option<String> = read_container_id(cid_file)?;
                if let Some(id) = last_written {
                    return Ok(ContainerIdWait::Written {
                        id,
                    });
                }
                return Ok(ContainerIdWait::ClientEnded);
            }
        }
    }
}

/// Announce a container's ID as soon as its client writes it,
/// and say what remains to identify it when it did not.
///
/// What:
///     waits through `container_id_when_written`,
///     hands the chosen line to `emit_line`,
///     and for a written ID awaits `on_started` with that owned ID before returning.
/// Why:
///     the line puts the ID in front of the container output,
///     and awaiting the callback lets evidence reach disk while the container runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function announceContainerId({ identity, cidFile, running, onStarted, deadlineMilliseconds = 120_000 }) {
///   const waited = await containerIdWhenWritten({ cidFile, ended: running, deadlineMilliseconds });
///   if (waited.kind === 'client-ended') { console.log(gateContainerNotCreatedLineOf({ identity, cidFile })); return; }
///   if (waited.kind === 'deadline') { console.log(gateContainerNoIdLineOf({ identity, cidFile, waitedMilliseconds: deadlineMilliseconds })); return; }
///   console.log(gateContainerIdLineOf({ identity, id: waited.id }));
///   await onStarted?.(waited.id);
/// }
/// ```
pub async fn announce_container_id<OnStarted, OnStartedFuture, EmitLine>(
    identity: &GateContainerIdentity,
    cid_file: &Path,
    running: impl Future<Output = ()>,
    deadline_milliseconds: u64,
    mut on_started: OnStarted,
    mut emit_line: EmitLine,
) -> Result<ContainerIdWait, ImageRetentionRefusal>
where
    OnStarted: FnMut(String) -> OnStartedFuture,
    OnStartedFuture: Future<Output = ()>,
    EmitLine: FnMut(&str),
{
    // What: `waited` is the ID outcome the child wait reported.
    // Why:  each variant chooses one line and only Written calls the callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = await containerIdWhenWritten({ cidFile, ended: running, deadlineMilliseconds });
    // ```
    let waited: ContainerIdWait = container_id_when_written(
        cid_file,
        running,
        deadline_milliseconds,
    )
    .await?;
    // What: `cid_text` borrows the ID file path as text for the two lines that name it.
    // Why:  both refusal-free lines show where the ID was expected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cidText = cidFile;
    // ```
    let cid_text: String = cid_file.to_string_lossy().into_owned();
    match &waited {
        ContainerIdWait::ClientEnded => {
            let line: String =
                gate_container_not_created_line_of(identity, cid_text.as_str());
            emit_line(line.as_str());
            return Ok(waited);
        }
        ContainerIdWait::Deadline => {
            let line: String = gate_container_no_id_line_of(
                identity,
                cid_text.as_str(),
                deadline_milliseconds,
            );
            emit_line(line.as_str());
            return Ok(waited);
        }
        ContainerIdWait::Written {
            id,
        } => {
            let line: String = gate_container_id_line_of(identity, id.as_str());
            emit_line(line.as_str());
            // What: `id.clone()` owns the ID passed to the awaited callback.
            // Why:  the callback may keep it while the container still runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await onStarted?.(waited.id);
            // ```
            on_started(id.clone()).await;
            return Ok(waited);
        }
    }
}
