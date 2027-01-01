//! What:
//!  The pass mode a campaign directory records:
//!  one-pass or two-pass.
//! Why:
//!  A directory started in one mode refuses a run in the other before any mutant is scored again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passes?: 2
//! ```

/// What:
///  `TWO_PASS_COUNT` is the recorded number of passes for a two-pass campaign.
///       `i64` is the JSON integer type written into `campaign.json` (siblings `u8`,
///  `u32`).
/// Why:
///  The identity record writes the number two for a two-pass campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes: 2
/// ```
use crate::campaign_record_constants::TWO_PASS_COUNT;

/// What:
///  `CampaignPasses` names the two campaign modes.
///       Its sibling is an optional number where absence means one-pass;
///  the enum makes every mode explicit and keeps one-pass from writing a field.
/// Why:
///  Identity records and resume checks compare the mode without magic numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignPasses = 1 | 2;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CampaignPasses {
    /// What:
    ///  `One` is a one-pass campaign,
    ///  whose identity file writes no `passes` field.
    /// Why:
    ///  The one-pass file shape stays unchanged so existing evidence is still found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// undefined
    /// ```
    One,
    /// What:
    ///  `Two` is a two-pass campaign,
    ///  whose identity file records `"passes": 2`.
    /// Why:
    ///  A two-pass directory refuses a one-pass run and the reverse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 2
    /// ```
    Two,
}

/// What:
///  `impl CampaignPasses` inspects the mode and names it for messages.
/// Why:
///  Identity checks and refusal sentences need one spelling of each mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passes === 2 ? 'two-pass' : 'one-pass';
/// ```
impl CampaignPasses {
    /// What:
    ///  `is_two(self) -> bool` reports whether this mode is two-pass.
    ///       `self` copies the small enum by value (sibling `&self` would borrow needlessly).
    /// Why:
    ///  Identity writing and checking branch on the two-pass mode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return passes === 2;
    /// ```
    pub fn is_two(self) -> bool {
        // What: Compare the copied mode with `CampaignPasses::Two`.
        // Why:  Only the two-pass variant writes the passes field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return passes === 2;
        // ```
        return self == CampaignPasses::Two;
    }

    /// What:
    ///  `recorded_passes(self) -> Option<i64>` returns the JSON value for the identity file.
    /// Why:
    ///  A one-pass campaign writes no field while a two-pass campaign writes two.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return passes === 2 ? 2 : undefined;
    /// ```
    pub fn recorded_passes(self) -> Option<i64> {
        // What: Match the two modes to their recorded number or absence.
        // Why:  The one-pass file must stay exactly as older versions wrote it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passes === 2) return 2; return undefined;
        // ```
        match self {
            CampaignPasses::One => {
                return None;
            }
            CampaignPasses::Two => {
                return Some(TWO_PASS_COUNT);
            }
        }
    }

    /// What:
    ///  `label(self) -> &'static str` returns the mode word used in refusal messages.
    ///       `&'static str` borrows constant text because the two labels never change.
    /// Why:
    ///  The captured identity refusal names both modes in one exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return passes === 2 ? 'two-pass' : 'one-pass';
    /// ```
    pub fn label(self) -> &'static str {
        // What: Match the two modes to their message words.
        // Why:  The captured refusal sentence compares byte for byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return passes === 2 ? 'two-pass' : 'one-pass';
        // ```
        match self {
            CampaignPasses::One => {
                return "one-pass";
            }
            CampaignPasses::Two => {
                return "two-pass";
            }
        }
    }
}
