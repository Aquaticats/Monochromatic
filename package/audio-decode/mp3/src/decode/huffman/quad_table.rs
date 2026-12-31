use super::canonical_codebook::HuffBook;
#[cfg(any(test, fuzzing))]
use crate::bitio::BitReader;

/// A `count1` quad table:
/// a 16-entry book whose index is the 4 value bits.
pub struct QuadTable {
    pub book: HuffBook,
}

impl QuadTable {
    /// Decode one (v,
    /// w,
    /// x,
    /// y) quad:
    /// index bits give magnitudes (0/1),
    /// each
    /// non-zero followed by a sign bit.
    /// The reference for the count1 LUT.
    #[cfg(any(test, fuzzing))]
    pub(super) fn read(
        &self,
        r: &mut BitReader,
    ) -> (i32, i32, i32, i32) {
        let idx = self.book.decode_index(r).unwrap_or(0);
        let mut q = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        for v in &mut q {
            if *v != 0 && r.read(1) == 1 {
                *v = -*v;
            }
        }
        return q.into();
    }
}
