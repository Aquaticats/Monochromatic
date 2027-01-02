//! What:
//! Controls that a slow SSH program still hears the agent's refusal.
//! Why:
//! An SSH program that is a moment slower must not find the connection closed while it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the agent', () => {});
//! ```

use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::UnixStream,
};

use super::refuse_an_ssh_program;

use crate::{
    passing_requests_on::how_busy_it_is::REFUSED_REQUEST_LIMIT,
    signing_in_with_ssh::messages_of_an_agent::{
        LIST,
        NOT_POSSIBLE,
        length_of,
    },
};

/// A refusal waits for the request a slow program asks,
/// and it reads the agent's failure.
#[tokio::test(start_paused = true)]
async fn a_refusal_waits_for_a_slow_request_and_the_program_reads_it() {
    let (mut service, mut client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a pair can be made");
    let serving = tokio::spawn(async move {
        refuse_an_ssh_program(&mut service, REFUSED_REQUEST_LIMIT).await;
    });
    tokio::task::yield_now().await;
    tokio::time::sleep(REFUSED_REQUEST_LIMIT / 2).await;
    let asked: [u8; 1] = [LIST];
    let mut request: Vec<u8> = length_of(asked.len()).to_vec();
    request.extend_from_slice(&asked);
    client
        .write_all(&request)
        .await
        .expect("the slow program can ask");
    let mut answer: Vec<u8> = Vec::new();
    client
        .read_to_end(&mut answer)
        .await
        .expect("the program reads the answer");
    let mut expected: Vec<u8> = length_of(NOT_POSSIBLE.len()).to_vec();
    expected.extend_from_slice(&NOT_POSSIBLE);
    assert_eq!(answer, expected, "the slow program heard the refusal");
    serving.await.expect("the refusal task ends");
}
