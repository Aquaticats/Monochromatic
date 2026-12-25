//! Optional HE-AAC support for MP4 audio tracks.
//! FFmpeg reads only the chosen local input,
//! emits audio through a bounded OS pipe and never creates a converted file.
//! The WAV header on that pipe gives the real output rate and channel count after SBR or stereo expansion.

/// Borrowed and owned filesystem path types.
use std::path::{
    Path,
    PathBuf,
};
/// Child process handle and command builder for the FFmpeg child.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Audio codec identifiers and AAC profile constants from Symphonia.
use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    profiles::{
        CODEC_PROFILE_AAC_HE,
        CODEC_PROFILE_AAC_HE_V2,
    },
};
/// Container format identifiers used to select MP4 tracks.
use symphonia::core::formats::{
    FormatId,
    well_known::FORMAT_ID_ISOMP4,
};
/// Read-only input source wrapping FFmpeg's standard output.
use symphonia::core::io::ReadOnlySource;

/// Decoder types shared with the parent module.
use super::{
    AudioSpec,
    FormatOptions,
    Hint,
    MediaSourceStream,
    MetadataOptions,
    PlayerError,
    Source,
    SymphoniaSource,
    Track,
    TrackType,
    audio_params_of,
};

/// Return the container track's presentation duration in seconds.
fn track_duration_secs(track: &Track) -> f64 {
    let Some((base, duration)) = track.time_base.zip(track.duration) else {
        return 0.0;
    };
    let Some(time) = base.calc_duration(duration) else {
        return 0.0;
    };
    return time.as_secs_f64();
}

/// Retain the MP4 track ID and presentation duration before passing the format to Symphonia.
pub(super) struct Candidate {
    /// MP4 track identifier passed to FFmpeg's `-map`.
    id: u32,
    /// Presentation duration in seconds from the container track.
    duration_secs: f64,
}

/// Selection and opening of candidate HE-AAC tracks.
impl Candidate {
    /// Ordinary AAC,
    /// bad containers and unrelated decoder failures stay on the existing path.
    pub(super) fn from_track(
        format: FormatId,
        track: &Track,
    ) -> Option<Self> {
        if format != FORMAT_ID_ISOMP4 {
            return None;
        }
        let audio = audio_params_of(track)?;
        if audio.codec != CODEC_ID_AAC
            || !matches!(
                audio.profile,
                Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2)
            )
        {
            return None;
        }
        let duration_secs = track_duration_secs(track);
        return Some(Self {
            id: track.id,
            duration_secs,
        });
    }

    /// Absence of the optional decoder leaves the normal unsupported-file handling intact.
    pub(super) fn open(
        self,
        path: &Path,
        native_error: PlayerError,
    ) -> Result<Box<dyn Source>, PlayerError> {
        let Some(program) = installed_ffmpeg() else {
            tracing::debug!(path = %path.display(), "no installed FFmpeg for unsupported HE-AAC");
            return Err(native_error);
        };
        let input = Input {
            program,
            file: std::path::absolute(path)?,
            track: self,
        };
        tracing::info!(file = %input.file.display(), track = input.track.id, cause = %native_error,
            "opening HE-AAC with installed FFmpeg");
        let stream = match input.start(0.0) {
            Ok(stream) => stream,
            Err(error) => {
                tracing::warn!(%error, program = %input.program.display(), file = %input.file.display(),
                    "FFmpeg could not open the HE-AAC track");
                return Err(error);
            }
        };
        let mut spec = stream.wav.spec();
        spec.duration_secs = input.track.duration_secs;
        return Ok(Box::new(FfmpegSource {
            input,
            spec,
            stream: Some(stream),
        }));
    }
}

/// Resolve the executable once per source.
/// Never search relative entries or the media directory implicitly.
pub(crate) fn installed_ffmpeg() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let search_path = std::env::split_paths(&path);
    // Finder launches usually have a shorter PATH than a terminal.
    #[cfg(target_os = "macos")]
    let directories = search_path.chain([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    #[cfg(not(target_os = "macos"))]
    let directories = search_path;
    for directory in directories {
        if !directory.is_absolute() {
            continue;
        }
        let program = directory.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
        let Ok(metadata) = program.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        #[cfg(unix)]
        {
            /// Permission bits needed to tell whether the file is executable.
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        return Some(program);
    }
    return None;
}

/// The executable and the input are separate OS arguments,
/// including for non-UTF-8 names.
struct Input {
    /// Resolved FFmpeg executable path.
    program: PathBuf,
    /// Absolute path of the audio file handed to FFmpeg.
    file: PathBuf,
    /// Selected track and its container metadata.
    track: Candidate,
}

/// Starting and restarting the FFmpeg decoder for one input.
impl Input {
    /// An accurate input seek restarts the decoder at the requested position without buffering the track.
    fn start(
        &self,
        secs: f64,
    ) -> Result<Stream, PlayerError> {
        // Counted before it starts, so the answer to an eject cannot go out while it does.
        let open = crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves()?;
        tracing::debug!(secs, track = self.track.id, "starting FFmpeg audio stream");
        let mut command = Command::new(&self.program);
        #[cfg(windows)]
        {
            /// Windows command extension for process creation flags.
            use std::os::windows::process::CommandExt;
            /// Creation flag suppressing the console window.
            use windows::Win32::System::Threading::CREATE_NO_WINDOW;
            command.creation_flags(CREATE_NO_WINDOW.0);
        }
        let mut process = Process(
            command
                .args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-xerror",
                    "-protocol_whitelist",
                    "file",
                    "-f",
                    "mov",
                ])
                .arg("-ss")
                .arg(format!("{secs:.9}"))
                .arg("-i")
                .arg(&self.file)
                .arg("-map")
                .arg(format!("0:i:{}", self.track.id))
                .args([
                    "-vn",
                    "-sn",
                    "-dn",
                    "-c:a",
                    "pcm_f32le",
                    "-f",
                    "wav",
                    "pipe:1",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?,
            // FFmpeg holds the track open for as long as it runs.
            open,
        );
        let Some(stdout) = process.0.stdout.take() else {
            return Err(PlayerError::Audio(
                "FFmpeg did not open its audio pipe".to_string(),
            ));
        };
        let stream =
            MediaSourceStream::new(Box::new(ReadOnlySource::new(stdout)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("wav");
        let format = symphonia::default::get_probe().probe(
            &hint,
            stream,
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
        return Ok(Stream {
            wav,
            process,
        });
    }
}

/// Own the child even while its first packet is being validated.
/// Close on track change,
/// error and quit.
struct Process(
    /// The spawned FFmpeg child process.
    Child,
    /// Counted until the program is ended and collected.
    #[allow(dead_code, reason = "held only for what dropping it does")]
    crate::files_on_the_drive::OpenOnTheDrive,
);

/// Stop and reap the FFmpeg child when playback releases it.
impl Drop for Process {
    /// Stops and reaps FFmpeg unless it already exited.
    fn drop(&mut self) {
        if let Ok(Some(_)) = self.0.try_wait() {
            return;
        }
        if let Err(error) = self.0.kill() {
            tracing::debug!(%error, "FFmpeg exited while stopping playback");
        }
        if let Err(error) = self.0.wait() {
            tracing::warn!(%error, "could not collect the FFmpeg exit status");
        }
    }
}

/// Drop the read end before reaping a decoder that could still be writing to the pipe.
struct Stream {
    /// WAV source decoded from FFmpeg's standard output.
    wav: SymphoniaSource,
    /// FFmpeg child that writes the pipe.
    process: Process,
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
            Err(PlayerError::Decode(super::Error::IoError(error)))
                if error.kind() == std::io::ErrorKind::UnexpectedEof => {}
            Err(error) => {
                self.stream = None;
                return Err(error);
            }
        }
        let status = stream.process.0.wait()?;
        self.stream = None;
        if !status.success() {
            return Err(PlayerError::Audio(format!(
                "FFmpeg could not finish decoding HE-AAC ({status})"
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
                "non-finite HE-AAC seek position".to_string(),
            ));
        }
        if self.spec.duration_secs > 0.0 && secs >= self.spec.duration_secs {
            self.stream = None;
            return Ok(());
        }
        let replacement = self.input.start(secs.max(0.0))?;
        let spec = replacement.wav.spec();
        if spec.rate != self.spec.rate || spec.channels != self.spec.channels {
            return Err(PlayerError::Audio(
                "HE-AAC format changed during the seek".to_string(),
            ));
        }
        self.stream = Some(replacement);
        return Ok(());
    }
}
