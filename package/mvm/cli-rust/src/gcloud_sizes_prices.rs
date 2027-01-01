//! What:
//!     Prices Google Cloud machine types and cards from the dated price list,
//!     and filters the types a job may rent.
//! Why:
//!     The listing builds one candidate per type from these rates and leaves out the types a need rules out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{price-rows,machine-types-with-nested-virtualization,sizes-candidates}.ts
//! ```

/// Import `serde_json::Value`,
/// the parsed JSON tree a price list entry is read from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which would refuse every unknown shape with its own error.
/// Why:
///     Today's `isGcloudPriceEntries` checks each entry field by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the value types and fixed lists this module reads.
/// What:
///     `RateEntry` is one price row,
///     and the three slices name the machine series with nested virtualization,
///     the card each series attaches and the families whose boot disk is Hyperdisk Balanced.
///     Their sibling is the gcloud backend's own configuration,
///which the TypeScript keeps in one large file.
/// Why:
///     The series lists and the price row shape decide every rate and every filter here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRAPHICS_CARD_BY_SERIES, SERIES_WITH_NESTED_VIRTUALIZATION } from './config.ts';
/// ```
use crate::gcloud_sizes_settings::{
    GRAPHICS_CARD_BY_SERIES,
    HYPERDISK_BOOT_DISK_FAMILIES,
    RateEntry,
    SERIES_WITH_NESTED_VIRTUALIZATION,
};

//region Price list and rates

/// Read the normalized rate entries out of a dated price list's JSON value.
/// What:
///     `fn gcloud_price_entries(value: &Value) -> Option<Vec<RateEntry>>` checks the value is a list
///     and every entry has text family,
///region and resource,
/// a known resource and usage word,
///     and a finite number rate,
///     answering none when any entry fails.
///     Its sibling is today's `isGcloudPriceEntries`.
/// Why:
///     A copy holding a malformed entry reads as no copy at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isGcloudPriceEntries(value: unknown): value is GcloudPriceEntries { ... }
/// ```
pub(crate) fn gcloud_price_entries(value: &Value) -> Option<Vec<RateEntry>> {
    let list = value.as_array()?;
    // What: `Vec::with_capacity` leaves room for one rate row per entry.
    // Why:  the lookup walks these rows in file order.
    //
    // In TS you'd write (pseudocode):
    // const entries = [];
    let mut entries: Vec<RateEntry> = Vec::with_capacity(list.len());
    for item in list {
        let object = item.as_object()?;
        let family: &str = object.get("family").and_then(Value::as_str)?;
        let region: &str = object.get("region").and_then(Value::as_str)?;
        let resource: &str = object.get("resource").and_then(Value::as_str)?;
        if resource != "CPU" && resource != "GPU" && resource != "RAM" {
            return None;
        }
        let usage: &str = object.get("usage").and_then(Value::as_str)?;
        if usage != "OnDemand" && usage != "Preemptible" {
            return None;
        }
        let usd_per_hour: f64 = object.get("usdPerHour").and_then(Value::as_f64)?;
        if !usd_per_hour.is_finite() {
            return None;
        }
        entries.push(RateEntry {
            family: family.to_owned(),
            region: region.to_owned(),
            resource: resource.to_owned(),
            usage: usage.to_owned(),
            usd_per_hour,
        });
    }
    return Some(entries);
}

/// Find the hourly rate of one family in one region for one resource and usage.
/// What:
///     `fn rate_usd(entries, family, region, resource, usage) -> Option<f64>` answers the first
///     matching row's USD per hour,
/// or nothing when the list holds no such row.
///     Its sibling is the machine rate built from one CPU row and one RAM row.
/// Why:
///     Every machine and card rate is one such lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudRateUsd({ entries, family, region, resource, usage }) {
///   return entries.find((candidate) => ...)?.usdPerHour;
/// }
/// ```
fn rate_usd(
    entries: &[RateEntry],
    family: &str,
    region: &str,
    resource: &str,
    usage: &str,
) -> Option<f64> {
    for entry in entries {
        if entry.family == family
            && entry.region == region
            && entry.resource == resource
            && entry.usage == usage
        {
            return Some(entry.usd_per_hour);
        }
    }
    return None;
}

/// Read one machine type's family token before its first hyphen.
/// What:
///     `fn machine_family(machine_type: &str) -> Option<&str>` cuts the text before the first hyphen,
///     which must not be the first character.
///     Its sibling is the lower-case form the price list keys a family by.
/// Why:
///     The family picks both the price row and the boot disk type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineFamily(machineType: string) {
///   const dash = machineType.indexOf('-'); return dash <= 0 ? undefined : machineType.slice(0, dash);
/// }
/// ```
fn machine_family(machine_type: &str) -> Option<&str> {
    let dash: usize = machine_type.find('-')?;
    if dash == 0 {
        return None;
    }
    return Some(&machine_type[..dash]);
}

/// Compute one machine type's hourly rate for one region and usage type.
/// What:
///     `fn machine_hour_usd(entries, machine_type, vcpus, memory_gib, region, usage) -> Option<f64>`
///     multiplies the family's CPU rate by the vCPUs and its RAM rate by the GiB,
///     answering nothing when either rate is missing.
///     Its sibling is the graphics-card rate lookup.
/// Why:
///     Today's price row is built from these two amounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudMachineHourUsd({ machineType, vcpus, memoryGiB, region, usage, prices }) {
///   const family = machineType.slice(0, machineType.indexOf('-')).toLowerCase();
///   const cpu = gcloudRateUsd(...); const ram = gcloudRateUsd(...);
///   if (cpu === NO_PRICE_RATE || ram === NO_PRICE_RATE) return NO_PRICE_RATE;
///   return cpu * vcpus + ram * memoryGiB;
/// }
/// ```
pub(crate) fn machine_hour_usd(
    entries: &[RateEntry],
    machine_type: &str,
    vcpus: f64,
    memory_gib: f64,
    region: &str,
    usage: &str,
) -> Option<f64> {
    let family_text: &str = machine_family(machine_type)?;
    let family: String = family_text.to_lowercase();
    let cpu: f64 = rate_usd(entries, family.as_str(), region, "CPU", usage)?;
    let ram: f64 = rate_usd(entries, family.as_str(), region, "RAM", usage)?;
    return Some((cpu * vcpus) + (ram * memory_gib));
}

/// Find the hourly rate of one graphics card in one region and usage.
/// What:
///     `fn graphics_card_hour_usd(entries, accelerator, region, usage) -> Option<f64>` looks up the
///     accelerator's GPU row.
///     Its sibling is the machine rate built from CPU and RAM rows.
/// Why:
///     A job needing a card is priced with the card's rate beside the machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudGraphicsCardHourUsd({ accelerator, prices, region, usage }) {
///   return gcloudRateUsd({ family: accelerator, prices, region, resource: 'GPU', usage });
/// }
/// ```
pub(crate) fn graphics_card_hour_usd(
    entries: &[RateEntry],
    accelerator: &str,
    region: &str,
    usage: &str,
) -> Option<f64> {
    return rate_usd(entries, accelerator, region, "GPU", usage);
}

/// Return the boot disk type a machine type accepts.
/// What:
///     `fn boot_disk_type_for( machine_type: &str) -> &'static str` answers `hyperdisk-balanced` for the
///     Hyperdisk-only families and `pd-balanced` for every other type.
///     Its sibling is the price row field that keeps the answer.
/// Why:
///     Every printed row names the boot disk type the machine accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootDiskTypeForMachineType(machineType: string) {
///   return HYPERDISK_BOOT_DISK_FAMILIES.has(machineType.split('-')[0] ?? '') ? 'hyperdisk-balanced' : 'pd-balanced';
/// }
/// ```
pub(crate) fn boot_disk_type_for(machine_type: &str) -> &'static str {
    let family: &str = match machine_family(machine_type) {
        // The text before the first hyphen is the family word.
        Some(word) => word,
        // A type without a hyphen has its whole name as the family word.
        None => machine_type,
    };
    if HYPERDISK_BOOT_DISK_FAMILIES.contains(&family) {
        return "hyperdisk-balanced";
    }
    return "pd-balanced";
}

//endregion Price list and rates

//region Machine sizes and candidates

/// Return the accelerator type one machine type can attach.
/// What:
///     `fn graphics_card_for_machine_type(machine_type: &str) -> &'static str` answers the card of the
///     machine's series,
/// or empty text when its series takes none.
///     Its sibling is the graphics-card rate lookup that prices the card.
/// Why:
///     A job needing a graphics card is offered only machine types that can attach one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function graphicsCardForMachineType(machineType: string) {
///   return GRAPHICS_CARD_BY_SERIES.get(machineType.split('-')[0] ?? '') ?? '';
/// }
/// ```
pub(crate) fn graphics_card_for_machine_type(machine_type: &str) -> &'static str {
    let family: &str = match machine_family(machine_type) {
        // The text before the first hyphen is the series word.
        Some(word) => word,
        // A type without a hyphen has its whole name as the series word.
        None => machine_type,
    };
    for (series, card) in GRAPHICS_CARD_BY_SERIES {
        if series == family {
            return card;
        }
    }
    return "";
}

/// Whether a machine type belongs to a series whose guest can have `/dev/kvm`.
/// What:
///     `fn has_nested_virtualization(machine_type: &str) -> bool` checks the machine's series word
///     against the series measured to have nested virtualization.
///     Its sibling is the graphics-card series check.
/// Why:
///     A job needing KVM is offered no other machine type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasNestedVirtualization(machineType: string) {
///   return SERIES_WITH_NESTED_VIRTUALIZATION.has(machineType.split('-')[0] ?? '');
/// }
/// ```
pub(crate) fn has_nested_virtualization(machine_type: &str) -> bool {
    let family: &str = match machine_family(machine_type) {
        // The text before the first hyphen is the series word.
        Some(word) => word,
        // A type without a hyphen has its whole name as the series word.
        None => machine_type,
    };
    return SERIES_WITH_NESTED_VIRTUALIZATION.contains(&family);
}
