//! What:
//!     Holds the UTM settings reader,
//!     the one bounded `utmctl` call and address question,
//!     and the starter-note kind check that every UTM answer shares.
//! Why:
//!     Listing and exec ask one Mac the same questions with today's words and timeout,
//!     and later commands need the same pieces without a second copy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/{config,utmctl,utm-list,mac-guest-note-kind}.ts
//! ```

/// Declare the starter-note kind check.
mod starter_note;
/// Declare the UTM settings reader.
mod utm_settings;
/// Declare one bounded `utmctl` call and the machine address question.
mod utmctl;

/// Export the starter-note kind check.
/// What:
///     `is_mac_starter_note` answers whether a note's attempt folder names a macOS or Windows starter machine.
///     Its sibling is today's `isMacStarterNote`.
/// Why:
///     Listing and exec treat starter notes differently from Linux notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMacStarterNote } from './backend/utm/mac-guest-note-kind.ts';
/// ```
pub(crate) use starter_note::is_mac_starter_note;
/// Export the UTM settings reader.
/// What:
///     `UtmSettings::load` reads the `utmctl` command,
/// call bound and this computer's data folder.
///     Its sibling is today's separate readers in `config.ts`.
/// Why:
///     Every UTM answer loads the same settings before asking the Mac.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmctlCommand, utmctlTimeoutMs, utmDataDir } from './backend/utm/config.ts';
/// ```
pub(crate) use utm_settings::UtmSettings;
/// Export the bounded `utmctl` calls.
/// What:
///     `utmctl_or_throw` refuses a failed answer in today's words,
/// and `utm_ip_address` asks UTM for one machine's address.
///     Their sibling is today's `utmctlOrThrow` and `utmIpAddress`.
/// Why:
///     Listing reads rows and refuses a failure,
/// while exec asks the address the same way today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmctlOrThrow } from './backend/utm/utmctl.ts';
/// import { utmIpAddress } from './backend/utm/utm-list.ts';
/// ```
pub(crate) use utmctl::{
    utm_ip_address,
    utmctl_or_throw,
};
