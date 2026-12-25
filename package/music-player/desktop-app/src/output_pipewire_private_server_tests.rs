//! The sound output against a private PipeWire (see `output_pipewire_private_server.rs`).
//! Run them with `--run-ignored all` and a `TMPDIR` short enough for a socket.

use super::*;
use super::private_server::*;
use ringbuf::HeapRb;
use ringbuf::traits::{
    Producer,
    Split,
};
use sound_output_recovery::RingHome;
use std::sync::Mutex;

/// The rate of every stream the tests open,
/// the null sink's own.
const RATE: u32 = 48_000;

/// A ring of one channel pair whose read end waits in its home,
/// holding `frames` of a ramp that starts after `first`:
/// frame `n` carries `(first + n + 1) / 2^23` on both channels,
/// so each sample names its place.
fn ramp(first: usize, frames: usize) -> RingHome {
    let (mut producer, consumer) = HeapRb::<f32>::new(frames * 2).split();
    for n in first..first + frames {
        let sample = place(n);
        producer.try_push(sample).expect("room");
        producer.try_push(sample).expect("room");
    }
    return Arc::new(Mutex::new(Some(consumer)));
}

/// The sample that stands at place `n` of the ramp.
fn place(n: usize) -> f32 {
    return (n + 1) as f32 / 8_388_608.0;
}

/// An output with a stream of a ramp,
/// open and paused.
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
        let ring = ramp(0, RATE as usize);
        let _output = open_output(&ring);
        wait_until("the stream", || return !own_props("PipeWire:Interface:Node").is_null());
        for kind in ["PipeWire:Interface:Client", "PipeWire:Interface:Node"] {
            let props = own_props(kind);
            assert_eq!(props["application.name"], "Music Player", "{kind}");
            assert_eq!(props["application.id"], crate::identity::APP_ID, "{kind}");
            assert_eq!(props["application.icon-name"], env!("CARGO_PKG_NAME"), "{kind}");
        }
        assert_eq!(own_props("PipeWire:Interface:Node")["node.name"], env!("CARGO_PKG_NAME"));
        let mixer = output_of("pactl", &["list", "sink-inputs"]);
        println!("{mixer}");
        for line in [
            "application.name = \"Music Player\"",
            "application.icon_name = \"music-player\"",
            "media.name = \"Playback\"",
        ] {
            assert!(mixer.contains(line), "a PulseAudio mixer is not told {line}");
        }
    });
}
