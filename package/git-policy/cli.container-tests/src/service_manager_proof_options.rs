//! What:
//!  The command-line pair readers of both service-manager proof commands.
//! Why:
//!  Both TypeScript entries read option/value pairs with the last occurrence winning,
//!  refuse only when a required option is absent,
//!  and print one exact usage sentence on refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function options({ argv }) { const given = new Map(); for (let index = 0; index < argv.length; index += 2) given.set(...); ... }
//! ```

/// What:
///  `parse_javascript_number` reads a number by JavaScript's rules.
///  Its sibling `str::parse` would accept and refuse different spellings.
/// Why:
///  the `--units` and `--probe-deadline` words are converted the way the proof's TypeScript form converted them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const units = Number(text);
/// ```
use git_policy_rented_try::rented_options_javascript_text::parse_javascript_number;
/// What:
///  `ServiceManagerProofError` is the refusal both option readers return.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  a missing required option or a non-numeric count surfaces as this typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(usage);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `BTreeMap` is a sorted map from option word to its value.
///  Its sibling `HashMap` would iterate the given options in no stated order.
/// Why:
///  both readers collect the pairs of a command line into one map where a repeated option overwrites the earlier value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// The option naming the gate image a proof machine starts from.
const IMAGE_OPTION: &str = "--image";
/// The option naming the release installed from `main` in the reload proof.
const MAIN_WRAPPER_OPTION: &str = "--main-wrapper";
/// The option naming the unit count a reload proof machine holds.
const UNITS_OPTION: &str = "--units";
/// The option naming the desktop stand-in start deadline.
const PROBE_DEADLINE_OPTION: &str = "--probe-deadline";
/// The option naming the older release the install proof replaces.
const OLDER_WRAPPER_OPTION: &str = "--older-wrapper";
/// The option naming the release the install proof installs.
const CANDIDATE_WRAPPER_OPTION: &str = "--candidate-wrapper";
/// The probe deadline when no option gives one.
const DEFAULT_PROBE_DEADLINE: &str = "250ms";
/// The unit count when no option gives one.
const DEFAULT_UNIT_COUNT: &str = "4000";
/// The reload proof's refusal when a required option is absent.
pub const RELOAD_PROOF_USAGE: &str = "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager -- --image <tag> --main-wrapper <path> [--units <count>] [--probe-deadline <value>]";
/// The install proof's refusal when a required option is absent.
pub const INSTALL_PROOF_USAGE: &str = "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager.install -- --image <tag> --older-wrapper <path> [--candidate-wrapper <path>]";

/// What:
///  `ReloadProofOptions` is what the reload proof command line asked for.
/// Why:
///  The image,
///  installed wrapper,
///  unit count and probe deadline all reach machine or scenario steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { readonly image: string; readonly installedWrapper: string; readonly units: number; readonly probeDeadline: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ReloadProofOptions {
    /// The gate image the proof machine is started from.
    pub image: String,
    /// The executable of the release installed from `main`.
    pub installed_wrapper: String,
    /// How many transient units the machine holds.
    pub units: f64,
    /// How long the desktop stand-in's own start may take.
    pub probe_deadline: String,
}

/// What:
///  `InstallProofOptions` is what the install proof command line asked for.
/// Why:
///  The older and optional candidate wrapper decide what is installed and removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { readonly image: string; readonly olderWrapper: string; readonly candidateWrapper?: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallProofOptions {
    /// The gate image the proof machine is started from.
    pub image: String,
    /// The build of the release the account had before this one.
    pub older_wrapper: String,
    /// The release the install puts in place,
    /// when the caller names one.
    pub candidate_wrapper: Option<String>,
}

/// What:
///  `option_pairs` collects every name/value pair with the later value winning.
/// Why:
///  Both TypeScript readers advance by two tokens and store into a `Map`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = new Map(); for (let index = 0; index < argv.length; index += 2) { const [name = '', value = ''] = argv.slice(index, index + 2); given.set(name, value); }
/// ```
fn option_pairs(argv: &[String]) -> BTreeMap<String, String> {
    let mut given: BTreeMap<String, String> = BTreeMap::new();
    let mut index: usize = 0;
    while index < argv.len() {
        let name: String = argv.get(index).cloned().unwrap_or_default();
        let value: String = argv.get(index + 1).cloned().unwrap_or_default();
        given.insert(name, value);
        index += 2;
    }
    return given;
}

/// What:
///  `reload_proof_options` reads the reload proof command line.
/// Why:
///  The proof starts a container,
///  so missing required options end the run before any machine exists with the exact usage sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const image = given.get('--image'); const installedWrapper = given.get('--main-wrapper'); if (image === undefined || installedWrapper === undefined) throw new NativeVerificationError('Usage: ...'); return { image, installedWrapper, units: Number(given.get('--units') ?? defaultUnitCount), probeDeadline: given.get('--probe-deadline') ?? defaultProbeDeadline };
/// ```
pub fn reload_proof_options(
    argv: &[String]
) -> Result<ReloadProofOptions, ServiceManagerProofError> {
    let given: BTreeMap<String, String> = option_pairs(argv);
    let image: String = match given.get(IMAGE_OPTION) {
        Some(value) => value.clone(),
        None => return Err(ServiceManagerProofError::new(RELOAD_PROOF_USAGE)),
    };
    let installed_wrapper: String = match given.get(MAIN_WRAPPER_OPTION) {
        Some(value) => value.clone(),
        None => return Err(ServiceManagerProofError::new(RELOAD_PROOF_USAGE)),
    };
    let units_text: &str = given
        .get(UNITS_OPTION)
        .map(String::as_str)
        .unwrap_or(DEFAULT_UNIT_COUNT);
    let units: f64 = parse_javascript_number(units_text).unwrap_or(f64::NAN);
    let probe_deadline: String = given
        .get(PROBE_DEADLINE_OPTION)
        .cloned()
        .unwrap_or_else(|| return String::from(DEFAULT_PROBE_DEADLINE));
    return Ok(ReloadProofOptions {
        image,
        installed_wrapper,
        units,
        probe_deadline,
    });
}

/// What:
///  `install_proof_options` reads the install proof command line.
/// Why:
///  The installed proof refuses missing required options with the exact usage text the TypeScript unit test locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const image = given.get('--image'); const olderWrapper = given.get('--older-wrapper'); if (image === undefined || olderWrapper === undefined) throw new NativeVerificationError('Usage: ...'); return { image, olderWrapper, ...(candidateWrapper === undefined ? {} : { candidateWrapper }) };
/// ```
pub fn install_proof_options(
    argv: &[String]
) -> Result<InstallProofOptions, ServiceManagerProofError> {
    let given: BTreeMap<String, String> = option_pairs(argv);
    let image: String = match given.get(IMAGE_OPTION) {
        Some(value) => value.clone(),
        None => return Err(ServiceManagerProofError::new(INSTALL_PROOF_USAGE)),
    };
    let older_wrapper: String = match given.get(OLDER_WRAPPER_OPTION) {
        Some(value) => value.clone(),
        None => return Err(ServiceManagerProofError::new(INSTALL_PROOF_USAGE)),
    };
    let candidate_wrapper: Option<String> = given.get(CANDIDATE_WRAPPER_OPTION).cloned();
    return Ok(InstallProofOptions {
        image,
        older_wrapper,
        candidate_wrapper,
    });
}
