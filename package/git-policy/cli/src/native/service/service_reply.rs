//! What:
//!  The service's side of one waiting client:
//! the queue of messages the landing thread answers with,
//! and the loop that writes
//!  them to the client's connection together with a heartbeat while nothing else is to say.
//! Why:
//!  A client's wait for an answer ends when the service goes silent (`service_client.rs`),
//! so what the service sends is the only sign that it is alive and working.
//! The task that read the request has nothing else to do while the request is queued or landing,
//! so it writes
//!  the heartbeats,
//! and a long batch,
//! a long queue or a slow disk in front of the landing never reads as a dead service.
//! The
//!  landing thread hands its messages to that same task through a channel instead of writing the connection itself,
//! so the
//!  connection has one writer,
//! a line is written whole,
//! and no lock guards it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [reply, messages] = makeReply(); queue.push({ request, reply }); await writeUntilAnswered(socket, messages, HEARTBEAT_EVERY);
//! ```

use crate::service_protocol::{
    ServiceMessage,
    encode_service,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;
use tokio::io::{
    AsyncWrite,
    AsyncWriteExt,
};
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel,
};
use tokio::time::Instant;

/// What:
///  The landing thread's end of one client's messages.
/// Why:
///   Dropping it is what answering the request ends with:
/// the writer sees the channel closed,
/// writes what is left,
/// and closes
///  the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reply { constructor(private queue: Channel<ServiceMessage>) {} send(message) { this.queue.push(message) } }
/// ```
pub struct Reply {
    /// Where the messages for the client go.
    sender: UnboundedSender<ServiceMessage>,
}

/// How many requests this process has taken and not yet answered.
/// Why:
///   A landing that holds the index is what the commits behind it wait for,
/// and a count taken while it holds is
///  the only thing that says how many did;
/// the landing records it in the answer it writes.
static WAITING: AtomicUsize = AtomicUsize::new(0);

impl Reply {
    /// A reply and the end the writer task reads.
    pub fn new() -> (Self, UnboundedReceiver<ServiceMessage>) {
        let (sender, receiver) = unbounded_channel();
        let _taken = WAITING.fetch_add(1, Ordering::SeqCst);
        return (
            Self {
                sender,
            },
            receiver,
        );
    }

    /// How many requests this process has taken and not yet answered,
    /// which is how many commits are waiting for a landing or for their turn.
    pub fn waiting() -> usize {
        return WAITING.load(Ordering::SeqCst);
    }

    /// Queues `message` for the client;
    /// a client that went away has nothing to be told.
    /// Never waits,
    /// so the landing thread that sends and a task that writes never hold each other.
    pub fn send(
        &self,
        message: &ServiceMessage,
    ) {
        let _queued = self.sender.send(message.clone());
    }

    /// What:
    ///  Whether the client this reply answers is gone,
    ///  so nothing will read an answer written to it.
    /// Why:
    ///   A commit exists for the person who asked for it,
    ///  and a client that is gone cannot be given its answer.
    /// The channel closes when the task that writes the connection ends,
    ///  which it does when the connection breaks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reply.clientIsGone() // this.queue.isClosed()
    /// ```
    pub fn client_is_gone(&self) -> bool {
        return self.sender.is_closed();
    }

    /// What:
    ///  The channel this reply's messages go to,
    /// for a task that must answer through the connection's one writer
    ///  without counting as a request of its own.
    /// Why:
    ///   The check that decides whether a request is this instance's answers on the same connection as the landing,
    /// and two writers would interleave their bytes;
    /// a second `Reply` would count a request that never lands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const channel = reply.sender();
    /// ```
    pub fn sender(&self) -> UnboundedSender<ServiceMessage> {
        return self.sender.clone();
    }
}

impl Drop for Reply {
    fn drop(&mut self) {
        let _answered = WAITING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Writes `message` and a newline to `stream` as one write;
/// false when the client is gone.
async fn write_line<Stream: AsyncWrite + Unpin>(
    stream: &mut Stream,
    message: &ServiceMessage,
) -> bool {
    let mut line: String = encode_service(message);
    line.push('\n');
    // What: What the write of one line came to, and why it failed when it did.
    // Why:  A write that fails ends this connection,
    //        and the client on the other end reads that as the service having closed:
    //        a control that found a request closed under it reads here which end gave up and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrote = await stream.writeAll(line); if (wrote.error) noteAClose(`service-write/${wrote.error.code}`); return !wrote.error;
    // ```
    let wrote: std::io::Result<()> = stream.write_all(line.as_bytes()).await;
    if let Err(error) = &wrote {
        crate::service_step_instants::note_a_close(
            format!("service-write/{:?} {error}", error.kind()).as_str(),
        );
    }
    return wrote.is_ok();
}

/// What:
///  Writes each queued message to the client,
/// and a heartbeat whenever `every` passes with nothing queued,
/// until the reply is
///  dropped or the client is gone.
/// Why:
///   The heartbeat is the proof of life the client's wait rests on;
/// the queued messages come first,
/// in order,
/// so a beat never
///  stands between a notice and the answer that follows it.
/// The writer is a task:
/// the wait for the next message is an `.await`,
/// so a connection that waits holds no thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) { const m = await messages.next({ timeout: every }); if (m === END) return; if (!write(m ?? heartbeat)) return; }
/// ```
pub async fn write_until_answered<Stream: AsyncWrite + Unpin>(
    stream: &mut Stream,
    messages: &mut UnboundedReceiver<ServiceMessage>,
    every: Duration,
) {
    write_until_answered_noting(stream, messages, every, &mut NothingToSay).await;
}

/// What:
///  Where a connection's beat asks for a message to write with the beat.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The beat asks at most once;
/// what it asks (the board,
/// the request's identity,
/// the last words said) is the state of a small
///  struct that implements this.
///  The question may wait on storage (the board is files in the journal),
/// so it is asked with an `.await`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface NoteSource { note(): Promise<ServiceMessage | undefined> }
/// ```
pub trait NoteSource {
    /// The message to write with the beat,
    /// or nothing.
    fn note(&mut self) -> impl std::future::Future<Output = Option<ServiceMessage>> + Send;
}

/// What:
///  A note source that never has a note.
/// Why:
///  `write_until_answered` is `write_until_answered_noting` with nothing to add before each beat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingToSay = { note: async (): Promise<ServiceMessage | undefined> => undefined };
/// ```
struct NothingToSay;

impl NoteSource for NothingToSay {
    async fn note(&mut self) -> Option<ServiceMessage> {
        return None;
    }
}

/// What:
///  `write_until_answered`,
/// where each interval of a client's wait opens by asking `note`,
/// ends with that interval's beat,
///  and writes what the note's read answers,
/// with the beats going on meanwhile.
/// Why:
///   A client queued behind a write that never ends is told what the service is stuck in (`service_busy.rs`);
/// the note is a read of the journal,
///  which can wait on storage,
/// and that read is a job of the blocking pool a round of the after-commit work holds while it removes a trash,
/// so it is asked once an interval and held until it answers,
///  and a read that outlives many intervals is made once and never queued behind itself.
///   The ask opens its interval (`write_the_interval`) because the answer is one turn of the pool away:
/// a client's ceiling is a whole number of beats away from its request,
/// so an ask made at the interval's end leaves the read one interval and no more,
///  and a pool turn of one interval then carries the words past that ceiling
/// (measured for `landing::service_land::hung_write_tests`,
///  2026-12-06:
///  ask at 3121.3 ms,
///  the read's turn at 4167.5 ms,
///  the client's ceiling at 4123.2 ms).
///   The words are written when the read answers,
///  and never held for the beat behind it:
/// that cost a person a whole beat more.
///   The beat still proves life at its own instant,
/// because its instant is one arm of the wait the read is held in and never an `await` after the read:
/// a beat that waited for the note was 27 to 32 s without a word in the record of 2026-11-10
///  (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
///   The first interval is not yet a wait that has mattered:
/// its beat is written before the note's words,
///  and the words that say this commit is inside a write wait for the next interval's ask,
///  which stands at the first beat where that notice was always asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) { if (!writeTheInterval(stream, messages, every, note)) return; }
/// ```
pub async fn write_until_answered_noting<Stream: AsyncWrite + Unpin, Notes: NoteSource>(
    stream: &mut Stream,
    messages: &mut UnboundedReceiver<ServiceMessage>,
    every: Duration,
    note: &mut Notes,
) {
    // What: whether the interval about to be written is the first of this connection's wait.
    // Why:  the first interval is the one whose beat is still to come,
    //  and the one whose ask comes before the landing has had a beat to show which write the person waits on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstInterval = true;
    // ```
    let mut first_interval: bool = true;
    loop {
        if !write_the_interval(stream, messages, every, note, first_interval).await {
            return;
        }
        first_interval = false;
    }
}

/// What:
///  What one interval of a client's wait met:
///  a message the landing queued,
/// the answer of the note that interval asked for,
/// or the moment the interval ends and its beat is due.
/// Why:
///  The three are one `enum`,
/// a Rust type with one value per named alternative,
/// like a TypeScript discriminated union;
/// the sibling a reader might expect is a pair of booleans,
/// which could hold a combination the wait never produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheWaitMet = { kind: 'message'; heard: ServiceMessage | undefined } | { kind: 'note'; words: ServiceMessage | undefined } | { kind: 'beatDue' };
/// ```
enum WhatTheWaitMet {
    /// A message the reply queued,
    /// or nothing when the reply is gone.
    Message(Option<ServiceMessage>),
    /// The answer of the note's read.
    Note(Option<ServiceMessage>),
    /// The interval ends and its beat is due.
    BeatDue,
}

/// What:
///  Writes one interval of a client's wait:
/// the ask for the note whose words it carries,
/// its beat at its end,
///  and the words that read answers with,
/// with the landing's queued messages written meanwhile;
/// false when the client is gone
///  or the reply was dropped.
/// Why:
///   The ask opens the interval and its beat closes it,
/// because the answer is one turn of the blocking pool away:
///  a run whose process is held to one place,
/// as a capped threaded run holds it,
///  hands a read its place about one interval after it asks,
/// and a client's ceiling is a count of intervals from its request,
///  so an ask made at the beat's own instant carries the words past that ceiling
///  (`doc/troubleshooting/git-policy-cli-the-stuck-write-notice-rides-on-a-beat-that-outlives-it.md`).
///   A queued message is preferred to the note whenever both are ready,
/// so an answer is never written behind a notice that stands after it in the queue;
/// and the beat is written at its own instant whatever the read is doing,
/// so a read that outlives many intervals never takes the proof of life away;
/// a beat asked for first would hold back the answer behind it,
/// which is what left a waiting client 27 to 32 s without a word
///  (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
///   The beat is written before the note's words,
/// as it always was:
/// the first interval has no beat behind it,
///  so the words a read answers with before that beat wait for it,
///  and the words that say this commit is inside a write are not written in that interval at all,
/// because its ask comes before the landing has had a beat to show which write the person waits on.
/// The next interval's ask stands at the first beat,
///  where that notice was asked before,
/// so a write that begins and ends inside the first interval is never announced,
///  and a write that is still running is named by the words its own read then gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheInterval(stream, messages, every, note, first) { const reading = note.note(); let answered = false, held, beatWritten = !first, endsAt = now() + every; for (;;) { const met = await first(['message', messages.recv()], ['beatDue', sleepUntil(endsAt)], ['note', reading]); if (met.kind === 'message') { if (!met.heard) return false; if (!write(met.heard)) return false; } else if (met.kind === 'note') { answered = true; if (!met.words) continue; if (met.words.isInsideWrite && first) continue; if (!beatWritten) { held = met.words; continue; } if (!write(met.words)) return false; } else { if (!write(HEARTBEAT)) return false; beatWritten = true; if (held && !write(held)) return false; held = undefined; if (answered) return true; endsAt += every; } } }
/// ```
async fn write_the_interval<Stream: AsyncWrite + Unpin, Notes: NoteSource>(
    stream: &mut Stream,
    messages: &mut UnboundedReceiver<ServiceMessage>,
    every: Duration,
    note: &mut Notes,
    first_interval: bool,
) -> bool {
    // What: the note's read, asked for once as this interval opens and held while it answers.
    // Why:  it is asked once an interval, so a read that outlives many intervals is made once and never queued
    //       behind itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = note.note();
    // ```
    let reading = note.note();
    // What: `tokio::pin!` holds the read in this frame so the wait below may poll it again on each pass without
    //  moving it, which a future may not be after it is polled once.
    // Why:  the read is polled on every pass of the wait, and a read that awaited once may not be moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // a Promise needs no pinning; this names the Rust rule the macro keeps
    // ```
    tokio::pin!(reading);
    // What: whether the read above has answered, so the wait stops polling a future that is over.
    // Why:  a future polled after it answered is a panic, and the interval still goes on until its beat.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answered = false;
    // ```
    let mut answered: bool = false;
    // What: the words this interval's read answered with while its beat is still to be written.
    // Why:  the beat is written before the note's words, so the first interval's words wait for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let held;
    // ```
    let mut held: Option<ServiceMessage> = None;
    // What: whether this interval's beat has been written; every interval after the first begins just after one.
    // Why:  words that arrive after their interval's beat go at once, and the ones before it wait for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let beatWritten = !first;
    // ```
    let mut beat_written: bool = !first_interval;
    // What: the instant this interval ends and its beat is due.
    // Why:  the beats keep their pace from this one, whatever the messages, the read or the storage do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let endsAt = now() + every;
    // ```
    let mut ends_at: Instant = Instant::now() + every;
    loop {
        // What: whichever came first, of a queued message, the read's answer, and this interval's end.
        // Why:  one wait for the three is what lets the words go the moment the read answers, with the beats going
        //       on for a read that outlives many of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const met = await Promise.race([messages.recv().then(h => ({kind:'message', h})), reading.then(w => ({kind:'note', w})), sleepUntil(endsAt).then(() => ({kind:'beatDue'}))]);
        // ```
        let met: WhatTheWaitMet = tokio::select! {
            // A queued message comes first, so an answer is never written behind a notice queued after it,
            //  and the beat comes before the note, as it always did.
            biased;
            heard = messages.recv() => WhatTheWaitMet::Message(heard),
            () = tokio::time::sleep_until(ends_at) => WhatTheWaitMet::BeatDue,
            words = &mut reading, if !answered => WhatTheWaitMet::Note(words),
        };
        match met {
            WhatTheWaitMet::Message(Some(message)) => {
                if !write_line(stream, &message).await {
                    return false;
                }
            }
            // The reply was dropped and everything it queued has been read.
            WhatTheWaitMet::Message(None) => return false,
            // The read answered: its words go after this interval's beat, and never before it.
            WhatTheWaitMet::Note(words) => {
                answered = true;
                match words {
                    // The read found nothing to say.
                    None => {}
                    // What: the words that say this commit is inside a write, from the first interval's ask.
                    // Why:  that ask comes before the landing has had a beat to show which write the person waits
                    //       on; the next interval's ask stands at the first beat, where this notice was asked before.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (words.isInsideWrite && first) continue;
                    // ```
                    Some(ServiceMessage::InsideWrite {
                        ..
                    }) if first_interval => {}
                    // What: the words of a read that answered before its interval's beat, held until that beat.
                    // Why:  the beat is written first, and the words follow it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!beatWritten) { held = words; continue; }
                    // ```
                    Some(notice) if !beat_written => held = Some(notice),
                    // What: the words of a read that answered after its interval's beat, written at once.
                    // Why:  a client's ceiling is what these words are for.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!write(notice)) return false;
                    // ```
                    Some(notice) => {
                        if !write_line(stream, &notice).await {
                            return false;
                        }
                    }
                }
            }
            // The interval ends with its beat, and the next interval asks for its own note.
            WhatTheWaitMet::BeatDue => {
                // The beat is the proof of life, written at its instant whatever the read is doing.
                if !write_line(stream, &ServiceMessage::Heartbeat).await {
                    return false;
                }
                beat_written = true;
                // What: the words this interval's read answered with before its beat, which follow it.
                // Why:  a read that answered in time is never told again by the beat behind it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (held && !write(held)) return false;
                // ```
                if let Some(notice) = held.take()
                    && !write_line(stream, &notice).await
                {
                    return false;
                }
                if answered {
                    return true;
                }
                // The read is still out: the next interval's beat keeps the client's wait on.
                ends_at += every;
            }
        }
    }
}

/// The reply and its beat are controlled in the test module.
#[cfg(test)]
#[path = "service_reply_tests.rs"]
mod tests;
