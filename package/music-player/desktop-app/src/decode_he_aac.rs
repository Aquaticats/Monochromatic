//! Optional HE-AAC support for MP4 audio tracks. FFmpeg reads only the chosen local input,
//! emits audio through a bounded OS pipe and never creates a converted file.
//! The WAV header on that pipe gives the real output rate and channel count after SBR or stereo expansion.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    profiles::{CODEC_PROFILE_AAC_HE, CODEC_PROFILE_AAC_HE_V2},
};
use symphonia::core::formats::{
    FormatId,
    well_known::FORMAT_ID_ISOMP4,
};
use symphonia::core::io::ReadOnlySource;

use super::{
    AudioSpec, FormatOptions, Hint, MediaSourceStream, MetadataOptions, PlayerError, Source,
    SymphoniaSource, Track, TrackType, audio_params_of,
};

/// Retain the MP4 track ID and presentation duration before passing the format to Symphonia.
pub(super) struct Candidate {
    id: u32,
    duration_secs: f64,
}

impl Candidate {
    /// Ordinary AAC, bad containers and unrelated decoder failures stay on the existing path.
    pub(super) fn from_track(
        format: FormatId,
        track: &Track,
    ) -> Option<Self> {
        if format != FORMAT_ID_ISOMP4 {
            return None;
        }
        let audio = audio_params_of(track)?;
        if audio.codec != CODEC_ID_AAC
            || !matches!(audio.profile, Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2))
        {
            return None;
        }
        let duration_secs = track.time_base.zip(track.duration)
            .and_then(|(base, duration)| return base.calc_duration(duration))
            .map_or(0.0, |time| return time.as_secs_f64());
        return Some(Self { id: track.id, duration_secs });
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
        let stream = input.start(0.0).inspect_err(|error| {
            tracing::warn!(%error, program = %input.program.display(), file = %input.file.display(),
                "FFmpeg could not open the HE-AAC track");
        })?;
        let mut spec = stream.wav.spec();
        spec.duration_secs = input.track.duration_secs;
        return Ok(Box::new(FfmpegSource {
            input,
            spec,
            stream: Some(stream),
        }));
    }
}

/// Resolve the executable once per source. Never search relative entries or the media directory implicitly.
pub(super) fn installed_ffmpeg() -> Option<PathBuf> {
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
    for directory in directories.filter(|dir| return dir.is_absolute()) {
        let program = directory.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
        let Ok(metadata) = program.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        return Some(program);
    }
    return None;
}

/// The executable and the input are separate OS arguments, including for non-UTF-8 names.
struct Input {
    program: PathBuf,
    file: PathBuf,
    track: Candidate,
}

impl Input {
    /// An accurate input seek restarts the decoder at the requested position without buffering the track.
    fn start(&self, secs: f64) -> Result<Stream, PlayerError> {
        tracing::debug!(secs, track = self.track.id, "starting FFmpeg audio stream");
        let mut command = Command::new(&self.program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows::Win32::System::Threading::CREATE_NO_WINDOW;
            command.creation_flags(CREATE_NO_WINDOW.0);
        }
        let mut process = Process(command
            .args(["-nostdin", "-v", "error", "-xerror", "-protocol_whitelist", "file", "-f", "mov"])
            .arg("-ss").arg(format!("{secs:.9}"))
            .arg("-i").arg(&self.file)
            .arg("-map").arg(format!("0:i:{}", self.track.id))
            .args(["-vn", "-sn", "-dn", "-c:a", "pcm_f32le", "-f", "wav", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?);
        let stdout = process.0.stdout.take().ok_or_else(|| {
            return PlayerError::Audio("FFmpeg did not open its audio pipe".to_string());
        })?;
        let stream = MediaSourceStream::new(Box::new(ReadOnlySource::new(stdout)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("wav");
        let format = symphonia::default::get_probe().probe(
            &hint, stream, FormatOptions::default(), MetadataOptions::default(),
        )?;
        let track = format.first_track_known_codec(TrackType::Audio)
            .ok_or_else(|| return PlayerError::Audio("FFmpeg returned no audio stream".to_string()))?
            .clone();
        let id = track.id;
        let wav = SymphoniaSource::new(format, track, id)?;
        if wav.pending.as_ref().is_none_or(Vec::is_empty) {
            return Err(PlayerError::Audio("FFmpeg returned no audio samples".to_string()));
        }
        return Ok(Stream {
            wav,
            process,
        });
    }
}

/// Own the child even while its first packet is being validated. Close on track change, error and quit.
struct Process(Child);

impl Drop for Process {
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
    wav: SymphoniaSource,
    process: Process,
}

/// The stream is absent after a clean EOF, until a seek starts it again.
struct FfmpegSource {
    input: Input,
    spec: AudioSpec,
    stream: Option<Stream>,
}

impl Source for FfmpegSource {
    fn prefers_sequential_analysis(&self) -> bool {
        return true;
    }

    fn spec(&self) -> AudioSpec {
        return self.spec;
    }

    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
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
            return Err(PlayerError::Audio(format!("FFmpeg could not finish decoding HE-AAC ({status})")));
        }
        return Ok(Vec::new());
    }

    fn seek(&mut self, secs: f64) -> Result<(), PlayerError> {
        if !secs.is_finite() {
            return Err(PlayerError::Audio("non-finite HE-AAC seek position".to_string()));
        }
        if self.spec.duration_secs > 0.0 && secs >= self.spec.duration_secs {
            self.stream = None;
            return Ok(());
        }
        let replacement = self.input.start(secs.max(0.0))?;
        let spec = replacement.wav.spec();
        if spec.rate != self.spec.rate || spec.channels != self.spec.channels {
            return Err(PlayerError::Audio("HE-AAC format changed during the seek".to_string()));
        }
        self.stream = Some(replacement);
        return Ok(());
    }
}
