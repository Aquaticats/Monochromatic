//! Desktop true-peak resolution:
//!  a thin adapter that drives the shared policy resolver.
//!
//! "True peak" (a.k.a.
//!  inter-sample peak) is the highest level the analog waveform reaches
//! AFTER a DAC reconstructs it between the stored samples;
//!  it can sit above the largest stored sample.
//!  The measurement policy (full-scan short tracks,
//!  probe long ones),
//!  the true-peak meter,
//!  the attenuate-only gain,
//!  the window placement,
//!  and the decision cache now all live once in the shared `truepeak-core` crate.
//!  This module keeps only the desktop-specific glue:
//!  a [`TruePeakSource`] adapter over the desktop `decode::Source`,
//!  and two openers that hand that adapter to the shared resolvers.
//!  Foreground playback resolves a probe-or-full decision quickly ([`resolve_current`]);
//!  background warming upgrades to an exact full scan ([`resolve_full`]).
//!  See ../../../../doc/handover/music-player-truepeak-core-integration.md.

/// What:
///      `use std::path::Path;`.
///  Borrowed filesystem-path type (sibling:
///  the owned `PathBuf`,
///  like `&str` vs `String`).
/// Why:
///       The openers only read the path,
///  so they borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is just a string in TS
/// ```
use std::path::Path;

/// What:
///     `Read` and `Seek`:
///     take bytes and move the place.
/// Why:
///     The held file is looked at through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// ```
use std::io::{
    Read,
    Seek,
};

/// What:
///      `use crate::decode;`.
///  The decode module,
///  for `decode::open`.
///  The `Source` trait is NOT imported:
///  its `spec`/`next_chunk`/`seek` methods are callable on the
///           `Box<dyn Source>` value through the trait object itself,
///  with no import.
/// Why:
///       Measurement decodes through the same path playback uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as decode from "./decode";
/// ```
use crate::decode;
/// Names the cause that says a file has no sound.
use crate::error::PlayerErrorCause;

/// What:
///      `use truepeak_core::{AudioSpec, Decision, TruePeakError, TruePeakSource,
///           default_policy, probe_inputs_from_file, resolve_for_playback, resolve_full_scan};`.
///  The shared source contract and its descriptor,
///  the decision type,
///  the crate error,
///  the shipped policy,
///  the file probe for bucket inputs,
///  and the two resolvers.
/// Why:
///       The adapter implements `TruePeakSource` (returning an `AudioSpec`,
///  mapping decode errors into `TruePeakError`);
///  the openers call the resolvers under `default_policy`,
///  with the probed bucket inputs for the current track,
///  and return a `Decision`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioSpec, Decision, TruePeakError, TruePeakSource, defaultPolicy, probeInputsFromFile, resolveDecisionFor, resolveFullScan } from "truepeak-core";
/// ```
use truepeak_core::{
    AudioSpec,
    Decision,
    TruePeakError,
    TruePeakSource,
    default_policy,
    probe_inputs_from_bytes,
    resolve_for_playback,
    resolve_full_scan,
};

/// What:
///      `pub use truepeak_core::normalization_gain;`.
///  Re-export the shared attenuate-only gain function under this module's path.
/// Why:
///       `peak_swap` computes the cold-start fallback gain (`normalization_gain(1.0)`,
///  the -1 dBTP ceiling) from here,
///  so the one shared implementation stays authoritative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { normalizationGain } from "truepeak-core";
/// ```
pub use truepeak_core::normalization_gain;

/// What:
///      `struct DesktopSource { inner: Box<dyn decode::Source> }`.
///  A newtype wrapping the desktop decoder so it satisfies the shared [`TruePeakSource`] contract.
///  `Box<dyn decode::Source>` is an owned,
///  heap-allocated trait object (the concrete decoder,
///           Symphonia or Opus,
///  erased).
/// Why:
///       The shared resolver drives any `TruePeakSource`;
///  this adapts the desktop decoder to it,
///  bridging the seconds-based `seek` to the frame-based `seek_to_frame` and
///           mapping the desktop `PlayerError` to the crate's `TruePeakError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DesktopSource implements TruePeakSource { constructor(private inner: Source) {} }
/// ```
struct DesktopSource {
    /// What:
    ///      `inner: Box<dyn decode::Source>`.
    ///  The owned desktop decoder.
    /// Why:
    ///       The adapter forwards every trait method to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private inner: Source;
    /// ```
    inner: Box<dyn decode::Source>,
}

/// What:
///      `impl TruePeakSource for DesktopSource { ... }`.
///  Implement the shared contract by forwarding to the wrapped decoder.
/// Why:
///       Let the shared resolvers measure desktop audio without knowing the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // DesktopSource satisfies TruePeakSource
/// ```
impl TruePeakSource for DesktopSource {
    /// What:
    ///      `fn spec(&self) -> AudioSpec`.
    ///  Map the desktop `decode::AudioSpec` to the shared `AudioSpec` (identical fields,
    ///  different crate).
    /// Why:
    ///       The resolver reads rate,
    ///  channels,
    ///  and duration through this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec() { const s = this.inner.spec(); return { rate: s.rate, channels: s.channels, durationSecs: s.durationSecs }; }
    /// ```
    fn spec(&self) -> AudioSpec {
        // What:     `let spec = self.inner.spec();`. The desktop descriptor (a COPY).
        // Why:      Read its three fields into the shared shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spec = this.inner.spec();
        // ```
        let spec = self.inner.spec();
        // What:     `AudioSpec { rate, channels, duration_secs }`. The shared descriptor.
        //           Tail -> return.
        // Why:      Same values, in the crate's type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { rate: spec.rate, channels: spec.channels, durationSecs: spec.durationSecs };
        // ```
        return AudioSpec {
            rate: spec.rate,
            channels: spec.channels,
            duration_secs: spec.duration_secs,
        };
    }

    /// What:
    ///      `fn next_chunk(&mut self) -> Result<Vec<f32>, TruePeakError>`.
    ///  Forward the next decoded block,
    ///  mapping a decode error to `TruePeakError::Decode`.
    /// Why:
    ///       The meter feeds these blocks;
    ///  the error type must be the crate's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk() { try { return this.inner.nextChunk(); } catch (e) { throw decodeError(e); } }
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, TruePeakError> {
        // What:     `match self.inner.next_chunk() { Ok(chunk) => Ok(chunk), Err(error) => Err(TruePeakError::Decode
        //           { message: error.to_string() }) }` keeps a chunk and wraps a decoder failure as the decode error
        //           with its text.
        // Why:      Keep the decoder's message while crossing the crate boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mapErr(this.inner.nextChunk(), (e) => ({ kind: "decode", message: String(e) }));
        // ```
        return match self.inner.next_chunk() {
            Ok(chunk) => Ok(chunk),
            Err(error) => Err(TruePeakError::Decode {
                message: error.to_string(),
            }),
        };
    }

    /// What:
    ///      `fn seek_to_frame(&mut self, frame: u64) -> Result<(), TruePeakError>`.
    ///  Seek the desktop decoder to the interleaved frame by converting it to seconds
    ///           (`frame / rate`),
    ///  mapping a seek error to `TruePeakError::Seek`.
    /// Why:
    ///       The probe places windows by frame;
    ///  the desktop decoder seeks by seconds.
    /// Gotcha:
    ///    The seconds-granular seek lands at the nearest packet boundary,
    ///  not the exact frame,
    ///  so probe windows are placed approximately.
    ///  That is acceptable for the runtime:
    ///  the probe takes the loudest of several spread windows,
    ///  and a few milliseconds of drift does not change which window is loudest.
    ///  The bench sidecar (which needs exact placement) uses its own frame-exact source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekToFrame(frame) { try { this.inner.seek(frame / this.inner.spec().rate); } catch (e) { throw seekError(e); } }
    /// ```
    fn seek_to_frame(
        &mut self,
        frame: u64,
    ) -> Result<(), TruePeakError> {
        // What:     `let rate = self.inner.spec().rate;`. Samples per second per channel.
        // Why:      Convert the frame index to a time offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = this.inner.spec().rate;
        // ```
        let rate = self.inner.spec().rate;
        // What:     `let seconds = frame as f64 / f64::from(rate);`. Frame index over rate.
        // Why:      The desktop `seek` takes seconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seconds = frame / rate;
        // ```
        let seconds = frame as f64 / f64::from(rate);
        // What:     `match self.inner.seek(seconds) { Ok(()) => Ok(()), Err(error) => Err(TruePeakError::Seek {
        //           message: error.to_string() }) }` keeps a successful seek and wraps a decoder failure as the seek
        //           error with its text.
        // Why:      Keep the decoder's message while crossing the crate boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mapErr(this.inner.seek(seconds), (e) => ({ kind: "seek", message: String(e) }));
        // ```
        return match self.inner.seek(seconds) {
            Ok(()) => Ok(()),
            Err(error) => Err(TruePeakError::Seek {
                message: error.to_string(),
            }),
        };
    }
}

/// What:
///      `fn open_adapter(path: &Path) -> Result<DesktopSource, TruePeakError>`.
///  Open the desktop decoder for `path` and wrap it in the shared-source adapter,
///  mapping an open failure to `TruePeakError::Decode`.
///  Module-private.
/// Why:
///       Both openers start the same way;
///  one helper keeps the open-and-wrap in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openAdapter(path) { return new DesktopSource(decode.open(path)); }
/// ```
/// One failed resolution and whether its cause is that the file has no sound.
pub(crate) struct ResolveFailure {
    /// The resolution error as the caller logs and matches it.
    pub(crate) error: TruePeakError,
    /// Whether the file opened and holds no sound.
    pub(crate) no_sound: bool,
}

/// Whether a resolution error says the file has no sound.
fn resolution_says_no_sound(error: &TruePeakError) -> bool {
    return match error {
        TruePeakError::Decode {
            message,
        } => matches!(
            message.as_str(),
            "unsupported: no audio track" | "unsupported: no packet of the track could be decoded"
        ),
        TruePeakError::Seek {
            ..
        } => false,
    };
}

/// Opens the decoder and keeps whether an open failure means the file has no sound.
fn open_adapter_with_cause(path: &Path) -> Result<DesktopSource, ResolveFailure> {
    let inner = match decode::open(path) {
        Ok(inner) => inner,
        Err(error) => {
            let no_sound = error.cause() == PlayerErrorCause::NoSound;
            return Err(ResolveFailure {
                error: TruePeakError::Decode {
                    message: error.to_string(),
                },
                no_sound,
            });
        }
    };
    return Ok(DesktopSource {
        inner,
    });
}

/// Opens the decoder,
/// dropping the failure's cause class for callers that need only the error.
fn open_adapter(path: &Path) -> Result<DesktopSource, TruePeakError> {
    return match open_adapter_with_cause(path) {
        Ok(source) => Ok(source),
        Err(failure) => Err(failure.error),
    };
}

/// Measure the selected track on a worker.
/// In-process decoders keep their normal sampling policy.
pub(crate) fn resolve_current(path: &Path) -> Result<Decision, TruePeakError> {
    let mut source = open_adapter(path)?;
    return measure_selected(path, &mut source);
}

/// The inputs of the estimate from a held file.
/// Only a FLAC file is looked at whole,
/// and one starts with `fLaC` or with an ID3 tag;
/// every other file is answered from its first bytes,
/// without waiting for the rest.
fn inputs_from_held(
    mut reader: monochromatic_file_read_ahead::HeldReader,
    policy: &truepeak_core::Policy,
) -> (truepeak_core::TrackProvenance, Option<Vec<usize>>) {
    // `[0_u8; 4]` is a fixed array of four bytes.
    let mut start = [0_u8; 4];
    let looked = reader.read_exact(&mut start);
    // `&start[..3]` is its first three; `b"ID3"` is those three letters as bytes.
    if looked.is_err() || (&start != b"fLaC" && &start[..3] != b"ID3") {
        return (truepeak_core::TrackProvenance::unknown(), None);
    }
    // `Vec::new()` is an empty growable array.
    let mut bytes = Vec::new();
    // `rewind` goes back to the first byte; the rest is read only when that worked.
    let mut read = reader.rewind();
    if read.is_ok() {
        // `.map(drop)` forgets the count and keeps success or failure.
        read = reader.read_to_end(&mut bytes).map(drop);
    }
    if let Err(error) = read {
        tracing::warn!(cause = %error, "could not read the held file for probe inputs; using the bare bucket");
        return (truepeak_core::TrackProvenance::unknown(), None);
    }
    return probe_inputs_from_bytes(&bytes, policy);
}

/// Read the probe inputs of a file on the drive while its open is counted and refused.
/// What:
/// `path` is the file to read and `policy` the probe policy;
/// the answer is the provenance and optional bones seeds,
/// or the uninformed provenance when the file cannot be read.
/// Why:
/// a non-FLAC file is answered from its first bytes,
/// so the selected track's estimate never pulls a long film into memory,
/// while the open stays counted and refused while the drive is leaving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeInputsFromADriveFile(path: string, policy: Policy): [TrackProvenance, number[] | undefined] {
///   using file = Counted.open(path); // throws while the drive is leaving
///   return probeInputsFromStream(file, policy);
/// }
/// ```
fn probe_inputs_from_a_drive_file(
    path: &Path,
    policy: &truepeak_core::Policy,
) -> (truepeak_core::TrackProvenance, Option<Vec<usize>>) {
    let mut file = match crate::files_on_the_drive::Counted::<std::fs::File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::warn!(
                path = %path.display(),
                cause = %error,
                "could not open file for probe inputs; using the bare bucket"
            );
            return (truepeak_core::TrackProvenance::unknown(), None);
        }
    };
    let length = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => {
            tracing::warn!(
                path = %path.display(),
                cause = %error,
                "could not look at file for probe inputs; using the bare bucket"
            );
            return (truepeak_core::TrackProvenance::unknown(), None);
        }
    };
    return match truepeak_core::probe_inputs_from_stream(&mut file, length, policy) {
        Ok(inputs) => inputs,
        Err(error) => {
            tracing::warn!(
                path = %path.display(),
                cause = %error,
                "could not read file for probe inputs; using the bare bucket"
            );
            return (truepeak_core::TrackProvenance::unknown(), None);
        }
    };
}

/// Repeatedly restarting a decoder for individual windows can cost more than reading the entire
/// track.
/// A pipe delivers the same samples for an exact,
/// streaming scan with no intermediate file.
fn measure_selected(
    path: &Path,
    source: &mut DesktopSource,
) -> Result<Decision, TruePeakError> {
    let policy = default_policy();
    let sequential_only = source.inner.prefers_sequential_analysis();
    if sequential_only {
        tracing::debug!("measuring a sequential source in one pass");
    }
    // A held file is looked at in memory, so it is not read from the drive a second time.
    let (provenance, bones) = match crate::read_ahead::join(path) {
        Some(held) => inputs_from_held(held.reader(), &policy),
        None => probe_inputs_from_a_drive_file(path, &policy),
    };
    return resolve_for_playback(
        &policy,
        source,
        provenance,
        bones.as_deref(),
        sequential_only,
    );
}

/// What:
///      `pub(crate) fn resolve_full(path: &Path) -> Result<Decision, TruePeakError>`.
///           Resolve an EXACT gain decision by full-scanning the whole track,
///  regardless of length.
///  `pub(crate)` so `measure` (background warming) calls it.
/// Why:
///       Warming upgrades a probe estimate to an exact cached gain over idle time;
///  the cache's exact-over-probe precedence then keeps the exact decision.
/// Gotcha:
///    This BLOCKS on a full decode;
///  warming runs it at idle scheduling priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFull(path: string): Decision { return resolveFullScan(defaultPolicy(), openAdapter(path)); }
/// ```
#[cfg(test)]
pub(crate) fn resolve_full(path: &Path) -> Result<Decision, TruePeakError> {
    return match resolve_full_with_cause(path) {
        Ok(decision) => Ok(decision),
        Err(failure) => Err(failure.error),
    };
}

/// Resolves the whole track exactly and keeps whether a failure means it has no sound.
pub(crate) fn resolve_full_with_cause(path: &Path) -> Result<Decision, ResolveFailure> {
    let mut source = open_adapter_with_cause(path)?;
    return match resolve_full_scan(&default_policy(), &mut source) {
        Ok(decision) => Ok(decision),
        Err(error) => Err(ResolveFailure {
            no_sound: resolution_says_no_sound(&error),
            error,
        }),
    };
}

/// What:
///      `#[cfg(test)] #[path = "truepeak_tests.rs"] mod tests;` declares a test-only
///           submodule whose code lives in the sibling file `truepeak_tests.rs`.
/// Why:
///       Keep `truepeak.rs` to production code;
///  the test lives beside it without inflating
///           this file or its max-lines budget (sibling `*_tests.rs` files are exempt from the linter).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // truepeak.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "truepeak_tests.rs"]
mod tests;
