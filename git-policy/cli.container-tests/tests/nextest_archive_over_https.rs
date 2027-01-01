//! What:
//!  The real download client against a server on this machine.
//! Why:
//!  Stand-in sources cannot show that redirects are followed or that a refused status arrives as an answer.
//!  GitHub answers the pinned address with a redirect.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const server = createServer(...); assert.equal((await fetch(url)).status, 200);
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::nextest_archive_over_https::HttpsNextestArchive;
use git_policy_cli_container_tests::source_snapshot_nextest::{
    NextestArchiveSource,
    NextestFetchResponse,
};
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::net::TcpListener;

/// The body of the one address that answers with a file.
const CONTENT: &[u8] = b"archive bytes \0 and more";

/// Fetches `path` from a server that answers `requests` connections and then ends.
fn fetch(
    path: &str,
    requests: usize,
) -> Result<NextestFetchResponse, String> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("the local address");
    let server = std::thread::spawn(move || {
        for _ in 0..requests {
            let (mut stream, _) = listener.accept().expect("one request");
            let mut lines = BufReader::new(stream.try_clone().expect("a second handle")).lines();
            let request = lines
                .next()
                .expect("a request line")
                .expect("readable text");
            // The empty line ends the request's headers.
            for header in lines {
                if header.expect("readable header").is_empty() {
                    break;
                }
            }
            let (head, body): (&str, &[u8]) = if request.starts_with("GET /moved ") {
                ("302 Found\r\nLocation: /file", b"")
            } else if request.starts_with("GET /file ") {
                ("200 OK", CONTENT)
            } else {
                ("404 Not Found", b"no such file")
            };
            // One write for the whole answer: the client may close once it has read a redirect's head,
            // and a second write would then end this server with a broken pipe (red on GitHub now and then).
            let mut whole = format!(
                "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .into_bytes();
            whole.extend_from_slice(body);
            stream.write_all(&whole).expect("the whole answer");
        }
    });
    let answer = HttpsNextestArchive.fetch(format!("http://{address}{path}").as_str());
    server.join().expect("the server ended cleanly");
    return answer;
}

#[test]
fn a_redirected_archive_arrives_whole() {
    assert_eq!(
        fetch("/moved", 2),
        Ok(NextestFetchResponse {
            ok: true,
            status: 200,
            bytes: CONTENT.to_vec(),
        })
    );
}

#[test]
fn a_refused_status_is_an_answer_without_a_body() {
    assert_eq!(
        fetch("/absent", 1),
        Ok(NextestFetchResponse {
            ok: false,
            status: 404,
            bytes: Vec::new(),
        })
    );
}

#[test]
fn an_unreachable_server_names_the_address() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let url = format!(
        "http://{}/file",
        listener.local_addr().expect("the local address")
    );
    drop(listener);
    let message = HttpsNextestArchive
        .fetch(url.as_str())
        .expect_err("nothing listens there");
    assert!(
        message.starts_with(format!("Downloading {url} failed: ").as_str()),
        "{message}"
    );
}
