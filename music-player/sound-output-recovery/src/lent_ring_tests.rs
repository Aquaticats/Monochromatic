//! Tests of lending the read end and getting it back with what was not played.

use super::{
    LentRing,
    RingHome,
};
use ringbuf::HeapRb;
use ringbuf::traits::{
    Consumer,
    Producer,
    Split,
};
use std::sync::{
    Arc,
    Mutex,
};

#[test]
fn closing_an_output_sends_home_what_was_not_played() {
    let (mut producer, consumer) = HeapRb::<f32>::new(4).split();
    let home: RingHome = Arc::new(Mutex::new(Some(consumer)));
    assert_eq!(producer.push_slice(&[1.0, 2.0, 3.0]), 3);
    let mut lent = LentRing::borrow(&home).expect("the read end is home");
    assert!(LentRing::borrow(&home).is_none(), "one output at a time");
    assert_eq!(
        lent.consumer
            .as_mut()
            .and_then(|ring| return ring.try_pop()),
        Some(1.0)
    );
    drop(lent);
    let mut again = LentRing::borrow(&home).expect("the read end came home");
    assert_eq!(
        again
            .consumer
            .as_mut()
            .and_then(|ring| return ring.try_pop()),
        Some(2.0)
    );
}
