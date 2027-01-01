//! What:
//!     Gives the words a kept-connection call builds to the real `ssh -G`.
//! Why:
//!     On 2027-01-01 every numbered option of the host connection carried its name twice
//!     while every stand-in stayed green,
//!     so a real OpenSSH client must take the words this crate builds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ssh -G -F /dev/null -o ControlPath=... ... mvm-kept
//! ```

/// Import the option builder under test.
use super::kept_options;
/// Import the process builder that starts the real ssh.
use std::process::Command;

/// The real `ssh -G` accepts the kept words with the socket path spelled once.
#[test]
fn real_ssh_reads_the_kept_words_without_refusal() {
    let home = std::env::var_os("HOME").expect("the empty home of this test");
    let scratch = tempfile::tempdir_in(home).expect("a scratch folder under the empty home");
    let messages = scratch.path().join("ssh-messages");
    let socket: &str = "/run/user/1000/mvm-gcloud-ssh/a-b";
    let control: String = format!("ControlPath={socket}");
    let words: Vec<String> = kept_options(socket);
    assert_eq!(
        words,
        [
            "-F",
            "/dev/null",
            "-o",
            control.as_str(),
            "-o",
            "ControlMaster=no",
            "-o",
            "ProxyCommand=false",
            "-o",
            "LogLevel=DEBUG1",
            "-o",
            "BatchMode=yes",
        ]
        .map(str::to_owned)
        .to_vec()
    );
    let output = Command::new("ssh")
        .arg("-E")
        .arg(messages.as_os_str())
        .args(words.as_slice())
        .arg("-G")
        .arg("mvm-kept")
        .output()
        .expect("the real ssh must start");
    assert!(
        output.status.success(),
        "the real ssh refused the kept words: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(output.stdout.as_slice()).starts_with("host mvm-kept\n"),
        "the real ssh must name the kept destination"
    );
}
