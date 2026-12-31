//! What:
//!     Decode MPEG-4 AAC raw access units from the selected track.
//!     One access unit is one compressed AAC block that the container already separated.
//!     The container reader owns transport headers and packet boundaries,
//!     so this module receives only the compressed block bytes and a configuration.
//! Why:
//!     The MP4,
//!     CAF and ADTS readers all play AAC through this wrapper,
//!     and the two music players use the same wrapper for playback and peak measurement.
//!     The imported decoder implements ISO/IEC 14496-3,
//!     including spectral band replication (SBR) for HE-AAC and parametric stereo (PS) for HE-AAC v2.
//!     See the Mata Network notices in `NOTICE.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Decoder {
//!   static open(extraData: Uint8Array): Decoder { /* parse AudioSpecificConfig */ }
//!   rate(): number { /* output rate after SBR */ }
//!   channels(): number { /* output channels after PS */ }
//!   packetFrames(): number { /* 1024 or 960 core frames, doubled by SBR */ }
//!   decode(packet: Uint8Array, trimStart: bigint, trimEnd: bigint): Uint8Array { /* Float32Array */ }
//!   reset(): void { /* restart synthesis state */ }
//! }
//! ```

/// What:
///     `rusty_aac_decoder` is the repository's adapted copy of the `rusty_aac` 2.3.1 decoder.
///     It is a safe Rust implementation of the AAC standards that can decode one raw access unit at a time.
///     `config` is its AudioSpecificConfig parser module,
///     `StreamConfig` is the parsed stream description,
///     `aot` is the table of audio object type numbers,
///     and `decode::Decoder as Raw` is the stateful block decoder renamed so this wrapper can also be called `Decoder`.
/// Why:
///     The container supplies configuration bytes and separate access units,
///     so the wrapper needs the config parser and the raw block decoder,
///     not the transport reader.
///     The file keeps the imported decoder behind a small wrapper because the players also need
///     trimming in output frames,
///     layout checks and reset behaviour around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module decodes AAC. The Rust crate in src/vendor/rusty-aac-decoder supplies it.
/// type StreamConfig = { objectType: number; sampleRate: number; extSampleRate: number; sbr: boolean; channels(): number };
/// type RawDecoder = { decode(au: Uint8Array, pts: null): { samples: Float32Array; sampleRate: number; channels: number } };
/// ```
use rusty_aac_decoder::{
    config::{
        self,
        StreamConfig,
        aot,
    },
    decode::Decoder as Raw,
};

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`.
///     `ErrorKind` is the enum of broad error categories inside an `io::Error`.
/// Why:
///     The players expect every decoder failure through `io::Error`,
///     so a corrupt packet and an unsupported profile reach the player with its usual error type.
///     `ErrorKind::Unsupported` tells the player to fall back to another decoder,
///     while `InvalidData` says this track is damaged.
///     In TypeScript a function would throw an `Error` with a `kind` property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error carries an added `kind`.
/// throw Object.assign(new Error("AAC requires a low-complexity core"), { kind: "Unsupported" });
/// ```
use std::io::{
    self,
    ErrorKind,
};

/// What:
///     `sbr_history` is this crate's side module that remembers SBR noise phases
///     observed during uninterrupted MP4 playback so a seek can restore them.
/// Why:
///     The code lives in its own file because the phase history has one small state
///     and its own tests,
///     while this file keeps the AAC layout and packet wrapper easy to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { History } from "./aac_sbr_history.ts";
/// ```
#[path = "aac_sbr_history.rs"]
mod sbr_history;

/// What:
///     `CORE_FRAMES: usize` is the number of sample frames per channel in one full-length AAC core transform,
///     1024.
///     `usize` is the machine's unsigned memory-sized integer;
///     its siblings are `u32`,
///     `u64` and `isize`.
/// Why:
///     AAC-LC produces 1024 frames per access unit,
///     and ADTS duration and trim code counts frames with Rust's slice and vector sizes.
///     `usize` avoids casts where a frame count indexes or sizes a buffer;
///     `u32` and `u64` would need a conversion at each slice use,
///     and `isize` is signed though frame counts never are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CORE_FRAMES = 1024;
/// ```
pub const CORE_FRAMES: usize = 1024;

/// What:
///     `HE_HISTORY_PACKETS: u64` is how many preceding HE-AAC packets a seek restores:
///     ten to cover the repeated in-band SBR header interval plus one extra filter block,
///     eleven in total.
///     `u64` is an unsigned 64-bit integer;
///     its siblings are `u32`,
///     `usize` and `i64`.
/// Why:
///     Both player HE-AAC fixtures repeat their in-band SBR header every ten packets.
///     In 1,148 seeks around packet boundaries and midpoints,
///     nine preceding packets left a maximum sample error of 0.005956.
///     Ten met the 0.001 cold seek tolerance.
///     One extra packet reduced the replay error at the last HE-AAC v2 transient
///     from 0.000469 to less than one signed 16-bit quantization step.
///     `u64` matches the frame counts returned by `seek_history_frames`;
///     `u32` would need a cast at that multiply and `usize` varies by platform.
///     The constant is a measured property of the tested files,
///     not a standard field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HE_HISTORY_PACKETS = 10n + 1n;
/// ```
const HE_HISTORY_PACKETS: u64 = 10 + 1;

/// What:
///     `packet_error` converts one imported decoder error into an `io::Error`.
///     `rusty_aac_decoder::Error::Unsupported` becomes `ErrorKind::Unsupported`;
///     every other imported error becomes `ErrorKind::InvalidData`.
/// Why:
///     A profile or syntax feature this decoder does not implement is not track damage.
///     The player needs that distinction to decide whether another reader may play the file,
///     and to report a damaged track separately from an unsupported one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packetError(error: DecoderError): Error {
///   const kind = error.kind === "Unsupported" ? "Unsupported" : "InvalidData";
///   return Object.assign(new Error(String(error)), { kind });
/// }
/// ```
fn packet_error(error: rusty_aac_decoder::Error) -> io::Error {
    // What:
    //     `match error` extracts the `Unsupported` variant or falls through to every other error.
    //     `ErrorKind::Unsupported` and `ErrorKind::InvalidData` are the two categories named in the import block.
    // Why:
    //     Only the unsupported feature keeps its own category;
    //     malformed data and decoder limits both mean this track has no usable audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = error.kind === "Unsupported" ? "Unsupported" : "InvalidData";
    // ```
    let kind = match error {
        // `Unsupported(_)` is the variant raised when valid syntax uses a feature the crate lacks.
        rusty_aac_decoder::Error::Unsupported(_) => ErrorKind::Unsupported,
        // Every other variant becomes invalid data for this track.
        _ => ErrorKind::InvalidData,
    };
    return io::Error::new(kind, error);
}

/// What:
///     `Layout` is the output clock and channel layout derived from an MPEG-4 AudioSpecificConfig.
///     It keeps the parsed `StreamConfig` as well because packet frame length and reset checks need it.
/// Why:
///     A container declares the core sample rate before SBR doubles it,
///     and it declares the input channel count before parametric stereo may expand a mono core to stereo.
///     Playback and peak measurement need the output rate and channel count before the first packet is decoded,
///     so this type computes and checks them once when the track opens.
///     The standard fields come from ISO/IEC 14496-3 section 1.6.2.1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layout = { rate: number; channels: number; sbr: boolean; config: StreamConfig };
/// ```
pub(crate) struct Layout {
    /// What:
    ///     `rate: u32` is the output sample rate in frames per second after SBR.
    ///     It is the extension rate when SBR is present and the core rate otherwise.
    /// Why:
    ///     The player device opens at this rate and packet trimming counts output frames,
    ///     so one field carries the rate every caller expects.
    ///     `u32` matches the sample rate field in the audio description;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed or platform-sized.
    pub(crate) rate: u32,
    /// What:
    ///     `channels: u16` is the output channel count after parametric stereo expansion.
    ///     It is two for a mono SBR stream because PS may appear in the first packet.
    /// Why:
    ///     Interleaved samples are laid out by this count and the players configure their mixer with it.
    ///     `u16` matches the channel count returned by the public playback API;
    ///     `u8` would be narrower than that API,
    ///     and `u32` or `usize` would need casts at each call.
    pub(crate) channels: u16,
    /// What:
    ///     `sbr: bool` records whether the configuration signaled spectral band replication.
    ///     It decides the seek history length and whether resetting can reuse the raw decoder.
    /// Why:
    ///     HE-AAC needs the longer header and synthesis history after a seek,
    ///     while plain AAC-LC needs only one preceding transform.
    ///     `bool` is Rust's two-value type,
    ///     the same as a TS `boolean`.
    pub(crate) sbr: bool,
    /// What:
    ///     `config: StreamConfig` owns the parsed AudioSpecificConfig fields used again after open.
    ///     Its sibling `&StreamConfig` would borrow the bytes passed to `parse`,
    ///     which do not outlive the open call.
    /// Why:
    ///     `packet_frames` reads the core frame length and core rate from this description,
    ///     and `raw` recreates a fresh decoder from the same configuration after a seek or reset.
    ///     `&StreamConfig` cannot be stored because the configuration bytes are not kept by the caller.
    config: StreamConfig,
}

/// What:
///     The `impl Layout` block holds the one constructor that parses and validates a configuration.
/// Why:
///     Layout checks belong together with the fields they fill,
///     and callers only need `Layout::parse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Layout type.
/// ```
impl Layout {
    /// What:
    ///     `parse` reads AudioSpecificConfig bytes into a checked output `Layout`.
    ///     It rejects any core profile other than AAC-LC,
    ///     rejects an unsupported SBR rate ratio,
    ///     and rejects a missing rate or channel count.
    ///     A mono SBR configuration reserves two output channels because parametric stereo can start later.
    /// Why:
    ///     MP4 and CAF hand their audio description bytes here,
    ///     and every later sample count and channel width depends on this answer.
    ///     Accepting a profile this wrapper cannot play later would delay the failure until after priming.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(extraData: Uint8Array): Layout {
    ///   const config = parseAudioSpecificConfig(extraData);
    ///   if (config.objectType !== AAC_LC) throw unsupported("AAC requires a low-complexity core");
    ///   const rate = config.sbr ? config.extSampleRate : config.sampleRate;
    ///   if (config.sbr && config.sampleRate !== rate && config.sampleRate * 2 !== rate) throw unsupported("unsupported AAC extension rate");
    ///   const count = config.channels();
    ///   if (count === 0 || config.sampleRate === 0) throw invalid("missing AAC output layout");
    ///   const width = config.sbr && count === 1 ? 2 : count;
    ///   return { rate, channels: width, sbr: config.sbr, config };
    /// }
    /// ```
    pub(crate) fn parse(extra_data: &[u8]) -> io::Result<Self> {
        // What:
        //     `config::parse(extra_data)` reads the borrowed configuration bytes.
        //     `&[u8]` is a borrowed byte slice, the sibling of `Vec<u8>` and `[u8; N]`,
        //     and the argument borrows the caller's bytes read-only.
        //     `.map_err(packet_error)` converts the crate error into `io::Error` through the named function,
        //     and `?` returns that error early instead of continuing with a missing config.
        // Why:
        //     The container owns these bytes only for the open call,
        //     and the `?` keeps a malformed configuration a single early error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const config = parseAudioSpecificConfig(extraData);
        // ```
        let config = config::parse(extra_data).map_err(packet_error)?;
        // What:
        //     `config.object_type` is the Audio Object Type number;
        //     `aot::AAC_LC` is its constant for Low Complexity profile, object type 2.
        // Why:
        //     This wrapper supplies the decode buffers and trimming rules for AAC-LC and its HE extensions only.
        //     Another core profile has different frame decoding and is reported as unsupported rather than misread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (config.objectType !== AAC_LC) throw unsupported("AAC requires a low-complexity core");
        // ```
        if config.object_type != aot::AAC_LC {
            // What:
            //     `Err(...)` builds the failure variant of `Result`;
            //     `io::Error::new(ErrorKind::Unsupported, ...)` creates the error with its category.
            // Why:
            //     A Main, SSR or LTP profile is valid AAC but not a layout this decoder plays,
            //     so the player can try another path instead of calling the file corrupt.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw Object.assign(new Error("AAC requires a low-complexity core"), { kind: "Unsupported" });
            // ```
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "AAC requires a low-complexity core",
            ));
        }
        // What:
        //     `if config.sbr` chooses the extension output rate or the core rate.
        //     The tail `if ... else ...` is this `let` expression's result, not a statement sequence.
        // Why:
        //     SBR synthesizes high frequencies at the extension rate,
        //     so output frames and device rate must use that rate when SBR is signaled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = config.sbr ? config.extSampleRate : config.sampleRate;
        // ```
        let rate = if config.sbr {
            config.ext_sample_rate
        } else {
            config.sample_rate
        };
        // What:
        //     This condition allows an SBR stream whose extension rate equals the core rate
        //     or exactly doubles it, and rejects every other ratio.
        //     `config.sample_rate.checked_mul(2)` returns `Some(double)` unless the multiply overflows,
        //     and `Some(rate)` compares both the overflow absence and the exact ratio.
        // Why:
        //     The wrapper's frame count and history use either one core block or its doubled SBR block.
        //     A different ratio would make every output timestamp wrong instead of failing clearly here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (config.sbr && config.sampleRate !== rate && config.sampleRate * 2 !== rate) {
        //   throw unsupported("unsupported AAC extension rate");
        // }
        // ```
        if config.sbr
            && config.sample_rate != rate
            && config.sample_rate.checked_mul(2) != Some(rate)
        {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "unsupported AAC extension rate",
            ));
        }
        // What:
        //     `config.channels()` returns the channel count described by the configuration,
        //     using the channel configuration index or a program configuration element.
        // Why:
        //     The output width must be known before the first decoded block and checked for zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = config.channels();
        // ```
        let count = config.channels();
        // What:
        //     A zero channel count or zero sample rate means the configuration did not describe a playable layout.
        // Why:
        //     Both values divide or size decoded buffers later,
        //     so a malformed description must be rejected as invalid data now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (count === 0 || config.sampleRate === 0) throw invalid("missing AAC output layout");
        // ```
        if count == 0 || config.sample_rate == 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "missing AAC output layout",
            ));
        }
        // What:
        //     `width` is the number of output channels to reserve.
        //     A mono SBR stream can signal parametric stereo (PS) in its first packet,
        //     so it reserves two channels as the decoder's `configure_initial` does.
        //     The constant tail is an `if` expression choosing between the two numbers.
        // Why:
        //     The raw decoder's initial output layout already reserves both channels for this case,
        //     and the wrapper checks that layout at open;
        //     reserving fewer would declare a layout the decoder rejects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = config.sbr && count === 1 ? 2 : count;
        // ```
        let width = if config.sbr && count == 1 { 2 } else { count };
        // What:
        //     `let Ok(channels) = u16::try_from(width) else { ... }` narrows the channel count
        //     to the public `u16` type; the `else` branch runs when the value does not fit.
        // Why:
        //     The configuration can name up to 24 channels,
        //     which fits `u16`, and a count beyond that cannot be played by this API.
        //     `try_from` avoids a silent wrap that would mis-size interleaved samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (width > 65535) throw invalid("AAC channel count is out of range");
        // const channels = width;
        // ```
        let Ok(channels) = u16::try_from(width) else {
            // What:
            //     `return Err(io::Error::new(...))` builds the failure result and leaves the constructor.
            // Why:
            //     A channel count outside `u16` is malformed data for this layout and cannot be trimmed safely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw invalid("AAC channel count is out of range");
            // ```
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "AAC channel count is out of range",
            ));
        };
        // What:
        //     `Ok(Self { ... })` wraps the newly checked layout in the success variant.
        //     The field names take the local rate, channels and SBR flag,
        //     and `config` moves the parsed description into the structure.
        // Why:
        //     Every field is now consistent and validated, so callers can use the layout without rechecking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { rate, channels, sbr: config.sbr, config };
        // ```
        return Ok(Self {
            rate,
            channels,
            sbr: config.sbr,
            config,
        });
    }
}

/// What:
///     `Decoder` owns one AAC stream's output layout,
///     current raw decoder and reused output storage.
///     `raw` is `Option<Raw>` because a reset may drop the decoder and the next packet recreates it lazily.
///     `output` is a `Vec<f32>` buffer used by `decode_borrowed` to lend samples without allocating a new vector.
///     `history` is the optional MP4-only SBR phase history.
/// Why:
///     Resetting a stream must reset noise synthesis and parametric stereo in addition to transform overlap,
///     and a seek past the end should not allocate decoder state for no sound.
///     The players call this type through containers and through the raw ADTS reader,
///     so one wrapper owns the shared trimming and layout rules.
///     `Vec<f32>` is the growable float list sibling of the borrowed slice returned by `decode`;
///     it is owned here so `decode_borrowed` can lend it until the next packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class Decoder {
///   private layout: Layout;
///   private raw?: RawDecoder;
///   private output: Float32Array = new Float32Array();
///   private history?: History;
/// }
/// ```
pub struct Decoder {
    /// What:
    ///     `layout` is the output rate,
    ///     channel count and parsed configuration this decoder was opened with.
    /// Why:
    ///     Every packet checks the decoder's actual output against this layout
    ///     and recreation uses its configuration.
    ///     It lives here because `Layout` is owned by the same wrapper,
    ///     not borrowed from the container.
    layout: Layout,
    /// What:
    ///     `raw: Option<Raw>` holds the imported stateful decoder,
    ///     or `None` after a reset that could not rewind it in place.
    ///     Its sibling `Raw` would always hold a decoder,
    ///     which would force allocating one even for a seek past the end.
    /// Why:
    ///     `None` lets reset release a HE-AAC or changed-layout decoder
    ///     and lets the next packet recreate a fresh one with clean history.
    raw: Option<Raw>,
    /// What:
    ///     `output: Vec<f32>` owns the last decoded interleaved samples handed out by `decode_borrowed`.
    ///     `Vec<f32>` is the growable float list sibling of `&[f32]` and `[f32; N]`.
    /// Why:
    ///     A borrowed return value needs storage that outlives the call,
    ///     and reusing one vector avoids allocating on every playback packet.
    ///     `&[f32]` cannot be returned from owned decoder data without a lifetime source,
    ///     and `[f32; N]` needs a compile-time frame count.
    output: Vec<f32>,
    /// What:
    ///     `history: Option<Box<sbr_history::History>>` holds the optional SBR header phase records.
    ///     `Box<T>` puts the small history on the heap and owns it;
    ///     its siblings `Rc<T>` and `Arc<T>` add shared reference counting this single owner does not need.
    /// Why:
    ///     Only MP4 plays numbered packet streams and needs this state,
    ///     so the field is absent for other containers.
    ///     `Box` keeps `Decoder` small in the playback enum while `Rc` or `Arc` would add unused sharing cost.
    history: Option<Box<sbr_history::History>>,
}

/// What:
///     The `impl Decoder` block holds the public wrapper operations and the lazy raw-decoder access.
/// Why:
///     Containers and the ADTS reader call these methods to open,
///     measure,
///     decode,
///     borrow and reset a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Decoder type.
/// ```
impl Decoder {
    /// What:
    ///     `open` parses the container's AudioSpecificConfig bytes,
    ///     builds the raw decoder and verifies that its output rate and channel count match the layout.
    /// Why:
    ///     A container already separated one access unit,
    ///     so this uses the raw decoder rather than an ADTS sniffing entry point
    ///     that could consume valid payload bytes as a transport header.
    ///     Checking the actual decoder layout catches a configuration the wrapper and decoder disagree about before priming.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(extraData: Uint8Array): Decoder {
    ///   const layout = Layout.parse(extraData);
    ///   const raw = Raw.withStreamConfig(layout.config);
    ///   if (raw.outputSampleRate() !== layout.rate || raw.channels() !== layout.channels) throw invalid("inconsistent AAC output layout");
    ///   return new Decoder(layout, raw);
    /// }
    /// ```
    pub fn open(extra_data: &[u8]) -> io::Result<Self> {
        // What:
        //     `Layout::parse(extra_data)?` borrows the configuration bytes and returns the checked layout,
        //     with `?` propagating a parse error before any raw decoder exists.
        // Why:
        //     The raw decoder needs the validated configuration inside that layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layout = Layout.parse(extraData);
        // ```
        let layout = Layout::parse(extra_data)?;
        // What:
        //     `layout.config.clone()` copies the parsed configuration rather than moving it out of `layout`,
        //     because the layout keeps its own copy for later resets and checks.
        //     `.map_err(packet_error)?` converts and returns any raw decoder creation error.
        // Why:
        //     The imported decoder owns its configuration and cannot borrow the one stored in `layout`;
        //     `.clone()` keeps both copies independent after open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = Raw.withStreamConfig(structuredClone(layout.config));
        // ```
        let raw = Raw::with_stream_config(layout.config.clone()).map_err(packet_error)?;
        // What:
        //     `raw.output_sample_rate()` returns the decoder's chosen output rate and `raw.channels()` its channel count.
        //     `usize::from(layout.channels)` widens the stored `u16` channel count for the comparison.
        //     The `if` fails when either value disagrees with the layout computed above.
        // Why:
        //     A disagreement means the wrapper would size trimmed blocks or report a rate that differs from the sound,
        //     so this is invalid data at open rather than a silent misplay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (raw.outputSampleRate() !== layout.rate || raw.channels() !== layout.channels) throw invalid("inconsistent AAC output layout");
        // ```
        if raw.output_sample_rate() != layout.rate || raw.channels() != usize::from(layout.channels)
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "inconsistent AAC output layout",
            ));
        }
        // What:
        //     `Ok(Self { .. })` stores the header's raw decoder as `Some(raw)`,
        //     starts the borrowed-output vector empty and leaves the optional SBR history absent.
        // Why:
        //     An ordinary container stream decodes immediately and only MP4's numbered path creates history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Decoder(layout, raw, new Float32Array(), undefined);
        // ```
        return Ok(Self {
            layout,
            raw: Some(raw),
            output: Vec::new(),
            history: None,
        });
    }

    /// What:
    ///     `rate` returns output sample frames per second,
    ///     including any spectral band replication.
    /// Why:
    ///     Playback devices and seek calculations need the rate after SBR,
    ///     not the core rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.layout.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.layout.rate;
    }

    /// What:
    ///     `channels` returns interleaved output channel count,
    ///     including parametric stereo expansion.
    /// Why:
    ///     Interleaved sample offsets and device mixing need the expanded count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.layout.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.layout.channels;
    }

    /// What:
    ///     `packet_frames` returns sample frames per channel in one decoded access unit.
    ///     It multiplies the configuration's core frame length by two when SBR doubles the output rate.
    /// Why:
    ///     SBR can double either the 1024-frame AAC-LC transform or its 960-sample variant,
    ///     and the player needs the resulting count to trim and advance its frame target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetFrames(): number {
    ///   const factor = this.rate() === this.layout.config.sampleRate ? 1 : 2;
    ///   return this.layout.config.frameLength * factor;
    /// }
    /// ```
    pub fn packet_frames(&self) -> u32 {
        // What:
        //     The `if` expression chooses factor one when output and core rate agree, otherwise two.
        // Why:
        //     An equal rate means no SBR doubling; a doubled extension rate means each core block expands to two frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const factor = this.rate() === this.layout.config.sampleRate ? 1 : 2;
        // ```
        let factor = if self.rate() == self.layout.config.sample_rate {
            1
        } else {
            2
        };
        // What:
        //     `frame_length as u32` narrows the configuration's `usize` length to the `u32` API type.
        // Why:
        //     The frame length is 1024 or 960 core frames, which fits `u32`,
        //     and `packet_frames` returns `u32` for the FFI and player callers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.layout.config.frameLength * factor;
        // ```
        return self.layout.config.frame_length as u32 * factor;
    }

    /// What:
    ///     `high_efficiency` reports whether spectral band replication or parametric stereo extends this stream.
    /// Why:
    ///     SBR and PS need a longer seek history and a fresh decoder on reset,
    ///     so callers ask this one question rather than inspecting the configuration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// highEfficiency(): boolean { return this.layout.sbr; }
    /// ```
    pub fn high_efficiency(&self) -> bool {
        return self.layout.sbr;
    }

    /// What:
    ///     `seek_history_frames` returns how many output frames of preceding audio a seek must decode
    ///     before the requested position:
    ///     eleven packets for HE-AAC and one packet for AAC-LC.
    /// Why:
    ///     AAC-LC requires one preceding overlap transform,
    ///     while SBR and parametric stereo also require an in-band header and synthesis filter history.
    ///     Counting output frames lets both 960 and 1024 frame cores retain whole packets,
    ///     and playback seeks back by this amount so the decoder state matches continuous playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekHistoryFrames(): bigint {
    ///   const blocks = this.highEfficiency() ? HE_HISTORY_PACKETS : 1n;
    ///   return blocks * BigInt(this.packetFrames());
    /// }
    /// ```
    pub fn seek_history_frames(&self) -> u64 {
        // What:
        //     The `if` expression chooses the measured HE packet count or one AAC-LC packet.
        // Why:
        //     Choosing eleven only for HE streams keeps ordinary AAC-LC seeks cheap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const blocks = this.highEfficiency() ? HE_HISTORY_PACKETS : 1n;
        // ```
        let blocks = if self.high_efficiency() {
            HE_HISTORY_PACKETS
        } else {
            1
        };
        // What:
        //     `u64::from(self.packet_frames())` widens the packet frame count before multiplication.
        // Why:
        //     The public method returns `u64`, and eleven times a frame count fits comfortably.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return blocks * BigInt(this.packetFrames());
        // ```
        return blocks * u64::from(self.packet_frames());
    }

    /// What:
    ///     `raw` returns a mutable reference to the raw decoder,
    ///     creating a fresh one when reset left none.
    ///     `&mut Raw` is a mutable borrow,
    ///     so only the caller may use the decoder until that borrow ends.
    /// Why:
    ///     `decode` needs the decoder to advance or decode,
    ///     and `aac_sbr_history::decode_numbered` needs it to restore and read SBR phases.
    ///     Lazy creation lets a seek past the end allocate no decoder state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private raw(): RawDecoder {
    ///   if (!this.raw) this.raw = Raw.withStreamConfig(clone(this.layout.config));
    ///   return this.raw;
    /// }
    /// ```
    fn raw(&mut self) -> io::Result<&mut Raw> {
        // What:
        //     `match &mut self.raw` borrows the optional slot mutably.
        //     `Some(decoder)` yields the existing decoder reference,
        //     while `slot @ None` binds the whole absent slot so `slot.insert(fresh)` can fill it.
        //     `Raw::with_stream_config(layout.config.clone())` rebuilds a decoder from the saved configuration.
        // Why:
        //     Returning the existing decoder preserves synthesis history during normal playback,
        //     while the `None` arm serves the first packet after a reset that dropped state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.raw) return this.raw;
        // this.raw = Raw.withStreamConfig(clone(this.layout.config));
        // return this.raw;
        // ```
        return Ok(match &mut self.raw {
            // `Some(decoder)` is the present variant and borrows the stored decoder for the caller.
            Some(decoder) => decoder,
            // `slot @ None` captures the absent slot, inserts a fresh decoder, and yields its reference.
            slot @ None => {
                let fresh =
                    Raw::with_stream_config(self.layout.config.clone()).map_err(packet_error)?;
                slot.insert(fresh)
            }
        });
    }

    /// What:
    ///     `decode` decodes one access unit,
    ///     advances all synthesis state,
    ///     and returns interleaved samples with `trim_start` frames dropped from the front
    ///     and `trim_end` frames dropped from the back,
    ///     per channel.
    ///     When every frame is trimmed from the front,
    ///     it uses `advance` to update history without allocating output.
    /// Why:
    ///     A packet discarded as encoder delay still contributes to the first audible frame,
    ///     so both trims must apply after decoding the whole block.
    ///     The player uses the returned samples through `next_chunk`,
    ///     and the trimmed counts are output frames per channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(packet: Uint8Array, trimStart: bigint, trimEnd: bigint): Float32Array {
    ///   if (trimStart >= BigInt(this.packetFrames())) { this.raw().advance(packet); return new Float32Array(); }
    ///   const decoded = this.raw().decode(packet, null);
    ///   check(decoded.rate, decoded.channels, decoded.samples.length);
    ///   const front = Math.min(frames, Number(trimStart));
    ///   const back = Math.min(frames - front, Number(trimEnd));
    ///   return decoded.samples.slice(front * width, (frames - back) * width);
    /// }
    /// ```
    pub fn decode(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `history_only` is true when the front trim reaches or passes one whole packet's frames.
        //     `trim_start >= u64::from(self.packet_frames())` compares the trim count with the widened frame count.
        // Why:
        //     When no sample of this packet is audible,
        //     `Raw::advance` still runs full SBR and PS synthesis,
        //     skipping only the interleaved output allocation that `collect_output` would build and discard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const historyOnly = trimStart >= BigInt(this.packetFrames());
        // ```
        let history_only = trim_start >= u64::from(self.packet_frames());
        // What:
        //     `rate` is this stream's output rate and `width` is its channel count as a `usize` for indexing.
        // Why:
        //     Both are compared against the raw decoder's answer after advancing or decoding,
        //     so a changed output layout is caught before the player uses samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = this.rate();
        // const width = this.channels();
        // ```
        let rate = self.rate();
        let width = usize::from(self.channels());
        // What:
        //     `self.raw()?` borrows the raw decoder mutably and returns early if recreating it fails.
        // Why:
        //     Every branch below needs the raw decoder, and the borrow lasts for the rest of this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = this.raw();
        // ```
        let raw = self.raw()?;
        // What:
        //     The `if history_only` branch calls `raw.advance(packet)` with the borrowed packet bytes,
        //     checks the resulting layout, and returns an empty vector.
        // Why:
        //     `Raw::advance` updates overlap, SBR and PS history for the discarded packet,
        //     and the layout check matches the normal decode path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (historyOnly) {
        //   raw.advance(packet);
        //   checkLayout(raw);
        //   return new Float32Array();
        // }
        // ```
        if history_only {
            // What:
            //     `.advance(packet)` consumes one access unit for history, returning the bytes used or an error.
            //     `.map_err(packet_error)?` converts the crate error and returns it early on failure.
            // Why:
            //     A discarded delay packet must still validate its compressed syntax and update filters.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // raw.advance(packet);
            // ```
            raw.advance(packet).map_err(packet_error)?;
            // What:
            //     `raw.output_sample_rate()` and `raw.channels()` are compared with the stored rate and width.
            // Why:
            //     A packet that changes the output layout would make the timeline mismatch even when no samples return.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (raw.outputSampleRate() !== rate || raw.channels() !== width) throw invalid("AAC packet changed the output layout");
            // ```
            if raw.output_sample_rate() != rate || raw.channels() != width {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "AAC packet changed the output layout",
                ));
            }
            // What:
            //     `Vec::new()` constructs an empty owned vector as this branch's return value.
            // Why:
            //     No frame of this packet is audible, so the caller gets no samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new Float32Array();
            // ```
            return Ok(Vec::new());
        }
        // What:
        //     `raw.decode(packet, None)` decodes the access unit with no presentation timestamp.
        //     `.map_err(packet_error)?` converts its crate error and returns early on failure.
        // Why:
        //     AAC decoding does not need a timestamp here; the container clock supplies packet timing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoded = raw.decode(packet, null);
        // ```
        let decoded = raw.decode(packet, None).map_err(packet_error)?;
        // What:
        //     `frames` is the expected output frame count per channel from `packet_frames`,
        //     narrowed to `usize` for vector arithmetic.
        // Why:
        //     The decoder must return exactly this many frames for every full-length core or SBR block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = this.packetFrames();
        // ```
        let frames = self.packet_frames() as usize;
        // What:
        //     The condition checks decoded rate, decoded channel count and sample buffer length
        //     against the stored rate, the public channel count and frames times width.
        // Why:
        //     A truncated or differently shaped block would make the trim offsets point into the wrong channel,
        //     so rejecting it as invalid data keeps interleaved output consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (decoded.sampleRate !== this.rate() || decoded.channels !== this.channels() || decoded.samples.length !== frames * width) {
        //   throw invalid("AAC packet changed the output layout");
        // }
        // ```
        if decoded.sample_rate != self.rate()
            || decoded.channels != self.channels()
            || decoded.samples.len() != frames * width
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "AAC packet changed the output layout",
            ));
        }
        // What:
        //     `front` is how many frames to drop from the front, capped at the block's frame count.
        //     `usize::try_from(trim_start)` returns `Ok` when the count fits this machine's index width,
        //     and `.unwrap_or(usize::MAX)` substitutes the maximum on failure so `.min(frames)` caps it.
        // Why:
        //     A trim larger than a packet means the whole block is discarded,
        //     and using the maximum avoids wrapping a huge `u64` into a small `usize`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const front = Math.min(frames, Number(trimStart));
        // ```
        let front = frames.min(usize::try_from(trim_start).unwrap_or(usize::MAX));
        // What:
        //     `back` is how many frames to drop from the back of the frames that remain after `front`.
        //     The same `try_from` and fallback cap a huge `trim_end` at the remaining length.
        // Why:
        //     Front and back trims together can never exceed the block,
        //     and subtracting the front first gives the true remaining range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const back = Math.min(frames - front, Number(trimEnd));
        // ```
        let back = (frames - front).min(usize::try_from(trim_end).unwrap_or(usize::MAX));
        // What:
        //     `decoded.samples` is the owned interleaved float vector handed over by the raw decoder.
        // Why:
        //     This wrapper mutates the vector to trim both ends without copying into another allocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let data = decoded.samples;
        // ```
        let mut data = decoded.samples;
        // What:
        //     When `front` is nonzero, `data.copy_within(range, 0)` moves the kept interleaved range
        //     from frame `front` through frame `frames - back` to the start of the same vector.
        //     `front * width` and `(frames - back) * width` convert frame numbers to interleaved element offsets.
        // Why:
        //     Moving the kept bytes left avoids allocating and copying through a second vector,
        //     and copying with an overlapping range is safe because `copy_within` handles overlap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (front !== 0) data.copyWithin(0, front * width, (frames - back) * width);
        // ```
        if front != 0 {
            data.copy_within(front * width..(frames - back) * width, 0);
        }
        // What:
        //     `data.truncate((frames - front - back) * width)` drops the old tail after the kept range.
        // Why:
        //     The caller must receive only the audible frames and channels, no leftover samples from before the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // data.length = (frames - front - back) * width;
        // ```
        data.truncate((frames - front - back) * width);
        // What:
        //     `Ok(data)` hands the already trimmed interleaved vector to the player.
        // Why:
        //     The decoded block and both trims are complete, so this success result carries samples ready to mix or measure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return data;
        // ```
        return Ok(data);
    }

    /// What:
    ///     `decode_borrowed` decodes one packet,
    ///     stores the result in `output`,
    ///     and lends it as `&[f32]`.
    ///     `&[f32]` is a borrowed slice of floats that the caller may read until the next call that mutates this decoder.
    /// Why:
    ///     Peak measurement and some container paths process samples without taking ownership,
    ///     and lending the stored vector avoids returning an owned allocation just to borrow from it.
    ///     The caller must consume the slice before the next decode or reset,
    ///     because Rust will not allow another mutable borrow while the slice is alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeBorrowed(packet: Uint8Array, trimStart: bigint, trimEnd: bigint): Float32Array {
    ///   this.output = this.decode(packet, trimStart, trimEnd);
    ///   return this.output;
    /// }
    /// ```
    pub fn decode_borrowed(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<&[f32]> {
        // What:
        //     `self.decode(packet, trim_start, trim_end)?` runs the ordinary decode with the two borrowed trims
        //     and returns early on error, otherwise assigning the owned samples to `self.output`.
        // Why:
        //     The returned vector is then stored in a field that lives past this call,
        //     so the function can borrow from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.output = this.decode(packet, trimStart, trimEnd);
        // ```
        self.output = self.decode(packet, trim_start, trim_end)?;
        // What:
        //     `&self.output` borrows the stored vector read-only as a float slice and returns it.
        // Why:
        //     The caller gets borrowed samples without a second copy; the borrow ends with its use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.output;
        // ```
        return Ok(&self.output);
    }

    /// What:
    ///     `reset` restarts this stream at the beginning of playback in place.
    ///     For clean fixed-layout AAC-LC it reuses the allocated raw decoder through `rewind_lc`;
    ///     for every other layout it drops the decoder so the next packet creates a fresh one.
    ///     It also clears the SBR phase continuation flag and the borrowed output buffer.
    /// Why:
    ///     A seek past the end should not allocate state or affect a later seek.
    ///     Resetting noise synthesis and parametric stereo requires either the imported decoder's clean AAC-LC rewind
    ///     or a fresh decoder,
    ///     while the stored SBR phases stay available for seeks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void {
    ///   this.history?.reset();
    ///   if (!this.raw?.rewindLc()) this.raw = undefined;
    ///   this.output.length = 0;
    /// }
    /// ```
    pub fn reset(&mut self) {
        // What:
        //     `if let Some(history) = &mut self.history` borrows the optional history mutably
        //     and calls `reset` to clear its continuous-packet continuation while keeping observed phases.
        // Why:
        //     A seek restarts the numbered stream, so the next decoded packet must not look continuous with the old pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.history) this.history.reset();
        // ```
        if let Some(history) = &mut self.history {
            history.reset();
        }
        // What:
        //     `self.raw.as_mut()` borrows the optional raw decoder mutably.
        //     `.is_some_and(Raw::rewind_lc)` returns true only when a decoder exists
        //     and the named `rewind_lc` method resets it cleanly in place.
        //     The outer `!` inverts that answer, and the `if` drops the decoder when rewind was impossible.
        // Why:
        //     AAC-LC without SBR or layout changes can keep its buffers and restart cleanly,
        //     while HE-AAC and changed layouts need their noise and parametric stereo state rebuilt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.raw?.rewindLc()) this.raw = undefined;
        // ```
        if !self.raw.as_mut().is_some_and(Raw::rewind_lc) {
            // `None` clears the optional decoder so `raw` recreates it from the stored configuration.
            self.raw = None;
        }
        // What:
        //     `self.output.clear()` drops the previous borrowed samples while keeping the vector's capacity.
        // Why:
        //     A stale slice from an earlier packet must not remain reachable after reset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.output.length = 0;
        // ```
        self.output.clear();
    }
}

/// What:
///     The `tests` module holds AAC wrapper unit tests in a sidecar file.
/// Why:
///     The tests stay beside the code without counting toward this file's code line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./aac_tests.ts";
/// ```
#[cfg(test)]
#[path = "aac_tests.rs"]
mod tests;
