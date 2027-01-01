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
use std::io::Read;
use std::process::{
    Command,
    Stdio,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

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
/// A ring of one channel pair whose read end waits in its home,
/// holding `frames` of a ramp that starts after `first`:
/// frame `n` carries `(first + n + 1) / 2^23` on both channels,
/// so each sample names its place.
fn ramp(
    first: usize,
    frames: usize,
) -> RingHome {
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

/// Looks at the output as the engine thread does,
/// every ten milliseconds,
/// for `how_long`.
/// `rests` is off for the measurement's arm that stands for the player before the rest.
fn look_for(
    output: &Output,
    how_long: Duration,
    rests: bool,
) {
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
    wait_until("the stream", || {
        return node_named(env!("CARGO_PKG_NAME")).is_some();
    });
    return node_named(env!("CARGO_PKG_NAME")).expect("the stream")["id"].to_string();
}

/// The state PipeWire gives the player's node.
fn node_state() -> String {
    return node_named(env!("CARGO_PKG_NAME"))
        .map(|node| return node["info"]["state"].to_string())
        .unwrap_or_default();
}

/// The recorded sound is the ramp from place `first` on,
/// with nothing missing and nothing twice.
fn assert_ramp(
    sound: &[f32],
    first: usize,
) {
    for (index, sample) in sound.iter().enumerate() {
        assert!(
            *sample == place(first + index),
            "sample {index} of {} is {sample} and not {}: sound was lost or heard twice",
            sound.len(),
            place(first + index)
        );
    }
}

/// What the sink was given,
/// recorded from its monitor,
/// with the time each piece arrived.
struct Recorder {
    /// The `pw-record` program.
    child: std::process::Child,
    /// The pieces:
    /// when each arrived and its left channel samples.
    pieces: Arc<Mutex<Vec<(Instant, Vec<f32>)>>>,
}

impl Recorder {
    /// Starts recording and waits for the first piece.
    fn start() -> Recorder {
        let help = Command::new("pw-record")
            .arg("--help")
            .stdin(Stdio::null())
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
            SINK,
            "--latency",
            "128",
            "-",
        ]);
        let mut child = Command::new("pw-record")
            .args(&arguments)
            .args(["-P", "{ stream.capture.sink=true node.name=recording }"])
            .stdout(Stdio::piped())
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("pw-record starts");
        let mut from_it = child.stdout.take().expect("its output is piped");
        let pieces: Arc<Mutex<Vec<(Instant, Vec<f32>)>>> = Arc::default();
        let kept = Arc::clone(&pieces);
        std::thread::spawn(move || {
            let mut bytes = vec![0_u8; 65536];
            let mut rest: Vec<u8> = Vec::new();
            while let Ok(read) = from_it.read(&mut bytes) {
                if read == 0 {
                    break;
                }
                let at = Instant::now();
                rest.extend_from_slice(&bytes[..read]);
                let whole = rest.len() - rest.len() % 8;
                let left: Vec<f32> = rest[..whole]
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|frame| {
                        return f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
                    })
                    .collect();
                rest.drain(..whole);
                kept.lock().expect("the pieces").push((at, left));
            }
        });
        let recorder = Recorder {
            child,
            pieces,
        };
        wait_until("the recording", || {
            return !recorder.pieces.lock().expect("the pieces").is_empty();
        });
        return recorder;
    }

    /// Every sample that is not silence,
    /// in the order the sink got them.
    fn sound(&self) -> Vec<f32> {
        return self
            .pieces
            .lock()
            .expect("the pieces")
            .iter()
            .flat_map(|(_, samples)| return samples.iter().copied())
            .filter(|sample| return *sample != 0.0)
            .collect();
    }

    /// When the first sample that is not silence arrived among the pieces after `since`.
    fn first_sound_after(
        &self,
        since: Instant,
    ) -> Option<Instant> {
        return self
            .pieces
            .lock()
            .expect("the pieces")
            .iter()
            .find(|(at, samples)| {
                return *at > since && samples.iter().any(|sample| return *sample != 0.0);
            })
            .map(|(at, _)| return *at);
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_stream_only_opened_rests_and_play_starts_at_its_first_sample() {
    in_a_private_server(
        module_path!(),
        "a_stream_only_opened_rests_and_play_starts_at_its_first_sample",
        || {
            let ring = ramp(0, 4 * RATE as usize);
            let recorder = Recorder::start();
            let output = open_output(&ring);
            look_for(&output, Duration::from_millis(700), true);
            println!(
                "opened: corked={} state={} flow={:?}",
                corked(),
                node_state(),
                output.flow()
            );
            assert!(corked(), "a stream only opened does not rest");
            assert_eq!(output.flow(), Flow::Flowing, "a resting output stands well");
            assert!(recorder.sound().is_empty(), "nothing sounds before Play");
            output.set_playing(true);
            look_for(&output, Duration::from_millis(400), true);
            let sound = recorder.sound();
            assert!(!sound.is_empty(), "Play sounds");
            assert_ramp(&sound, 0);
            assert!(!output.is_lost());
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_paused_stream_rests_and_play_goes_on_with_the_next_sample() {
    in_a_private_server(
        module_path!(),
        "a_paused_stream_rests_and_play_goes_on_with_the_next_sample",
        || {
            let ring = ramp(0, 12 * RATE as usize);
            let recorder = Recorder::start();
            let output = open_output(&ring);
            for round in 0..2 {
                output.set_playing(true);
                look_for(&output, Duration::from_millis(400), true);
                assert!(!corked(), "round {round}: a playing stream is not corked");
                assert_eq!(output.flow(), Flow::Flowing, "round {round}");
                output.set_playing(false);
                look_for(&output, Duration::from_millis(1500), true);
                println!(
                    "paused round {round}: corked={} state={} flow={:?}",
                    corked(),
                    node_state(),
                    output.flow()
                );
                assert!(
                    corked(),
                    "round {round}: a paused stream still counts as playing"
                );
                assert_eq!(
                    output.flow(),
                    Flow::Flowing,
                    "round {round}: a resting output stands well"
                );
                assert!(!output.is_lost(), "round {round}");
            }
            // Play pressed again after a quiet pause, and after a pause too short to rest.
            for pause in [505_u64, 520, 50, 0] {
                output.set_playing(true);
                look_for(&output, Duration::from_millis(200), true);
                output.set_playing(false);
                look_for(&output, Duration::from_millis(pause), true);
            }
            output.set_playing(true);
            look_for(&output, Duration::from_millis(400), true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(300), true);
            let sound = recorder.sound();
            assert!(
                sound.len() > RATE as usize,
                "only {} samples sounded",
                sound.len()
            );
            assert_ramp(&sound, 0);
            assert!(!output.is_lost());
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_pause_during_a_start_rests_and_play_goes_on_from_the_first_sample() {
    in_a_private_server(
        module_path!(),
        "a_pause_during_a_start_rests_and_play_goes_on_from_the_first_sample",
        || {
            let ring = ramp(0, 4 * RATE as usize);
            let recorder = Recorder::start();
            let output = open_output(&ring);
            output.set_playing(true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "a pause during a start rests the stream");
            assert_eq!(output.flow(), Flow::Flowing);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(400), true);
            let sound = recorder.sound();
            assert!(!sound.is_empty(), "Play after the pause sounds");
            assert_ramp(&sound, 0);
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_volume_set_in_a_mixer_while_the_stream_rests_is_kept() {
    in_a_private_server(
        module_path!(),
        "a_volume_set_in_a_mixer_while_the_stream_rests_is_kept",
        || {
            let ring = ramp(0, 8 * RATE as usize);
            let recorder = Recorder::start();
            let output = open_output(&ring);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(300), true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "the stream rests");
            let mixer = output_of("pactl", &["list", "sink-inputs"]);
            assert!(
                mixer.contains("application.name = \"Music Player\""),
                "the resting stream keeps its name in the mixer"
            );
            assert!(mixer.contains("Corked: yes"));
            let heard_before = recorder.sound().len();
            output_of(
                "pw-cli",
                &[
                    "set-param",
                    &own_stream_id(),
                    "Props",
                    "{ channelVolumes: [ 0.25, 0.25 ] }",
                ],
            );
            look_for(&output, Duration::from_millis(500), true);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(1000), true);
            let sound = recorder.sound();
            let index = heard_before + RATE as usize / 2;
            assert!(
                sound.len() > index,
                "only {} samples sounded, needed {index}",
                sound.len()
            );
            let ratio = sound[index] / place(index);
            assert!(
                (ratio - 0.25).abs() < 0.01,
                "the mixer's volume was not kept: {ratio} of the sample"
            );
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_seek_while_the_stream_rests_plays_from_the_new_place() {
    in_a_private_server(
        module_path!(),
        "a_seek_while_the_stream_rests_plays_from_the_new_place",
        || {
            let ring = ramp(0, 8 * RATE as usize);
            let recorder = Recorder::start();
            let mut output = open_output(&ring);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(300), true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "the stream rests");
            let heard_before = recorder.sound().len();
            // A seek is a new ring and a new stream.
            let sought = ramp(100_000, 3 * RATE as usize);
            output
                .open(&sought, RATE, 2, RATE as usize)
                .expect("the stream of the seek");
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "the new stream rests as well");
            output.set_playing(true);
            look_for(&output, Duration::from_millis(500), true);
            let sound = recorder.sound();
            assert!(
                sound.len() > heard_before + RATE as usize / 4,
                "nothing sounded after the seek"
            );
            assert_ramp(&sound[heard_before..], 100_000);
        },
    );
}

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn an_output_chosen_while_the_stream_rests_plays_there() {
    in_a_private_server(
        module_path!(),
        "an_output_chosen_while_the_stream_rests_plays_there",
        || {
            let ring = ramp(0, 6 * RATE as usize);
            let output = open_output(&ring);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(300), true);
            output.set_playing(false);
            look_for(&output, Duration::from_millis(1500), true);
            assert!(corked(), "the stream rests");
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
            let stream = node_named(env!("CARGO_PKG_NAME")).expect("the stream")["id"].to_string();
            let other =
                node_named(OTHER).expect("the other sink")["info"]["props"]["object.serial"]
                    .to_string();
            output_of("pw-metadata", &[&stream, "target.object", &other, "Spa:Id"]);
            look_for(&output, Duration::from_millis(300), true);
            assert!(
                corked(),
                "the stream still rests after another output is chosen"
            );
            let recording = Recording::of(OTHER);
            output.set_playing(true);
            look_for(&output, Duration::from_millis(600), true);
            assert!(linked_into(OTHER), "the stream links to the chosen sink");
            assert!(
                recording.frames_heard() > 0,
                "the chosen sink hears the sound"
            );
        },
    );
}

/// Long enough for a woken stream that does not play to be found out.
const WAKE_LOOK: Duration = Duration::from_millis(3500);

#[test]
#[ignore = "starts a private sound server of its own: the desktop sound check runs it, which installs PipeWire's programs"]
fn a_sink_that_goes_while_the_stream_rests_is_noticed_at_play() {
    in_a_private_server(
        module_path!(),
        "a_sink_that_goes_while_the_stream_rests_is_noticed_at_play",
        || {
            let ring = ramp(0, 6 * RATE as usize);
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
                wait_until("the stream plays again", || {
                    return output.flow() == Flow::Flowing;
                });
                look_for(&output, Duration::from_millis(500), true);
                assert!(!recorder.sound().is_empty(), "the new sink hears nothing");
            }
        },
    );
}

/// Measures the time from Play to the first sound at the sink,
/// resting and not resting in turns.
/// `MUSIC_PLAYER_PAUSE_MS` is the pause and `MUSIC_PLAYER_ROUNDS` the number of turns.
#[test]
#[ignore = "a measurement, run by name against a private sound server"]
fn measure_first_sound_after_play() {
    in_a_private_server(module_path!(), "measure_first_sound_after_play", || {
        let number = |name: &str, otherwise: u64| {
            return std::env::var(name)
                .ok()
                .and_then(|text| return text.parse().ok())
                .unwrap_or(otherwise);
        };
        let pause = Duration::from_millis(number("MUSIC_PLAYER_PAUSE_MS", 1000));
        let rounds = number("MUSIC_PLAYER_ROUNDS", 10);
        let seconds = (rounds * 2 * 3) as usize + 10;
        let ring = ramp(0, seconds * RATE as usize);
        let recorder = Recorder::start();
        let output = open_output(&ring);
        output.set_playing(true);
        std::thread::sleep(Duration::from_millis(500));
        for round in 0..rounds {
            for rests in [false, true] {
                output.set_playing(false);
                // Uneven, so that Play lands anywhere in a graph cycle.
                look_for(
                    &output,
                    pause + Duration::from_millis(round * 7 % 23),
                    rests,
                );
                let corked_now = corked();
                let sink = node_named(SINK).expect("the sink")["info"]["state"].clone();
                let asked = Instant::now();
                output.set_playing(true);
                wait_until("sound", || {
                    return recorder.first_sound_after(asked).is_some();
                });
                let took = recorder.first_sound_after(asked).expect("sound") - asked;
                println!(
                    "first-sound pause_ms={} rests={rests} corked={corked_now} sink={sink} state={} micros={}",
                    pause.as_millis(),
                    node_state(),
                    took.as_micros()
                );
                std::thread::sleep(Duration::from_millis(400));
            }
        }
    });
}
