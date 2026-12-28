# Symphonia 0.6.1 lands an ADPCM WAV or AIFF seek after the end of the file

**Written by Claude** on 2026-12-27.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`,
in the merge whose subject is
`Merge the mends of seeking in ADPCM files, titles of Matroska files and unfinished recordings.`
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

A WAV file with IMA ADPCM or MS ADPCM decodes from its start,
but a seek to a place after the first frame lands past the end of the data chunk,
and the next `next_packet` returns no packet.
The frame number is multiplied by the size of a whole block,
though one block holds many frames.
The AIFF reader has the same multiplication in its `seek` function.
In 0.6.1 and the makers' `main`,
the AIFF-C compression parser accepts no block ADPCM format yet,
so the visible end landing today is in WAV;
the AIFF expression would land after the end the same way once a block codec reaches it.

## Root cause

`PacketInfo` records both the size of one block in bytes and the number of frames in one block
at [`symphonia-format-riff/src/common.rs:330-365`][packet-info-061]:

```rust
// symphonia-format-riff-0.6.1/src/common.rs:330-365
pub struct PacketInfo {
    pub block_size: NonZero<u64>,
    pub frames_per_block: NonZero<u64>,
    pub max_blocks_per_packet: NonZero<u64>,
    pub max_frames_per_packet: NonZero<u64>,
}

impl PacketInfo {
    pub fn with_blocks(block_size: u16, frames_per_block: u64) -> Result<Self> {
        // Frames/block must be non-zero.
        let frames_per_block = match NonZero::new(frames_per_block) {
            Some(value) => value,
            _ => return decode_error("riff: frames per block is 0"),
        };

        // Block size must be non-zero.
        let block_size = match NonZero::new(u64::from(block_size)) {
            Some(value) => value,
            None => return decode_error("riff: block size is 0"),
        };

        // Atleast one block must be present per packet.
        let max_blocks_per_packet = match NonZero::new(
            frames_per_block.max(MAX_FRAMES_PER_PACKET).get() / frames_per_block.get(),
        ) {
            Some(value) => value,
            _ => return decode_error("riff: max blocks per packet is 0"),
        };

        // Pre-compute maximum frames per packet.
        let max_frames_per_packet = match max_blocks_per_packet.checked_mul(frames_per_block) {
            Some(value) => value,
            _ => return decode_error("riff: max frames per packet overflow"),
        };

        Ok(Self { block_size, frames_per_block, max_blocks_per_packet, max_frames_per_packet })
    }
```

For IMA ADPCM and MS ADPCM,
`FormatAdpcm::make_packet_info` passes `block_align` as `block_size` and computes `frames_per_block`
larger than one at [`symphonia-format-riff/src/common.rs:230-255`][format-adpcm-061]:

```rust
// symphonia-format-riff-0.6.1/src/common.rs:230-255
impl FormatAdpcm {
    pub fn make_packet_info(&self) -> Result<PacketInfo> {
        let num_channels = self.channels.count() as u16;
        let bits_per_frame = (self.bits_per_sample * num_channels) as u64;

        match self.codec {
            CODEC_ID_ADPCM_MS => {
                // Don't allow underflow to occur.
                if 7 * num_channels > self.block_align {
                    return decode_error("riff (adpcm_ms): block align too small");
                }
                let frames_per_block =
                    (8 * u64::from(self.block_align - 7 * num_channels)) / bits_per_frame + 2;
                PacketInfo::with_blocks(self.block_align, frames_per_block)
            }
            CODEC_ID_ADPCM_IMA_WAV => {
                // Don't allow underflow to occur.
                if 4 * num_channels > self.block_align {
                    return decode_error("riff (adpcm_ima_wav): block align too small");
                }
                let frames_per_block =
                    (8 * u64::from(self.block_align - 4 * num_channels)) / bits_per_frame + 1;
                PacketInfo::with_blocks(self.block_align, frames_per_block)
            }
            _ => unimplemented!("incomplete new adpcm codec"),
        }
    }
}
```

`PacketInfo::get_num_frames_at` correctly uses the same relation for reading:
`(data_pos / self.block_size) * self.frames_per_block.get()` at
[`symphonia-format-riff/src/common.rs:383-385`][frames-at-061].
For PCM,
`without_blocks` sets `frames_per_block` to one,
so multiplying frames by `block_size` happens to equal the byte offset.

The WAV reader instead computes the seek byte offset as the frame number times the block size
at [`symphonia-format-riff/src/wave/mod.rs:293-297`][wav-seek-061]:

```rust
// symphonia-format-riff-0.6.1/src/wave/mod.rs:293-297
let actual_ts = self.packet_info.get_actual_ts(required_ts);

// Calculate the absolute byte offset of the desired audio frame.
let seek_pos =
    self.data_start_pos + (actual_ts.get() as u64 * self.packet_info.block_size.get());
```

The AIFF reader has the same expression at [`symphonia-format-riff/src/aiff/mod.rs:437-441`][aiff-seek-061]:

```rust
// symphonia-format-riff-0.6.1/src/aiff/mod.rs:437-441
let actual_ts = self.packet_info.get_actual_ts(required_ts);

// Calculate the absolute byte offset of the desired audio frame.
let seek_pos =
    self.data_start_pos + (actual_ts.get() as u64 * self.packet_info.block_size.get());
```

With `frames_per_block` greater than one,
that product is larger than the data chunk as soon as `actual_ts` exceeds a few frames,
so the seek lands past the end.
Only a seek to timestamp zero gives a zero offset.

The AIFF reader also refuses every ADPCM compression type at
[`symphonia-format-riff/src/aiff/chunks.rs:275-288`][aiff-compression-061],
and `CommonChunk::packet_info` refuses `FormatData::Adpcm` at
[`symphonia-format-riff/src/aiff/chunks.rs:183-195`][aiff-packet-info-061]:

```rust
// symphonia-format-riff-0.6.1/src/aiff/chunks.rs:183-195
pub fn packet_info(&self) -> Result<PacketInfo> {
    match &self.format_data {
        FormatData::Pcm(pcm) => pcm.make_packet_info(),
        FormatData::ALaw(alaw) => alaw.make_packet_info(),
        FormatData::MuLaw(mulaw) => mulaw.make_packet_info(),
        FormatData::IeeeFloat(ieee) => ieee.make_packet_info(),
        FormatData::Extensible(_) => {
            unsupported_error("aiff: packet info not implemented for format Extensible")
        }
        FormatData::Adpcm(_) => {
            unsupported_error("aiff: packet info not implemented for format Adpcm")
        }
    }
}
```

The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` has the same `PacketInfo`,
ADPCM block calculation,
WAV seek,
AIFF seek,
and AIFF refusal:
[packet info][packet-info-main],
[ADPCM frames per block][format-adpcm-main],
[WAV seek][wav-seek-main],
[AIFF seek][aiff-seek-main],
and [AIFF packet info][aiff-packet-info-main].

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-27;
neither was built or run here.
The agents that wrote each mend ran the fork's tests on the fork's base:
red without the mend and green with it.

The fork's `main` has these tests in `symphonia-format-riff/src/wave/mod.rs`:

- `wav_ima_adpcm_mono_seeks`
- `wav_ima_adpcm_stereo_seeks`
- `wav_ms_adpcm_seeks`
- `wav_pcm_seek_stays_as_it_is` (control)

The three ADPCM tests were red without the mend and green with it on the fork's base.
The same mend changes AIFF's expression and adds the same overflow refusal in the CAF reader,
with `caf_fixed_block_codec_seeks` and `caf_seek_that_overflows_is_refused` in `symphonia-format-caf/src/demuxer.rs`.

Open pull request [#693](https://github.com/pdeljanov/Symphonia/pull/693),
`riff: Fix seeking in ADPCM WAVE files.`,
reports the same line on the makers' `main`.
Its author tested 66 IMA ADPCM WAV files with 20 seeks each:
1,252 of 1,320 seeks landed past the end without the fix,
and every seek landed in the right place with it,
with audio identical to FFmpeg's.
That pull request changes the same AIFF line and says AIFF formats have one frame per block today.

## Verified workarounds

### Convert the file to PCM or FLAC with FFmpeg

This was run on `fixture/invented-ima-adpcm-3bits.wav`:

```sh
# from package/music-player/desktop-app
ffmpeg -i fixture/invented-ima-adpcm-3bits.wav adpcm.flac
```

The output FLAC had 44,100 Hz,
two channels,
and 18,830 frames,
the same frame count as decoding the input directly.
A PCM WAV or FLAC track has one frame per block in `PacketInfo`,
so the 0.6.1 calculation no longer overruns the data chunk.
Tradeoff:
the new file is usually larger,
loses the original ADPCM blocks,
and must be kept beside or in place of the original.
Running FFmpeg directly at playback time instead adds an external process and bypasses Symphonia.
The desktop player's installed-FFmpeg fallback does not catch an ordinary 4-bit ADPCM WAV,
because that file opens without the refusal answer its list holds.

## Workarounds not tried

### Play without seeking

Not tried in this session.
A consumer can keep the 0.6.1 reader and read packets from the start to the wanted place instead of calling
`FormatReader::seek`.
Tradeoff:
a seek costs reading and decoding every frame before the place,
so late places in long files wait much longer.

## What does not work

- Seeking by `SeekTo::Time` instead of `SeekTo::Timestamp`:
  both branches produce `required_ts`,
  and both reach the same `seek_pos` multiplication.
- Using `SeekMode::Accurate`:
  `WavReader::seek` and `AiffReader::seek` ignore the mode argument at the start of the function
  and compute the same byte offset.
- Seeking to a small nonzero frame number:
  `get_actual_ts` aligns to a packet boundary,
  but any nonzero frame count still multiplies by a whole block's byte size,
  which is far too large for a block codec.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia,
WAV,
AIFF,
or ADPCM (checked 2026-12-27).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-27 found open pull request
[#693](https://github.com/pdeljanov/Symphonia/pull/693),
`riff: Fix seeking in ADPCM WAVE files.`,
which reports the same fault and changes the same files,
and open issue [#492](https://github.com/pdeljanov/Symphonia/issues/492),
`AIFF: Support block-aligned sound data.`,
which is about the `SSND` block-size field rather than this seek calculation;
no open issue was found for the ADPCM seek calculation itself.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has the fault.

[packet-info-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/common.rs#L330-L365
[format-adpcm-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/common.rs#L230-L255
[frames-at-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/common.rs#L383-L385
[wav-seek-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/wave/mod.rs#L293-L297
[aiff-seek-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/aiff/mod.rs#L437-L441
[aiff-compression-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/aiff/chunks.rs#L275-L288
[aiff-packet-info-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/aiff/chunks.rs#L183-L195
[packet-info-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-riff/src/common.rs#L330-L365
[format-adpcm-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-riff/src/common.rs#L230-L255
[wav-seek-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-riff/src/wave/mod.rs#L293-L297
[aiff-seek-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-riff/src/aiff/mod.rs#L437-L441
[aiff-packet-info-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-riff/src/aiff/chunks.rs#L183-L195
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74
