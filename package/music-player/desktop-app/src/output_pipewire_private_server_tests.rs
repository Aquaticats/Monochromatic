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
use std::time::{
    Duration,
    Instant,
};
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
        // A node does not carry the process's number everywhere, so the stream is found by its name.
        own_stream_id();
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
    });
}

/// Looks at the output as the engine thread does,
/// every ten milliseconds,
/// for `how_long`.
/// `rests` is off for the measurement's arm that stands for the player before the rest.
fn look_for(output: &Output, how_long: Duration, rests: bool) {
    let until = Instant::now() + how_long;
    while Instant::now() < until {
        if rests {
            output.rest_when_quiet();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Whether the server calls this process's stream,
/// as a mixer is told it (`Corked: yes` when not).
fn corked() -> bool {
    return output_of("pactl", &["list", "sink-inputs"]).contains("Corked: yes");
}

/// The server's own number of this process's stream.
fn own_stream_id() -> String {
    wait_until("the stream", || return node_named(env!("CARGO_PKG_NAME")).is_some());
    return node_named(env!("CARGO_PKG_NAME")).expect("the stream")["id"].to_string();
}

/// The recorded sound is the ramp from place `first` on,
/// with nothing missing and nothing twice.
fn assert_ramp(sound: &[f32], first: usize) {
    for (index, sample) in sound.iter().enumerate() {
        assert!(
            *sample == place(first + index),
            "sample {index} of {} is {sample} and not {}: sound was lost or heard twice",
            sound.len(),
            place(first + index)
        );
    }
}

#[test]
#[ignore = "starts a private sound server of its own: needs PipeWire's programs"]
fn a_paused_stream_rests_and_play_goes_on_with_the_next_sample() {
    in_a_private_server(module_path!(), "a_paused_stream_rests_and_play_goes_on_with_the_next_sample", || {
        let ring = ramp(0, 10 * RATE as usize);
        let recorder = Recorder::start();
        let output = open_output(&ring);
        for round in 0..3 {
            output.set_playing(true);
            look_for(&output, Duration::from_millis(500), true);
            assert!(!corked(), "round {round}: a playing stream is not corked");
            assert_eq!(output.flow(), Flow::Flowing, "round {round}");
            output.set_playing(false);
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "round {round}: a paused stream still counts as playing");
            assert_eq!(output.flow(), Flow::Flowing, "round {round}: a resting output stands well");
        }
        // Play pressed again at once, and after a pause too short to rest.
        for pause in [505_u64, 520, 50, 0] {
            output.set_playing(true);
            look_for(&output, Duration::from_millis(200), true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(pause), true);
        }
        output.set_playing(true);
        look_for(&output, WAKE_LOOK, true);
        assert_eq!(output.flow(), Flow::Flowing, "a woken stream plays");
        output.set_playing(false);
        look_for(&output, Duration::from_millis(300), true);
        let sound = recorder.sound();
        assert!(sound.len() > 2 * RATE as usize, "only {} samples sounded", sound.len());
        assert_ramp(&sound, 0);
        assert!(!output.is_lost());
    });
}

/// Long enough for a woken stream that does not play to be found out.
const WAKE_LOOK: Duration = Duration::from_millis(3500);

#[test]
#[ignore = "starts a private sound server of its own: needs PipeWire's programs"]
fn a_volume_set_in_a_mixer_while_the_stream_rests_is_kept() {
    in_a_private_server(module_path!(), "a_volume_set_in_a_mixer_while_the_stream_rests_is_kept", || {
        let ring = ramp(0, 10 * RATE as usize);
        let recorder = Recorder::start();
        let output = open_output(&ring);
        output.set_playing(true);
        look_for(&output, Duration::from_millis(300), true);
        output.set_playing(false);
        look_for(&output, Duration::from_millis(1500), true);
        assert!(corked(), "the stream rests");
        let heard_before = recorder.sound().len();
        output_of("pw-cli", &["set-param", &own_stream_id(), "Props", "{ channelVolumes: [ 0.25, 0.25 ] }"]);
        look_for(&output, Duration::from_millis(500), true);
        output.set_playing(true);
        look_for(&output, Duration::from_millis(1000), true);
        let sound = recorder.sound();
        // Well past the volume's own ramp: the sample that stands at this place is a quarter of the ramp's.
        let index = heard_before + RATE as usize / 2;
        let ratio = sound[index] / place(index);
        assert!((ratio - 0.25).abs() < 0.001, "the mixer's volume was not kept: {ratio} of the sample");
    });
}

#[test]
#[ignore = "starts a private sound server of its own: needs PipeWire's programs"]
fn a_seek_while_the_stream_rests_plays_from_the_new_place() {
    in_a_private_server(module_path!(), "a_seek_while_the_stream_rests_plays_from_the_new_place", || {
        let ring = ramp(0, 10 * RATE as usize);
        let recorder = Recorder::start();
        let mut output = open_output(&ring);
        output.set_playing(true);
        look_for(&output, Duration::from_millis(300), true);
        output.set_playing(false);
        look_for(&output, Duration::from_millis(1500), true);
        assert!(corked(), "the stream rests");
        let heard_before = recorder.sound().len();
        // A seek is a new ring and a new stream.
        let sought = ramp(100_000, RATE as usize);
        output.open(&sought, RATE, 2, RATE as usize).expect("the stream of the seek");
        look_for(&output, Duration::from_millis(1500), true);
        assert!(corked(), "the new stream rests as well");
        output.set_playing(true);
        look_for(&output, Duration::from_millis(500), true);
        let sound = recorder.sound();
        assert!(sound.len() > heard_before + RATE as usize / 4, "nothing sounded after the seek");
        assert_ramp(&sound[heard_before..], 100_000);
    });
}

#[test]
#[ignore = "starts a private sound server of its own: needs PipeWire's programs"]
fn a_sink_that_goes_while_the_stream_rests_is_noticed_at_play() {
    in_a_private_server(module_path!(), "a_sink_that_goes_while_the_stream_rests_is_noticed_at_play", || {
        let ring = ramp(0, 10 * RATE as usize);
        let output = open_output(&ring);
        output.set_playing(true);
        look_for(&output, Duration::from_millis(300), true);
        output.set_playing(false);
        look_for(&output, Duration::from_millis(1500), true);
        assert!(corked(), "the stream rests");
        // The PulseAudio layer would put a dummy sink in the place of the last one; without it there is none.
        output_of("pactl", &["unload-module", "module-always-sink"]);
        output_of("pw-cli", &["destroy", SINK]);
        wait_until("the sink's end", || return node_named(SINK).is_none());
        look_for(&output, Duration::from_millis(500), true);
        output.set_playing(true);
        look_for(&output, WAKE_LOOK, true);
        assert!(
            output.flow() == Flow::Waiting || output.is_lost(),
            "nothing to play to and the output says {:?}",
            output.flow()
        );
        if !output.is_lost() {
            make_the_sink();
            let recorder = Recorder::start();
            wait_until("the stream plays again", || return output.flow() == Flow::Flowing);
            look_for(&output, Duration::from_millis(500), true);
            assert!(!recorder.sound().is_empty(), "the new sink hears nothing");
        }
    });
}

/// Measures the time from Play to the first sound at the sink,
/// resting and not resting in turns.
/// `MUSIC_PLAYER_PAUSE_MS` is the pause and `MUSIC_PLAYER_ROUNDS` the number of turns.
#[test]
#[ignore = "a measurement, run by name against a private sound server"]
fn measure_first_sound_after_play() {
    in_a_private_server(module_path!(), "measure_first_sound_after_play", || {
        let number = |name: &str, otherwise: u64| {
            return std::env::var(name).ok().and_then(|text| return text.parse().ok()).unwrap_or(otherwise);
        };
        let pause = Duration::from_millis(number("MUSIC_PLAYER_PAUSE_MS", 1000));
        let rounds = number("MUSIC_PLAYER_ROUNDS", 10);
        let seconds = (rounds * 2 * 2) as usize + 10;
        let ring = ramp(0, seconds * RATE as usize);
        let recorder = Recorder::start();
        let output = open_output(&ring);
        output.set_playing(true);
        std::thread::sleep(Duration::from_millis(500));
        for round in 0..rounds {
            for rests in [false, true] {
                output.set_playing(false);
                // Uneven, so that Play lands anywhere in a graph cycle.
                look_for(&output, pause + Duration::from_millis(round * 7 % 23), rests);
                assert_eq!(corked(), rests, "the arm stands as it is called");
                let sink = node_named(SINK).expect("the sink")["info"]["state"].clone();
                let asked = Instant::now();
                output.set_playing(true);
                wait_until("sound", || return recorder.first_sound_after(asked).is_some());
                let took = recorder.first_sound_after(asked).expect("sound") - asked;
                println!(
                    "first-sound pause_ms={} rests={rests} sink={sink} micros={}",
                    pause.as_millis(),
                    took.as_micros()
                );
                std::thread::sleep(Duration::from_millis(400));
            }
        }
    });
}
