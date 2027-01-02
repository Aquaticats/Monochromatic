//! What:
//!     Medians of one size's records and the cheapest observation.
//! Why:
//!     Records of one size speak through their medians,
//!     and nearly equal costs prefer the faster size,
//!     so noise never moves the choice on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! medianOf(values); observationsOf(records); cheapestObservation(observations);
//! ```

/// Import the record shape the observations group.
/// What:
///     `RecordForSizeChoice` holds the fields the choice reads.
///     Its sibling is the chosen size,
///     which the observations lead to.
/// Why:
///     Medians are taken over the same cut record everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunRecord } from './run-record-store.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::RecordForSizeChoice;

/// What:
///     Smallest number of virtual CPUs a chosen size may have.
/// Why:
///     A machine with one processor cannot show
///     whether another would cost less.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_CHOSEN_VCPUS = 2;
/// ```
pub(crate) const MINIMUM_CHOSEN_VCPUS: f64 = 2.0;

/// What:
///     Share of the cheapest cost within which dearer costs count
///     as nearly equal.
/// Why:
///     The faster size is taken over a slower one
///     that saves only noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEARLY_EQUAL_COST_SHARE = 0.05;
/// ```
pub(crate) const NEARLY_EQUAL_COST_SHARE: f64 = 0.05;

/// What:
///     Bytes in one gibibyte for converting measured memory peaks.
/// Why:
///     Records state peaks in bytes and sizes in gibibytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTES_PER_GIBIBYTE = 1_073_741_824;
/// ```
pub(crate) const BYTES_PER_GIBIBYTE: f64 = 1_073_741_824.0;

/// What:
///     One observation of a job at one processor count,
///     with medians of its records.
/// Why:
///     The choice moves between observations,
///     never between single runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizeObservation = { vcpus: number; medianCost: number; medianDurationSeconds: number; medianHighestProcessors: number; medianAverageProcessors: number; records: RunRecord[] };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SizeObservation {
    /// Processor count the records ran at.
    pub vcpus: f64,
    /// Median cost of one run at this count.
    pub median_cost: f64,
    /// Median whole-run time at this count,
    /// setup included.
    pub median_duration_seconds: f64,
    /// Median of each run's highest processor use at this count.
    pub median_highest_processors: f64,
    /// Median of each run's average processor use at this count.
    pub median_average_processors: f64,
    /// Positions of this observation's records in the list they came from.
    pub record_indices: Vec<usize>,
}

/// What:
///     Answer the middle value of a non-empty list,
///     averaging the two middles of an even count.
/// Why:
///     One size's runs speak through their middle run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// medianOf(values);
/// ```
pub(crate) fn median_of(values: &[f64]) -> f64 {
    // An empty list answers zero, as today's median does.
    if values.is_empty() {
        return 0.0;
    }
    // Values in ascending order.
    let mut sorted: Vec<f64> = values.to_vec();
    sorted
        .sort_by(|left, right| return left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    // Index of the upper middle value.
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        return sorted[middle];
    }
    // The two middle values of an even count, averaged.
    return (sorted[middle - 1] + sorted[middle]) / 2.0;
}

/// What:
///     Group usable records of one currency by processor count
///     and take each size's medians.
/// Why:
///     The choice compares sizes,
///     and each size's evidence is its middle run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observationsOf(records);
/// ```
pub(crate) fn observations_of(records: &[&RecordForSizeChoice]) -> Vec<SizeObservation> {
    // Records grouped by their recorded processor count, in first-seen order.
    let mut grouped: Vec<(f64, Vec<usize>)> = Vec::new();
    for (index, record) in records.iter().enumerate() {
        // Processor count this record ran at, when its size states one.
        let Some(vcpus) = record.size.as_ref().and_then(|size| return size.vcpus) else {
            continue;
        };
        match grouped.iter_mut().find(|(seen, _)| return *seen == vcpus) {
            Some((_, list)) => list.push(index),
            None => grouped.push((vcpus, vec![index])),
        }
    }
    // Processor counts observed, ascending.
    grouped.sort_by(|left, right| {
        return left
            .0
            .partial_cmp(&right.0)
            .unwrap_or(std::cmp::Ordering::Equal);
    });
    // One observation per count, medians over its records.
    return grouped
        .iter()
        .map(|(vcpus, list)| {
            // The records of this count.
            let members: Vec<&RecordForSizeChoice> =
                list.iter().map(|index| return records[*index]).collect();
            return SizeObservation {
                vcpus: *vcpus,
                median_cost: median_of(
                    members
                        .iter()
                        .map(|record| {
                            return record
                                .cost
                                .as_ref()
                                .and_then(|cost| return cost.amount)
                                .unwrap_or(0.0);
                        })
                        .collect::<Vec<f64>>()
                        .as_slice(),
                ),
                median_duration_seconds: median_of(
                    members
                        .iter()
                        .map(|record| {
                            return record.setup_seconds.unwrap_or(f64::NAN)
                                + record.command_seconds.unwrap_or(f64::NAN);
                        })
                        .collect::<Vec<f64>>()
                        .as_slice(),
                ),
                median_highest_processors: median_of(
                    members
                        .iter()
                        .map(|record| {
                            return record
                                .usage
                                .as_ref()
                                .and_then(|usage| return usage.highest_processors)
                                .unwrap_or(f64::NAN);
                        })
                        .collect::<Vec<f64>>()
                        .as_slice(),
                ),
                median_average_processors: median_of(
                    members
                        .iter()
                        .map(|record| {
                            return record
                                .usage
                                .as_ref()
                                .and_then(|usage| return usage.average_processors)
                                .unwrap_or(f64::NAN);
                        })
                        .collect::<Vec<f64>>()
                        .as_slice(),
                ),
                record_indices: list.clone(),
            };
        })
        .collect();
}

/// What:
///     Pick the cheapest observation,
///     taking the faster one when costs are nearly equal.
/// Why:
///     The choice repeats or moves away from this observation,
///     and a dearer size that saves only noise must not win.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cheapestObservation(observations);
/// ```
pub(crate) fn cheapest_observation(observations: &[SizeObservation]) -> SizeObservation {
    // The no-observation answer today's choice falls back to.
    let fallback = SizeObservation {
        vcpus: 4.0,
        median_cost: 0.0,
        median_duration_seconds: 0.0,
        median_highest_processors: 0.0,
        median_average_processors: 0.0,
        record_indices: Vec::new(),
    };
    // Cheapest cost among all observed sizes.
    let lowest_cost = observations
        .iter()
        .map(|item| return item.median_cost)
        .fold(f64::INFINITY, f64::min);
    // Ceiling of the costs that count as nearly equal to the cheapest.
    let near_cost = lowest_cost * (1.0 + NEARLY_EQUAL_COST_SHARE);
    // Sizes whose costs are nearly equal to the cheapest, faster first.
    let mut near: Vec<&SizeObservation> = observations
        .iter()
        .filter(|item| return item.median_cost <= near_cost)
        .collect();
    near.sort_by(|left, right| {
        return left
            .median_duration_seconds
            .partial_cmp(&right.median_duration_seconds)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                return left
                    .median_cost
                    .partial_cmp(&right.median_cost)
                    .unwrap_or(std::cmp::Ordering::Equal);
            })
            .then_with(|| {
                return left
                    .vcpus
                    .partial_cmp(&right.vcpus)
                    .unwrap_or(std::cmp::Ordering::Equal);
            });
    });
    return near.first().map_or_else(
        || return observations.first().cloned().unwrap_or(fallback),
        |first| return (*first).clone(),
    );
}
