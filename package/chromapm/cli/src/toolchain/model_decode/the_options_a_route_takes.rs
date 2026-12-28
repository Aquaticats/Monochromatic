//! What:
//! The `options` object of a plan or lock entry:
//! the Rust components and targets,
//! the `cargo` features and whether the default ones are off,
//! the release asset pattern and its tag prefix,
//! the builds npm may run,
//! the Android packages,
//! the postinstall step,
//! the bin aliases and the bootstrap a PyPI wheel needs.
//! Why:
//! Every option is optional and every key is known,
//! so a misspelled key is refused with its path rather than ignored,
//! and a tag prefix is checked here because it is the start of a release tag.
//! A caller imports from `model_decode` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeOptions(scope: 'repo' | 'global', value: unknown, path: string): Options;
//! ```

/// Imports the JSON value the options object is read from.
use serde_json::Value;

/// Imports the model types an option is read into.
use super::super::model::{
    Bootstrap,
    Options,
};
/// Imports the decoding checks this file shares with its siblings.
use super::super::model_decode_support::{
    DecodeResult,
    as_bool,
    as_nonempty_text,
    as_object,
    as_text,
    as_text_list,
    reject_unknown_keys,
};
/// Imports `ScopeKind` from `super::super::scope`,
/// the scope whose plan a refused alias names the repair for.
use super::super::scope::ScopeKind;
/// Imports the check that a bin alias is one plain program name.
use super::super::segment::check_bin_name;

/// Imports the postinstall step an entry may declare,
/// and the check that a tag prefix may be the start of a release tag.
use super::a_request_and_its_postinstall::{
    decode_postinstall,
    is_tag_character,
};
/// What:
/// Whether `text` is a relative archive path with no `..`,
/// no empty segment and no NUL,
/// made only of `/` separators.
/// Why:
/// The value becomes a path inside a `.deb`'s data archive and its basename becomes a file name in the
/// version directory,
/// so a leading `/` or a `..` segment would leave that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRelativeArchivePath(text: string): boolean {
///   return !text.startsWith('/') && !text.includes('\0') && text.split('/').every((part) => part !== '' && part !== '.' && part !== '..');
/// }
/// ```
fn is_relative_archive_path(text: &str) -> bool {
    if text.starts_with('/') || text.contains('\0') {
        return false;
    }
    for part in text.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return false;
        }
    }
    return true;
}

/// The options object at `path`.
pub(super) fn decode_options(
    scope: ScopeKind,
    value: &Value,
    path: &str,
) -> DecodeResult<Options> {
    let map = as_object(value, path)?;
    reject_unknown_keys(
        map,
        &[
            "rustComponents",
            "rustTargets",
            "rustupDefault",
            "cargoFeatures",
            "cargoNoDefaultFeatures",
            "asset",
            "tagPrefix",
            "allowBuilds",
            "androidPackages",
            "systemPackage",
            "postinstall",
            "binAliases",
            "bootstrap",
            "debProgram",
        ],
        path,
    )?;
    let mut options: Options = Options::default();
    if let Some(list) = map.get("rustComponents") {
        options.rust_components = Some(as_text_list(list, &format!("{path}.rustComponents"))?);
    }
    if let Some(list) = map.get("rustTargets") {
        options.rust_targets = Some(as_text_list(list, &format!("{path}.rustTargets"))?);
    }
    // What: read the `rustupDefault` switch when the row writes it,
    //  refusing it anywhere but the machine-global scope.
    // Why: a checkout must not change a setting of the whole account,
    //  and a global row asks for its toolchain to be rustup's default with this switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('rustupDefault' in map) {
    //   const path = `${path}.rustupDefault`;
    //   const wanted = asBool(map.rustupDefault, path);
    //   if (scope !== 'global') throw new Error(theDefaultOptionRefusal(path));
    //   options.rustupDefault = wanted;
    // }
    // ```
    if let Some(flag) = map.get("rustupDefault") {
        let rustup_default_path: String = format!("{path}.rustupDefault");
        let wanted: bool = as_bool(flag, &rustup_default_path)?;
        if scope != ScopeKind::Global {
            return Err(
                super::super::install_rust_android::the_default_option_refusal(
                    &rustup_default_path,
                ),
            );
        }
        options.rustup_default = wanted;
    }
    if let Some(list) = map.get("cargoFeatures") {
        options.cargo_features = Some(as_text_list(list, &format!("{path}.cargoFeatures"))?);
    }
    // What: read the `cargoNoDefaultFeatures` switch when the row writes it.
    // Why: a `cargo-binstall` row that sets it is compiled with its default features off,
    //  and a row that leaves it out reads the same as one that writes `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('cargoNoDefaultFeatures' in map) options.cargoNoDefaultFeatures = asBoolean(map.cargoNoDefaultFeatures, `${path}.cargoNoDefaultFeatures`);
    // ```
    if let Some(flag) = map.get("cargoNoDefaultFeatures") {
        options.cargo_no_default_features =
            as_bool(flag, &format!("{path}.cargoNoDefaultFeatures"))?;
    }
    if let Some(pattern) = map.get("asset") {
        options.asset = Some(as_nonempty_text(pattern, &format!("{path}.asset"))?);
    }
    if let Some(prefix) = map.get("tagPrefix") {
        let prefix_path: String = format!("{path}.tagPrefix");
        let text: String = as_nonempty_text(prefix, &prefix_path)?;
        if !text.chars().all(is_tag_character) {
            return Err(format!(
                "{prefix_path}: {text:?} may hold only letters, digits, '.', '_' and '-' (it is the start of a release tag)"
            ));
        }
        options.tag_prefix = Some(text);
    }
    if let Some(list) = map.get("allowBuilds") {
        options.allow_builds = Some(as_text_list(list, &format!("{path}.allowBuilds"))?);
    }
    if let Some(list) = map.get("androidPackages") {
        options.android_packages = Some(as_text_list(list, &format!("{path}.androidPackages"))?);
    }
    if let Some(package) = map.get("systemPackage") {
        let package_path: String = format!("{path}.systemPackage");
        let name: String = as_nonempty_text(package, &package_path)?;
        let valid: bool = name
            .as_bytes()
            .first()
            .is_some_and(|byte| return byte.is_ascii_alphanumeric())
            && name.bytes().all(|byte| {
                return byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'_' | b'-');
            });
        if !valid {
            return Err(format!(
                "{package_path}: {name:?} must be one distribution package name"
            ));
        }
        options.system_package = Some(name);
    }
    if let Some(step) = map.get("postinstall") {
        options.postinstall = Some(decode_postinstall(step, &format!("{path}.postinstall"))?);
    }
    if let Some(aliases) = map.get("binAliases") {
        let alias_path: String = format!("{path}.binAliases");
        let alias_map = as_object(aliases, &alias_path)?;
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (alias, primary) in alias_map {
            let primary_path: String = format!("{alias_path}.{alias}");
            let primary_name: String = as_nonempty_text(primary, &primary_path)?;
            for name in [alias, &primary_name] {
                if let Err(message) = check_bin_name(scope, name) {
                    return Err(format!("{primary_path}: {message}"));
                }
            }
            pairs.push((alias.clone(), primary_name));
        }
        options.bin_aliases = Some(pairs);
    }
    if let Some(program) = map.get("debProgram") {
        let program_path: String = format!("{path}.debProgram");
        let text: String = as_nonempty_text(program, &program_path)?;
        if !is_relative_archive_path(&text) {
            return Err(format!(
                "{program_path}: {text:?} must be a relative path of plain segments, like usr/local/bin/program"
            ));
        }
        options.deb_program = Some(text);
    }
    if let Some(bootstrap) = map.get("bootstrap") {
        let boot_path: String = format!("{path}.bootstrap");
        let boot_map = as_object(bootstrap, &boot_path)?;
        reject_unknown_keys(boot_map, &["requiresTool", "distribution"], &boot_path)?;
        let Some(distribution) = boot_map.get("distribution") else {
            return Err(format!("{boot_path}.distribution is required"));
        };
        let distribution_text: String =
            as_text(distribution, &format!("{boot_path}.distribution"))?;
        if distribution_text != "wheel" && distribution_text != "standalone-binary" {
            return Err(format!(
                "{boot_path}.distribution must be \"wheel\" or \"standalone-binary\""
            ));
        }
        let requires_tool: Option<String> = match boot_map.get("requiresTool") {
            Some(tool) => Some(as_nonempty_text(
                tool,
                &format!("{boot_path}.requiresTool"),
            )?),
            None => None,
        };
        options.bootstrap = Some(Bootstrap {
            requires_tool,
            distribution: distribution_text,
        });
    }
    return Ok(options);
}
