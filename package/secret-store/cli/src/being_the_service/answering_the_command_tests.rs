//! What:
//! Controls that a slow command client still hears the refusal.
//! Why:
//! A client that is a moment slower must not find the connection closed while it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('answering the command', () => {});
//! ```

use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::UnixStream,
};

use super::refuse;

use crate::{
    passing_requests_on::how_busy_it_is::{
        NO_OPEN_FILE_LEFT,
        REFUSED_REQUEST_LIMIT,
    },
    speaking_with_the_service::{
        one_message_at_a_time::{
            as_line,
            from_line,
        },
        questions_and_answers::{
            Answer,
            Question,
        },
    },
};

/// A refusal waits for the question a slow client asks,
/// and its client reads the reason.
#[tokio::test(start_paused = true)]
async fn a_refusal_waits_for_a_slow_question_and_the_client_reads_it() {
    let (mut service, mut client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a pair can be made");
    let serving = tokio::spawn(async move {
        refuse(
            &mut service,
            String::from(NO_OPEN_FILE_LEFT),
            REFUSED_REQUEST_LIMIT,
        )
        .await;
    });
    tokio::task::yield_now().await;
    tokio::time::sleep(REFUSED_REQUEST_LIMIT / 2).await;
    let question: Vec<u8> = as_line(&Question::Status {})
        .expect("the question can be written")
        .to_vec();
    client
        .write_all(&question)
        .await
        .expect("the slow client can ask");
    let mut heard: Vec<u8> = Vec::new();
    client
        .read_to_end(&mut heard)
        .await
        .expect("the client reads the answer");
    let answer: Answer = from_line(&heard).expect("the answer is understood");
    assert!(
        matches!(answer, Answer::Refused { .. }),
        "the slow client heard another answer: {answer:?}"
    );
    serving.await.expect("the refusal task ends");
}
