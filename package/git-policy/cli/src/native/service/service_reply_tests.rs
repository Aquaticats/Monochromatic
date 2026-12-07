//! Controls for the beat a waiting client is sent and for the single writer that keeps beats and answers in order.
//!
//! The writer is a task.
//! Every control runs it on a current-thread runtime where one thread also runs the client's reads and a counting task,
//! so a writer that held its thread while it waited for a beat would leave the client no turn to read and the counter none to count.

use super::*;
use crate::service_protocol::decode_service;
use crate::ticker_beside_a_wait::with_a_ticker_beside;
use tokio::io::{
    AsyncBufReadExt,
    BufReader,
};
use tokio::net::UnixStream;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// How often the controls beat:
/// fast enough that a control needing several beats takes well under a second.
const QUICK_BEAT: Duration = Duration::from_millis(20);

/// How many beats a control waits for before it is satisfied.
const BEATS_WANTED: usize = 3;

/// A reply,
/// the task that writes it to a connection,
/// and the client's end of that connection.
fn connected() -> (Reply, JoinHandle<()>, BufReader<UnixStream>) {
    let (mut service, client) = UnixStream::pair().expect("a connected pair");
    let (reply, mut messages) = Reply::new();
    let writer = tokio::spawn(async move {
        write_until_answered(&mut service, &mut messages, QUICK_BEAT).await;
    });
    return (reply, writer, BufReader::new(client));
}

/// The next message the client reads.
async fn next(client: &mut BufReader<UnixStream>) -> ServiceMessage {
    let mut line: String = String::new();
    client.read_line(&mut line).await.expect("a line arrives");
    return decode_service(line.trim_end_matches('\n')).expect("a message");
}

/// Reads to the end of the stream and says whether every line is a beat.
async fn only_beats_until_the_end(client: &mut BufReader<UnixStream>) -> Result<(), String> {
    let mut rest: String = String::new();
    while client.read_line(&mut rest).await.expect("read") > 0 {
        if !rest.contains("heartbeat") {
            return Err(rest);
        }
        rest.clear();
    }
    return Ok(());
}

/// A request that waits for a long time is sent a beat the whole time,
/// however long the wait;
/// the beat is what the client reads
/// in place of a clock.
#[test]
fn a_waiting_client_is_sent_heartbeats_until_it_is_answered() {
    let ((), ticks) = with_a_ticker_beside(async {
        let (reply, writer, mut client) = connected();
        for _ in 0..BEATS_WANTED {
            assert_eq!(next(&mut client).await, ServiceMessage::Heartbeat);
        }
        let landed: ServiceMessage = ServiceMessage::Landed {
            id: String::from("x"),
            commit: String::from("c"),
            already: false,
            landing: None,
        };
        reply.send(&landed);
        loop {
            let heard: ServiceMessage = next(&mut client).await;
            if heard != ServiceMessage::Heartbeat {
                assert_eq!(heard, landed);
                break;
            }
        }
        drop(reply);
        writer
            .await
            .expect("the writer ends once the reply is gone");
    });
    assert!(
        ticks > 0,
        "the writer waited for its beats on the runtime, so the counting task ran beside it"
    );
}

/// Dropping the reply,
/// which is what answering the request does,
/// ends the writer and closes the connection:
/// the client reads
/// the end of the stream,
/// after only beats.
#[test]
fn the_beat_ends_with_the_reply_and_the_connection_closes() {
    let ((), _ticks) = with_a_ticker_beside(async {
        let (reply, writer, mut client) = connected();
        drop(reply);
        writer.await.expect("the writer ends");
        assert_eq!(
            only_beats_until_the_end(&mut client).await,
            Ok(()),
            "only beats may arrive after the reply is dropped"
        );
    });
}

/// What:
///  Queues one answer `delay` after the writer started,
/// drops the reply,
/// and checks that the client reads,
/// in this order:
/// any beats,
///  the answer,
/// then only beats until the end of the stream.
/// Why:
///   Beats before an answer are allowed (the writer beats whenever nothing is queued for a beat's length),
/// so the claim is that the
///  queued answer is written before the connection closes,
/// not that it is the first line;
/// a delay longer than a beat makes the
///  beats certain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(skipBeats(lines).next()).toEqual(landed); expect(lines.rest().every(isBeat)).toBe(true);
/// ```
fn queued_answer_is_written_before_the_connection_closes(delay: Duration) {
    let ((), _ticks) = with_a_ticker_beside(async move {
        let (reply, writer, mut client) = connected();
        let landed: ServiceMessage = ServiceMessage::Landed {
            id: String::from("x"),
            commit: String::from("c"),
            already: false,
            landing: None,
        };
        tokio::time::sleep(delay).await;
        reply.send(&landed);
        drop(reply);
        writer.await.expect("the writer ends");
        let mut first_answer: ServiceMessage = next(&mut client).await;
        while first_answer == ServiceMessage::Heartbeat {
            first_answer = next(&mut client).await;
        }
        assert_eq!(first_answer, landed);
        assert_eq!(
            only_beats_until_the_end(&mut client).await,
            Ok(()),
            "only beats may follow the answer"
        );
    });
}

/// A message queued before the reply is dropped is written before the connection closes,
/// whether or not a beat came first.
#[test]
fn a_queued_answer_is_written_before_the_connection_closes() {
    queued_answer_is_written_before_the_connection_closes(Duration::ZERO);
}

/// POSITIVE CONTROL of the race:
/// the answer is queued after the writer has beaten,
/// as it is when the thread that sends it is
///  scheduled late (the gate of the branch merged with main at `944bdd30b5` read a `Heartbeat` first).
/// The delay makes the beat
///  certain,
/// and the answer still arrives before the close.
#[test]
fn a_queued_answer_is_written_before_the_connection_closes_even_when_the_sender_is_late() {
    queued_answer_is_written_before_the_connection_closes(QUICK_BEAT * 3);
}

/// A client that closed its end stops the writer on the next write.
#[test]
fn the_beat_ends_when_the_client_is_gone() {
    let ((), _ticks) = with_a_ticker_beside(async {
        let (reply, writer, client) = connected();
        drop(client);
        writer
            .await
            .expect("a write to a closed client ends the writer");
        drop(reply);
    });
}

/// Beats and answers come from one writer;
/// every line the client reads is a whole message,
/// however long,
/// and the answers keep
/// the order they were queued in.
#[test]
fn beats_and_answers_never_interleave_their_bytes_and_keep_their_order() {
    let ((), _ticks) = with_a_ticker_beside(async {
        let (reply, writer, mut client) = connected();
        // A long line, as a request sent back with many captures is, so a write is longer than one segment would be.
        let long_text: String = "w".repeat(200_000);
        // The sender is another thread, as the landing thread is.
        let answerer = std::thread::spawn(move || {
            for number in 0..BEATS_WANTED * 10 {
                reply.send(&ServiceMessage::Waiting {
                    text: format!("{number}:{long_text}"),
                });
            }
        });
        let mut waits: usize = 0;
        while waits < BEATS_WANTED * 10 {
            match next(&mut client).await {
                ServiceMessage::Heartbeat => {}
                ServiceMessage::Waiting {
                    text,
                } => {
                    assert!(
                        text.starts_with(format!("{waits}:").as_str()),
                        "answers keep their order: {}",
                        &text[..8]
                    );
                    waits += 1;
                }
                other => panic!("unexpected {other:?}"),
            }
        }
        answerer.join().expect("answerer");
        writer
            .await
            .expect("the writer ends when the reply is dropped with the answerer");
    });
}

/// What:
///  The beat is written before its note is asked,
///  and a note that takes a while still follows it.
/// Why:
///  A note reads the journal,
///  which can wait on storage,
/// and the beat is the proof of life the client's wait rests on,
///  so the beat is written first and the note rides behind it.
///  The other tasks keep their turns throughout,
/// which is what a note awaited on the runtime means.
#[test]
fn a_note_that_takes_a_while_is_written_after_the_beat() {
    /// A note source that answers after a pause and says so.
    struct SlowNote;

    impl NoteSource for SlowNote {
        async fn note(&mut self) -> Option<ServiceMessage> {
            tokio::time::sleep(QUICK_BEAT / 2).await;
            return Some(ServiceMessage::Waiting {
                text: String::from("slow"),
            });
        }
    }

    let ((), ticks) = with_a_ticker_beside(async {
        let (mut service, mut client) = {
            let (service, client) = UnixStream::pair().expect("a connected pair");
            (service, BufReader::new(client))
        };
        let (reply, mut messages) = Reply::new();
        let writer = tokio::spawn(async move {
            write_until_answered_noting(&mut service, &mut messages, QUICK_BEAT, &mut SlowNote)
                .await;
        });
        assert_eq!(
            next(&mut client).await,
            ServiceMessage::Heartbeat,
            "the beat is written before its note is asked"
        );
        assert_eq!(
            next(&mut client).await,
            ServiceMessage::Waiting {
                text: String::from("slow")
            },
            "the note follows the beat it rides on"
        );
        drop(reply);
        drop(client);
        writer.await.expect("the writer ends");
    });
    assert!(ticks > 0, "the note's wait was awaited on the runtime");
}

/// What:
///  A note that outlives one beat is left for the next beat,
///  and the beats keep their pace while it waits.
/// Why:
///  Every beat asks the journal what the landing thread is inside,
/// and a read that storage holds longer than one beat must not stop the beats:
///  a client that hears nothing for five seconds reconnects,
/// sends the commit again,
///  and may report it failed although it landed.
///  The note's own read is left running on the blocking pool and its answer is dropped.
#[test]
fn a_note_that_outlives_its_beat_is_left_for_the_next_beat() {
    /// A note source whose answer never comes within one beat.
    struct StuckNote;

    impl NoteSource for StuckNote {
        async fn note(&mut self) -> Option<ServiceMessage> {
            tokio::time::sleep(QUICK_BEAT.saturating_mul(8)).await;
            return Some(ServiceMessage::Waiting {
                text: String::from("stuck"),
            });
        }
    }

    let ((), ticks) = with_a_ticker_beside(async {
        let (mut service, mut client) = {
            let (service, client) = UnixStream::pair().expect("a connected pair");
            (service, BufReader::new(client))
        };
        let (reply, mut messages) = Reply::new();
        let writer = tokio::spawn(async move {
            write_until_answered_noting(&mut service, &mut messages, QUICK_BEAT, &mut StuckNote)
                .await;
        });
        for _ in 0..BEATS_WANTED {
            let heard: ServiceMessage =
                tokio::time::timeout(QUICK_BEAT.saturating_mul(20), next(&mut client))
                    .await
                    .expect("a beat arrives while the note waits");
            assert_eq!(
                heard,
                ServiceMessage::Heartbeat,
                "only beats come while the note is held"
            );
        }
        drop(reply);
        drop(client);
        writer.await.expect("the writer ends");
    });
    assert!(ticks > 0, "the note's wait was awaited on the runtime");
}

/// What:
///  How many milliseconds one beat lasts in the control whose note's read gets its place after that beat's wait for
///  it:
///  a thousand.
/// Why:
///  The control tells three instants apart,
///  the beat,
///  the read's answer and the beat behind it,
///  and a quarter of this figure separates each of them,
///  which is room a host that wakes a thread late does not spend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES = 1000;
/// ```
const MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES: u64 = 1_000;

/// What:
///  The words that control's note has once its read answers.
/// Why:
///  A person reads them as the reason the wait goes on,
///  and the control reads them as the note's own message rather
///  than as the beat that may stand in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WORDS_A_LATE_NOTE_HAS = "the landing is inside a write that does not end";
/// ```
const THE_WORDS_A_LATE_NOTE_HAS: &str = "the landing is inside a write that does not end";

/// What:
///  A note source whose read gets its place after the beat's own wait for it,
///  and answers before the beat behind that one.
/// Why:
///   A note's read is a job of the blocking pool,
///  and a run whose process is held to one place,
///  as a capped threaded run holds it,
///  hands the read its place only when the work ahead of it ends,
///  so the answer can come a moment after the beat gave up on it
///  (measured for the queued control of `landing/service_land_hung_write_tests.rs`:
///  its beat asked at 3139.9 ms,
///  and its read began at 4158.4 ms).
///   The instant the read answers is kept once a beat has asked for it,
///  as `StuckNotice` keeps the read it started,
///  so the control stages the shipped state and never a source that starts a new read at every beat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ANoteWhoseReadOutlivesItsBeat { read: number; answersAt: number | undefined; async note() { this.answersAt ??= now() + this.read; await sleepUntil(this.answersAt); return { type: 'waiting', text: THE_WORDS_A_LATE_NOTE_HAS }; } }
/// ```
struct ANoteWhoseReadOutlivesItsBeat {
    /// How long the read takes,
    /// counted from the moment a beat asks for it.
    read: Duration,
    /// What:
    ///  When the read answers,
    ///  once a beat has asked for it,
    ///  which is `Instant`,
    ///  the clock a wait of tokio's own timers is measured on;
    ///  the sibling a reader might expect is `std::time::Instant`,
    ///  which is the fallback clock this crate's waits never mix with tokio's timers.
    /// Why:
    ///   The instant is taken once,
    ///  so a read that outlives the beat which asked for it answers at the same moment when the next beat asks again,
    ///  as a read kept by its source does;
    ///  `Instant` and not `std::time::Instant`
    ///  because `sleep_until` reads only tokio's clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answersAt: number | undefined; // milliseconds on the runtime's clock
    /// ```
    answers_at: Option<Instant>,
}

impl NoteSource for ANoteWhoseReadOutlivesItsBeat {
    async fn note(&mut self) -> Option<ServiceMessage> {
        // What: the instant this read answers: the one it already has, or the one this beat's ask sets.
        // Why:  a read is out once and answers once, however many beats wait for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answersAt = this.answersAt ?? (this.answersAt = now() + this.read);
        // ```
        let answers_at: Instant = match self.answers_at {
            Some(taken) => taken,
            None => {
                let taken: Instant = Instant::now() + self.read;
                self.answers_at = Some(taken);
                taken
            }
        };
        // What: the wait this read makes, which ends at that instant and at no other.
        // Why:  the control's claim is about when the writer writes these words, so the read's own length is a stated
        //       instant rather than a pause measured from whenever the beat happened to ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleepUntil(answersAt);
        // ```
        tokio::time::sleep_until(answers_at).await;
        // What: `Some(...)` is the present half of `Option`: this read has words to say, and the writer writes them.
        // Why:  a note that answered `None` would say the landing is inside nothing, which is the state this control is
        //       not about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { type: 'waiting', text: THE_WORDS_A_LATE_NOTE_HAS };
        // ```
        return Some(ServiceMessage::Waiting {
            text: String::from(THE_WORDS_A_LATE_NOTE_HAS),
        });
    }
}

/// What:
///  A note whose read gets its place after the beat's own wait for it reaches the client before the beat behind it.
/// Why:
///   The read is a job of the blocking pool,
///  and a capped run gives the whole process one place and one pool thread,
///  so the read begins after the beat that asked for it has waited a whole beat
///  (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
///   A client's ceiling can be nearer than the beat behind that one,
///  so the words are written when the read answers and never left for the next beat:
///  a writer that waits one more beat spends a whole beat of a person's wait on nothing,
///  and the client of the queued control ended before its notice came that way (`bf03b05834`).
///   The read answers a quarter of a beat after the beat's wait and the beat behind it comes half a beat after that,
///  so a writer which writes the words when they arrive has a quarter of a beat to spare,
///  and one which leaves them for the next beat is half a beat late.
#[test]
fn a_note_that_answers_after_its_beat_reaches_the_client_before_the_beat_behind_it() {
    // What: the beat the writer of this control is given, and the read of its note, which outlives that beat's wait.
    // Why:  the three instants the claim separates are a quarter of a beat apart, which is a host's own lateness away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beat = MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES; const read = beat + beat / 4; const longest = beat + beat / 2;
    // ```
    let beat: Duration = Duration::from_millis(MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES);
    let read: Duration = Duration::from_millis(
        MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES
            + MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES / 4,
    );
    // What: the most this control waits for the notice after the beat that asked for it.
    // Why:  a beat and a half fails a writer that leaves the answer for the beat behind (two beats) and gives one that
    //       writes it when it arrives (a beat and a quarter) a quarter of a beat to spare.
    let longest: Duration = Duration::from_millis(
        MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES
            + MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES / 2,
    );
    let ((), ticks) = with_a_ticker_beside(async move {
        let (mut service, client) = UnixStream::pair().expect("a connected pair");
        let mut client = BufReader::new(client);
        let (reply, mut messages) = Reply::new();
        let mut note: ANoteWhoseReadOutlivesItsBeat = ANoteWhoseReadOutlivesItsBeat {
            read,
            answers_at: None,
        };
        let writer = tokio::spawn(async move {
            write_until_answered_noting(&mut service, &mut messages, beat, &mut note).await;
        });
        assert_eq!(
            next(&mut client).await,
            ServiceMessage::Heartbeat,
            "the beat is written before its note is asked"
        );
        // What: when this control stops waiting for the note's words: a beat and a half after the beat that asked for
        //  them.
        // Why:  the beat behind the asking one stands two beats after it, so a writer which left the note's words for
        //       that beat never fills this window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const due = now() + longest;
        // ```
        let due: Instant = Instant::now() + longest;
        // What: what the client read, starting at the beat that asked for the note, which is no note of its own.
        // Why:  the beat behind the asking one may stand in front of the note's words, so every beat is read and
        //       passed over before the words are judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let heard = HEARTBEAT; while (heard === HEARTBEAT) { heard = await withTimeout(due - now(), next(client)); }
        // ```
        let mut heard: ServiceMessage = ServiceMessage::Heartbeat;
        while heard == ServiceMessage::Heartbeat {
            // What: the next line, waited for no longer than the window this control keeps.
            // Why:  a writer which writes the words when they arrive fills it, and one which leaves them for the beat
            //       behind does not.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const readBy = await withTimeout(due - now(), next(client));
            // ```
            let read_by: Result<ServiceMessage, tokio::time::error::Elapsed> =
                tokio::time::timeout_at(due, next(&mut client)).await;
            assert!(
                read_by.is_ok(),
                "the note's read answered {read:?} after the beat that asked for it, and its words had not come {longest:?} after that beat"
            );
            heard = read_by.expect("the note's words arrived, as the line above asserted");
        }
        assert_eq!(
            heard,
            ServiceMessage::Waiting {
                text: String::from(THE_WORDS_A_LATE_NOTE_HAS),
            },
            "the note's own words are what the client reads"
        );
        drop(reply);
        drop(client);
        writer.await.expect("the writer ends");
    });
    assert!(ticks > 0, "the note's wait was awaited on the runtime");
}

/// What:
///  A reply whose client went away says so.
/// Why:
///  The channel closes when the task that writes the connection ends,
///  which is what a connection that broke leaves;
///  the landing asks this before it makes a commit nobody would read (`service_server_land_group.rs`).
#[test]
fn a_reply_whose_client_went_away_says_so() {
    let (reply, messages) = Reply::new();
    assert!(
        !reply.client_is_gone(),
        "the writer of the connection is there"
    );
    drop(messages);
    assert!(
        reply.client_is_gone(),
        "nothing reads an answer, so the client is gone"
    );
}
