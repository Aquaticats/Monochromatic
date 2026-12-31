//! Layer I's twelve-block synthesis through the four-lane cosine transform.

use crate::decode::synth_window::SYNTH_D;
use crate::frame::SUBBANDS;

use super::dct32;
/// Keep the sixteen synthesis taps in the original order.
/// Each vector
/// holds four consecutive output samples,
/// so no lane depends on its neighbor.
/// The subband history and window tables are both aligned to 32-sample rows.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[inline]
fn layer1_window<F: crate::lanes::Four>(
    fifo: &[f32; 1024],
    head: usize,
    output: &mut [f32; 32],
) {
    let rows = fifo.as_chunks::<32>().0;
    let windows = SYNTH_D.as_chunks::<32>().0;
    let mut sums = [F::all(0.0); 8];
    for tap in 0..8 {
        let at = (head / 32 + tap * 4) & 31;
        let a = rows[at].as_chunks::<4>().0;
        let b = rows[(at + 3) & 31].as_chunks::<4>().0;
        let first = windows[2 * tap].as_chunks::<4>().0;
        let second = windows[2 * tap + 1].as_chunks::<4>().0;
        for lane in 0..8 {
            let x = F::load(&a[lane]).mul(F::load(&first[lane]));
            let y = F::load(&b[lane]).mul(F::load(&second[lane]));
            sums[lane] = sums[lane].add(x).add(y);
        }
    }
    for (samples, value) in output.as_chunks_mut::<4>().0.iter_mut().zip(sums) {
        value.store(samples);
    }
}

/// Layer I has twelve time slots.
/// Retain the FIFO head between frames so
/// the decoder does not rotate 1024 samples for each channel of every packet.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn layer1_blocks(
    blocks: &[[f32; SUBBANDS]; 12],
    fifo: &mut [f32; 1024],
    head: &mut usize,
    pcm: &mut [f32],
    stride: usize,
) {
    #[cfg(target_arch = "x86_64")]
    type Simd = std::arch::x86_64::__m128;
    #[cfg(target_arch = "aarch64")]
    type Simd = std::arch::aarch64::float32x4_t;
    let mut rows = [[0.0; 32]; 4];
    let mut output = [0.0; 32];
    for (group, values) in blocks.as_chunks::<4>().0.iter().enumerate() {
        dct32::layer1::<Simd>(values, &mut rows);
        for (phase, row) in rows.iter().enumerate() {
            *head = (*head + 1024 - 64) & 1023;
            let slot: &mut [f32; 64] = fifo[*head..].first_chunk_mut().expect("aligned FIFO slot");
            // Expand straight into the FIFO in three contiguous runs. The
            // center is identically positive zero. The reversed run includes
            // minus row[0], the first entry of the following forward run.
            slot[..16].copy_from_slice(&row[16..]);
            slot[16] = 0.0;
            for (to, &value) in slot[17..49].iter_mut().zip(row.iter().rev()) {
                *to = -value;
            }
            for (to, &value) in slot[48..].iter_mut().zip(&row[..16]) {
                *to = -value;
            }
            layer1_window::<Simd>(fifo, *head, &mut output);
            let at = (group * 4 + phase) * SUBBANDS;
            if stride == 1 {
                pcm[at..at + SUBBANDS].copy_from_slice(&output);
            } else {
                for (i, sample) in output.iter().enumerate() {
                    pcm[(at + i) * stride] = *sample;
                }
            }
        }
    }
}

/// Tests of Layer I's factored output against the direct filter bank.
#[cfg(test)]
#[path = "layer_one_tests.rs"]
mod tests;
