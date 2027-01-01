//! What:
//!  Validation of the options object of the `worktree-place` policy.
//! Why:
//!  The policy reader validates every policy's options and stays under the file-size limit;
//!  this policy's one option is a repository-relative folder,
//!  checked by the same rules as a `rulesFile` name so it cannot point outside the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // worktreePlaceOptions(value, path) returns WorktreePlaceOptions or throws ConfigError naming the key.
//! ```

/// The error type that names the offending configuration key.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::rejected_settings::ConfigError;
/// The check of a repository-relative path and the words of each refusal.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::the_rules_file_option::{
    check_rules_file,
    rules_file_refusal_reason,
};
/// The typed settings of the policy and the defaults a missing key keeps.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    PolicyConfig,
    WorktreePlaceOptions,
};
/// The shared value readers.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_readers_over_json_values::{
    member_keys,
    member_path,
    text,
    wrong_kind,
};
/// The repository's JSONC value type,
/// which the reader walks directly.
use monochromatic_jsonc_edit::JsoncValue;

/// What:
///  Validate the options object of `worktree-place`.
/// Why:
///   The place is a folder inside the repository,
///  so an absolute path,
///  a drive,
///  a backslash or a `..` component is refused by key with the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreePlaceOptions(value: JsoncValue, path: string): WorktreePlaceOptions;
/// ```
pub fn worktree_place_options(
    value: &JsoncValue,
    path: &str,
) -> Result<WorktreePlaceOptions, ConfigError> {
    let Some(entries) = value.entries() else {
        return Err(wrong_kind(value, path, "an options object"));
    };
    let keys: Vec<String> = member_keys(entries, path)?;
    let mut options: WorktreePlaceOptions = PolicyConfig::defaults().worktree_place;
    for (index, key) in keys.iter().enumerate() {
        let key_path: String = member_path(path, key.as_str());
        let member: &JsoncValue = &entries[index].value;
        if key == "place" {
            let place: String = text(member, key_path.as_str())?;
            if let Err(refusal) = check_rules_file(place.as_str()) {
                return Err(ConfigError::new(
                    format!(
                        "Configuration key {key_path} {}.",
                        rules_file_refusal_reason(refusal)
                    )
                    .as_str(),
                ));
            }
            options.place = place;
        } else {
            return Err(ConfigError::new(
                format!("Unknown configuration key: {key_path}. Accepted options: place.").as_str(),
            ));
        }
    }
    return Ok(options);
}
