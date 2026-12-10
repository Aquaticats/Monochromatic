//! Holds what one coverage comparison reads:
//! the sanoid.conf text in file order,
//! the dataset tree one machine measured,
//! the coverage the project decided with the section text it writes,
//! and the sentences a correction prints.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sanoid_section.rs`:
//!   one section and one setting,
//!   the words sanoid reads a toggle as,
//!   and the text a person pastes.
//! - `sanoid_conf_reading.rs`:
//!   a configuration text's sections in file order and the reasons one cannot
//!   be proved.
//! - `measured_dataset_tree.rs`:
//!   the datasets one machine measured,
//!   their ancestry,
//!   their mount points and the dataset that holds a path.
//! - `decided_coverage.rs`:
//!   the recursive ancestor,
//!   the template and the eight exclusions the project decided,
//!   and the text that writes them.
//! - `coverage_words.rs`:
//!   the corrections and the sentences that read a measured value.
//! - `coverage_facts.rs`:
//!   what one coverage comparison is asked with,
//!   and the check's stable name in a report line.
//! - `coverage_settings_not_modelled.rs`:
//!   the settings a relevant section writes that this build cannot judge,
//!   which leave the coverage unproved rather than passed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const generated = generatedText(decidedCoverage());
//! const coverage = checkCoverage(facts);   // { outcome, findings, unproved }
//! const scope = checkSpaceGuardScope(guard); // { outcome, lines }
//! ```
/// One `sanoid.conf` section,
/// one setting,
/// the toggle words and the text a
/// correction adds.
pub mod sanoid_section;

/// A configuration text's sections in file order and its refusals.
pub mod sanoid_conf_reading;

/// The datasets one machine measured and their ancestry.
pub mod measured_dataset_tree;

/// The coverage the project decided and the text that writes it.
pub mod decided_coverage;

/// The corrections and the sentences that read a measured value.
pub mod coverage_words;

/// What one coverage comparison is asked with,
/// and the check's stable name.
pub mod coverage_facts;

/// The settings a relevant section writes that this build cannot judge.
pub mod coverage_settings_not_modelled;

/// The healthy facts every control in this folder changes one field at a time,
/// never part of the release executable.
#[cfg(test)]
#[path = "coverage_test_facts.rs"]
pub(crate) mod coverage_test_facts;

/// The comparison of a measured tree and configuration with the decision.
pub use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::coverage_facts::{
    COVERAGE_CHECK_NAME,
    CoverageFacts,
};

/// The corrections and the sentences that read a measured value.
pub use coverage_words::{
    AUTO_SNAPSHOT_OFF,
    AUTO_SNAPSHOT_PROPERTY,
    marker_correction,
    mountpoint_words,
};

/// The decided coverage and the text that writes it.
pub use decided_coverage::{
    CoverageDecision,
    Exclusion,
    ExclusionMount,
    GENERATED_HEADER,
    RECURSIVE_ROOT,
    TEMPLATE,
    decided_coverage,
    exclusion_section,
    generated_text,
    root_section,
    sections_of,
};

/// The datasets one machine measured and their ancestry.
pub use measured_dataset_tree::{
    MeasuredDataset,
    MeasuredTree,
    has_path_mountpoint,
    is_under,
};

/// A configuration text's sections,
/// its duplicates and its refusals.
pub use sanoid_conf_reading::{
    ConfigRefusal,
    DuplicateKey,
    ReadConfig,
    ReadSection,
    ReadSetting,
    SettingLookup,
    read_sanoid_conf,
};

/// One section,
/// one setting and the words sanoid reads a toggle as.
pub use sanoid_section::{
    AUTOSNAP_NO,
    AUTOSNAP_SETTING,
    FALSE_WORDS,
    PATH_SETTING,
    PROCESS_CHILDREN_ONLY_SETTING,
    RECURSIVE_SETTING,
    RECURSIVE_YES,
    RECURSIVE_ZFS,
    Recursion,
    SKIP_CHILDREN_SETTING,
    SanoidSection,
    SanoidSetting,
    TEMPLATE_SETTING,
    TRUE_WORDS,
    is_false_word,
    is_true_word,
    recursion_of,
    render_section,
    render_sections,
};
