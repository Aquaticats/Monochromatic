//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Bounds and file modes every guest driver shares.
/// What:
///     The module holds the host-command timeout,
/// guest timeout margin,
///     poll interval,
/// swap size,
/// recipe step bound and private modes
///     (sibling modules build command text and backend records).
/// Why:
///     One bounds module lets the eventual Rust guest runner share the same
///     values as the old drivers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bounds from './mvm-guest-bounds.ts';
/// ```
pub mod guest_options_bounds;

/// The one typed refusal of a guest driver's steps.
/// What:
///     The module holds `GuestDriverError`,
/// its refusal constructor and
///     `CaughtGuestValue` wrapping (sibling modules build reboot refusals
///     and backend refusals).
/// Why:
///     Every guest step reports a sentence about one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as error from './mvm-guest-error.ts';
/// ```
pub mod guest_options_error;

/// The host-side facts one guest run names.
/// What:
///     The module holds `GuestLogFolder` and `GuestFacts` (sibling modules
///     carry driver options and recipe requests).
/// Why:
///     A command that needs only the guest name or log folder can take the
///     smaller typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as guestFacts from './mvm-guest-guest-facts.ts';
/// ```
pub mod guest_options_guest_facts;

/// The command line every guest driver reads.
/// What:
///     The module holds `RunArguments`,
/// `GuestDriverOptions`,
/// the flag scan
///     and shared flag lookup (sibling modules build other guest text).
/// Why:
///     Every driver's step word and shared flags use one first-occurrence
///     rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as options from './mvm-guest-options.ts';
/// ```
pub mod guest_options_options;

/// Reading a machine name and a round's machine names from `mvm list`.
/// What:
///     The module holds `holds_guest_name` and
///     `names_of_the_prefix_in_a_listing` (sibling modules build guest
///     commands and backend records).
/// Why:
///     A driver refuses a guest name another run holds and finds its own
///     round's machines by prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listing from './mvm-guest-listing.ts';
/// ```
pub mod guest_options_listing;

/// The backend kinds,
/// their records,
/// hostnames and provider records.
/// What:
///     The module holds backend kind records,
/// hostname rules,
/// push destinations and virtual provider record reads (sibling module
///     resolves the run's backend word and refuses an unsupported one).
/// Why:
///     Every guest step needs one backend's `mvm` words,
/// root words and
///     shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as backend from './mvm-guest-backend.ts';
/// ```
pub mod guest_options_backend;

/// Resolving the run's backend word and environment to a typed backend.
/// What:
///     The module holds `resolve_guest_backend`,
/// `guest_backend_word_of` and the typed backend choice refusal (sibling module owns the
///     backend records).
/// Why:
///     A guest starts only when its backend is named by the run's word or
///     the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, guestBackendWordOf } from './mvm-guest-backend.ts';
/// ```
pub mod guest_options_backend_resolution;

/// Guest command lines,
/// detached script files and status lines.
/// What:
///     The module holds timeout arithmetic,
/// shell quoting,
/// guest command lines,
/// detached script builders and `DONE=` status parsing (sibling
///     module builds reboot lines from guest command lines).
/// Why:
///     Every piece of text a guest driver hands a shell or reads back out of
///     a log lives where tests can hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as commandLine from './mvm-guest-command-line.ts';
/// ```
pub mod guest_options_command_line;

/// Reboot and boot-id guest lines and their checks.
/// What:
///     The module holds reboot and boot-id command lines,
/// boot-id shape reading,
/// shown boot prefixes and same-boot refusals (sibling module
///     builds ordinary guest command lines).
/// Why:
///     The words a reboot is asked with and the boot id that proves it
///     stay testable without a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reboot from './mvm-guest-reboot-request.ts';
/// ```
pub mod guest_options_reboot_request;

/// The ZFS binding's guest recipe path and step argument words.
/// What:
///     The module holds the recipe driver path,
/// the typed step request and
///     the argument words and failure sentence (sibling modules supply
///     backend records and guest facts).
/// Why:
///     A driver's recipe steps need the guest name,
/// log folder and backend
///     words in one exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recipeStep from './mvm-guest-recipe-step.ts';
/// ```
pub mod guest_options_recipe_step;

/// The eventual runner's typed command line parsed with `clap`.
/// What:
///     The module holds the `GuestDriverCommand` parser and conversion to
///     the shared driver options (sibling module holds the legacy word
///     scan used by captured fixtures).
/// Why:
///     A Rust runner gets typed flags and clap's own help and errors for
///     mistyped words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clapCommand from './guest-options-clap.ts';
/// ```
pub mod guest_options_clap;
