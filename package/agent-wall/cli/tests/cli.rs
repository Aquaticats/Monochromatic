//! Exercise the installed interface through child processes,
//! including real service restart and PID lookup.

use monochromatic_empty_home as _;

use std::path::Path;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

use serde_json::Value;
use tempfile::TempDir;

const AW: &str = env!("CARGO_BIN_EXE_aw");
// Limit the time a single client call may take in the sleeping recipient test.
const RECIPIENT_LIFETIME: Duration = Duration::from_secs(60);

struct Wall {
    home: TempDir,
    peers: Vec<Child>,
}

impl Wall {
    fn new() -> Self {
        let build = Path::new(AW)
            .parent()
            .expect("binary in the build directory");
        return Self {
            home: tempfile::tempdir_in(build).expect("disposable home in the build directory"),
            peers: Vec::new(),
        };
    }

    fn command(
        &self,
        args: &[&str],
    ) -> Command {
        let root = self.home.path();
        let mut command = Command::new(AW);
        command
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("test PATH"))
            .env("HOME", root)
            .env("AW_STATE_DIR", root.join("state"))
            .env("AW_RUNTIME_DIR", root.join("run"))
            .current_dir(root);
        return command;
    }

    fn run(
        &self,
        args: &[&str],
    ) -> String {
        let output = self.command(args).output().expect("run aw");
        assert!(output.status.success(), "aw {args:?} failed: {output:?}");
        return String::from_utf8(output.stdout).expect("UTF-8 terminal output");
    }

    fn reject(
        &self,
        args: &[&str],
    ) -> Output {
        let output = self.command(args).output().expect("run aw");
        assert!(
            !output.status.success(),
            "aw {args:?} unexpectedly succeeded: {output:?}"
        );
        return output;
    }

    fn rows(
        &self,
        args: &[&str],
    ) -> Vec<Value> {
        return serde_json::from_str(&self.run(args)).expect("aw returned a JSON array");
    }

    fn inbox(&self) -> Vec<Value> {
        return self.rows(&["read", "--json"]);
    }

    fn register(
        &self,
        family: &str,
        id: &str,
        name: &str,
        pid: u32,
    ) {
        let signal = self.run(&[
            "register",
            family,
            id,
            "--name",
            name,
            "--pid",
            &pid.to_string(),
            "--wake",
            if family == "agy" { "event" } else { "file" },
        ]);
        assert!(Path::new(signal.trim()).is_absolute(), "{signal}");
    }

    fn peer(
        &mut self,
        family: &str,
        id: &str,
        name: &str,
    ) {
        // A reader stays alive until the parent closes its pipe, including on a crash.
        // The first release runner waited for every sleep process to time out after kill.
        let child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("start an idle recipient outside the sender's ancestry");
        let pid = child.id();
        self.peers.push(child);
        self.register(family, id, name, pid);
    }

    fn pending(
        &self,
        family: &str,
        id: &str,
    ) -> Vec<Value> {
        return self.rows(&["pending", family, id, "--json"]);
    }

    fn receive(
        &self,
        family: &str,
        id: &str,
        post: &Value,
        wake: bool,
    ) {
        let notices = self.pending(family, id);
        let [notice] = notices.as_slice() else {
            panic!("expected one notice for {family} {id}, got {notices:?}");
        };
        assert_eq!(notice["id"], post["id"]);
        assert_eq!(notice["wake"], wake);
        self.run(&["ack", family, id, &post["id"].to_string()]);
        assert!(self.pending(family, id).is_empty());
    }
}

impl Drop for Wall {
    fn drop(&mut self) {
        // Even a failing assertion must release the listener and reap the children it started.
        let shutdown = self.command(&["shutdown"]).output();
        for peer in &mut self.peers {
            drop(peer.stdin.take());
            let _ = peer.wait();
        }
        if !std::thread::panicking() {
            let output = shutdown.expect("request service shutdown");
            assert!(
                output.status.success(),
                "service shutdown failed: {output:?}"
            );
        }
    }
}

#[test]
fn quiet_posts_keep_literal_text_and_page_newest_first_across_restart() {
    let mut wall = Wall::new();
    wall.peer("claude", "fern-id", "fern");
    let literal = "@everyone \"$(false)\"\n@fern · quoted text";
    let latest = "An address in the middle @fern stays literal.";
    wall.run(&["send", "--", literal]);
    wall.run(&["send", latest]);
    assert!(wall.pending("claude", "fern-id").is_empty());

    let all = wall.inbox();
    let [new, old] = all.as_slice() else {
        panic!("expected both posts, got {all:?}");
    };
    assert_eq!(old["body"], literal);
    assert_eq!(new["body"], latest);
    let cursor = new["id"].to_string();
    let first = wall.rows(&["read", "--limit", "1", "--json"]);
    let second = wall.rows(&["read", "--before", &cursor, "--json"]);
    assert_eq!(first.as_slice(), std::slice::from_ref(new));
    assert_eq!(second.as_slice(), std::slice::from_ref(old));
    assert!(wall.run(&["read", &cursor]).contains(latest));
    wall.run(&["shutdown"]);
    assert_eq!(wall.inbox(), all);
    wall.run(&["clear", "--before", &cursor, "--preview"]);
    assert_eq!(wall.inbox(), all);
    wall.reject(&["clear", "--before", &cursor]);
    assert_eq!(wall.inbox(), all);
    wall.run(&["clear", "--before", &cursor, "--confirm"]);
    assert_eq!(wall.inbox(), first);
}

#[test]
fn overlapping_addresses_choose_the_strongest_notice_for_each_peer() {
    let mut wall = Wall::new();
    wall.peer("claude", "fern-id", "fern");
    wall.peer("claude", "ash-id", "ash");
    wall.peer("pi", "moss-id", "moss");
    wall.run(&["send", "@claude", "--", "@moss stays in the body"]);
    let family = &wall.inbox()[0];
    wall.receive("claude", "fern-id", family, false);
    wall.receive("claude", "ash-id", family, false);
    assert!(wall.pending("pi", "moss-id").is_empty());

    for targets in [
        ["@fern", "@fern-id", "@claude", "@everyone"],
        ["@everyone", "@claude", "@fern-id", "@fern"],
    ] {
        let mut args = vec!["send"];
        args.extend(targets);
        args.extend(["--", "Only Fern should wake"]);
        wall.run(&args);
        let post = &wall.inbox()[0];
        wall.receive("claude", "fern-id", post, true);
        wall.receive("claude", "ash-id", post, false);
        wall.receive("pi", "moss-id", post, false);
    }
}

#[test]
fn the_nearest_registered_sender_never_gets_its_own_notice() {
    let mut wall = Wall::new();
    wall.peer("claude", "ash-id", "ash");
    wall.register("claude", "fern-id", "fern", std::process::id());
    wall.run(&[
        "send",
        "@fern",
        "@fern-id",
        "--",
        "Visible only in the inbox",
    ]);
    assert!(wall.pending("claude", "fern-id").is_empty());
    assert!(wall.pending("claude", "ash-id").is_empty());
    wall.run(&[
        "send",
        "@everyone",
        "@fern-id",
        "@claude",
        "@fern",
        "--",
        "Peers only",
    ]);
    let all = wall.inbox();
    assert_eq!(all[1]["body"], "Visible only in the inbox");
    assert_eq!(all[0]["body"], "Peers only");
    assert!(wall.pending("claude", "fern-id").is_empty());
    wall.receive("claude", "ash-id", &all[0], false);
}

#[test]
fn an_inherited_agent_id_cannot_send_notices_as_a_different_session() {
    let mut wall = Wall::new();
    wall.peer("claude", "ash-id", "ash");
    wall.register("pi", "fern-id", "fern", std::process::id());
    let output = wall
        .command(&["send", "@everyone", "@ash", "--", "A mismatched identity"])
        .env("AW_SESSION_ID", "ash-id")
        .output()
        .expect("send with an inherited session ID");
    assert!(!output.status.success(), "{output:?}");
    assert!(wall.pending("pi", "fern-id").is_empty());
    assert!(wall.pending("claude", "ash-id").is_empty());
    let all = wall.inbox();
    let [post] = all.as_slice() else {
        panic!("the post must be saved exactly once: {all:?}");
    };
    assert_eq!(post["body"], "A mismatched identity");
    wall.run(&["notify", &post["id"].to_string(), "@everyone", "@ash"]);
    wall.receive("claude", "ash-id", post, true);
    assert_retry(post, &wall);
}

#[test]
fn ambiguous_names_preserve_the_post_and_retry_only_the_missed_recipient() {
    let mut wall = Wall::new();
    wall.peer("claude", "fern-id", "fern");
    wall.peer("pi", "moss-id", "moss");
    wall.peer("pi", "other-id", "moss");
    let failure = wall.reject(&["send", "@fern", "@moss", "--", "One saved post"]);
    let all = wall.inbox();
    let [post] = all.as_slice() else {
        panic!("expected a single saved post, got {all:?}");
    };
    let id = post["id"].to_string();
    let feedback = format!(
        "{}{}",
        String::from_utf8_lossy(&failure.stdout),
        String::from_utf8_lossy(&failure.stderr)
    );
    assert!(
        feedback.contains("moss") && feedback.contains(&id),
        "{feedback}"
    );
    wall.receive("claude", "fern-id", post, true);
    assert!(wall.pending("pi", "moss-id").is_empty());
    assert!(wall.pending("pi", "other-id").is_empty());
    wall.run(&["notify", &id, "@moss-id"]);
    wall.receive("pi", "moss-id", post, true);
    assert!(wall.pending("claude", "fern-id").is_empty());
    assert!(wall.pending("pi", "other-id").is_empty());
    wall.reject(&["notify", &id, "@other-id"]);
    assert_retry(post, &wall);
}

#[test]
fn a_closed_session_gets_no_deferred_wake_when_it_returns() {
    let mut wall = Wall::new();
    wall.peer("pi", "moss-id", "moss");
    wall.run(&["unregister", "pi", "moss-id"]);
    wall.reject(&["send", "@moss-id", "--", "Read after returning"]);
    wall.peer("pi", "moss-id", "moss");
    assert!(wall.pending("pi", "moss-id").is_empty());
    assert_eq!(wall.inbox()[0]["body"], "Read after returning");
}

#[test]
fn sending_and_reading_finish_while_the_recipient_is_still_asleep() {
    let mut wall = Wall::new();
    wall.peer("claude", "fern-id", "fern");
    let control = ["who", "--json"];
    let post = [
        "send",
        "@fern",
        "--",
        "Sending does not wait for the recipient",
    ];
    let read = ["read", "--json"];
    for args in [control.as_slice(), &post, &control, &read] {
        let start = Instant::now();
        let result = wall.run(args);
        let elapsed = start.elapsed();
        assert!(!result.is_empty());
        assert!(elapsed < RECIPIENT_LIFETIME, "aw {args:?} took {elapsed:?}");
        println!("aw {} while the recipient sleeps took {elapsed:?}", args[0]);
    }
    assert!(wall.peers[0].try_wait().expect("check sleeper").is_none());
    wall.receive("claude", "fern-id", &wall.inbox()[0], true);
}
fn assert_retry(
    post: &Value,
    wall: &Wall,
) {
    let updated = wall.inbox();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0]["id"], post["id"]);
    assert_eq!(updated[0]["body"], post["body"]);
    assert_eq!(updated[0]["missing"], serde_json::json!([]));
}

#[test]
fn aliases_follow_the_live_run_and_do_not_make_a_closed_id_a_recipient() {
    let mut wall = Wall::new();
    wall.peer("agy", "kite-id", "");
    wall.run(&["name", "agy", "kite-id", "kite"]);
    wall.reject(&["name", "agy", "kite-id", "everyone"]);
    let receipt = wall.run(&["send", "@kite", "--", "Take another look"]);
    assert!(receipt.contains("no immediate wake"));
    wall.receive("agy", "kite-id", &wall.inbox()[0], true);
    wall.run(&["unregister", "agy", "kite-id"]);
    wall.peer("agy", "kite-id", "");
    wall.reject(&["send", "@kite", "--", "Old name"]);
    assert!(wall.pending("agy", "kite-id").is_empty());
}

#[test]
fn piped_bodies_never_create_targets() {
    use std::io::Write;
    let mut wall = Wall::new();
    wall.peer("pi", "moss-id", "moss");
    let mut sender = wall
        .command(&["send"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let message = "@everyone\n@pi @moss\n";
    sender
        .stdin
        .take()
        .unwrap()
        .write_all(message.as_bytes())
        .unwrap();
    assert!(sender.wait().unwrap().success());
    assert_eq!(wall.inbox()[0]["body"], message);
    assert!(wall.pending("pi", "moss-id").is_empty());
}

#[test]
fn racing_consumers_cannot_both_claim_a_notice() {
    let mut wall = Wall::new();
    wall.peer("claude", "fern-id", "fern");
    wall.run(&["send", "@fern", "--", "Claim once"]);
    let mut command = wall.command(&["pending", "claude", "fern-id", "--json"]);
    command.stdout(Stdio::piped());
    let first = command.spawn().unwrap();
    let second = command.spawn().unwrap();
    let claimed: Vec<Value> = [first, second]
        .into_iter()
        .flat_map(|child| {
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success());
            return serde_json::from_slice::<Vec<Value>>(&out.stdout).unwrap();
        })
        .collect();
    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0]["id"], wall.inbox()[0]["id"]);
}

#[test]
fn concurrent_starters_and_restarts_preserve_one_inbox() {
    let wall = Wall::new();
    let input = ["first server candidate", "other server candidate"];
    let clients = input.map(|message| {
        return wall
            .command(&["send", "--", message])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
    });
    for mut client in clients {
        assert!(client.wait().unwrap().success());
    }
    wall.run(&["shutdown"]);
    let posts = wall.inbox();
    assert_eq!(posts.len(), input.len());
    assert!(posts[0]["id"].as_i64() > posts[1]["id"].as_i64());
    for message in input {
        assert!(posts.iter().any(|p| return p["body"] == message));
    }
}
