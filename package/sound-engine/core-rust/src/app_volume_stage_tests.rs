//! Tests of the app-volume output stage.

/// Imports the stage under test.
use crate::AppVolumeStage;
/// Imports the ring producer that feeds the callback test.
use crate::RingProducer;
/// Imports the ring consumer trait.
use ringbuf::traits::Consumer;

/// A typical test sample rate.
const RATE: u32 = 48_000;

/// Full volume leaves every sample bit for bit unchanged.
#[test]
fn one_leaves_every_bit() {
    let mut samples = vec![0.0_f32, -0.0, 0.25, -0.75, 1.0, -1.0, 0.123_456_79];
    let before: Vec<u32> = samples
        .iter()
        .map(|sample| return sample.to_bits())
        .collect();
    let mut stage = AppVolumeStage::new(RATE, 1.0);
    stage.apply(&mut samples, 1, 1.0);
    let after: Vec<u32> = samples
        .iter()
        .map(|sample| return sample.to_bits())
        .collect();
    assert_eq!(after, before);
}

/// Zero volume writes only positive zeros.
#[test]
fn zero_is_only_zeros() {
    let mut samples = vec![0.5_f32; 64];
    let mut stage = AppVolumeStage::new(RATE, 0.0);
    stage.apply(&mut samples, 1, 0.0);
    for sample in samples {
        assert_eq!(sample.to_bits(), 0.0_f32.to_bits());
    }
}

/// The way from full to zero ends at exactly zero after a hundredth of a second,
/// even when it is spread over many small blocks.
#[test]
fn a_hundredth_of_a_second_reaches_zero_across_many_blocks() {
    let mut stage = AppVolumeStage::new(RATE, 1.0);
    let frames = (RATE / 100) as usize;
    let mut left = frames;
    while left > 0 {
        let count = left.min(7);
        let mut block = vec![1.0_f32; count];
        stage.apply(&mut block, 1, 0.0);
        left -= count;
        assert!(
            block.iter().all(|sample| return *sample >= 0.0),
            "the gain stays between its ends"
        );
    }
    let mut probe = [1.0_f32];
    stage.apply(&mut probe, 1, 0.0);
    assert_eq!(probe[0].to_bits(), 0.0_f32.to_bits());
}

/// No step between two frames is larger than the bound.
#[test]
fn no_frame_step_is_larger_than_the_bound() {
    let step = 100.0_f32 / RATE as f32;
    let mut stage = AppVolumeStage::new(RATE, 1.0);
    let mut block = vec![1.0_f32; 200];
    stage.apply(&mut block, 1, 0.0);
    let mut previous = 1.0_f32;
    for sample in block {
        assert!(
            (previous - sample).abs() <= step + 1e-6,
            "step {} exceeds {step}",
            (previous - sample).abs()
        );
        previous = sample;
    }
}

/// A stage made at zero lets nothing through.
#[test]
fn a_stage_made_at_zero_lets_nothing_through() {
    let mut stage = AppVolumeStage::new(RATE, 0.0);
    let mut block = vec![0.75_f32; 100];
    stage.apply(&mut block, 2, 0.0);
    assert!(block.iter().all(|sample| return *sample == 0.0));
}

/// A full ring of a loud tone,
/// with the target at zero,
/// is only zeros in the block after the next.
#[test]
fn a_full_ring_goes_silent_in_the_block_after_the_next() {
    let mut producer = RingProducer::new();
    let home = producer.new_ring(RATE as usize);
    let mut consumer = home
        .lock()
        .expect("the ring home lock is not poisoned")
        .take()
        .expect("the read end is in its home");
    let pushed = producer.push_chunk(vec![0.8_f32; RATE as usize]);
    assert_eq!(pushed.pushed_samples, RATE as usize);
    let mut stage = AppVolumeStage::new(RATE, 1.0);
    let block_frames = 1_024_usize;
    let mut first = vec![0.0_f32; block_frames];
    let popped = consumer.pop_slice(&mut first);
    assert_eq!(popped, block_frames);
    stage.apply(&mut first, 1, 0.0);
    let mut second = vec![1.0_f32; block_frames];
    let popped_again = consumer.pop_slice(&mut second);
    assert_eq!(popped_again, block_frames);
    stage.apply(&mut second, 1, 0.0);
    assert!(
        second
            .iter()
            .all(|sample| return sample.to_bits() == 0.0_f32.to_bits()),
        "the block after next must be only zeros once the stage is after the ring"
    );
}
