//! What:
//!  Bounded reads of one child's captured output pipe and the completed-stream event.
//! Why:
//!  A gate command or container client stops reading when one stream passes its byte limit,
//!  so the runner can stop the process group and report the overflow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function readCapturedStream(stream, limit, child): Promise<CapturedStream>
//! ```

/// Import the input/output error type.
use std::io;
/// Import the async read extension used to read a captured stream.
use tokio::io::AsyncReadExt;
/// Import the tokio pipe receiver.
use tokio::net::unix::pipe::Receiver;

/// Which captured stream a read task finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamKind = 'stdout' | 'stderr';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StreamKind {
    /// Standard output.
    Output,
    /// Standard error.
    Error,
}

/// One captured stream's read answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedStream = { text: string; overflowed: boolean };
/// ```
pub(crate) struct CapturedStreamBytes {
    /// The bytes read before end of stream or the offending chunk.
    pub(crate) bytes: Vec<u8>,
    /// Whether the stream passed the capture limit.
    pub(crate) overflowed: bool,
}

/// One read task's completion sent to the runner loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadDone = { stream: StreamKind; result: { bytes: Uint8Array; overflowed: boolean } | { error: string } };
/// ```
pub(crate) struct ReadDone {
    /// Which stream finished.
    pub(crate) stream: StreamKind,
    /// The bytes and overflow flag,
    /// or the read error text.
    pub(crate) result: Result<CapturedStreamBytes, String>,
}

/// Read one captured pipe up to its byte limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readBounded(receiver, limit) { const bytes = []; let overflowed = false; for (;;) { const chunk = await receiver.read(); if (chunk.length === 0) break; if (bytes.length + chunk.length > limit) { overflowed = true; break; } bytes.push(...chunk); } return { bytes, overflowed }; }
/// ```
pub(crate) async fn read_bounded(
    mut receiver: Receiver,
    limit_bytes: usize,
) -> io::Result<CapturedStreamBytes> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer: [u8; 8_192] = [0; 8_192];
    loop {
        let read: usize = receiver.read(&mut buffer).await?;
        if read == 0 {
            return Ok(CapturedStreamBytes {
                bytes,
                overflowed: false,
            });
        }
        if bytes.len().saturating_add(read) > limit_bytes {
            return Ok(CapturedStreamBytes {
                bytes,
                overflowed: true,
            });
        }
        bytes.extend_from_slice(&buffer[..read]);
    }
}
