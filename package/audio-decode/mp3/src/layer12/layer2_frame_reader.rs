//! What:
//!     Reads the side information and the 36 time slots of samples of one Layer II frame
//!     into the Layer II sample buffer,
//!     following ISO/IEC 11172-3 sections 2.4.1.6 and 2.4.3.3.
//!     A Layer II frame carries,
//!     in order:
//!     a bit allocation per subband up to `sblimit` (width and meaning from the selected table),
//!     a 2-bit scalefactor-selection code (`scfsi`) for each allocated channel and subband,
//!     and three 6-bit scalefactors per allocated channel and subband
//!     where the `scfsi` code lets some of the three be reused from another part.
//!     The samples follow in three parts of 12 slots,
//!     each part split into four granules of three samples,
//!     subband by subband.
//! Why:
//!     Layer II adds grouped 3/5/9-level codewords,
//!     per-frame allocation tables and reused
//!     scalefactors on top of Layer I's simple fields;
//!     `frame_decoder.rs::try_decode_frame` calls this reader,
//!     which turns those bits into a `Field` list and calls the shared twelfth reader,
//!     while Layer I keeps its own simpler reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readLayer2(br: BitReader, header: Layer12Header, kbps: number, time: Halves): void {
//!   /* allocation, scfsi, scalefactors, 3 parts of 4 granules through readTwelfth */
//! }
//! ```

/// What:
///     `BitReader` is the MSB-first cursor over the frame payload that supplies allocation,
///     `scfsi`,
///     scalefactor and sample fields in bitstream order.
///     It is imported because this reader and the Layer I reader share one cursor type and payload.
/// Why:
///     `read_layer2` reads a variable mixture of 2-,
///     4-,
///     6-,
///     7- and up-to-16-bit fields;
///     one borrowed reader threaded through the loops keeps the bit position exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `SUBBAND_LINES` is 18,
///     the number of time lines in one granule (half) per subband,
///     and `SUBBANDS` is 32,
///     the number of subbands.
///     Their sibling `GRANULE_LINES` (576 = 18 * 32) is the size of one channel-half buffer.
/// Why:
///     The field offset is `subband * 18`,
///     the frame's 36 slots split into two 18-line halves,
///     and the allocation and scalefactor arrays are indexed over the subband count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SUBBAND_LINES, SUBBANDS } from '../frame.ts';
/// ```
use crate::frame::{
    SUBBAND_LINES,
    SUBBANDS,
};

/// What:
///     `MpegVersion` is the shared MPEG version enum from the Layer III header module.
///     Its sibling `Layer12Header::version` is the parsed header field compared with it;
///     only the V1 case avoids the LSF allocation table and low-rate rules.
/// Why:
///     `lsf = header.version != MpegVersion::V1` decides whether the MPEG-2 LSF table is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MpegVersion } from '../header.ts';
/// ```
use crate::header::MpegVersion;

/// What:
///     `Layer12Header` is the parsed four-byte frame header:
///     `channels()`,
///     `bound()`,
///     `sample_rate` and `version` drive the table choice,
///     the number of channel fields and the joint-stereo sharing boundary.
///     It is borrowed (`&Layer12Header`) because this reader only reads header facts.
/// Why:
///     Every loop bound and the allocation-table choice come from the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Layer12Header } from './frame_header.ts';
/// ```
use super::frame_header::Layer12Header;

/// What:
///     `ALLOC_TABLES` is the five Layer II allocation tables and
///     `select_table` is the function that chooses their index from bitrate,
///     channels,
///     sample rate and the LSF flag.
///     Their sibling `kbps` is the effective bitrate passed into `read_layer2`.
/// Why:
///     Layer II's allocation field widths and class mappings depend on which table the
///     encoder used,
///     so this reader asks `select_table` and then indexes the chosen table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ALLOC_TABLES, selectTable } from './layer2_allocation_tables.ts';
/// ```
use super::layer2_allocation_tables::{
    ALLOC_TABLES,
    select_table,
};

/// What:
///     `Halves` is the Layer II destination buffer type `[half][channel][subband * 18 + line]`.
///     It is borrowed mutably (`&mut Halves`) by `read_layer2` because the reader fills it in place.
/// Why:
///     Naming the alias keeps the reader's signature readable and matches the two 18-line halves
///     the Layer III synthesis entry points expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Halves } from './sample_buffers.ts';
/// ```
use super::sample_buffers::Halves;

/// What:
///     `Field` is the descriptor of one allocated subband's codewords for one twelfth of the frame,
///     and `read_twelfth` reads three samples for every field into a destination half.
///     Their sibling `read_twelfth_plain` is the scalar body behind `read_twelfth`.
/// Why:
///     `read_layer2` builds the field list once per 12-slot part and then calls `read_twelfth`
///     four times (one per three-sample granule),
///     so the descriptor work is not repeated per granule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Field, readTwelfth } from './subband_sample_requantization.ts';
/// ```
use super::subband_sample_requantization::{
    Field,
    read_twelfth,
};

/// What:
///     `read_layer2` reads one Layer II frame's allocation,
///     scalefactor selection,
///     scalefactors
///     and 36 time slots of samples into `time`.
///     `br` is the frame payload cursor,
///     `header` the parsed header,
///     `kbps` the frame's effective bitrate (needed for the table choice,
///     including free format)
///     and `time` the two-half `[half][channel]` destination.
/// Why:
///     This is the single place the Layer II side-information layout is parsed;
///     it hands the sample reading to `read_twelfth`,
///     which is shared with the AVX2 path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLayer2(br: BitReader, header: Layer12Header, kbps: number, time: Halves): void
/// ```
pub(super) fn read_layer2(
    br: &mut BitReader<'_>,
    header: &Layer12Header,
    kbps: u32,
    time: &mut Halves,
) {
    // What: `channels = header.channels()` is 1 or 2;
    // `lsf = header.version != MpegVersion::V1` is true for MPEG-2 and MPEG-2.5;
    // `table = &ALLOC_TABLES[select_table(kbps, channels, header.sample_rate, lsf)]`
    // borrows the chosen allocation table;
    // `sblimit = table.sblimit` is its coded subband count, and
    // `bound = header.bound().min(sblimit)` is the intensity-stereo boundary clamped to sblimit.
    // Why: These five values fix the loop bounds and field widths for the rest of the frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channels = header.channels();
    // const lsf = header.version !== MpegVersion.V1;
    // const table = ALLOC_TABLES[selectTable(kbps, channels, header.sampleRate, lsf)];
    // const sblimit = table.sblimit;
    // const bound = Math.min(header.bound(), sblimit);
    // ```
    let channels = header.channels();
    let lsf = header.version != MpegVersion::V1;
    let table = &ALLOC_TABLES[select_table(kbps, channels, header.sample_rate, lsf)];
    let sblimit = table.sblimit;
    let bound = header.bound().min(sblimit);

    // What: `alloc` is the two-row array of allocation values per channel and subband.
    // The loop `for i in 0..sblimit` reads each subband's allocation in the row's `nbal` bits:
    // per channel below the bound, or one value copied to both channel rows above it.
    // Why: The allocation fields lead the frame and their widths differ by subband table row;
    // a zero allocation means that channel/subband is silent and sends no later bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const alloc = [[...], [...]];
    // for (let i = 0; i < sblimit; i++) {
    //   const nbal = table.rows[i].nbal;
    //   if (i < bound) for (let ch = 0; ch < channels; ch++) alloc[ch][i] = br.read(nbal);
    //   else { const v = br.read(nbal); alloc[0][i] = alloc[1][i] = v; }
    // }
    // ```
    // Bit allocation.
    let mut alloc = [[0u8; SUBBANDS]; 2];
    // What: `for i in 0..sblimit` visits each coded subband in order.
    // Why: Allocation fields are sent subband by subband, channel inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < sblimit; i++) {
    // ```
    for i in 0..sblimit {
        // What: `nbal = table.rows[i].nbal` is this subband's allocation field width (2, 3 or 4).
        // Why: The row chosen by subband number tells how many bits to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nbal = table.rows[i].nbal;
        // ```
        let nbal = table.rows[i].nbal;
        // What: Below the intensity bound each channel gets its own `nbal`-bit allocation field;
        // above the bound one field `v` is read and copied into both channel rows.
        // Why: Joint-stereo intensity subbands share one allocation for both channels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (i < bound) for (let ch = 0; ch < channels; ch++) alloc[ch][i] = br.read(nbal);
        // else { const v = br.read(nbal); alloc[0][i] = alloc[1][i] = v; }
        // ```
        if i < bound {
            // What: `for a in alloc.iter_mut().take(channels)` reads one allocation field per channel row.
            // Why: The field value is the index into this subband's allocation class list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const row of alloc.slice(0, channels)) row[i] = br.read(nbal);
            // ```
            for a in alloc.iter_mut().take(channels) {
                a[i] = br.read_u8(nbal);
            }
        } else {
            // What: One `nbal`-bit value `v` is read and assigned to both channel rows.
            // Why: Above the bound, both channels share the same allocation value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const v = br.read(nbal); alloc[0][i] = v; alloc[1][i] = v;
            // ```
            let v = br.read_u8(nbal);
            alloc[0][i] = v;
            alloc[1][i] = v;
        }
    }
    // What: `scfsi` is the two-row array of 2-bit scalefactor-selection codes.
    // The loop reads one 2-bit code for each allocated channel and subband;
    // an unallocated channel has no code.
    // Why: The code tells the scalefactor loop below which of a subband's three scalefactors are
    // sent and which are copied from another part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scfsi = [[...], [...]];
    // for (let i = 0; i < sblimit; i++) for (let ch = 0; ch < channels; ch++)
    //   if (alloc[ch][i] !== 0) scfsi[ch][i] = br.read(2);
    // ```
    // Scalefactor selection information.
    let mut scfsi = [[0u8; SUBBANDS]; 2];
    // What: `for i in 0..sblimit` and `for ch in 0..channels` walk the allocated channel-subbands
    // in bitstream order, reading a 2-bit `scfsi` when the allocation is nonzero.
    // `br.read_u8(2)` masks the two bits to `u8`.
    // Why: Only allocated subbands send scalefactor-selection codes;
    // silent ones have no code and their `scfsi` stays zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < sblimit; i++) for (let ch = 0; ch < channels; ch++)
    //   if (alloc[ch][i] !== 0) scfsi[ch][i] = br.read(2);
    // ```
    for i in 0..sblimit {
        // What: `for ch in 0..channels` handles each channel's scalefactor-selection code for subband `i`.
        // Why: Stereo channels carry separate `scfsi` fields; mono has one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ch = 0; ch < channels; ch++) {
        // ```
        for ch in 0..channels {
            // What: `if alloc[ch][i] != 0` reads the 2-bit `scfsi[ch][i]` value only for an allocated subband.
            // Why: The format omits the field for a zero allocation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (alloc[ch][i] !== 0) scfsi[ch][i] = br.read(2);
            // ```
            if alloc[ch][i] != 0 {
                scfsi[ch][i] = br.read_u8(2);
            }
        }
    }
    // What: `scale` is the three-deep array `[channel][subband][part]` of 6-bit scalefactors,
    // one per 12-sample part (three parts per frame).
    // The loop below reads the `scfsi` code for each allocated channel and subband and fills the
    // three entries according to the code:
    // 0 sends all three scalefactors;
    // 1 sends the first and third and copies the first into the second;
    // 2 sends the first and copies it into both the second and third;
    // 3 sends the first and third and copies the third into the second.
    // Why: Reusing a scalefactor saves bits when a band's loudness stays constant across parts;
    // the decoder must copy the same way the encoder omitted them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale = [[[0, 0, 0], ...], ...];
    // for (let i = 0; i < sblimit; i++) for (let ch = 0; ch < channels; ch++) {
    //   if (alloc[ch][i] === 0) continue;
    //   const s = scale[ch][i];
    //   switch (scfsi[ch][i]) {
    //     case 0: s[0] = br.read(6); s[1] = br.read(6); s[2] = br.read(6); break;
    //     case 1: s[0] = br.read(6); s[1] = s[0]; s[2] = br.read(6); break;
    //     case 2: s[0] = br.read(6); s[1] = s[0]; s[2] = s[0]; break;
    //     default: s[0] = br.read(6); s[2] = br.read(6); s[1] = s[2]; break;
    //   }
    // }
    // ```
    // Scalefactors: three per subband (one per 12-sample part), some shared.
    let mut scale = [[[0u8; 3]; SUBBANDS]; 2];
    // What: `for i in 0..sblimit` and `for ch in 0..channels` visit each allocated channel-subband.
    // `if alloc[ch][i] == 0 { continue; }` skips a silent subband without reading scalefactors.
    // Why: A zero allocation means no scalefactors are sent for that channel/subband.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < sblimit; i++) for (let ch = 0; ch < channels; ch++) {
    //   if (alloc[ch][i] === 0) continue;
    // ```
    for i in 0..sblimit {
        // What: `for ch in 0..channels` visits the channel rows for this subband.
        // Why: Each channel of an allocated subband carries its own scalefactors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ch = 0; ch < channels; ch++) {
        // ```
        for ch in 0..channels {
            // What: `if alloc[ch][i] == 0 { continue; }` skips an unallocated channel.
            // Why: The scalefactors for a silent subband are not present in the stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (alloc[ch][i] === 0) continue;
            // ```
            if alloc[ch][i] == 0 {
                continue;
            }
            // What: `let s = &mut scale[ch][i]` borrows the three-element scalefactor array of this
            // channel and subband so the branches below fill `s[0]`, `s[1]` and `s[2]` directly.
            // Why: The `match` needs mutable access to the three slots; borrowing once avoids
            // indexing the outer arrays in every arm.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const s = scale[ch][i];
            // ```
            let s = &mut scale[ch][i];
            // What: `match scfsi[ch][i]` selects one of four sharing patterns:
            // 0 reads three 6-bit values, 1 reads the first and third and copies the first into the second,
            // 2 reads only the first and copies it into the second and third,
            // and the last arm reads the first and third and copies the third into the second.
            // `br.read_u8(6)` reads each 6-bit scalefactor.
            // Why: These four arms are ISO/IEC 11172-3's scalefactor-selection cases;
            // the number of bits consumed must match what the encoder skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (scfsi[ch][i]) {
            //   case 0: s[0] = br.read(6); s[1] = br.read(6); s[2] = br.read(6); break;
            //   case 1: s[0] = br.read(6); s[1] = s[0]; s[2] = br.read(6); break;
            //   case 2: s[0] = br.read(6); s[1] = s[0]; s[2] = s[0]; break;
            //   default: s[0] = br.read(6); s[2] = br.read(6); s[1] = s[2]; break;
            // }
            // ```
            match scfsi[ch][i] {
                0 => {
                    s[0] = br.read_u8(6);
                    s[1] = br.read_u8(6);
                    s[2] = br.read_u8(6);
                }
                1 => {
                    s[0] = br.read_u8(6);
                    s[1] = s[0];
                    s[2] = br.read_u8(6);
                }
                2 => {
                    s[0] = br.read_u8(6);
                    s[1] = s[0];
                    s[2] = s[0];
                }
                _ => {
                    s[0] = br.read_u8(6);
                    s[2] = br.read_u8(6);
                    s[1] = s[2];
                }
            }
        }
    }
    // What: `fields` is a fixed 64-entry array of `Field` descriptors (at most 2 * 32 subbands).
    // For each of the three 12-slot `part`s, the loop rebuilds `fields[..n]` for that part's
    // scalefactors and then reads four granules of three samples from the bitstream:
    // `block = part * 12 + gr * 3` is the time-line index 0..35,
    // `time[block / 18]` selects the 18-line half and `block % 18` the line inside it.
    // Subbands above `sblimit` and fields with zero allocation stay zero in `time`.
    // Why: A part's scalefactors are constant across its four granules,
    // so building the descriptors once per part and reading four granules with them avoids
    // repeating table lookups per granule; the 36 slots fill two 18-line halves for Layer III's
    // synthesis entry points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields: Field[] = Array(64).fill(defaultField);
    // for (let part = 0; part < 3; part++) {
    //   let n = 0;
    //   for (let i = 0; i < sblimit; i++) { ...fields[n++] = new Field(...); }
    //   for (let gr = 0; gr < 4; gr++) {
    //     const block = part * 12 + gr * 3;
    //     readTwelfth(br, fields.slice(0, n), time[Math.floor(block / 18)], block % 18);
    //   }
    // }
    // ```
    // Samples: 3 parts x 4 granules x 3 samples; subbands above sblimit stay 0.
    let mut fields = [Field::default(); 2 * SUBBANDS];
    // What: `for part in 0..3` walks the three 12-sample parts of the frame.
    // Why: Each part has its own three scalefactors (choose `scale[..][part]`) and four granules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let part = 0; part < 3; part++) {
    // ```
    for part in 0..3 {
        // What: `n` counts the field descriptors built for this part, from 0 upward.
        // Why: Only the first `n` entries of `fields` are valid; the slice `&fields[..n]` is passed below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let n = 0;
        // ```
        let mut n = 0;
        // What: `for i in 0..sblimit` walks the coded subbands in bitstream order.
        // `shared = i >= bound` marks the intensity-stereo subbands;
        // `channel_count = if shared { 1 } else { channels }` makes a shared subband produce one
        // descriptor covering both channels, and an independent one produce one per channel.
        // `for (ch, allocation) in alloc.iter().enumerate().take(channel_count)` visits the channel rows
        // (enumerate gives the channel index `ch`, `allocation` is the row).
        // `b = usize::from(allocation[i])` is the allocation value; `classes = table.rows[i].classes`
        // is the row's class list.
        // The two `let ... else { continue; }` lines translate allocation value `b` into qindex:
        // subtract 1 to index the class list and look it up; a zero allocation or an out-of-range
        // index skips the channel without adding a field.
        // `scales = [scale[0][i][part], scale[1][i][part]]` takes this part's scalefactors for both channels,
        // `Field::new(usize::from(q), scales, i * SUBBAND_LINES, ch, shared)` builds the descriptor at
        // subband offset `i * 18`, and `n += 1` advances the field count.
        // Why: These descriptors are the exact list of codewords the bitstream sends for this part,
        // in order; skipped channels send no bits at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < sblimit; i++) {
        //   const shared = i >= bound, channelCount = shared ? 1 : channels;
        //   for (let ch = 0; ch < channelCount; ch++) {
        //     const b = alloc[ch][i], classes = table.rows[i].classes;
        //     const index = b - 1; if (b === 0 || index >= classes.length) continue;
        //     fields[n++] = new Field(classes[index], [scale[0][i][part], scale[1][i][part]],
        //       i * SUBBAND_LINES, ch, shared);
        //   }
        // }
        // ```
        for i in 0..sblimit {
            // What: `shared` is true when this subband is in the intensity-stereo region.
            // Why: Shared subbands yield one descriptor that writes both channels.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const shared = i >= bound;
            // ```
            let shared = i >= bound;
            // What: `channel_count` is 1 for a shared subband and `channels` otherwise.
            // Why: It bounds the channel loop below so a shared subband is processed once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const channel_count = shared ? 1 : channels;
            // ```
            let channel_count = if shared { 1 } else { channels };
            // What: `for (ch, allocation) in alloc.iter().enumerate().take(channel_count)` walks the
            // channel rows up to `channel_count`, yielding the channel number `ch` and a borrowed row.
            // Why: `ch` records the first channel the descriptor writes and `allocation[i]` is the value
            // for this subband.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [ch, allocation] of alloc.entries().slice(0, channel_count)) {
            // ```
            for (ch, allocation) in alloc.iter().enumerate().take(channel_count) {
                // What: `b = usize::from(allocation[i])` widens this channel's allocation value to the
                // slice-index type, and `classes` borrows the subband's class list from its table row.
                // Why: The value indexes `classes` and the list maps it to a qindex.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const b = allocation[i], classes = table.rows[i].classes;
                // ```
                let b = usize::from(allocation[i]);
                let classes = table.rows[i].classes;
                // What: `let Some(index) = b.checked_sub(1) else { continue; }` computes `b - 1` when
                // `b` is nonzero and skips this channel when it is zero.
                // Why: A zero allocation means no codeword for this channel, so it gets no field.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (b === 0) continue; const index = b - 1;
                // ```
                let Some(index) = b.checked_sub(1) else {
                    continue;
                };
                // What: `let Some(&q) = classes.get(index) else { continue; };` looks up the qindex in the
                // class list and skips if the index is past its end; the `&q` pattern copies the byte.
                // Why: The class list has one entry per nonzero allocation value the row allows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index >= classes.length) continue; const q = classes[index];
                // ```
                let Some(&q) = classes.get(index) else {
                    continue;
                };
                // What: `scales = [scale[0][i][part], scale[1][i][part]]` builds this part's two-channel
                // scalefactor array, and `Field::new(usize::from(q), scales, i * SUBBAND_LINES, ch, shared)`
                // creates the descriptor stored at `fields[n]`; `n += 1` advances the used count.
                // Why: The descriptor needs the qindex, both scalefactors, the subband's line offset,
                // the first channel and the sharing flag.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const scales = [scale[0][i][part], scale[1][i][part]];
                // fields[n++] = new Field(q, scales, i * SUBBAND_LINES, ch, shared);
                // ```
                let scales = [scale[0][i][part], scale[1][i][part]];
                fields[n] = Field::new(usize::from(q), scales, i * SUBBAND_LINES, ch, shared);
                n += 1;
            }
        }
        // What: `for gr in 0..4` walks the four three-sample granules inside this 12-sample part.
        // `block = part * 12 + gr * 3` is the time-line index 0..35;
        // `half = &mut time[block / SUBBAND_LINES]` selects the 0 or 1 half;
        // `read_twelfth(br, &fields[..n], half, block % SUBBAND_LINES)` reads three samples per field
        // into that half starting at line offset `block % 18`.
        // Why: Each granule's three lines are consecutive; the descriptor list and its slice length
        // are reused for all four granules while each call advances the bit reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let gr = 0; gr < 4; gr++) {
        //   const block = part * 12 + gr * 3;
        //   readTwelfth(br, fields.slice(0, n), time[Math.floor(block / 18)], block % 18);
        // }
        // ```
        for gr in 0..4 {
            // What: `block` is the absolute time-line index of this granule (part * 12 + granule * 3).
            // Why: The 36 lines map to two 18-line halves and a line offset.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const block = part * 12 + gr * 3;
            // ```
            let block = part * 12 + gr * 3;
            // What: `half = &mut time[block / SUBBAND_LINES]` borrows the half containing this block.
            // Why: `block / 18` is 0 for lines 0..17 and 1 for lines 18..35.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const half = time[Math.floor(block / 18)];
            // ```
            let half = &mut time[block / SUBBAND_LINES];
            // What: `read_twelfth(br, &fields[..n], half, block % SUBBAND_LINES)` passes the first `n`
            // descriptors and the line offset inside the half (`block % 18`), reading three samples per field.
            // Why: The slice `&fields[..n]` excludes unused default entries, and the offset places the
            // three samples at this granule's time line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // readTwelfth(br, fields.slice(0, n), half, block % 18);
            // ```
            read_twelfth(br, &fields[..n], half, block % SUBBAND_LINES);
        }
    }
}
