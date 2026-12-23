//! What:
//!  The ID file one gate container's client writes its ID to,
//!  the bounded wait for that ID,
//!  and the lines that put the ID before the container's own output.
//! Why:
//!  `podman run --cidfile` writes the file once the container exists and before its command runs,
//!  so a gate prints the ID while the container is starting and stops waiting
//!  the moment its client ends or its bound passes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waited = await containerIdWhenWritten({ cidFile, ended, deadlineMilliseconds });
//! await announceContainerId({ identity, cidFile, running, onStarted });
//! ```

/// Import the absent-file error predicate.
use crate::scope_accounting_file_error_codes::is_missing;
/// Import JavaScript-compatible trimming for the ID file text.
use crate::installation_javascript_text::javascript_trimmed;
/// Import the naming hook for the printed lines.
use crate::gate_child_naming_hook::GateChildContainerNaming;
/// Import the identity type.
use crate::gate_child_types::GateChildContainerIdentity;
/// Import the verification refusal type.
use crate::gate_child_error::NativeVerificationError;
/// Import filesystem reading for the ID file.
use std::fs;
/// Import the future types of the injected wait seam.
use std::future::Future;
/// Import the duration between two looks.
use std::pin::Pin;
/// Import the duration type of the polling interval.
///
/// What:
///     `Duration` is a length of time in seconds and nanoseconds,
///     not a moment on the clock;
///     its sibling `Instant` marks a moment.
/// Why:
///     the wait computes the pause between two looks at the ID file as a `Duration`,
///     so the loop's step and its remaining bound compare in one unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // delay between two polls, in milliseconds
/// ```
use std::time::Duration;
/// Import the client-settlement watch receiver.
use tokio::sync::watch;

/// Milliseconds the gate waits for a container's ID to reach its ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerIdDeadlineMilliseconds = 120_000;
/// ```
pub const CONTAINER_ID_DEADLINE_MILLISECONDS: u64 = 120_000;

/// Milliseconds between two looks at a container's ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerIdPollMilliseconds = 25;
/// ```
pub const CONTAINER_ID_POLL_MILLISECONDS: u64 = 25;

/// What one wait for a container's ID found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerIdWait = { kind: 'written'; id: string } | { kind: 'client-ended' } | { kind: 'deadline' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GateChildContainerIdWait {
    /// The client wrote an ID,
    /// trimmed of podman's trailing newline.
    Written {
        /// The container's ID.
        id: String,
    },
    /// The client ended before writing an ID,
    /// meaning it created no container.
    ClientEnded,
    /// The wait used its whole bound with no ID written.
    Deadline,
}

/// The injected wait seam one bounded ID wait uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Wait { wait(milliseconds: number): Promise<unknown> }
/// ```
pub trait GateChildWait {
    /// Wait one interval,
    /// performing any synchronous side effect before returning its future.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(milliseconds);
    /// ```
    fn wait<'a>(
        &'a mut self,
        milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

/// The real wait that sleeps on the runtime's timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function wait(ms) { await new Promise((resolve) => setTimeout(resolve, ms)); }
/// ```
#[derive(Default)]
pub struct GateChildRealWait;

/// Sleep on the runtime's timer for the interval the wait read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(milliseconds);
/// ```
impl GateChildWait for GateChildRealWait {
    /// Return a future that completes after the interval.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return sleep(milliseconds);
    /// ```
    fn wait<'a>(
        &'a mut self,
        milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        return Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(milliseconds)).await;
        });
    }
}

/// The ID one container's client wrote to its ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readContainerId(cidFile): Promise<string[]> { try { const id = (await readFile(cidFile, 'utf8')).trim(); return id === '' ? [] : [id]; } catch (error) { if (isMissing(error)) return []; throw new NativeVerificationError(...); } }
/// ```
pub fn read_container_id(cid_file: &str) -> Result<Option<String>, NativeVerificationError> {
    let bytes: Vec<u8> = match fs::read(cid_file) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(NativeVerificationError::new(format!(
                "The ID file {cid_file} of this gate's container is there and could not be read, so the container cannot be named by its ID: {error}"
            )));
        }
    };
    let decoded: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    let id: &str = javascript_trimmed(decoded.as_str());
    if id.is_empty() {
        return Ok(None);
    }
    return Ok(Some(id.to_owned()));
}

/// Wait,
/// bounded,
/// for a container's client to write its ID,
/// and stop when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function containerIdWhenWritten({ cidFile, ended, deadlineMilliseconds, wait }): Promise<ContainerIdWait>
/// ```
pub async fn container_id_when_written(
    cid_file: &str,
    ended: &mut watch::Receiver<bool>,
    deadline_milliseconds: u64,
    wait: &mut dyn GateChildWait,
) -> Result<GateChildContainerIdWait, NativeVerificationError> {
    let deadline = std::time::Instant::now() + Duration::from_millis(deadline_milliseconds);
    loop {
        if let Some(id) = read_container_id(cid_file)? {
            return Ok(GateChildContainerIdWait::Written {
                id,
            });
        }
        let now = std::time::Instant::now();
        if now >= deadline {
            return Ok(GateChildContainerIdWait::Deadline);
        }
        let left = deadline.saturating_duration_since(now);
        let interval_milliseconds: u64 =
            u64::try_from(left.as_millis()).unwrap_or(u64::MAX).min(CONTAINER_ID_POLL_MILLISECONDS);
        let mut interval = wait.wait(interval_milliseconds);
        let ended_check = async {
            if *ended.borrow() {
                return true;
            }
            if ended.changed().await.is_err() {
                return true;
            }
            return true;
        };
        tokio::pin!(ended_check);
        let waited: bool = tokio::select! {
            _ = &mut interval => true,
            _ = &mut ended_check => false,
        };
        if !waited {
            if let Some(id) = read_container_id(cid_file)? {
                return Ok(GateChildContainerIdWait::Written {
                    id,
                });
            }
            return Ok(GateChildContainerIdWait::ClientEnded);
        }
    }
}

/// Print one container's ID when its client writes it,
/// or say what remains to identify it by when it wrote none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function announceContainerId({ identity, cidFile, running, onStarted, deadlineMilliseconds }): Promise<void>
/// ```
pub async fn announce_container_id(
    identity: &GateChildContainerIdentity,
    cid_file: &str,
    ended: &mut watch::Receiver<bool>,
    deadline_milliseconds: u64,
    wait: &mut dyn GateChildWait,
    naming: &dyn GateChildContainerNaming,
    lines: &mut dyn FnMut(&str),
    on_started: Option<&mut dyn FnMut(&str)>,
) -> Result<(), NativeVerificationError> {
    let waited: GateChildContainerIdWait = container_id_when_written(
        cid_file,
        ended,
        deadline_milliseconds,
        wait,
    )
    .await?;
    match waited {
        GateChildContainerIdWait::ClientEnded => {
            let line: String = naming.not_created_line(identity, cid_file);
            lines(line.as_str());
            return Ok(());
        }
        GateChildContainerIdWait::Deadline => {
            let line: String = naming.no_id_line(identity, cid_file, deadline_milliseconds);
            lines(line.as_str());
            return Ok(());
        }
        GateChildContainerIdWait::Written {
            id,
        } => {
            let line: String = naming.id_line(identity, id.as_str());
            lines(line.as_str());
            if let Some(callback) = on_started {
                callback(id.as_str());
            }
            return Ok(());
        }
    }
}
