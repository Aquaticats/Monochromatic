//! What:
//!     Which providers cannot choose a disk size,
//!     with the one sentence each refusal and pass-over uses.
//! Why:
//!     A chosen `--disk-gib` leaves out providers that cannot choose one,
//!     read from the one provider table in `provider_offers.rs`.

/// Import the provider table lookup.
/// What:
///     `offers_of` finds one row of the provider table by backend word.
/// Why:
///     This file asks the table whether a provider can choose a disk size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CANNOT_CHOOSE_DISK } from './provider_offers.ts';
/// ```
use super::provider_offers::offers_of;

/// Refuses a disk size asked of one provider that cannot choose one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseDiskSizeOnProvider({ diskGiB: 100, provider: 'beam' });
/// ```
pub fn refuse_disk_size_on_provider(
    disk_gib: Option<f64>,
    provider: &str,
) -> Result<(), String> {
    // What: `let Some(_) = disk_gib else { return Ok(()); }` returns quietly
    //       when the caller asked for no disk size.
    // Why:  a call that names no disk size has nothing to refuse.
    let Some(_) = disk_gib else {
        return Ok(());
    };
    // What: look up this provider's row, or answer `Ok(())` for an unknown word.
    // Why:  a word no row names cannot choose no disk size.
    let Some(row) = offers_of(provider) else {
        return Ok(());
    };
    // What: `match` reads the row's disk sentence, or nothing when it can choose.
    // Why:  the sentence is the exact refusal today's program throws.
    return match row.cannot_choose_disk {
        Some(sentence) => Err(String::from(sentence)),
        None => Ok(()),
    };
}

/// Those providers of a chain that cannot choose a disk size,
/// each with its one sentence,
/// in the order the providers came in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providersWithoutDiskSize({ diskGiB: 100, providers: ['gcloud', 'beam'] }); // Map { 'beam' => '...' }
/// ```
#[must_use]
pub fn providers_without_disk_size(
    disk_gib: Option<f64>,
    providers: &[&str],
) -> Vec<(String, String)> {
    // What: `Vec::new()` starts an empty list of name-and-sentence pairs.
    // Why:  JS Map keeps first-insertion order, which a list of pairs keeps too.
    let mut lacking: Vec<(String, String)> = Vec::new();
    if disk_gib.is_none() {
        return lacking;
    }
    for provider in providers {
        // What: the row this provider word names, or nothing for an unknown word.
        // Why:  an unknown word has no disk sentence to pass over with.
        let Some(row) = offers_of(provider) else {
            continue;
        };
        // What: `if let Some(sentence)` runs only for a provider that cannot choose.
        // Why:  a provider that can choose stays in the chain.
        if let Some(sentence) = row.cannot_choose_disk {
            // What: update an existing provider in place or append it once.
            // Why:  a repeated provider word appears once, as in a JS Map.
            let mut replaced = false;
            for (name, stored) in &mut lacking {
                if name == provider {
                    *stored = String::from(sentence);
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                lacking.push((String::from(*provider), String::from(sentence)));
            }
        }
    }
    // What: hand back the pairs in insertion order.
    // Why:  the pass-over prints each provider in that order.
    return lacking;
}
