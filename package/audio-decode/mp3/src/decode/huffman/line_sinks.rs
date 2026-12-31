use std::sync::OnceLock;

use crate::frame::GRANULE_LINES;
use crate::powers::{
    self,
    LOW,
};

/// Where decoded values go:
/// coefficients ([`IntSink`]) or dequantized lines
/// ([`DeqSink`]).
/// Monomorphised,
/// so the integer path is the code it was.
pub(super) trait LineSink {
    fn put(
        &mut self,
        i: usize,
        v: i32,
    );
    /// [`put`](Self::put) for lines `i` and `i + 1` from a plain pair entry `e`.
    #[inline]
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let entry = i32::from(e);
        self.put(i, (entry << 22) >> 27);
        self.put(i + 1, (entry << 17) >> 27);
    }
    /// The same for the four lines,
    /// each -1,
    /// 0 or +1,
    /// of a quad entry.
    #[inline]
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let entry = i32::from(e);
        self.put(i, (entry << 26) >> 30);
        self.put(i + 1, (entry << 24) >> 30);
        self.put(i + 2, (entry << 22) >> 30);
        self.put(i + 3, (entry << 20) >> 30);
    }
    /// Zero `i..i + 4` again (the dropped straddling quad).
    fn clear4(
        &mut self,
        i: usize,
    );
    /// Write zeros to `from..to` (a region coded with the empty book).
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    );
}

pub(super) struct IntSink<'a>(pub(super) &'a mut [i32; GRANULE_LINES]);

impl LineSink for IntSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        self.0[i] = v;
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.0[i..i + 4].fill(0);
    }
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        self.0[from..to].fill(0);
    }
}

/// The four values of a quad entry,
/// by its bits above the length.
static UNITS: [[f32; 4]; 256] = {
    let of = [0.0, 1.0, 0.0, -1.0];
    let mut t = [[0.0; 4]; 256];
    let mut e = 0;
    while e < 256 {
        t[e] = [of[e & 3], of[e >> 2 & 3], of[e >> 4 & 3], of[e >> 6]];
        e += 1;
    }
    t
};

/// `sign(v) * |v|^(4/3)` for the 5-bit two's-complement values of a pair entry.
pub(super) fn small_powers() -> &'static [f64; 32] {
    static T: OnceLock<[f64; 32]> = OnceLock::new();
    return T.get_or_init(|| {
        let pow = powers::low();
        return std::array::from_fn(|v| {
            if v < 16 {
                return pow[v];
            } else {
                return -pow[32 - v];
            }
        });
    });
}

/// [`small_powers`] of both values of plain pair entry `e`.
#[inline]
pub(super) fn pair_powers(
    small: &[f64; 32],
    e: u16,
) -> [f64; 2] {
    let at = |shift: u32| return small[usize::from(e >> shift) & 31];
    return [at(5), at(10)];
}

pub(super) struct DeqSink<'a> {
    pub(super) out: &'a mut [f32; GRANULE_LINES],
    pub(super) pow: &'static [f64; LOW],
    pub(super) small: &'static [f64; 32],
    pub(super) scales: [f64; 22],
    pub(super) off: &'static [u16; 23],
    /// The scalefactor band of the last line written,
    /// and its end.
    /// Lines arrive
    /// in increasing order,
    /// so the band only ever moves up.
    pub(super) band: usize,
    pub(super) band_end: usize,
}

impl DeqSink<'_> {
    /// The scale of line `i`'s band.
    #[inline]
    fn scale(
        &mut self,
        i: usize,
    ) -> f64 {
        while i >= self.band_end && self.band < 21 {
            self.band += 1;
            self.band_end = self.off[self.band + 1] as usize;
        }
        return self.scales[self.band];
    }
}

impl LineSink for DeqSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        let scale = self.scale(i);
        self.out[i] = crate::decode::requantize::dequant(v, self.pow, scale);
    }
    #[inline]
    #[allow(clippy::cast_possible_truncation)] // the output precision, as in `dequant`
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let scale = self.scale(i);
        if i + 2 > self.band_end {
            let entry = i32::from(e);
            self.put(i, (entry << 22) >> 27);
            self.put(i + 1, (entry << 17) >> 27);
            return;
        }
        let [x, y] = pair_powers(self.small, e);
        if let Some(o) = self.out.get_mut(i..i + 2) {
            o[0] = (x * scale) as f32;
            o[1] = (y * scale) as f32;
        }
    }
    /// `|v|^(4/3)` is `|v|` for -1,
    /// 0 and +1,
    /// and `v * scale` rounds as `scale` does.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let scale = self.scale(i);
        if i + 4 > self.band_end {
            let entry = i32::from(e);
            for (k, v) in [entry << 26, entry << 24, entry << 22, entry << 20]
                .into_iter()
                .enumerate()
            {
                self.put(i + k, v >> 30);
            }
            return;
        }
        if let Some(o) = self
            .out
            .get_mut(i..)
            .and_then(|o| return o.first_chunk_mut::<4>())
        {
            *o = UNITS[usize::from(e >> 4) & 0xFF].map(|v| return v * scale as f32);
        }
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.out[i..i + 4].fill(0.0);
    }
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        self.out[from..to].fill(0.0);
    }
}
