//! Decoding through the FFmpeg installed on the computer.
//! Finds the executable,
//! starts it for one local input and one sound track,
//! reads the WAV pipe through Symphonia and stops it with the stream.
//! The file reaches FFmpeg as the value of `-i`,
//! so a name that begins with `-` is never an option.

/// Import the decoder types shared with the parent module.
use super::{
    AudioSpec,
    Source,
    SymphoniaSource,
};
/// Import the user-visible error type.
use crate::error::PlayerError;
/// Import the path types for the input.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process types of the FFmpeg command.
use std::process::{
    Command,
    Stdio,
};
/// Import the channel receiver that carries FFmpeg's duration report.
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Import the probe hint,
/// format options,
/// track type and metadata options.
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
    probe::Hint,
};
/// Import the media source stream.
use symphonia::core::io::MediaSourceStream;
/// Import the metadata options.
use symphonia::core::meta::MetadataOptions;
/// Import the child process owner.
#[path = "decode_ffmpeg_process.rs"]
mod process;
/// Import the owned FFmpeg child process handle.
use process::Process;
/// Import the FFmpeg duration report reader.
#[path = "decode_ffmpeg_duration.rs"]
mod duration;
/// Import the lookup of the installed FFmpeg executable.
#[path = "decode_ffmpeg_lookup.rs"]
pub(crate) mod lookup;
/// Import Symphonia's error enum for the pipe's clean end.
use symphonia::core::errors::Error;
/// Import the read-only source wrapping FFmpeg's standard output.
use symphonia::core::io::ReadOnlySource;

/// Which sound track FFmpeg decodes and where its length comes from.
pub(crate) struct Selection {
    /// Input format forced on FFmpeg when the container is known.
    input_format: Option<&'static str>,
    /// The `-map` argument naming the sound track.
    map: String,
    /// Known length in seconds,
    /// or `None` to read FFmpeg's own `Duration:` report.
    duration_secs: Option<f64>,
}

/// Building the two selections the player uses.
impl Selection {
    /// Select a container track Symphonia read,
    /// forcing the input format and keeping its known length.
    pub(crate) fn container_track(
        input_format: &'static str,
        track_id: u32,
        duration_secs: f64,
    ) -> Self {
        return Self {
            input_format: Some(input_format),
            map: format!("0:i:{track_id}"),
            duration_secs: Some(duration_secs),
        };
    }

    /// Select the first sound track of a file Symphonia refused,
    /// with its length taken from FFmpeg's own report.
    pub(crate) fn first_sound_track() -> Self {
        return Self {
            input_format: None,
            map: "0:a:0".to_string(),
            duration_secs: None,
        };
    }
}

/// Resolve the executable once per source.
pub(crate) fn installed_ffmpeg() -> Option<PathBuf> {
    return lookup::installed_ffmpeg();
}

/// Resolve the `ffprobe` executable once per file facts read.
pub(crate) fn installed_ffprobe() -> Option<PathBuf> {
    return lookup::installed_ffprobe();
}

/// The executable and the input are separate OS arguments,
/// including for non-UTF-8 names.
struct Input {
    /// Resolved FFmpeg executable path.
    program: PathBuf,
    /// Absolute path of the audio file handed to FFmpeg.
    file: PathBuf,
    /// Selected track and its container metadata.
    selection: Selection,
}

/// A started stream and the duration FFmpeg reported for its input.
struct Started {
    /// The WAV stream read from FFmpeg's standard output.
    stream: Stream,
    /// Duration from FFmpeg's `Duration:` line,
    /// absent when the caller already knew it.
    reported_duration: Option<f64>,
}

/// Starting and restarting the FFmpeg decoder for one input.
impl Input {
    /// An accurate input seek restarts the decoder at the requested position without buffering the track.
    fn start(
        &self,
        secs: f64,
        read_duration: bool,
    ) -> Result<Started, PlayerError> {
        // Counted before it starts, so the answer to an eject cannot go out while it does.
        let open = crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves()?;
        tracing::debug!(secs, map = %self.selection.map, "starting FFmpeg audio stream");
        let mut command = Command::new(&self.program);
        #[cfg(windows)]
        {
            /// Windows command extension for process creation flags.
            use std::os::windows::process::CommandExt;
            /// Creation flag suppressing the console window.
            use windows::Win32::System::Threading::CREATE_NO_WINDOW;
            command.creation_flags(CREATE_NO_WINDOW.0);
        }
        let verbosity = if read_duration { "info" } else { "error" };
        command.args([
            "-nostdin",
            "-v",
            verbosity,
            "-xerror",
            "-protocol_whitelist",
            "file",
        ]);
        if read_duration {
            command.args(["-hide_banner", "-nostats"]);
        }
        if let Some(input_format) = self.selection.input_format {
            command.arg("-f").arg(input_format);
        }
        command
            .arg("-ss")
            .arg(format!("{secs:.9}"))
            .arg("-i")
            .arg(&self.file)
            .arg("-map")
            .arg(&self.selection.map)
            .args([
                "-vn",
                "-sn",
                "-dn",
                "-c:a",
                "pcm_f32le",
                "-f",
                "wav",
                "pipe:1",
            ]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(if read_duration {
                Stdio::piped()
            } else {
                Stdio::null()
            });
        let mut child = command.spawn()?;
        let (duration_report, stderr_reader): (Option<Receiver<Option<f64>>>, _) = if read_duration
        {
            let Some(stderr) = child.stderr.take() else {
                return Err(PlayerError::Audio(
                    "FFmpeg did not open its error pipe".to_string(),
                ));
            };
            let (sender, receiver) = mpsc::channel();
            let reader = std::thread::spawn(move || {
                duration::report_duration(stderr, sender);
            });
            (Some(receiver), Some(reader))
        } else {
            (None, None)
        };
        let mut process = Process::new(child, open, stderr_reader);
        let Some(stdout) = process.take_stdout() else {
            return Err(PlayerError::Audio(
                "FFmpeg did not open its audio pipe".to_string(),
            ));
        };
        let media =
            MediaSourceStream::new(Box::new(ReadOnlySource::new(stdout)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("wav");
        let format = symphonia::default::get_probe().probe(
            &hint,
            media,
            FormatOptions::default(),
            MetadataOptions::default(),
        )?;
        let Some(audio_track) = format.first_track_known_codec(TrackType::Audio) else {
            return Err(PlayerError::Audio(
                "FFmpeg returned no audio stream".to_string(),
            ));
        };
        let track = audio_track.clone();
        let id = track.id;
        let wav = SymphoniaSource::new(format, track, id)?;
        let reported_duration = match duration_report {
            Some(receiver) => receiver.recv().ok().flatten(),
            None => None,
        };
        return Ok(Started {
            stream: Stream {
                wav,
                process,
            },
            reported_duration,
        });
    }
}

/// Drop the read end before reaping a decoder that could still be writing to the pipe.
struct Stream {
    /// WAV source decoded from FFmpeg's standard output.
    wav: SymphoniaSource,
    /// FFmpeg child that writes the pipe.
    process: Process,
}

/// Open a track through the FFmpeg installed on the computer.
/// Without one,
/// the caller's native error is the answer.
pub(crate) fn open(
    path: &Path,
    selection: Selection,
    native_error: PlayerError,
) -> Result<Box<dyn Source>, PlayerError> {
    let Some(program) = installed_ffmpeg() else {
        let searched = lookup::candidate_paths();
        tracing::info!(
            path = %path.display(),
            cause = %native_error,
            executable = "ffmpeg",
            searched = ?searched,
            "no installed FFmpeg found for the track"
        );
        return Err(native_error);
    };
    let input = Input {
        program,
        file: std::path::absolute(path)?,
        selection,
    };
    tracing::info!(
        file = %input.file.display(),
        map = %input.selection.map,
        cause = %native_error,
        "opening track with installed FFmpeg"
    );
    let needed_duration = input.selection.duration_secs.is_none();
    let started = match input.start(0.0, needed_duration) {
        Ok(started) => started,
        Err(error) => {
            tracing::warn!(
                %error,
                program = %input.program.display(),
                file = %input.file.display(),
                "FFmpeg could not open the track"
            );
            return Err(error);
        }
    };
    let mut spec = started.stream.wav.spec();
    spec.duration_secs = match input.selection.duration_secs {
        Some(secs) => secs,
        None => started.reported_duration.unwrap_or(0.0),
    };
    return Ok(Box::new(FfmpegSource {
        input,
        spec,
        stream: Some(started.stream),
    }));
}

/// The stream is absent after a clean EOF,
/// until a seek starts it again.
struct FfmpegSource {
    /// Input and track metadata used to start fresh decoders.
    input: Input,
    /// Audio specification captured when the stream starts.
    spec: AudioSpec,
    /// Active FFmpeg stream,
    /// absent before a seek starts it.
    stream: Option<Stream>,
}

/// Symphonia source view of an FFmpeg-decoded track.
impl Source for FfmpegSource {
    /// Marks the source as sequential-only because FFmpeg decodes one pipe in order.
    fn prefers_sequential_analysis(&self) -> bool {
        return true;
    }

    /// Returns the audio specification captured when the stream starts.
    fn spec(&self) -> AudioSpec {
        return self.spec;
    }

    /// Reads the next chunk and finishes the stream at a clean pipe EOF.
    /// FFmpeg reads the file for as long as it runs.
    fn reads_the_file_itself(&self) -> bool {
        return true;
    }

    /// The next decoded samples;
    /// ends FFmpeg when the drive leaves.
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        if let Err(error) = crate::files_on_the_drive::refuse_while_the_drive_leaves() {
            // Dropping the stream ends FFmpeg.
            self.stream = None;
            return Err(error.into());
        }
        let Some(stream) = &mut self.stream else {
            return Ok(Vec::new());
        };
        match stream.wav.next_chunk() {
            Ok(chunk) if !chunk.is_empty() => return Ok(chunk),
            Ok(_) => {}
            // A pipe has no WAV data length. Only this stream may end at the end of the pipe,
            // and only when the decoder also reports success. A failed decode must never cache a partial peak.
            Err(PlayerError::Decode(Error::IoError(error)))
                if error.kind() == std::io::ErrorKind::UnexpectedEof => {}
            Err(error) => {
                self.stream = None;
                return Err(error);
            }
        }
        let status = stream.process.wait()?;
        self.stream = None;
        if !status.success() {
            return Err(PlayerError::Audio(format!(
                "FFmpeg could not finish decoding the track ({status})"
            )));
        }
        return Ok(Vec::new());
    }

    /// Restarts FFmpeg at the requested position while keeping the audio format.
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        if !secs.is_finite() {
            return Err(PlayerError::Audio(
                "non-finite seek position for the FFmpeg stream".to_string(),
            ));
        }
        if self.spec.duration_secs > 0.0 && secs >= self.spec.duration_secs {
            self.stream = None;
            return Ok(());
        }
        let replacement = self.input.start(secs.max(0.0), false)?;
        let spec = replacement.stream.wav.spec();
        if spec.rate != self.spec.rate || spec.channels != self.spec.channels {
            return Err(PlayerError::Audio(
                "FFmpeg's audio format changed during the seek".to_string(),
            ));
        }
        self.stream = Some(replacement.stream);
        return Ok(());
    }
}
