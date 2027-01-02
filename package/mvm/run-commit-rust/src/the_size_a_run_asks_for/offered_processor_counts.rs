//! What:
//!     The processor counts a provider offers,
//!     a wanted count mapped onto them,
//!     and whether a neighbour was already tried at no better cost.
//! Why:
//!     A choice may only ask for a size the provider sells,
//!     and a neighbour that already ran dearer
//!     must not be tried again while those records stand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! offeredVcpusOf(providerSizes); offeredTarget({ offered, wanted }); neighbourWasNoBetter({ chosen, neighbour });
//! ```

/// Import the smallest chosen count,
/// the near-equal share and one observation.
/// What:
///     `MINIMUM_CHOSEN_VCPUS` is the fewest processors a choice asks for,
///     `NEARLY_EQUAL_COST_SHARE` is how close two costs count as equal,
///     and `SizeObservation` holds one size's medians.
/// Why:
///     Offered counts below the minimum are dropped,
///     and the neighbour check compares costs against the chosen observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MINIMUM_CHOSEN_VCPUS, NEARLY_EQUAL_COST_SHARE, type SizeObservation } from './medians-and-observations.ts';
/// ```
use crate::the_size_a_run_asks_for::medians_and_observations::{
    MINIMUM_CHOSEN_VCPUS,
    NEARLY_EQUAL_COST_SHARE,
    SizeObservation,
};
/// Import the offered sizes and the observation compared against.
/// What:
///     `ProviderSize` is one offered size,
///     and `SizeObservation` one size's medians.
///     Their sibling is the chosen size,
///     which the next file answers.
/// Why:
///     The catalogue and the records meet only here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProviderSize } from './run-size-choice-types.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::ProviderSize;

/// What:
///     List the distinct processor counts a provider offers,
///     ascending and at or above the chosen minimum.
/// Why:
///     Neighbour steps land on counts the provider actually sells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// offeredVcpusOf(providerSizes);
/// ```
pub(crate) fn offered_vcpus_of(provider_sizes: &[ProviderSize]) -> Vec<f64> {
    // Distinct offered counts, whole numbers at or above the chosen minimum.
    let mut offered: Vec<f64> = Vec::new();
    for size in provider_sizes {
        let count = size.vcpus;
        if count.is_finite()
            && count.fract() == 0.0
            && count >= MINIMUM_CHOSEN_VCPUS
            && !offered.contains(&count)
        {
            offered.push(count);
        }
    }
    // Ascending, as the mapping below reads them.
    offered
        .sort_by(|left, right| return left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    return offered;
}

/// What:
///     Map a wanted processor count onto the provider's offered counts:
///     the largest offered count no bigger than wanted,
///     else the smallest offered count,
///     or wanted itself when no list was supplied.
/// Why:
///     Half of a recorded count is rarely a size anyone sells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// offeredTarget({ offered, wanted });
/// ```
pub(crate) fn offered_target(
    offered: &[f64],
    wanted: f64,
) -> f64 {
    // No list supplied: the wanted count stands as it is.
    if offered.is_empty() {
        return wanted;
    }
    // Offered counts at or below the wanted one, in ascending order.
    let below: Vec<f64> = offered
        .iter()
        .copied()
        .filter(|count| return *count <= wanted)
        .collect();
    if !below.is_empty() {
        return *below.last().expect("a non-empty list has a last count");
    }
    return offered[0];
}

/// What:
///     Whether a neighbour was already tried and did no better
///     than the cheapest size.
/// Why:
///     Such a neighbour must not be tried again
///     while those records stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// neighbourWasNoBetter({ chosen, neighbour });
/// ```
pub(crate) fn neighbour_was_no_better(
    chosen: &SizeObservation,
    neighbour: Option<&SizeObservation>,
) -> bool {
    // A neighbour never tried cannot have done worse.
    let Some(tried) = neighbour else {
        return false;
    };
    // Dearer at the neighbour count: stay.
    if tried.median_cost > chosen.median_cost {
        return true;
    }
    // Nearly equal in cost and no faster: stay as well.
    return tried.median_cost <= chosen.median_cost * (1.0 + NEARLY_EQUAL_COST_SHARE)
        && tried.median_duration_seconds >= chosen.median_duration_seconds;
}
