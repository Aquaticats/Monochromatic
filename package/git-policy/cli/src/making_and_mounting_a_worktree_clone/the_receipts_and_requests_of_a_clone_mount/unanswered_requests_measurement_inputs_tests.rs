//! What:
//! Check the three timing inputs of the measurement executable.
//! Why:
//! Measurements must choose all the delays explicitly.
//! A partial environment could otherwise turn on retries accidentally.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.equal(measuredGaps({}), undefined);
//! ```

use super::{
    FIRST_GAP,
    LONGEST_GAP,
    TheGaps,
    WAIT_DELAY,
    measurement_gaps,
};
use std::time::Duration;

/// Give the wait a shorter delay than the first command.
const WAIT: Duration = Duration::from_millis(1);
const FIRST: Duration = WAIT.saturating_mul(2);
const LONGEST: Duration = FIRST.saturating_mul(2);

fn inputs(name: &str) -> Option<String> {
    let value = match name {
        FIRST_GAP => FIRST,
        LONGEST_GAP => LONGEST,
        WAIT_DELAY => WAIT,
        _ => panic!("the measurement read an unrelated value"),
    };
    return Some(value.as_millis().to_string());
}

#[test]
fn only_a_full_measurement_sets_the_delays() {
    assert_eq!(
        measurement_gaps(inputs),
        Some(TheGaps {
            first: FIRST,
            longest: LONGEST,
            wait_delay: WAIT
        })
    );
    for missing in [FIRST_GAP, LONGEST_GAP, WAIT_DELAY] {
        for unusable in [
            None,
            Some(""),
            Some("zero"),
            Some("0"),
            Some("-1"),
            Some("1;unexpected"),
        ] {
            let gaps = measurement_gaps(|key| {
                return if key == missing {
                    unusable.map(str::to_owned)
                } else {
                    inputs(key)
                };
            });
            assert_eq!(gaps, None, "invalid {missing} must disable retries");
        }
    }
}

#[test]
fn a_cap_below_the_first_gap_disables_the_measurement() {
    let gaps = measurement_gaps(|name| {
        if name == LONGEST_GAP {
            return Some(WAIT.as_millis().to_string());
        }
        return inputs(name);
    });
    assert_eq!(gaps, None);
}
