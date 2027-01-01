//! The compact store answers like a standard map of whole records,
//! through adds,
//! replacements,
//! and removals across several chunks.

/// The store under test.
use super::FactStore;
/// The record the store takes and gives back.
use crate::appended_records::TrackFact;
/// The gain decision kinds.
use crate::decision::DecisionKind;
/// The identity of the measurements.
use crate::policy::CacheIdentity;
/// The model the store is compared with.
use std::collections::HashMap;

/// A made identity.
const IDENTITY: CacheIdentity = CacheIdentity {
    policy_id: 1,
    meter_id: 2,
    decoder_stack_id: 3,
    schema_version: 4,
};

/// A record whose path,
/// numbers,
/// and present values follow from two numbers.
/// Paths have no folder,
/// one folder,
/// two,
/// or a slash at the end,
/// and one byte that is not text.
fn record(
    number: u64,
    version: u64,
) -> TrackFact {
    let mut path: Vec<u8> = match number % 4 {
        0 => format!("{number}.flac").into_bytes(),
        1 => format!("Album {}/{number}.flac", number % 97).into_bytes(),
        2 => format!("Artist {}/Album/{number}.flac", number % 13).into_bytes(),
        _ => format!("Trailing {number}/").into_bytes(),
    };
    if number % 5 == 0 {
        path.insert(0, 0xff);
    }
    // Each bit of `mix` turns one optional value on.
    let mix: u64 = number + version;
    return TrackFact {
        path,
        size: number * 3 + version,
        time_nanos: -(i128::from(number) << 70) + i128::from(version),
        duration_secs: (mix & 1 != 0).then_some(number as f64 / 3.0),
        gain: (mix & 2 != 0).then_some(version as f32),
        measured_peak: (mix & 4 != 0).then_some(0.5),
        decision_kind: (mix & 8 != 0).then_some(DecisionKind::ProbeEstimate),
        measured_by: (mix & 16 != 0).then_some(IDENTITY),
        content_id: (mix & 32 != 0).then_some(u128::MAX - u128::from(number)),
        gone_since_day: (mix & 64 != 0).then_some(u32::MAX - 1),
    };
}

/// Every fact of the model is found by its path with its values,
/// and the places hold exactly the model's paths.
fn assert_same(
    store: &FactStore,
    model: &HashMap<Vec<u8>, TrackFact>,
) {
    assert_eq!(store.len(), model.len());
    for (path, fact) in model {
        let place: usize = store.find(path).expect("a held path is found");
        assert_eq!(&store.fact(place), fact);
        assert!(store.holds(place, fact));
    }
    let mut buffer: Vec<u8> = Vec::new();
    for place in 0..store.len() {
        store.path_into(place, &mut buffer);
        assert!(model.contains_key(&buffer));
        assert_eq!(store.find(&buffer), Some(place));
    }
}

/// Adds,
/// replacements,
/// and removals in a fixed order leave the store equal to the map.
#[test]
fn the_store_answers_like_a_map_of_records() {
    let mut store: FactStore = FactStore::new(IDENTITY);
    let mut model: HashMap<Vec<u8>, TrackFact> = HashMap::new();
    for number in 0..10_000 {
        let fact: TrackFact = record(number, 0);
        assert!(!store.put(&fact));
        model.insert(fact.path.clone(), fact);
    }
    assert_same(&store, &model);
    for number in (0..10_000).step_by(3) {
        let fact: TrackFact = record(number, 1);
        assert!(store.put(&fact));
        model.insert(fact.path.clone(), fact);
    }
    // Removals from the front, the middle, and past the last whole chunk.
    for number in (0..10_000).rev().filter(|number| return number % 7 != 0) {
        assert!(store.remove(&record(number, 0).path));
        model.remove(&record(number, 0).path);
        if number % 1000 == 1 {
            assert_same(&store, &model);
        }
    }
    assert!(!store.remove(b"Album 1/1.flac"));
    assert_eq!(store.find(b"never stored"), None);
    assert_same(&store, &model);
    // Adds after removals reuse the freed places.
    for number in 10_000..15_000 {
        let fact: TrackFact = record(number, 2);
        assert!(!store.put(&fact));
        model.insert(fact.path.clone(), fact);
    }
    assert!(store.has_removed());
    assert_same(&store, &model);
}
