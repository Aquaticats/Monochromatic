//! What:
//!     Prints one Google Cloud sizes row in today's words.
//! Why:
//!     Every listing line,
//!     named or chosen by the floors,
//!     comes from this one function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/sizes.ts: sizesRow
//! ```

/// Import the boot disk type lookup a row prints.
/// What:
///     `boot_disk_type_for` answers the boot disk type a machine type accepts.
///     Its sibling is the row's own price row that carries the same answer.
/// Why:
///     An unpriced machine type still prints its boot disk type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bootDiskTypeForMachineType } from './config.ts';
/// ```
use crate::gcloud_sizes_prices::boot_disk_type_for;

/// Import the candidate and the marks a row prints.
/// What:
///     `Candidate` is the machine type a row describes,
///     `GRAPHICS_CARDS_PER_MACHINE` the card count a card clause names,
///     and `TAKEN_MARK`/`NOT_TAKEN_MARK` the labels on a taken and an untaken row.
///     Their sibling is the listing that prints the rows.
/// Why:
///     The row reads every field it prints from these one declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_TAKEN_MARK, TAKEN_MARK } from '../sizes-listing.ts';
/// ```
use crate::gcloud_sizes_settings::{
    Candidate,
    GRAPHICS_CARDS_PER_MACHINE,
    NOT_TAKEN_MARK,
    TAKEN_MARK,
};

//region Printing

/// Build one printed listing row.
/// What:
///     `fn sizes_row(candidate, rental, taken, list_clause) -> String` prints the mark,
///     machine type,
///     region,
///     size,
///     boot disk type,
///     price clause and card clause,
///     ending with the taken mark on the taken row.
///     Its sibling is today's `sizesRow`.
/// Why:
///     Every listing line carries the same fields in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sizesRow({ candidate, rental = 'spot', taken }): string { ... }
/// ```
pub(crate) fn sizes_row(
    candidate: &Candidate,
    rental: &str,
    taken: bool,
    list_clause: &str,
) -> String {
    // What: the boot disk type the machine type accepts.
    // Why:  the row names it before the price.
    //
    // In TS you'd write (pseudocode):
    // const diskType = candidate.priceRow?.bootDiskType ?? bootDiskTypeForMachineType(candidate.machineType);
    let disk_type: &str = match candidate.price_row.as_ref() {
        // A priced type keeps the disk type its row names.
        Some(row) => row.boot_disk_type,
        // An unpriced type's disk type is read from its family word.
        None => boot_disk_type_for(candidate.machine_type.as_str()),
    };
    let size: String = format!("{} vCPUs, {} GiB", candidate.vcpus, candidate.memory_gib);
    // What: the rate word this rental kind prints.
    // Why:  spot and standard rows say their own word.
    //
    // In TS you'd write (pseudocode):
    // const rateWord = rental === 'spot' ? 'spot' : 'standard';
    let rate_word: &str = if rental == "spot" { "spot" } else { "standard" };
    // What: the machine's own rate for this rental kind, absent when unpriced.
    // Why:  the price clause prints the rate or says it was not read.
    //
    // In TS you'd write (pseudocode):
    // const machineRate = rental === 'spot' ? candidate.priceRow?.spotUsdPerHour : candidate.priceRow?.standardUsdPerHour;
    let machine_rate: Option<f64> = match candidate.price_row.as_ref() {
        // The row carries both rates; this rental kind picks one.
        Some(row) => {
            if rental == "spot" {
                row.spot_usd_per_hour
            } else {
                row.standard_usd_per_hour
            }
        }
        // Without a row neither rate was read.
        None => None,
    };
    // What: the card's rate for this rental kind, absent when no card or unpriced.
    // Why:  the card clause prints the card's rate.
    //
    // In TS you'd write (pseudocode):
    // const cardRate = rental === 'spot' ? candidate.graphicsCardSpotUsdPerHour : candidate.graphicsCardStandardUsdPerHour;
    let card_rate: Option<f64> = if rental == "spot" {
        candidate.graphics_card_spot_usd_per_hour
    } else {
        candidate.graphics_card_standard_usd_per_hour
    };
    // What: machine and card rate together, absent when either needed part is unpriced.
    // Why:  the card clause adds the total when one exists.
    //
    // In TS you'd write (pseudocode):
    // const totalRate = rental === 'spot' ? candidate.totalSpotUsdPerHour : candidate.totalStandardUsdPerHour;
    let total_rate: Option<f64> = if rental == "spot" {
        candidate.total_spot_usd_per_hour
    } else {
        candidate.total_standard_usd_per_hour
    };
    // What: the price clause of this row.
    // Why:  an unpriced machine type says which rate was not read and from which list.
    //
    // In TS you'd write (pseudocode):
    // const price = machineRate === undefined
    //   ? `the ${rateWord} price was not read for this machine type in this region in the ${listClause}`
    //   : `${machineRate} USD per hour ${rateWord} at the rate read on ${candidate.priceRow?.readOn} from the ${listClause}, excluding tax`;
    let price: String = match (machine_rate, candidate.price_row.as_ref()) {
        // Both the rate and its row exist, so the clause names the rate and its read day.
        (Some(amount), Some(row)) => format!(
            "{amount} USD per hour {rate_word} at the rate read on {} from the {list_clause}, excluding tax",
            row.read_on,
        ),
        // Without a rate the clause says the rate was not read.
        _ => format!(
            "the {rate_word} price was not read for this machine type in this region in the {list_clause}"
        ),
    };
    // What: the card clause, empty when no card is attached.
    // Why:  a job needing a card names the card and its rate or that its rate was not read.
    //
    // In TS you'd write (pseudocode):
    // const cardClause = candidate.graphicsCardType === undefined ? '' : ...;
    let card_clause: String = match candidate.graphics_card_type.as_deref() {
        // No card attached, so nothing is added.
        None => String::new(),
        // A card is attached; its rate decides which sentence prints.
        Some(card_type) => match card_rate {
            // The card's rate was not read.
            None => format!(
                " plus {GRAPHICS_CARDS_PER_MACHINE} {card_type} graphics card whose {rate_word} price was not read"
            ),
            // The card is priced, and the total is added when one exists.
            Some(amount) => match total_rate {
                // Both machine and card are priced, so the total is printed too.
                Some(total) => format!(
                    " plus {GRAPHICS_CARDS_PER_MACHINE} {card_type} graphics card at {amount} USD per hour {rate_word}, {total} USD per hour for machine and card together"
                ),
                // The total is absent, so only the card's own rate is printed.
                None => format!(
                    " plus {GRAPHICS_CARDS_PER_MACHINE} {card_type} graphics card at {amount} USD per hour {rate_word}"
                ),
            },
        },
    };
    // What: the mark before the row, `* ` on the taken row and two spaces otherwise.
    // Why:  the taken row stands out in its first column.
    //
    // In TS you'd write (pseudocode):
    // const mark = taken ? '* ' : NOT_TAKEN_MARK;
    let mark: &str = if taken { "* " } else { NOT_TAKEN_MARK };
    // What: the words after the taken row, empty on every other row.
    // Why:  the label says in words what the star means.
    //
    // In TS you'd write (pseudocode):
    // const takenMark = taken ? TAKEN_MARK : '';
    let taken_mark: &str = if taken { TAKEN_MARK } else { "" };
    return format!(
        "{mark}{} in {} ({size}, {disk_type} boot disk): {price}{card_clause}{taken_mark}",
        candidate.machine_type, candidate.region,
    );
}

//endregion Printing
