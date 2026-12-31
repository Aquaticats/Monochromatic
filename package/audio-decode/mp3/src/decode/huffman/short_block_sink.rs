use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
};
use crate::header::FrameHeader;
use crate::powers::{
    self,
    LOW,
};
use super::super::requantize::{
    self,
    Run,
};
use super::super::scalefactors::ScaleFactors;
use super::granule_decoder::decode_into;
use super::line_sinks::{
    LineSink,
    pair_powers,
    small_powers,
};

/// [`decode_dequant_coded`] for a short block,
/// which is also reordered on the way:
/// each value goes straight to the line [`super::requantize::apply`] would put it on.
/// `out` must be all +0.0.
/// Returns the rzero count and the line `out` is still zero
/// from.
/// Pinned by `fused_short_blocks_match_two_pass`.
pub(crate) fn decode_dequant_short(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> (usize, usize) {
    let (runs, count) = requantize::short_runs(header, gi, sf);
    let mut sink = ShortSink {
        out,
        pow: powers::low(),
        small: small_powers(),
        runs: &runs,
        at: 0,
        run: runs[0],
    };
    let nz = decode_into(main, bit_pos, part2_3_end, header, gi, &mut sink);
    // The reorder interleaves the windows, so a band that is only partly coded still
    // reaches its own end.
    let last = runs[..count].iter().find(|r| return nz <= r.end);
    return (
        nz,
        last.map_or(nz, |r| return r.top).max(nz).min(GRANULE_LINES),
    );
}

/// Where a short block's values go:
/// see [`decode_dequant_short`].
struct ShortSink<'a> {
    out: &'a mut [f32; GRANULE_LINES],
    pow: &'static [f64; LOW],
    small: &'static [f64; 32],
    runs: &'a [Run; Run::MOST],
    /// The run of the last line written,
    /// which only ever moves up,
    /// and its number.
    at: usize,
    run: Run,
}

impl ShortSink<'_> {
    /// Where line `i` goes,
    /// and its scale.
    #[inline]
    fn place(
        &mut self,
        i: usize,
    ) -> (usize, f64) {
        while i >= self.run.end {
            self.at += 1;
            let Some(&run) = self.runs.get(self.at) else {
                return (GRANULE_LINES, 0.0);
            };
            self.run = run;
        }
        let Run {
            step,
            less,
            scale,
            ..
        } = self.run;
        return ((i * step).wrapping_sub(less), scale);
    }

    #[inline]
    #[allow(clippy::cast_possible_truncation)] // the output precision, as in `dequant`
    fn set(
        &mut self,
        i: usize,
        x: f64,
    ) {
        let (to, scale) = self.place(i);
        if let Some(line) = self.out.get_mut(to) {
            *line = (x * scale) as f32;
        }
    }
}

impl LineSink for ShortSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        let x = f64::from(v.signum()) * powers::power(self.pow, v.unsigned_abs());
        self.set(i, x);
    }
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let (to, scale) = self.place(i);
        let [x, y] = pair_powers(self.small, e);
        if i + 2 > self.run.end {
            self.set(i, x);
            self.set(i + 1, y);
            return;
        }
        let next = to + self.run.step;
        if next < GRANULE_LINES && to < GRANULE_LINES {
            self.out[to] = (x * scale) as f32;
            self.out[next] = (y * scale) as f32;
        }
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.at = 0;
        self.run = self.runs[0];
        for index in i..i + 4 {
            self.set(index, 0.0);
        }
    }
    /// They are zero already.
    fn zero(
        &mut self,
        _: usize,
        _: usize,
    ) {
    }
}
