//! The sound output against a private PipeWire (see `output_pipewire_private_server.rs`).
//! Run them with `--run-ignored all` and a `TMPDIR` short enough for a socket.

use super::*;
use crate::private_server::*;
use ringbuf::HeapRb;
use ringbuf::traits::{
    Producer,
    Split,
};
use sound_output_recovery::RingHome;
use std::sync::Mutex;
use std::time::Duration;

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
    let mut output = Output::new(
        std::thread::current(),
        crate::app_volume::AppVolumeTarget::full(),
    )
    .expect("the private server answers");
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
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn the_stream_and_its_connection_carry_the_players_names() {
    in_a_private_server(
        module_path!(),
        "the_stream_and_its_connection_carry_the_players_names",
        || {
            let ring = silent_ring();
            let _output = open_output(&ring);
            // A node does not carry the process's number everywhere, so the stream is found by its name.
            wait_until("the stream", || {
                return node_named(env!("CARGO_PKG_NAME")).is_some();
            });
            let node =
                node_named(env!("CARGO_PKG_NAME")).expect("the stream")["info"]["props"].clone();
            for (kind, props) in [
                ("connection", own_props("PipeWire:Interface:Client")),
                ("stream", node),
            ] {
                assert_eq!(props["application.name"], "Music Player", "{kind}");
                assert_eq!(props["application.id"], crate::identity::APP_ID, "{kind}");
                assert_eq!(
                    props["application.icon-name"],
                    env!("CARGO_PKG_NAME"),
                    "{kind}"
                );
            }
            let mixer = output_of("pactl", &["list", "sink-inputs"]);
            println!("{mixer}");
            for line in [
                "application.name = \"Music Player\"",
                "application.icon_name = \"music-player\"",
                "media.name = \"Playback\"",
            ] {
                assert!(
                    mixer.contains(line),
                    "a PulseAudio mixer is not told {line}"
                );
            }
            // The release's Alpine smoke test (`Containerfile.alpine`) finds the playing stream by these two names
            // in what `pw-link --links` prints.
            wait_until("the stream's link to the sink", || {
                let links = output_of("pw-link", &["--links"]);
                return links.contains(env!("CARGO_PKG_NAME"))
                    && links.contains(&format!("{SINK}:playback_"));
            });
        },
    );
}

/// Stops the recorder also when a test fails.
impl Drop for Recording {
    /// Ends the program and waits for it.
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

/// A second sink,
/// the one the session manager turns to when the first goes.
const OTHER: &str = "othersink";
/// The value of every sample played,
/// so what reached a sink is told from silence.
const LEVEL: f32 = 0.5;

/// An output playing a long constant tone into the first sink,
/// with a second sink there.
fn playing_output() -> (Output, RingHome) {
    output_of(
        "pw-cli",
        &[
            "create-node",
            "adapter",
            &format!(
                "{{ factory.name=support.null-audio-sink node.name={OTHER} media.class=Audio/Sink object.linger=true audio.position=[FL FR] }}"
            ),
        ],
    );
    wait_until("the second sink", || return node_named(OTHER).is_some());
    let (mut producer, consumer) = HeapRb::<f32>::new(RATE as usize * 2 * 60).split();
    while producer.try_push(LEVEL).is_ok() {}
    let ring: RingHome = Arc::new(Mutex::new(Some(consumer)));
    let output = open_output(&ring);
    output.set_playing(true);
    wait_until("the stream in the first sink", || return linked_into(SINK));
    wait_until("samples are taken", || {
        return output.flow() == Flow::Flowing;
    });
    return (output, ring);
}

/// Whether the player's stream is linked into the sink.
fn linked_into(sink: &str) -> bool {
    let links = output_of("pw-link", &["--links"]);
    let mut from_player = false;
    for line in links.lines() {
        if !line.starts_with(' ') {
            from_player = line.starts_with(env!("CARGO_PKG_NAME"));
        } else if from_player && line.contains(&format!("{sink}:playback_")) {
            return true;
        }
    }
    return false;
}

/// Records what one sink plays,
/// until it is stopped.
struct Recording {
    /// The recording program.
    child: std::process::Child,
    /// Where the samples go.
    file: std::path::PathBuf,
}

impl Recording {
    /// Starts to record the sink's monitor,
    /// and returns once the recording is linked.
    fn of(sink: &str) -> Recording {
        let folder = std::env::var_os("XDG_RUNTIME_DIR").expect("the private server's folder");
        let file = std::path::PathBuf::from(folder).join(format!("{sink}.raw"));
        // `--raw` exists from PipeWire 1.3.81; older programs reject it and write raw samples to a file already.
        let help = std::process::Command::new("pw-record")
            .arg("--help")
            .stdin(std::process::Stdio::null())
            .output()
            .map(|answer| {
                return format!(
                    "{}{}",
                    String::from_utf8_lossy(&answer.stdout),
                    String::from_utf8_lossy(&answer.stderr)
                );
            })
            .unwrap_or_default();
        let mut arguments: Vec<&str> = Vec::new();
        if help.contains("--raw") {
            arguments.push("--raw");
        }
        arguments.extend([
            "--format=f32",
            "--rate=48000",
            "--channels=2",
            "--target",
            sink,
        ]);
        let child = std::process::Command::new("pw-record")
            .args(&arguments)
            .args(["-P", "{ stream.capture.sink=true node.name=recording }"])
            .arg(&file)
            // The test's output is read to its end, which a recorder left holding it would put off for ever.
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("pw-record starts");
        wait_until("the recording", || {
            return output_of("pw-link", &["--links"]).contains("recording:input_");
        });
        return Recording {
            child,
            file,
        };
    }

    /// Stops and counts the frames that were not silent.
    fn frames_heard(mut self) -> usize {
        std::thread::sleep(Duration::from_millis(500));
        // An interrupt lets the program write what it holds.
        output_of("kill", &["-INT", &self.child.id().to_string()]);
        drop(self.child.wait());
        let bytes = std::fs::read(&self.file).expect("the recording");
        assert!(
            !bytes.is_empty(),
            "the recording holds samples, silent or not"
        );
        return bytes
            .as_chunks::<8>()
            .0
            .iter()
            .filter(|frame| return frame.iter().any(|byte| return *byte != 0))
            .count();
    }
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_sink_taken_away_is_a_pull_out_and_nothing_reaches_the_other_sink() {
    in_a_private_server(
        module_path!(),
        "a_sink_taken_away_is_a_pull_out_and_nothing_reaches_the_other_sink",
        || {
            let (output, _ring) = playing_output();
            let recording = Recording::of(OTHER);
            let taken = std::time::Instant::now();
            output_of("pw-cli", &["destroy", SINK]);
            wait_until("the verdict", || return output.take_pulled_out());
            // The wait before a verdict is waited, and not much more than it.
            let waited = taken.elapsed();
            println!("the verdict came after {} ms", waited.as_millis());
            assert!(
                waited >= sound_output_recovery::SETTLE_BEFORE_VERDICT,
                "a verdict before the system had its time"
            );
            assert!(
                waited < sound_output_recovery::SETTLE_BEFORE_VERDICT + Duration::from_secs(1),
                "a late verdict"
            );
            wait_until("the stream in the other sink", || return linked_into(OTHER));
            let heard = recording.frames_heard();
            println!("frames heard at the other sink: {heard}");
            assert_eq!(heard, 0);
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_stream_moved_to_another_sink_goes_on_there() {
    in_a_private_server(
        module_path!(),
        "a_stream_moved_to_another_sink_goes_on_there",
        || {
            let (output, _ring) = playing_output();
            let recording = Recording::of(OTHER);
            let stream = node_named(env!("CARGO_PKG_NAME")).expect("the stream")["id"].to_string();
            let other =
                node_named(OTHER).expect("the other sink")["info"]["props"]["object.serial"]
                    .to_string();
            // What a mixer writes when a person chooses another output for a program.
            output_of("pw-metadata", &[&stream, "target.object", &other, "Spa:Id"]);
            wait_until("the stream in the other sink", || return linked_into(OTHER));
            output_of("pw-cli", &["destroy", SINK]);
            std::thread::sleep(sound_output_recovery::SETTLE_BEFORE_VERDICT * 2);
            assert!(
                !output.take_pulled_out(),
                "the sink that went was no longer playing"
            );
            assert!(recording.frames_heard() > 0, "the music is heard there");
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_session_manager_stopped_with_its_sinks_is_no_pull_out() {
    in_a_private_server(
        module_path!(),
        "a_session_manager_stopped_with_its_sinks_is_no_pull_out",
        || {
            let (output, _ring) = playing_output();
            let manager = objects()
            .into_iter()
            .find(|object| {
                let name = object["info"]["props"]["application.name"].as_str().unwrap_or_default();
                return object["type"] == "PipeWire:Interface:Client" && name.starts_with("WirePlumber");
            })
            .expect("the session manager's connection")["info"]["props"]["application.process.id"]
            .to_string();
            // The sink goes and, at once, the session manager: the order in which a restarting system takes them.
            output_of("pw-cli", &["destroy", SINK]);
            output_of("kill", &["-TERM", manager.trim_matches('"')]);
            std::thread::sleep(sound_output_recovery::SETTLE_BEFORE_VERDICT * 2);
            assert!(!output.take_pulled_out());
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn the_only_sink_taken_away_is_a_pull_out_and_never_reads_as_nowhere_to_play() {
    in_a_private_server(
        module_path!(),
        "the_only_sink_taken_away_is_a_pull_out_and_never_reads_as_nowhere_to_play",
        || {
            let (mut producer, consumer) = HeapRb::<f32>::new(RATE as usize * 2 * 60).split();
            while producer.try_push(LEVEL).is_ok() {}
            let ring: RingHome = Arc::new(Mutex::new(Some(consumer)));
            let output = open_output(&ring);
            output.set_playing(true);
            wait_until("samples are taken", || {
                return output.flow() == Flow::Flowing;
            });
            output_of("pw-cli", &["destroy", SINK]);
            // The controller tells a person about a stream that waits, so it must not read so before the verdict.
            wait_until("the verdict", || {
                let flow = output.flow();
                let pulled = output.take_pulled_out();
                assert!(
                    pulled || flow != Flow::Waiting,
                    "a waiting stream before the verdict"
                );
                return pulled;
            });
        },
    );
}
