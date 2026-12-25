//! The sound output against a private PipeWire (see `output_pipewire_private_server.rs`).
//! Run them with `--run-ignored all` and a `TMPDIR` short enough for a socket.

use super::*;
use super::private_server::*;
use ringbuf::HeapRb;
use ringbuf::traits::Split;
use sound_output_recovery::RingHome;
use std::sync::Mutex;

/// The rate of every stream the tests open,
/// the null sink's own.
const RATE: u32 = 48_000;

/// An empty ring of one channel pair whose read end waits in its home.
fn silent_ring() -> RingHome {
    let (_producer, consumer) = HeapRb::<f32>::new(RATE as usize).split();
    return Arc::new(Mutex::new(Some(consumer)));
}

/// An output with an open stream,
/// paused.
fn open_output(ring: &RingHome) -> Output {
    let mut output = Output::new(std::thread::current()).expect("the private server answers");
    output.open(ring, RATE, 2, RATE as usize).expect("a stream");
    return output;
}

/// The properties of the node or client of this process that satisfy `kind`.
fn own_props(kind: &str) -> serde_json::Value {
    let me = std::process::id().to_string();
    return objects()
        .into_iter()
        .find(|object| {
            let props = &object["info"]["props"];
            let process = &props["application.process.id"];
            let is_me = process.to_string().trim_matches('"') == me;
            return object["type"] == kind && is_me;
        })
        .map(|object| return object["info"]["props"].clone())
        .unwrap_or_default();
}

#[test]
#[ignore = "starts a private sound server of its own: needs PipeWire's programs"]
fn the_stream_and_its_connection_carry_the_players_names() {
    in_a_private_server(module_path!(), "the_stream_and_its_connection_carry_the_players_names", || {
        let ring = silent_ring();
        let _output = open_output(&ring);
        // A node does not carry the process's number everywhere, so the stream is found by its name.
        wait_until("the stream", || return node_named(env!("CARGO_PKG_NAME")).is_some());
        let node = node_named(env!("CARGO_PKG_NAME")).expect("the stream")["info"]["props"].clone();
        for (kind, props) in [("connection", own_props("PipeWire:Interface:Client")), ("stream", node)] {
            assert_eq!(props["application.name"], "Music Player", "{kind}");
            assert_eq!(props["application.id"], crate::identity::APP_ID, "{kind}");
            assert_eq!(props["application.icon-name"], env!("CARGO_PKG_NAME"), "{kind}");
        }
        let mixer = output_of("pactl", &["list", "sink-inputs"]);
        println!("{mixer}");
        for line in [
            "application.name = \"Music Player\"",
            "application.icon_name = \"music-player\"",
            "media.name = \"Playback\"",
        ] {
            assert!(mixer.contains(line), "a PulseAudio mixer is not told {line}");
        }
        // The release's Alpine smoke test (`Containerfile.alpine`) finds the playing stream by these two names
        // in what `pw-link --links` prints.
        wait_until("the stream's link to the sink", || {
            let links = output_of("pw-link", &["--links"]);
            return links.contains(env!("CARGO_PKG_NAME")) && links.contains(&format!("{SINK}:playback_"));
        });
    });
}
