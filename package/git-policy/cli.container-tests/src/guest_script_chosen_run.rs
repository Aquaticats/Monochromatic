//! What:
//!  What one guest run names on the host side:
//!  the guest it drives and the folder its host-side logs land in.
//! Why:
//!  Every guest script step needs the same two facts;
//!  one small record keeps the port's signatures about the guest itself.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface GuestFacts { readonly name: string; readonly logDir: string; }
//! ```

/// One run on the host side:
/// the guest it drives and where its logs go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = { readonly name: string; readonly logDir: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestChosen {
    /// The guest's `mvm` name.
    pub name: String,
    /// The folder every host-side log of this run lands in.
    pub log_dir: String,
}

/// Sidecar tests for the chosen guest record.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_keeps_the_guest_name_and_log_folder() {
        let chosen: GuestChosen = GuestChosen {
            name: String::from("guest-a"),
            log_dir: String::from("/logs"),
        };
        assert_eq!(chosen.name, "guest-a");
        assert_eq!(chosen.log_dir, "/logs");
    }
}
