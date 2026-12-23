//! What:
//! Reads a package's version from every manifest Starship 1.28.0's package module reads,
//! trying the getters in Starship's order and returning the first that answers.
//! Why:
//! The package segment shows a version only when one of the manifests names it,
//! and the order decides which manifest wins when a folder holds several.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readThePackageVersion(folder: string, machine: MachineThePromptRunsOn, displayPrivate: boolean, timeoutMs: number, cancellation: ChildCancellation): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Every manifest getter takes the same working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a monotonic clock point,
/// and `SystemTime`,
/// a wall-clock point.
/// Why:
/// The Nimble getter's child command receives the caller's time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the switch that ends running children.
/// Why:
/// The Nimble getter's child must end when the caller ends its children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and search path.
/// Why:
/// The Nimble getter runs its command inside that snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the Cargo manifest getter.
/// What:
/// `read_the_cargo_toml_version` reads `[package].version` or the workspace package version.
/// Why:
/// `Cargo.toml` is the first manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheCargoTomlVersion } from './reading_the_cargo_toml_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_cargo_toml_version::read_the_cargo_toml_version;

/// Import the Nimble manifest getter.
/// What:
/// `read_the_nimble_version` runs `nimble dump --json` when a `.nimble` file is present.
/// Why:
/// The Nimble getter is the second manifest Starship tries and its only command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheNimbleVersion } from './reading_the_nimble_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_nimble_version::read_the_nimble_version;

/// Import the Node manifest getter.
/// What:
/// `read_the_package_json_version` reads `package.json` with Starship's private and placeholder rules.
/// Why:
/// `package.json` is the third manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readThePackageJsonVersion } from './reading_the_package_json_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_package_json_version::read_the_package_json_version;

/// Import the Deno and JSR manifest getter.
/// What:
/// `read_the_deno_or_jsr_version` reads the first readable of `deno.json`,
/// `deno.jsonc`,
/// `jsr.json`,
/// `jsr.jsonc`.
/// Why:
/// Those four names share the fourth place in Starship's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheDenoOrJsrVersion } from './reading_the_deno_or_jsr_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_deno_or_jsr_version::read_the_deno_or_jsr_version;

/// Import the Python project getter.
/// What:
/// `read_the_pyproject_toml_version` reads PEP 621 or Poetry versions and hatchling dynamic versions.
/// Why:
/// `pyproject.toml` is the fifth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readThePyprojectTomlVersion } from './reading_the_pyproject_toml_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_pyproject_toml_version::read_the_pyproject_toml_version;

/// Import the Python setup metadata getter.
/// What:
/// `read_the_setup_cfg_version` reads `[metadata].version`,
/// ignoring dynamic markers.
/// Why:
/// `setup.cfg` is the sixth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheSetupCfgVersion } from './reading_the_setup_cfg_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_setup_cfg_version::read_the_setup_cfg_version;

/// Import the Composer manifest getter.
/// What:
/// `read_the_composer_version` reads `composer.json`'s string version.
/// Why:
/// `composer.json` is the seventh manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheComposerVersion } from './reading_versions_from_json_manifests.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_versions_from_json_manifests::read_the_composer_version;

/// Import the Gradle manifest getter.
/// What:
/// `read_the_gradle_manifest_version` reads `gradle.properties` or the two Gradle build scripts.
/// Why:
/// Those Gradle manifests share the eighth place in Starship's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheGradleManifestVersion } from './reading_the_gradle_manifest_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_gradle_manifest_version::read_the_gradle_manifest_version;

/// Import the Julia project getter.
/// What:
/// `read_the_julia_project_version` reads `Project.toml`'s top-level version.
/// Why:
/// `Project.toml` is the ninth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheJuliaProjectVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_julia_project_version;

/// Import the Elixir project getter.
/// What:
/// `read_the_mix_version` reads `mix.exs`'s `version: "..."` line.
/// Why:
/// `mix.exs` is the tenth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheMixVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_mix_version;

/// Import the YAML manifest getter.
/// What:
/// `read_yaml_manifest_version` reads the first document's string version.
/// Why:
/// The Helm chart,
/// Shard,
/// Daml,
/// Dart and Galaxy manifests all share this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readYamlManifestVersion } from './reading_the_yaml_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_yaml_manifest_versions::read_yaml_manifest_version;

/// Import the Maven getter.
/// What:
/// `read_the_maven_pom_version` reads `pom.xml`'s root-level version text.
/// Why:
/// `pom.xml` is the twelfth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheMavenPomVersion } from './reading_the_maven_pom_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_maven_pom_version::read_the_maven_pom_version;

/// Import the Meson getter.
/// What:
/// `read_the_meson_build_version` reads `meson.build`'s project version.
/// Why:
/// `meson.build` is the thirteenth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheMesonBuildVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_meson_build_version;

/// Import the V language module getter.
/// What:
/// `read_the_vmod_version` reads `v.mod`'s single-quoted version line.
/// Why:
/// `v.mod` is the fifteenth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheVmodVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_vmod_version;

/// Import the vpkg getter.
/// What:
/// `read_the_vpkg_version` reads `vpkg.json`'s string version.
/// Why:
/// `vpkg.json` is the sixteenth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheVpkgVersion } from './reading_versions_from_json_manifests.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_versions_from_json_manifests::read_the_vpkg_version;

/// Import the Scala build getter.
/// What:
/// `read_the_sbt_version` reads `build.sbt`'s version assignment.
/// Why:
/// `build.sbt` is the seventeenth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheSbtVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_sbt_version;

/// Import the R package getter.
/// What:
/// `read_the_rlang_version` reads `DESCRIPTION`'s `Version:` line.
/// Why:
/// `DESCRIPTION` is the twentieth manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheRlangVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_rlang_version;

/// Import the Zig manifest getter.
/// What:
/// `read_the_zig_version` reads `build.zig.zon`'s `.version = "..."` line.
/// Why:
/// `build.zig.zon` is the last manifest Starship tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheZigVersion } from './reading_the_small_text_manifest_versions.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_zig_version;

/// What:
/// Reads the package version from the first manifest Starship 1.28.0's package module answers from.
/// `Option<String>` is either the owned shown version or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no manifest gives a version".
/// Why:
/// The worker needs one call that follows all of Starship's ordered manifest getters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readThePackageVersion(folder: string, machine: MachineThePromptRunsOn, displayPrivate: boolean, timeout: number, cancellation: ChildCancellation): string | undefined
/// ```
pub fn read_the_package_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    display_private: bool,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<String> {
    // What:
    // `Some(...)` wraps each getter's present answer;
    // the `?` after each call returns it from the function, and the `if let` runs the next getter only when the earlier gave `None`.
    // Why:
    // Starship's vector of twenty-two getters uses `find_map` in exactly this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const getter of getters) { const v = getter(...); if (v !== undefined) return v; }
    // ```
    if let Some(version) = read_the_cargo_toml_version(working_folder) {
        return Some(version);
    }
    if let Some(version) =
        read_the_nimble_version(working_folder, machine, timeout, cancellation)
    {
        return Some(version);
    }
    if let Some(version) = read_the_package_json_version(working_folder, display_private) {
        return Some(version);
    }
    if let Some(version) = read_the_deno_or_jsr_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_pyproject_toml_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_setup_cfg_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_composer_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_gradle_manifest_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_julia_project_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_mix_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_yaml_manifest_version(working_folder, "Chart.yaml") {
        return Some(version);
    }
    if let Some(version) = read_the_maven_pom_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_meson_build_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_yaml_manifest_version(working_folder, "shard.yml") {
        return Some(version);
    }
    if let Some(version) = read_the_vmod_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_vpkg_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_the_sbt_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_yaml_manifest_version(working_folder, "daml.yaml") {
        return Some(version);
    }
    if let Some(version) = read_yaml_manifest_version(working_folder, "pubspec.yaml") {
        return Some(version);
    }
    if let Some(version) = read_the_rlang_version(working_folder) {
        return Some(version);
    }
    if let Some(version) = read_yaml_manifest_version(working_folder, "galaxy.yml") {
        return Some(version);
    }
    if let Some(version) = read_the_zig_version(working_folder) {
        return Some(version);
    }
    return None;
}
