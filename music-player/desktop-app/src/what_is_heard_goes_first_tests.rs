//! Tests of the sign.

use super::HeardFirst;
use std::sync::Arc;

#[test]
fn the_sign_stays_up_until_the_last_guard_is_dropped() {
    let sign: Arc<HeardFirst> = Arc::default();
    let opening = sign.raise();
    let filling = sign.raise();
    drop(opening);
    assert!(sign.is_raised());
    drop(filling);
    assert!(!sign.is_raised());
    assert_eq!(sign.times_raised(), 2);
}
