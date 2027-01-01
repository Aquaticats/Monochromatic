//! What:
//!     The product of two rows of signed bytes:
//!     a plain version for every processor and an AVX2 version chosen at run time on x86-64.
//! Why:
//!     Cosine similarity needs the sum of the products of two rows' numbers,
//!     and that one loop is most of the search's work.
//!     A row is at most 1024 numbers wide in the first user,
//!     so the plain loop sums 16 products at a time into 32-bit lanes,
//!     which a compiler turns into the vector instructions of the build target,
//!     while the AVX2 copy gets that processor's wider instructions even in a build made for any x86-64 processor.

/// What:
///     The AVX2 types and functions of `std::arch::x86_64`.
///     `__m128i` and `__m256i` are registers of 16 and 32 bytes;
///     `_mm_loadu_si128` reads 16 bytes from an unaligned address;
///     `_mm256_cvtepi8_epi16` widens 16 signed bytes to 16 signed 16-bit numbers;
///     `_mm256_mullo_epi16` multiplies 16 pairs of 16-bit numbers;
///     `_mm256_madd_epi16` multiplies by ones and adds adjacent pairs into 32-bit lanes;
///     `_mm256_add_epi32` adds 32-bit lanes;
///     `_mm256_set1_epi16` fills every 16-bit lane with one number;
///     `_mm256_setzero_si256` makes a register of zero bytes;
///     `_mm256_storeu_si256` writes 32 bytes to an unaligned address.
/// Why:
///     The AVX2 copy calls these directly so a build for any x86-64 processor still uses 256-bit registers,
///     and every intrinsic stands in one import list that names the register types beside the calls.
///     The sibling families `core::arch::x86` and `core::arch::aarch64` are not imported because only x86-64 has this run-time AVX2 branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TS has no direct register intrinsics.
/// ```
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i,
    __m256i,
    _mm_loadu_si128,
    _mm256_add_epi32,
    _mm256_cvtepi8_epi16,
    _mm256_madd_epi16,
    _mm256_mullo_epi16,
    _mm256_set1_epi16,
    _mm256_setzero_si256,
    _mm256_storeu_si256,
};

/// What:
///     `fn(&[i8], &[i8]) -> i64` is the type of one product function:
///     it borrows two rows of signed bytes and returns their sum of products as a 64-bit signed integer.
///     `&[i8]` is a borrowed view of a list of signed bytes,
///     the sibling of an owned `Vec<i8>` and a fixed `[i8; N]`.
/// Why:
///     Search resolves the chosen version once and passes the function pointer to every worker,
///     so the processor check runs once per search and not once per candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DotFunction = (a: Int8Array, b: Int8Array) => bigint;
/// ```
pub(crate) type DotFunction = fn(&[i8], &[i8]) -> i64;

/// What:
///     `const DOT_BLOCK_LENGTH: usize = 1024` is how many numbers one block sums in 32-bit lanes.
///     `usize` is the unsigned integer type for list lengths (siblings:
///     `u32`,
///     `u64`).
/// Why:
///     1024 products of at most 16384 fit in 32-bit lanes with room to spare,
///     and 1024 is the first user's vector width,
///     so one block covers a whole vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOT_BLOCK_LENGTH = 1024;
/// ```
const DOT_BLOCK_LENGTH: usize = 1024;

/// What:
///     `fn dot_i8_plain(a: &[i8], b: &[i8]) -> i64` sums the products of two equal-length rows without intrinsics.
///     It walks each block of up to 1024 numbers in 16-number pieces,
///     widens each byte to a 16-bit signed integer,
///     multiplies the pair,
///     widens the product to a 32-bit lane and adds it to the block's 32-bit sum.
/// Why:
///     Every processor runs this version,
///     and the 16-number inner loop is the shape a compiler auto-vectorizes when it targets wider registers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dotPlain(a: Int8Array, b: Int8Array): bigint {
///   let total = 0n;
///   for (let block = 0; block < a.length; block += 1024) {
///     let sum = 0;
///     for (let i = block; i + 16 <= Math.min(block + 1024, a.length); i += 16) {
///       for (let j = 0; j < 16; j += 1) { sum += a[i + j] * b[i + j]; }
///     }
///     total += BigInt(sum);
///   }
///   return total;
/// }
/// ```
pub(crate) fn dot_i8_plain(
    a: &[i8],
    b: &[i8],
) -> i64 {
    // What:     `debug_assert_eq!` checks in test and debug builds that both rows have the same length.
    // Why:      The inner loop reads `b_block` at every index of `a_block`, so a mismatch would panic or silently stop at the shorter row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.assert(a.length === b.length);
    // ```
    debug_assert_eq!(
        a.len(),
        b.len(),
        "both rows of a product must have one width"
    );
    // What:     `let mut total: i64 = 0;` starts the 64-bit sum of all blocks; `mut` lets the loop add to it.
    // Why:      A wide vector's sum can exceed one 32-bit block's range, while one block's sum stays inside 32 bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let total = 0n;
    // ```
    let mut total: i64 = 0;
    // What:     `.chunks(DOT_BLOCK_LENGTH)` splits each row into borrowed blocks of at most 1024 numbers; `.zip(...)` walks both rows' blocks together.
    // Why:      Each block's 32-bit accumulator is bounded before its value joins the 64-bit total.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let start = 0; start < a.length; start += DOT_BLOCK_LENGTH)
    // ```
    for (a_block, b_block) in a.chunks(DOT_BLOCK_LENGTH).zip(b.chunks(DOT_BLOCK_LENGTH)) {
        // What:     `let mut sum: i32 = 0;` is this block's 32-bit accumulator.
        // Why:      The products of one block fit in `i32` and the loop can keep them in 32-bit lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sum = 0;
        // ```
        let mut sum: i32 = 0;
        // What:     `let (a_pieces, a_remainder) = a_block.as_chunks::<16>();` splits the block into 16-number arrays and leaves the remaining slice.
        //     `as_chunks::<16>()` returns a pair: the full `[i8; 16]` pieces and the zero-to-fifteen-number remainder.
        // Why:      Sixteen bytes is one 128-bit vector register, which lets the compiler vectorize this inner loop, and the remainder is kept for the tail loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [aPieces, aRemainder] = splitIntoChunksOf16(aBlock);
        // ```
        let (a_pieces, a_remainder) = a_block.as_chunks::<16>();
        // What:     Splits the second row into 16-number arrays and its remainder.
        // Why:      Its pieces pair one-to-one with the first row's pieces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [bPieces, bRemainder] = splitIntoChunksOf16(bBlock);
        // ```
        let (b_pieces, b_remainder) = b_block.as_chunks::<16>();
        // What:     `a_pieces.iter().zip(b_pieces.iter())` walks both rows' full 16-number pieces together.
        // Why:      Each pair of pieces contributes sixteen products into the block's 32-bit sum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let pieceIndex = 0; pieceIndex < aPieces.length; pieceIndex += 1) { /* both pieces */ }
        // ```
        for (a_piece, b_piece) in a_pieces.iter().zip(b_pieces.iter()) {
            // What:     `for index in 0..16` counts the 16 places of this piece.
            // Why:      Each piece is short and fixed, so the compiler unrolls it into vector lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < 16; index += 1)
            // ```
            for index in 0..16 {
                // What:     `i16::from(a_piece[index])` widens one signed byte to a signed 16-bit number;
                //     `i32::from(...)` widens the 16-bit product to a 32-bit lane; `+=` adds it to the block's sum.
                // Why:      A product of two bytes fits in 16 bits, and a whole block's sum fits in 32 bits.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sum += aPiece[index] * bPiece[index];
                // ```
                sum += i32::from(i16::from(a_piece[index]) * i16::from(b_piece[index]));
            }
        }
        // What:     `a_remainder.iter().zip(b_remainder.iter())` walks the zero to fifteen numbers left after the last full piece.
        // Why:      A width that is not a multiple of sixteen still gets every product counted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = 0; index < aRemainder.length; index += 1) sum += aRemainder[index] * bRemainder[index];
        // ```
        for (a_byte, b_byte) in a_remainder.iter().zip(b_remainder.iter()) {
            // What:     Adds this remainder product to the same 32-bit block sum.
            // Why:      Every number of the row participates in the cosine similarity.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sum += aByte * bByte;
            // ```
            sum += i32::from(i16::from(*a_byte) * i16::from(*b_byte));
        }
        // What:     `total += i64::from(sum);` widens this block's sum and adds it to the 64-bit total.
        // Why:      The total stays correct for vectors wider than the 32-bit range of one block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // total += BigInt(sum);
        // ```
        total += i64::from(sum);
    }
    // What:     Returns the 64-bit sum as the function's tail expression.
    // Why:      The caller scales it by the two vectors' inverse lengths for cosine similarity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return total;
    // ```
    return total;
}

/// What:
///     `unsafe fn dot_i8_avx2(a: &[i8], b: &[i8]) -> i64` is the AVX2 copy of `dot_i8_plain`.
///     It reads 32 bytes at a time:
///     two 16-byte loads per row,
///     widens each to 16-bit numbers,
///     multiplies the pairs,
///     adds adjacent products into 32-bit lanes with `_mm256_madd_epi16`,
///     and keeps eight 32-bit lanes of running sum in one register.
/// Why:
///     A build for any x86-64 processor compiles the plain loop for SSE2,
///     while this function is compiled with AVX2 enabled by its attribute and runs on processors that report AVX2.
///
/// # Safety
///
/// The caller must have confirmed at run time that the processor has AVX2,
/// as `selected_dot_function` and the tests do before calling this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dotAvx2(a: Int8Array, b: Int8Array): bigint { /* 32 bytes per step in AVX2 registers */ }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn dot_i8_avx2(
    a: &[i8],
    b: &[i8],
) -> i64 {
    // What:     The `unsafe { ... }` block is where Rust 2024 and later require every call to an unsafe intrinsic to stand.
    // Why:      The function's safety contract already says the caller checked AVX2, and every load reads inside a block of the two equal-length slices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No 1:1 equivalent: TS checks no memory access at compile time.
    // ```
    unsafe {
        // What:     `_mm256_set1_epi16(1)` fills a register with sixteen 16-bit ones; `_mm256_madd_epi16` multiplies by these ones to add adjacent products.
        // Why:      The multiply-add instruction always takes two 16-bit inputs, and a register of ones turns it into a pairwise sum of products.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ones = new Int16Array(16).fill(1);
        // ```
        let ones: __m256i = _mm256_set1_epi16(1);
        // What:     `let mut total: i64 = 0;` is the 64-bit sum of all 1024-number blocks.
        // Why:      Each block's 32-bit lanes cannot overflow, and the total still covers a wide vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let total = 0n;
        // ```
        let mut total: i64 = 0;
        // What:     Splits both rows into blocks of at most 1024 numbers and pairs them.
        // Why:      Each block's 32-bit lane sum is bounded before it joins the 64-bit total.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let start = 0; start < a.length; start += DOT_BLOCK_LENGTH)
        // ```
        for (a_block, b_block) in a.chunks(DOT_BLOCK_LENGTH).zip(b.chunks(DOT_BLOCK_LENGTH)) {
            // What:     `_mm256_setzero_si256()` makes a 32-byte register holding eight 32-bit zero lanes.
            // Why:      One block's 32-bit sums accumulate here before being widened to `i64`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const acc = new Int32Array(8); // all zero
            // ```
            let mut acc: __m256i = _mm256_setzero_si256();
            // What:     `let whole_groups_end: usize = a_block.len() / 32 * 32;` is the index after the last 32-byte group.
            // Why:      Each AVX2 step reads 16 bytes at two offsets, so it needs 32 bytes available.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wholeGroupsEnd = Math.floor(aBlock.length / 32) * 32;
            // ```
            let whole_groups_end: usize = a_block.len() / 32 * 32;
            // What:     `let mut offset: usize = 0;` walks the block 32 bytes at a time.
            // Why:      The loop condition stops at the last full group and the remainder is handled below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let offset = 0;
            // ```
            let mut offset: usize = 0;
            // What:     `while offset < whole_groups_end` repeats one 32-byte step until the last whole group is read.
            // Why:      Each trip reads 32 numbers and adds their products into the running 32-bit lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (offset < wholeGroupsEnd) { /* one 32-byte group */ }
            // ```
            while offset < whole_groups_end {
                // What:     `_mm_loadu_si128(a_block.as_ptr().add(offset).cast::<__m128i>())` loads 16 signed bytes from `a_block` at `offset` into a 128-bit register.
                //     `as_ptr()` gets a pointer to the block's bytes, `.add(offset)` advances it by that many bytes, and `.cast::<__m128i>()` changes the pointer type the intrinsic expects.
                // Why:      The first half of the 32-byte group needs its own 128-bit load before widening to 256 bits.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aLow = load16(aBlock, offset);
                // ```
                let a_low: __m128i =
                    _mm_loadu_si128(a_block.as_ptr().add(offset).cast::<__m128i>());
                // What:     Loads the matching 16 bytes of `b_block`; each line repeats the previous line's memory step for the other row.
                // Why:      A product needs one byte from each row at the same place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bLow = load16(bBlock, offset);
                // ```
                let b_low: __m128i =
                    _mm_loadu_si128(b_block.as_ptr().add(offset).cast::<__m128i>());
                // What:     Loads the upper 16 bytes of `a_block` at `offset + 16`.
                // Why:      The 32-byte group is handled as two 16-byte halves because `_mm256_cvtepi8_epi16` widens 16 bytes at a time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aHigh = load16(aBlock, offset + 16);
                // ```
                let a_high: __m128i =
                    _mm_loadu_si128(a_block.as_ptr().add(offset + 16).cast::<__m128i>());
                // What:     Loads the upper 16 bytes of `b_block` at `offset + 16`.
                // Why:      The upper half of the product needs the same place in the other row.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bHigh = load16(bBlock, offset + 16);
                // ```
                let b_high: __m128i =
                    _mm_loadu_si128(b_block.as_ptr().add(offset + 16).cast::<__m128i>());
                // What:     `_mm256_cvtepi8_epi16(a_low)` widens 16 signed bytes to sixteen signed 16-bit numbers in a 256-bit register.
                // Why:      Multiplying two bytes could produce a 16-bit product that the 16-bit multiply instruction needs widened first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aLow16 = widenInt8ToInt16(aLow);
                // ```
                let a_low16: __m256i = _mm256_cvtepi8_epi16(a_low);
                // What:     Widens `b_low` the same way.
                // Why:      The multiply instruction takes two widened registers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bLow16 = widenInt8ToInt16(bLow);
                // ```
                let b_low16: __m256i = _mm256_cvtepi8_epi16(b_low);
                // What:     Widens the high 16 bytes of `a_block`.
                // Why:      The upper half follows the same product step as the lower half.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aHigh16 = widenInt8ToInt16(aHigh);
                // ```
                let a_high16: __m256i = _mm256_cvtepi8_epi16(a_high);
                // What:     Widens the high 16 bytes of `b_block`.
                // Why:      Both halves must be widened before multiplying.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bHigh16 = widenInt8ToInt16(bHigh);
                // ```
                let b_high16: __m256i = _mm256_cvtepi8_epi16(b_high);
                // What:     `_mm256_mullo_epi16(a_low16, b_low16)` multiplies sixteen signed 16-bit pairs into sixteen signed 16-bit products.
                // Why:      One product of two bytes fits in 16 bits, and the next instruction adds adjacent products into 32-bit lanes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const lowProducts = multiplyInt16(aLow16, bLow16);
                // ```
                let low_products: __m256i = _mm256_mullo_epi16(a_low16, b_low16);
                // What:     Multiplies the high halves into sixteen 16-bit products.
                // Why:      The upper half contributes its own products to the lanes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const highProducts = multiplyInt16(aHigh16, bHigh16);
                // ```
                let high_products: __m256i = _mm256_mullo_epi16(a_high16, b_high16);
                // What:     `_mm256_madd_epi16(low_products, ones)` adds each adjacent pair of 16-bit products into one of eight 32-bit lanes.
                // Why:      The sum of two byte products fits in 32 bits and the AVX2 lane arithmetic adds eight at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const lowLanes = addAdjacentPairs(lowProducts, ones);
                // ```
                let low_lanes: __m256i = _mm256_madd_epi16(low_products, ones);
                // What:     Adds the high halves' adjacent pairs into another eight 32-bit lanes.
                // Why:      Both halves' products join the same block accumulator.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const highLanes = addAdjacentPairs(highProducts, ones);
                // ```
                let high_lanes: __m256i = _mm256_madd_epi16(high_products, ones);
                // What:     `_mm256_add_epi32(acc, low_lanes)` adds eight 32-bit lane sums into the accumulator.
                // Why:      The block accumulates all its products before being reduced to one number.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let lane = 0; lane < 8; lane += 1) acc[lane] += lowLanes[lane];
                // ```
                acc = _mm256_add_epi32(acc, low_lanes);
                // What:     Adds the high halves' eight lanes to the accumulator.
                // Why:      Every product of this 32-byte group is now in `acc`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let lane = 0; lane < 8; lane += 1) acc[lane] += highLanes[lane];
                // ```
                acc = _mm256_add_epi32(acc, high_lanes);
                // What:     `offset += 32;` advances to the next 32-byte group.
                // Why:      Each group read is 32 bytes long.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // offset += 32;
                // ```
                offset += 32;
            }
            // What:     `let mut lanes: [i32; 8] = [0; 8];` is eight zeroed 32-bit numbers ready to receive the accumulator's lanes.
            // Why:      The hardware register is not readable as a Rust array, so the lanes are stored to memory once per block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lanes = new Int32Array(8);
            // ```
            let mut lanes: [i32; 8] = [0; 8];
            // What:     `_mm256_storeu_si256(lanes.as_mut_ptr().cast::<__m256i>(), acc)` writes the accumulator's 32 bytes into `lanes`.
            //     `as_mut_ptr()` gets a writable pointer to the array and `.cast::<__m256i>()` changes its pointer type.
            // Why:      The eight 32-bit sums become ordinary Rust numbers that can be added into the block sum.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store32(lanes, acc);
            // ```
            _mm256_storeu_si256(lanes.as_mut_ptr().cast::<__m256i>(), acc);
            // What:     `let mut sum: i32 = 0;` is the block's total over all eight lanes and the scalar remainder.
            // Why:      A block's products all fit in one 32-bit number after the lanes are added.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let sum = 0;
            // ```
            let mut sum: i32 = 0;
            // What:     `for lane in lanes` walks the eight copied 32-bit lane sums.
            // Why:      The lane sums must be added into one block total before the remainder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const lane of lanes) sum += lane;
            // ```
            for lane in lanes {
                // What:     Adds one lane's 32-bit sum to the block sum.
                // Why:      This collects the eight independent lane sums.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sum += lane;
                // ```
                sum += lane;
            }
            // What:     `for index in whole_groups_end..a_block.len()` walks the zero to thirty-one numbers left after the last 32-byte group.
            // Why:      A width that is not a multiple of 32 still gets every product counted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = wholeGroupsEnd; index < aBlock.length; index += 1)
            // ```
            for index in whole_groups_end..a_block.len() {
                // What:     Adds one scalar product, widened the same way as in the plain version, to the block sum.
                // Why:      The tail is short and does not need vector loads.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sum += aBlock[index] * bBlock[index];
                // ```
                sum += i32::from(i16::from(a_block[index]) * i16::from(b_block[index]));
            }
            // What:     Adds the finished block's 32-bit sum to the 64-bit total.
            // Why:      The total covers every block of a wide vector without overflowing one block's lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // total += BigInt(sum);
            // ```
            total += i64::from(sum);
        }
        // What:     Returns the 64-bit total as the function's tail expression.
        // Why:      The caller uses it for cosine similarity exactly as it uses the plain function's answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return total;
        // ```
        return total;
    }
}

/// What:
///     `fn dot_i8_avx2_safe(a: &[i8], b: &[i8]) -> i64` is a safe wrapper around `dot_i8_avx2`.
/// Why:
///     A function pointer type is a safe function,
///     and the wrapper is the safe entry the dispatcher stores after it checked the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dotAvx2Safe(a: Int8Array, b: Int8Array): bigint { return dotAvx2(a, b); }
/// ```
#[cfg(target_arch = "x86_64")]
pub(crate) fn dot_i8_avx2_safe(
    a: &[i8],
    b: &[i8],
) -> i64 {
    // What:     `unsafe { return dot_i8_avx2(a, b); }` calls the AVX2 function inside the block Rust 2024 requires for a `#[target_feature]` call.
    // Why:      This wrapper is only stored in a function pointer after `is_x86_feature_detected!("avx2")` answered true,
    //           which is the safety contract of `dot_i8_avx2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return dotAvx2(a, b);
    // ```
    unsafe {
        // What:     Calls the AVX2 body and returns its sum.
        // Why:      The safe wrapper keeps the unsafe call inside this one checked place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return dotAvx2(a, b);
        // ```
        return dot_i8_avx2(a, b);
    }
}

/// What:
///     `fn selected_dot_function() -> DotFunction` chooses the product function for this processor once per search.
///     On x86-64 it asks `is_x86_feature_detected!("avx2")`;
///     when true it returns `dot_i8_avx2_safe`,
///     otherwise `dot_i8_plain`.
///     On every other processor it returns `dot_i8_plain`.
/// Why:
///     A build for any x86-64 processor still gets AVX2 speed on a processor that has it,
///     while a processor without AVX2 and every other architecture keeps the plain function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedDotFunction(): DotFunction {
///   return hasAvx2() ? dotAvx2Safe : dotPlain;
/// }
/// ```
pub(crate) fn selected_dot_function() -> DotFunction {
    // What:     `#[cfg(target_arch = "x86_64")]` compiles the next block only when building for x86-64.
    // Why:      `is_x86_feature_detected!` and the AVX2 function exist only on that architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.arch === 'x64') { /* check AVX2 */ }
    // ```
    #[cfg(target_arch = "x86_64")]
    {
        // What:     `if is_x86_feature_detected!("avx2")` asks the standard library's cached processor check whether AVX2 is usable.
        // Why:      The AVX2 function may only run on a processor that reported AVX2.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hasAvx2()) return dotAvx2Safe;
        // ```
        if is_x86_feature_detected!("avx2") {
            // What:     Returns the safe wrapper around the AVX2 function as a function pointer.
            // Why:      Search uses it for every candidate on a processor with AVX2.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return dotAvx2Safe;
            // ```
            return dot_i8_avx2_safe;
        }
    }
    // What:     Returns the plain function when AVX2 was not reported or this is another architecture.
    // Why:      The plain function runs on every processor and is the fallback the brief asks to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return dotPlain;
    // ```
    return dot_i8_plain;
}
