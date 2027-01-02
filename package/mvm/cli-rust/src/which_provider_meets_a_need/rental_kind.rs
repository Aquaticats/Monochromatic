//! What:
//!     How a rented machine is billed,
//!     what each place sells,
//!     and the refusals a rental word earns.
//! Why:
//!     Every place reads the same rental words and sells the kinds the one
//!     provider table in `provider_offers.rs` gives it.

/// Every rental word `--rental` accepts,
/// in the order help lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTAL_KINDS = ['spot', 'on-demand'];
/// ```
pub use super::provider_offers::RENTAL_KINDS;
/// Import the rental kind and the provider table lookup.
/// What:
///     `RentalKind` names the two billing kinds and `offers_of` finds one row of the provider table by backend word.
/// Why:
///     This file never branches on a provider's name;
/// the table answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SOLD_RENTALS, RentalKind, RENTAL_KINDS } from './provider_offers.ts';
/// ```
use super::provider_offers::{
    RentalKind,
    offers_of,
};

/// Turns the `--rental` and `--no-spot` words into one rental kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rentalOfCliOptions({ noSpot: true }); // 'on-demand'
/// ```
pub fn rental_of_cli_options(
    no_spot: bool,
    rental: Option<&str>,
) -> Result<Option<RentalKind>, String> {
    // What: `match` turns an optional rental word into a known kind or nothing.
    // Why:  a word that names neither kind asks for no rental kind.
    let asked: Option<RentalKind> = match rental {
        Some(word) => RentalKind::from_word(word),
        None => None,
    };
    if !no_spot {
        return Ok(asked);
    }
    if asked == Some(RentalKind::Spot) {
        // What: `Err(String::from(...))` returns today's conflict sentence.
        // Why:  `--no-spot` keeps a machine and `--rental spot` gives it back.
        return Err(String::from(
            "--no-spot asks for a machine the provider keeps and --rental spot asks for spare capacity it may take back, so the two cannot be asked together",
        ));
    }
    // What: `Some(RentalKind::OnDemand)` is the kept machine `--no-spot` asks for.
    // Why:  an unknown `--rental` word beside `--no-spot` also lands here, as today.
    return Ok(Some(RentalKind::OnDemand));
}

/// Why auto cannot choose this computer or a host place when a rental kind was asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noRentedPlaceIsLeftReason('on-demand');
/// ```
#[must_use]
pub fn no_rented_place_is_left_reason(rental: RentalKind) -> String {
    // What: `match` picks the words a person drops for this rental kind.
    // Why:  the sentence tells the reader how to let this computer take the job.
    let drop_words: &str = match rental {
        RentalKind::Spot => "--rental spot",
        RentalKind::OnDemand => "--rental on-demand or --no-spot",
    };
    // What: `format!` fills today's sentence with those drop words.
    // Why:  the refusal names the exact option the caller must drop.
    return format!(
        "no rented place is left: this workstation does not rent; drop {drop_words} to let this computer take the job"
    );
}

/// Whether a place sells the kind of machine asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backendSellsRental({ backend: 'gcloud', rental: 'spot' }); // true
/// ```
#[must_use]
pub fn backend_sells_rental(
    backend: &str,
    rental: RentalKind,
) -> bool {
    // What: the row this backend word names, or nothing for an unknown word.
    // Why:  a place absent from the table rents nothing.
    let Some(row) = offers_of(backend) else {
        return false;
    };
    // What: `contains` asks whether this provider's sold kinds hold this rental.
    // Why:  a provider that sells on-demand alone answers false for spot.
    return row.sells.contains(&rental);
}

/// Refuses `--rental` on a backend that rents nothing,
/// in one sentence saying why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseRentalOfBackendThatRentsNothing({ backend: 'libvirt', rental: 'spot', runsOn: 'on this computer' });
/// ```
pub fn refuse_rental_of_backend_that_rents_nothing(
    backend: &str,
    rental: RentalKind,
    runs_on: &str,
) -> Result<(), String> {
    // What: `format!` builds today's sentence naming the backend and where its
    //       machines run; `rental.as_str()` gives `spot` or `on-demand`.
    // Why:  the caller reads where that backend's machines really run.
    return Err(format!(
        "the {backend} backend rents nothing: its machines run {runs_on}, so --rental {} cannot be honoured",
        rental.as_str()
    ));
}

/// Refuses a spot rental on a backend that sells only on-demand machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseSpotOnOnDemandBackend({ backend: 'hetzner', rental: 'spot' });
/// ```
pub fn refuse_spot_on_on_demand_backend(
    backend: &str,
    rental: RentalKind,
) -> Result<(), String> {
    if rental != RentalKind::Spot {
        return Ok(());
    }
    // What: `Err(format!(...))` returns today's on-demand-only refusal.
    // Why:  a spot request on such a backend can never be honoured.
    return Err(format!(
        "the {backend} backend has no spot machines: it sells on-demand machines only, so --rental spot cannot be honoured"
    ));
}

/// Refuses `--rental` beside a source machine a clone or a run would copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseRentalBesideSource({ rental: 'spot', source: 'dev-01' });
/// ```
pub fn refuse_rental_beside_source(
    rental: RentalKind,
    source: &str,
) -> Result<(), String> {
    // What: `Err(format!(...))` returns today's sentence naming the source.
    // Why:  a copy keeps its source's rental kind, so the two conflict.
    return Err(format!(
        "a clone of {source} keeps its source's rental kind, so --rental {} cannot be honoured with it: drop the source machine, or drop --rental and clone as the source is",
        rental.as_str()
    ));
}

/// Refuses `--rental` on a command that named a backend renting nothing,
/// or beside a `--from` source machine,
/// before the backend is loaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseRentalForTheCommand({ args: { cmd: 'create', kind: 'libvirt', rental: 'spot' } });
/// ```
pub fn refuse_rental_for_the_command(
    cmd: &str,
    from: Option<&str>,
    rental: Option<RentalKind>,
    kind: &str,
) -> Result<(), String> {
    // What: `let Some(rental_kind) = rental else { return Ok(()); }` leaves a
    //       command that asked for no rental alone.
    // Why:  only a rental word earns these refusals.
    let Some(rental_kind) = rental else {
        return Ok(());
    };
    // What: a create that names both a source machine and a rental kind is refused.
    // Why:  the source refusal comes before the backend's rental refusal, as today.
    if cmd == "create"
        && let Some(source) = from
    {
        return refuse_rental_beside_source(rental_kind, source);
    }
    // What: the backend row decides whether its machines run where it rents nothing.
    // Why:  no rule here branches on a provider's name; the table's `runs_on` does.
    let Some(row) = offers_of(kind) else {
        return Ok(());
    };
    if let Some(runs_on) = row.runs_on {
        return refuse_rental_of_backend_that_rents_nothing(kind, rental_kind, runs_on);
    }
    return Ok(());
}

/// The rental kind of a Google Cloud provisioning model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rentalOfGcloudModel('SPOT'); // 'spot'
/// ```
#[must_use]
pub fn rental_of_gcloud_model(model: &str) -> RentalKind {
    // What: `if` reads `SPOT` as the kind Google may take back.
    // Why:  every other model name is the kept machine.
    return if model == "SPOT" {
        RentalKind::Spot
    } else {
        RentalKind::OnDemand
    };
}

/// The Google Cloud provisioning model a rental asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gcloudModelOfRental('on-demand'); // 'STANDARD'
/// ```
#[must_use]
pub fn gcloud_model_of_rental(rental: RentalKind) -> &'static str {
    // What: `match` maps the two rental kinds to Google's model words.
    // Why:  a create asks Google with these upper-case words.
    return match rental {
        RentalKind::Spot => "SPOT",
        RentalKind::OnDemand => "STANDARD",
    };
}

/// The rental kind of a Beam tier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rentalOfBeamTier('shared'); // 'on-demand'
/// ```
#[must_use]
pub fn rental_of_beam_tier(tier: &str) -> RentalKind {
    // What: `if` reads the spot tier as spot and every other tier as kept.
    // Why:  Beam's shared and performance tiers are on-demand machines.
    return if tier == "spot" {
        RentalKind::Spot
    } else {
        RentalKind::OnDemand
    };
}
