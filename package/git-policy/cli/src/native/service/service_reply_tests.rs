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
///  A note whose read takes a while is written as soon as it answers,
///  and the beat still comes at its own instant.
/// Why:
///  A note reads the journal,
///  which can wait on storage,
/// and the beat is the proof of life the client's wait rests on:
///  the read is held in one wait beside the beat's instant (`write_the_interval`),
/// so a read that takes a moment never holds the beat back,
///  and the words it answers with are a message of their own,
/// which is proof of life too and is written the moment they come.
///  The other tasks keep their turns throughout,
/// which is what a note awaited on the runtime means.
#[test]
fn a_note_that_takes_a_while_is_written_when_it_answers_and_the_beat_keeps_its_instant() {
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
            ServiceMessage::Waiting {
                text: String::from("slow")
            },
            "the note's words are written as soon as its read answers"
        );
        assert_eq!(
            next(&mut client).await,
            ServiceMessage::Heartbeat,
            "the beat follows at its own instant, held back by nothing the read did"
        );
        drop(reply);
        drop(client);
        writer.await.expect("the writer ends");
    });
    assert!(ticks > 0, "the note's wait was awaited on the runtime");
}

/// What:
///  A note that outlives several beats keeps the beats going,
///  and its words are written when its read answers.
/// Why:
///  Every beat asks the journal what the landing thread is inside,
/// and a read that storage holds longer than one beat must not stop the beats:
///  a client that hears nothing for five seconds reconnects,
/// sends the commit again,
///  and may report it failed although it landed.
///  The read's answer is the reason a person's wait goes on,
/// so it is written as soon as it comes
///  (`a_notice_whose_read_gets_its_turn_a_beat_late_reaches_the_client_before_its_ceiling`),
/// and a beat that dropped it would spend a whole beat of that wait on nothing.
#[test]
fn a_note_that_outlives_its_beat_keeps_the_beats_and_is_written_when_it_answers() {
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
                "the beats keep their pace while the note's read is out"
            );
        }
        // What: when this control stops waiting for the words: twenty beats after the wait began.
        // Why:  a bound on each read alone would never end while the beats keep coming, and a writer that dropped the
        //       words would hang this control instead of failing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const due = now() + QUICK_BEAT * 20;
        // ```
        let due: Instant = Instant::now() + QUICK_BEAT.saturating_mul(20);
        // What: the beats that come while the read is still out, and then its words.
        // Why:  the read is out for eight beats, so the words stand behind more beats than the three read above, and
        //       every one of them is passed over before the words are judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answered = HEARTBEAT; while (answered === HEARTBEAT) answered = await withTimeoutAt(due, next(client));
        // ```
        let mut answered: ServiceMessage = ServiceMessage::Heartbeat;
        while answered == ServiceMessage::Heartbeat {
            answered = tokio::time::timeout_at(due, next(&mut client))
                .await
                .expect("the words come when the note's read answers");
        }
        assert_eq!(
            answered,
            ServiceMessage::Waiting {
                text: String::from("stuck")
            },
            "the read's words are written, never dropped"
        );
        drop(reply);
        drop(client);
        writer.await.expect("the writer ends");
    });
    assert!(ticks > 0, "the note's wait was awaited on the runtime");
}

/// What:
///  How many milliseconds one beat lasts in the control whose note's read gets its turn a beat late:
///  a thousand,
///  which is `HEARTBEAT_EVERY` and not the control's own invention.
/// Why:
///  The shipped beat is one second and the queued control's client ceiling is two,
///  so a control about a notice arriving in time is written at the same pace,
/// and a quarter of this figure separates the read's answer from the ceiling,
/// which is room a host that wakes a thread late does not spend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES = 1000;
/// ```
const MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES: u64 = 1_000;

/// What:
///  How many of the beats above a client of that control waits for its notice:
///  two.
/// Why:
///  The queued control of `landing/service_land_hung_write_tests.rs` gives its second client a ceiling of two beats
///  (`SECOND_CEILING`,
///  two seconds,
///  beside a beat of one),
/// so a control about a notice arriving in time is about the same two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEATS_IN_THE_CEILING = 2;
/// ```
const BEATS_IN_THE_CEILING: u32 = 2;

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
///  A note source whose read gets its turn one beat after it is asked:
///  the lateness a whole process sharing one place of the blocking pool gives a read.
/// Why:
///   A note's read is a job of the blocking pool,
///  and a run whose process is held to one place,
///  as a capped threaded run holds it,
///  hands the read its place only when the work ahead of it ends,
/// which was 1046.1 ms after the ask in the measurement of the queued control
///  (`doc/troubleshooting/git-policy-cli-the-stuck-write-notice-rides-on-a-beat-that-outlives-it.md`).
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
///  A notice whose read gets its place one turn of the blocking pool after it is asked still reaches the client before
///  that client's ceiling.
/// Why:
///   A note's read is a job of the blocking pool,
///  and a capped threaded run gives the whole process one place and one thread for it,
///  so the read gets its turn about one beat after it asks
///  (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
///   The notice of a write that never ends is what a waiting client's error names,
///  and the queued control of `landing/service_land_hung_write_tests.rs` gives its client a ceiling of two beats:
///  the read's turn is one of them,
///  so the ask has to come at the beginning of the wait and words the read finds must be written as soon as it
///  answers.
///  A writer that asks at the beat's own instant leaves the read one beat and no more,
///  and one that holds the words for the beat behind its read spends a second,
///  and the measured red of that control shows both (`bf03b05834`,
///  and the page this round wrote for it).
///   The read here answers a quarter of a beat after one turn,
///  which is the shipped pool's own lateness measured in the queued control (1046.1 ms for a beat of 1000 ms),
///  and the ceiling is two beats,
///  so a writer that asks at the start and writes when the read answers has three quarters of a beat to spare,
///  while one that asks a beat in,
///  or holds the words a beat longer,
///  does not.
#[test]
fn a_notice_whose_read_gets_its_turn_a_beat_late_reaches_the_client_before_its_ceiling() {
    // What: the beat the writer of this control is given, the length of its note's read, and the client's ceiling.
    // Why:  the three are counted from the named beat, so the claim is a relation between them and no figure of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beat = MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES; const read = beat * 5 / 4; const ceiling = beat * BEATS_IN_THE_CEILING;
    // ```
    let beat: Duration = Duration::from_millis(MILLISECONDS_IN_A_BEAT_A_LATE_NOTE_OUTLIVES);
    let read: Duration = beat * 5 / 4;
    let ceiling: Duration = beat * BEATS_IN_THE_CEILING;
    let ((), ticks) = with_a_ticker_beside(async move {
        let (mut service, client) = UnixStream::pair().expect("a connected pair");
        // What: the client's end of the connection, read line by line, which is this control's only reader.
        // Why:  the pair's client half is borrowed once, so no second name holds the same end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reading = new BufReader(client);
        // ```
        let mut reading = BufReader::new(client);
        let (reply, mut messages) = Reply::new();
        let mut note: ANoteWhoseReadOutlivesItsBeat = ANoteWhoseReadOutlivesItsBeat {
            read,
            answers_at: None,
        };
        // What: when this client's wait began, which its ceiling is counted from, as the queued control's client counts
        //  its own.
        // Why:  a ceiling counted from the writer's first beat would hide the beat the ask is late by.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = now();
        // ```
        let began: Instant = Instant::now();
        let writer = tokio::spawn(async move {
            write_until_answered_noting(&mut service, &mut messages, beat, &mut note).await;
        });
        // What: what the client reads, starting with a beat it passes over, until the notice or its ceiling.
        // Why:  the beats that come while the read is out are proof of life and not the notice, so every one of them is
        //       read and passed over before the words are judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let heard = HEARTBEAT; while (heard === HEARTBEAT) heard = await withTimeoutAt(began + ceiling, next(client));
        // ```
        let mut heard: ServiceMessage = ServiceMessage::Heartbeat;
        while heard == ServiceMessage::Heartbeat {
            let read_by: Result<ServiceMessage, tokio::time::error::Elapsed> =
                tokio::time::timeout_at(began + ceiling, next(&mut reading)).await;
            assert!(
                read_by.is_ok(),
                "the notice had not come {ceiling:?} after the wait began, though its read takes {read:?} and a turn of the pool is one beat"
            );
            heard = read_by.expect("the notice arrived, as the line above asserted");
        }
        assert_eq!(
            heard,
            ServiceMessage::Waiting {
                text: String::from(THE_WORDS_A_LATE_NOTE_HAS),
            },
            "the note's own words are what the client reads"
        );
        drop(reply);
        drop(reading);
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
