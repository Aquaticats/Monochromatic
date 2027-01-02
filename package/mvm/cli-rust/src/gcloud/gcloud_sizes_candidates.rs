//! What:
//!     Builds one priced candidate per machine type and orders candidates cheapest first.
//! Why:
//!     The listing sorts the candidates by their pinned rate and names the one a create would take.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/sizes-candidates.ts
//! ```

/// Import the ordering type of the candidate sort.
/// What:
///     `Ordering` is `Less`,
///`Equal` or `Greater`,
/// the result one comparator returns.
///     Its sibling is a number comparator,
///which JavaScript's `toSorted` takes.
/// Why:
///     Rust's sort asks for an `Ordering` instead of a negative or positive number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: (a, b) => a.price - b.price returns a negative, zero or positive number.
/// ```
use std::cmp::Ordering;

/// Import the ordered map that groups machine types by their zone.
/// What:
///     `BTreeMap` keeps its keys sorted.
///     Its sibling `HashMap` holds the same pairs in no order.
/// Why:
///     Grouping only looks a zone up by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map.
/// ```
use std::collections::BTreeMap;

/// Import the value types and constants these functions build and read.
/// What:
///     `Candidate` is one priced machine type,
///     `PriceRow` its rate row,
///     `RateEntry` a price entry,
///     `GRAPHICS_CARDS_PER_MACHINE` the card count a total rate uses,
///     and `GRAPHICS_CARD_BY_SERIES`/`SERIES_WITH_NESTED_VIRTUALIZATION` the series a job's needs filter by.
///     Their sibling is the gcloud listing that prints them,
///which keeps its own copies of the same shapes in TypeScript.
/// Why:
///     A candidate is built,
///     filtered and sorted here from these one shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRAPHICS_CARDS_PER_MACHINE } from './machine-types-with-nested-virtualization.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    Candidate,
    GRAPHICS_CARD_BY_SERIES,
    GRAPHICS_CARDS_PER_MACHINE,
    PriceRow,
    RateEntry,
    SERIES_WITH_NESTED_VIRTUALIZATION,
};

/// Import the rate lookups and series checks a candidate is priced with.
/// What:
///     `machine_hour_usd` and `graphics_card_hour_usd` price the machine and its card,
///     `boot_disk_type_for` names the boot disk the type accepts,
///     `graphics_card_for_machine_type` names the card its series attaches,
///     and `has_nested_virtualization` says whether the series has `/dev/kvm`.
///     Their sibling is the gcloud backend's own price-row builder.
/// Why:
///     Building and filtering a candidate needs these four answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudGraphicsCardHourUsd, gcloudMachineHourUsd } from '../price-lists/gcloud-price-list.ts';
/// ```
use crate::gcloud::gcloud_sizes_prices::{
    boot_disk_type_for,
    graphics_card_for_machine_type,
    graphics_card_hour_usd,
    has_nested_virtualization,
    machine_hour_usd,
};

/// Import the kept machine type record a candidate is built from.
/// What:
///     `KeptMachineType` holds one type's name,
///architecture,
///size and zone.
///     Its sibling is the price entry that prices it.
/// Why:
///     Candidates and zone groups hold records read from the kept file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GcloudMachineType } from './types.ts';
/// ```
use crate::files_and_records_of_this_computer::kept_machine_types_file::KeptMachineType;

/// Tell whether the job declared one need word.
/// What:
///     `pub(crate) fn declares_need(needs: &[String], need: &str) -> bool` checks the need words for one word.
///     Its sibling is the filter that applies the card and KVM needs.
/// Why:
///     The listing and the filter both read the same need words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaresNeed(needs: string[], need: string): boolean { return needs.includes(need); }
/// ```
pub(crate) fn declares_need(
    needs: &[String],
    need: &str,
) -> bool {
    for word in needs {
        if word == need {
            return true;
        }
    }
    return false;
}

/// Leave out the machine types that cannot meet a job's needs.
/// What:
///     `fn machine_types_that_meet_the_needs(named, needs, types) -> Result<Vec<&KeptMachineType>, String>`
///     refuses a named type that cannot attach a needed card or has no `/dev/kvm`,
///     refuses a type with cards built in when no card was asked for,
///     and filters the rest by both needs.
///     Its sibling is the create's attempt filter.
/// Why:
///     The listing offers only machines a job with those needs may run on,
/// and a type with cards built in is left out while its price excludes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineTypesThatMeetTheNeeds({ named, needs, types }) { ... }
/// ```
pub(crate) fn machine_types_that_meet_the_needs<'a>(
    named: &str,
    needs: &[String],
    types: Vec<&'a KeptMachineType>,
) -> Result<Vec<&'a KeptMachineType>, String> {
    // What: whether the job needs a graphics card.
    // Why:  that need filters series and refuses a named type without a card.
    //
    // In TS you'd write (pseudocode):
    // const wantsCard = needs.includes('graphics-card');
    let wants_card: bool = declares_need(needs, "graphics-card");
    // What: whether the job needs a guest that can run virtual machines inside.
    // Why:  that need filters series and refuses a named type without `/dev/kvm`.
    //
    // In TS you'd write (pseudocode):
    // const wantsKvm = needs.includes('kvm');
    let wants_kvm: bool = declares_need(needs, "kvm");
    if wants_card && !named.is_empty() && graphics_card_for_machine_type(named).is_empty() {
        // What: the series that can attach a card, in today's order.
        // Why:  the refusal names them so a person can name another type.
        //
        // In TS you'd write (pseudocode):
        // const series = [...GRAPHICS_CARD_BY_SERIES.keys()].join(', ');
        let mut series: Vec<&str> = Vec::new();
        for (name, _) in GRAPHICS_CARD_BY_SERIES {
            series.push(name);
        }
        return Err(format!(
            "nothing was rented: the job needs a graphics card, and a Google Cloud machine of the type {named} cannot attach one; name a type of one of the series {}, or name none and let the floors choose one",
            series.join(", ",)
        ));
    }
    // What: whether the named type is offered with graphics cards built into it.
    // Why:  such a type must be refused when no card was asked for.
    //
    // In TS you'd write (pseudocode):
    // let namedHasBuiltInCards = false;
    // if (!wantsCard && named !== '') for (const type of types) if (type.name === named && type.accelerators.length > 0) namedHasBuiltInCards = true;
    let mut named_has_built_in_cards: bool = false;
    if !wants_card && !named.is_empty() {
        for machine_type in types.as_slice() {
            if machine_type.name == named && !machine_type.accelerators.is_empty() {
                named_has_built_in_cards = true;
            }
        }
    }
    if named_has_built_in_cards {
        return Err(format!(
            "nothing was rented: the Google Cloud machine type {named} has graphics cards built in and its price does not include them; name another type or name none and let the floors choose one"
        ));
    }
    if !named.is_empty() && wants_kvm && !has_nested_virtualization(named) {
        // What: the series whose guest had `/dev/kvm`, in today's order.
        // Why:  the refusal names them so a person can name another type.
        //
        // In TS you'd write (pseudocode):
        // const series = [...SERIES_WITH_NESTED_VIRTUALIZATION].join(', ');
        let series: String = SERIES_WITH_NESTED_VIRTUALIZATION.join(", ");
        return Err(format!(
            "nothing was rented: the job needs KVM, and a Google Cloud machine of the type {named} has no /dev/kvm; name a type of one of the series {series}, or name none and let the floors choose one"
        ));
    }
    // What: `Vec::new()` starts the list of types that meet every need.
    // Why:  a type lacking a needed feature is left out.
    //
    // In TS you'd write (pseudocode):
    // return types.filter((type) => canMeetNeeds(type));
    let mut kept: Vec<&KeptMachineType> = Vec::new();
    for machine_type in types {
        if !wants_card && !machine_type.accelerators.is_empty() {
            continue;
        }
        if wants_kvm && !has_nested_virtualization(machine_type.name.as_str()) {
            continue;
        }
        if wants_card && graphics_card_for_machine_type(machine_type.name.as_str()).is_empty() {
            continue;
        }
        kept.push(machine_type);
    }
    return Ok(kept);
}

/// Group machine types by the zone each record names,
/// keeping listing order inside each zone.
/// What:
///     `fn group_types_by_zone<'a>(types: &[&'a KeptMachineType]) -> BTreeMap<String, Vec<&'a KeptMachineType>>`
///     appends each type to its zone's list.
///     Its sibling is today's `typesByZone`.
/// Why:
///     The listing walks zones in selected order and each zone's types in listing order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typesByZone(types: GcloudMachineType[]) {
///   const grouped = new Map(); for (const type of types) { ... } return grouped;
/// }
/// ```
pub(crate) fn group_types_by_zone<'a>(
    types: &[&'a KeptMachineType]
) -> BTreeMap<String, Vec<&'a KeptMachineType>> {
    // What: `BTreeMap::new()` starts the empty map from zone name to its types.
    // Why:  the caller looks a selected zone up by name.
    //
    // In TS you'd write (pseudocode):
    // const grouped = new Map();
    let mut grouped: BTreeMap<String, Vec<&'a KeptMachineType>> = BTreeMap::new();
    for machine_type in types {
        // The zone's list, created empty on its first type, receives this type at its end.
        grouped
            .entry(machine_type.zone.clone())
            .or_default()
            .push(*machine_type);
    }
    return grouped;
}

/// Add one attached card's rate to a machine's rate for one rental kind.
/// What:
///     `fn total_rate(has_card, machine, card) -> Option<f64>` answers the machine's own rate when no card
///     is attached,
///     the sum of machine and card rates when both are priced,
///     and nothing when either needed rate is absent.
///     Its sibling is the price row builder that stores these totals.
/// Why:
///     The spot and standard totals follow one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function totalRate(hasCard, machine, card) {
///   if (!hasCard) return machine;
///   return machine === undefined || card === undefined ? undefined : machine + card * GRAPHICS_CARDS_PER_MACHINE;
/// }
/// ```
fn total_rate(
    has_card: bool,
    machine: Option<f64>,
    card: Option<f64>,
) -> Option<f64> {
    if !has_card {
        return machine;
    }
    let (Some(machine_amount), Some(card_amount)) = (machine, card) else {
        return None;
    };
    return Some(machine_amount + (card_amount * GRAPHICS_CARDS_PER_MACHINE as f64));
}

/// Build one candidate from a machine type record and the price list.
/// What:
///     `fn candidate_of(type, graphics_card, entries, read_on) -> Candidate` builds the type's price row
///     from its CPU and RAM rates,
///     attaches the card and its rates when the job needs one,
///     and totals machine and card rates for both rental kinds.
///     Its sibling is today's `candidateOf`.
/// Why:
///     Every printed row and the sort read these numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateOf({ graphicsCard, prices, type }): GcloudCandidate { ... }
/// ```
pub(crate) fn candidate_of(
    machine_type: &KeptMachineType,
    graphics_card: bool,
    entries: &[RateEntry],
    read_on: &str,
) -> Candidate {
    // The machine's spot and standard rates, each absent when the list has no such row.
    let machine_spot: Option<f64> = machine_hour_usd(
        entries,
        machine_type.name.as_str(),
        machine_type.vcpus,
        machine_type.memory_gib,
        machine_type.region.as_str(),
        "Preemptible",
    );
    let machine_standard: Option<f64> = machine_hour_usd(
        entries,
        machine_type.name.as_str(),
        machine_type.vcpus,
        machine_type.memory_gib,
        machine_type.region.as_str(),
        "OnDemand",
    );
    // What: the machine's price row, absent when the list prices neither rental kind.
    // Why:  an unpriced type carries no row and sorts after every priced one.
    //
    // In TS you'd write (pseudocode):
    // const priceRow = (spot === NO_PRICE_RATE && standard === NO_PRICE_RATE) ? NO_PRICE_ROW : { ... };
    let price_row: Option<PriceRow> = if machine_spot.is_none() && machine_standard.is_none() {
        None
    } else {
        Some(PriceRow {
            spot_usd_per_hour: machine_spot,
            standard_usd_per_hour: machine_standard,
            boot_disk_type: boot_disk_type_for(machine_type.name.as_str()),
            read_on: read_on.to_owned(),
        })
    };
    // What: the card the machine can attach when the job needs one, empty text otherwise.
    // Why:  only a needed card is priced and printed.
    //
    // In TS you'd write (pseudocode):
    // const cardType = graphicsCard ? graphicsCardForMachineType(type.name) : '';
    let card_type: String = if graphics_card {
        graphics_card_for_machine_type(machine_type.name.as_str()).to_owned()
    } else {
        String::new()
    };
    // Whether this job attaches a card to this machine type.
    let has_card: bool = !card_type.is_empty();
    // What: one card's spot and standard rates, absent when no card is attached or it is unpriced.
    // Why:  the card's rate is printed beside the machine's.
    //
    // In TS you'd write (pseudocode):
    // const cardSpot = cardType === '' ? NO_PRICE_RATE : gcloudGraphicsCardHourUsd({ ... usage: 'Preemptible' });
    let card_spot: Option<f64> = if has_card {
        graphics_card_hour_usd(
            entries,
            card_type.as_str(),
            machine_type.region.as_str(),
            "Preemptible",
        )
    } else {
        None
    };
    let card_standard: Option<f64> = if has_card {
        graphics_card_hour_usd(
            entries,
            card_type.as_str(),
            machine_type.region.as_str(),
            "OnDemand",
        )
    } else {
        None
    };
    // What: machine and card spot and standard rates together, each absent when a needed part is unpriced.
    // Why:  a job needing a card is ordered and printed by the total.
    //
    // In TS you'd write (pseudocode):
    // const totalSpot = (machineUnpriced || cardUnpriced) ? undefined : machineSpot + (cardSpot === NO_PRICE_RATE ? 0 : cardSpot * 1);
    let total_spot: Option<f64> = total_rate(has_card, machine_spot, card_spot);
    let total_standard: Option<f64> = total_rate(has_card, machine_standard, card_standard);
    // The attached card's name, absent when the job needs none.
    let graphics_card_type: Option<String> = if has_card { Some(card_type) } else { None };
    return Candidate {
        machine_type: machine_type.name.clone(),
        vcpus: machine_type.vcpus,
        memory_gib: machine_type.memory_gib,
        zone: machine_type.zone.clone(),
        region: machine_type.region.clone(),
        price_row,
        graphics_card_type,
        graphics_card_spot_usd_per_hour: card_spot,
        graphics_card_standard_usd_per_hour: card_standard,
        total_spot_usd_per_hour: total_spot,
        total_standard_usd_per_hour: total_standard,
    };
}

/// Find the candidate a named machine type makes in the first selected zone offering it.
/// What:
///     `fn named_candidate(zones, grouped, named, graphics_card, entries, read_on) -> Option<Candidate>`
///     walks the selected zones in order and their types in listing order,
///     answering the first record whose name matches.
///     Its sibling is today's `namedCandidate`,
///which answers the absent marker when none matches.
/// Why:
///     A named type is taken exactly as typed in the first selected zone that offers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedCandidate({ graphicsCard, grouped, named, prices, zones }) { ... }
/// ```
pub(crate) fn named_candidate(
    zones: &[String],
    grouped: &BTreeMap<String, Vec<&KeptMachineType>>,
    named: &str,
    graphics_card: bool,
    entries: &[RateEntry],
    read_on: &str,
) -> Option<Candidate> {
    for zone_name in zones {
        let Some(offered) = grouped.get(zone_name.as_str()) else {
            continue;
        };
        for machine_type in offered {
            if machine_type.name == named {
                return Some(candidate_of(*machine_type, graphics_card, entries, read_on));
            }
        }
    }
    return None;
}

/// Read a candidate's pinned hourly rate for one rental kind.
/// What:
///     `fn pinned_rate(candidate: &Candidate, rental: &str) -> Option<f64>` answers the total rate of a
///     machine with a card,
///     or the machine's own rate without one,
///     for the spot or standard rental kind.
///     Its sibling is the size comparator ties fall through to.
/// Why:
///     The cheapest-first order and the printed price clause both read this rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinnedRate({ candidate, rental }) {
///   if (rental === 'spot') return spotRate(candidate);
///   return candidate.graphicsCardType !== undefined ? candidate.totalStandardUsdPerHour ?? NO_PRICE_RATE : candidate.priceRow?.standardUsdPerHour ?? NO_PRICE_RATE;
/// }
/// ```
fn pinned_rate(
    candidate: &Candidate,
    rental: &str,
) -> Option<f64> {
    // Whether the caller ordered by the spot rate rather than the standard one.
    let by_spot: bool = rental == "spot";
    if candidate.graphics_card_type.is_some() {
        return if by_spot {
            candidate.total_spot_usd_per_hour
        } else {
            candidate.total_standard_usd_per_hour
        };
    }
    // The price row, absent for an unpriced type whose rate is thus absent.
    let row = candidate.price_row.as_ref()?;
    return if by_spot {
        row.spot_usd_per_hour
    } else {
        row.standard_usd_per_hour
    };
}

/// Order two candidates cheapest first by the pinned rate,
/// with unpriced candidates after every priced one and ties by size and name.
/// What:
///     `fn compare_candidates(left, right, rental) -> Ordering` compares rates,
///     then vCPUs,
///     then memory,
///     then machine type name and zone.
///     Its sibling is today's `byPinnedPrice`.
/// Why:
///     The listing prints the cheapest fitting types first and marks the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byPinnedPrice(rental) {
///   return (left, right) => { ... };
/// }
/// ```
pub(crate) fn compare_candidates(
    left: &Candidate,
    right: &Candidate,
    rental: &str,
) -> Ordering {
    let left_price: Option<f64> = pinned_rate(left, rental);
    let right_price: Option<f64> = pinned_rate(right, rental);
    if let (Some(left_amount), Some(right_amount)) = (left_price, right_price) {
        if left_amount != right_amount {
            return left_amount
                .partial_cmp(&right_amount)
                .unwrap_or(Ordering::Equal);
        }
    } else if left_price.is_none() && right_price.is_some() {
        return Ordering::Greater;
    } else if left_price.is_some() && right_price.is_none() {
        return Ordering::Less;
    }
    if left.vcpus != right.vcpus {
        return left
            .vcpus
            .partial_cmp(&right.vcpus)
            .unwrap_or(Ordering::Equal);
    }
    if left.memory_gib != right.memory_gib {
        return left
            .memory_gib
            .partial_cmp(&right.memory_gib)
            .unwrap_or(Ordering::Equal);
    }
    let order: Ordering = match left.machine_type.cmp(&right.machine_type) {
        // Equal machine types are told apart by their zone.
        Ordering::Equal => left.zone.cmp(&right.zone),
        // Different machine types are ordered by their names.
        other => other,
    };
    return order;
}
