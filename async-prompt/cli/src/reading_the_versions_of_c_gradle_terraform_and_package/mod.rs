//! What:
//! Reads the values and versions of the four tool-version segments that need code beside a configuration entry:
//! `c` (three compilers tried in turn,
//! and which answered),
//! `gradle` (a file read,
//! no command),
//! `terraform` (the workspace,
//! and `tofu` when `terraform` is missing),
//! and `package` (a manifest reader for each ecosystem).
//! Why:
//! The design's section "Segments and where their values come from" names these four as needing code,
//! and each follows Starship 1.28.0's source for what it reads and shows.
//! This folder uses only `reading_what_is_known_at_once`,
//! and the link in its `uses` folder says so.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `what_the_working_folder_holds.rs`:
//!   Starship's direct-folder scan of file names,
//!   folders and extensions.
//! - `reading_a_file_with_starships_bounds.rs`:
//!   reads a file without blocking and within Starship's size bound.
//! - `reading_a_current_folder_file.rs`:
//!   reads a direct file after the scan sees its name.
//! - `finding_a_program_on_the_search_path.rs`:
//!   finds an executable program on the snapshot's `PATH`.
//! - `children_the_caller_can_end.rs`:
//!   the shared switch that ends every running child.
//! - `running_a_child_command.rs`:
//!   runs one child with null input,
//!   pipes,
//!   the snapshot environment,
//!   a time limit and the end switch.
//! - `trying_tool_commands_in_order.rs`:
//!   runs a list of commands and returns the first successful one.
//! - `cleaning_a_package_version.rs`:
//!   Starship's shared package version cleanup.
//! - `reading_the_c_compiler_version.rs`:
//!   the C compiler version and compiler name.
//! - `reading_the_gradle_version.rs`:
//!   the Gradle wrapper properties version.
//! - `reading_the_terraform_workspace.rs`:
//!   the Terraform workspace without a command.
//! - `reading_the_terraform_version.rs`:
//!   the Terraform or OpenTofu version from the two commands.
//! - `reading_the_cargo_toml_version.rs`:
//!   the Cargo manifest's package or workspace version.
//! - `reading_the_nimble_version.rs`:
//!   the Nimble package version from `nimble dump --json`.
//! - `reading_the_package_json_version.rs`:
//!   the Node manifest's version with private and placeholder rules.
//! - `reading_the_deno_or_jsr_version.rs`:
//!   the Deno and JSR manifest versions.
//! - `reading_the_pyproject_toml_version.rs`:
//!   the Python project version and hatchling dynamic version.
//! - `reading_the_setup_cfg_version.rs`:
//!   the Python setup metadata version.
//! - `reading_versions_from_json_manifests.rs`:
//!   the Composer and vpkg versions.
//! - `reading_the_gradle_manifest_version.rs`:
//!   the Gradle properties and build script versions.
//! - `reading_the_maven_pom_version.rs`:
//!   the Maven root version element.
//! - `reading_the_yaml_manifest_versions.rs`:
//!   the Helm,
//!   Shard,
//!   Daml,
//!   Dart and Galaxy versions.
//! - `reading_the_small_text_manifest_versions.rs`:
//!   the Julia,
//!   Elixir,
//!   Meson,
//!   V,
//!   Scala,
//!   R and Zig manifest versions.
//! - `reading_the_package_version.rs`:
//!   tries every manifest getter in Starship's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_versions_of_c_gradle_terraform_and_package/index.ts
//! export * from './what_the_working_folder_holds';
//! export * from './reading_a_file_with_starships_bounds';
//! export * from './reading_a_current_folder_file';
//! export * from './finding_a_program_on_the_search_path';
//! export * from './children_the_caller_can_end';
//! export * from './running_a_child_command';
//! export * from './trying_tool_commands_in_order';
//! export * from './cleaning_a_package_version';
//! export * from './reading_the_c_compiler_version';
//! export * from './reading_the_gradle_version';
//! export * from './reading_the_terraform_workspace';
//! export * from './reading_the_terraform_version';
//! export * from './reading_the_cargo_toml_version';
//! export * from './reading_the_nimble_version';
//! export * from './reading_the_package_json_version';
//! export * from './reading_the_deno_or_jsr_version';
//! export * from './reading_the_pyproject_toml_version';
//! export * from './reading_the_setup_cfg_version';
//! export * from './reading_versions_from_json_manifests';
//! export * from './reading_the_gradle_manifest_version';
//! export * from './reading_the_maven_pom_version';
//! export * from './reading_the_yaml_manifest_versions';
//! export * from './reading_the_small_text_manifest_versions';
//! export * from './reading_the_package_version';
//! ```

/// What:
/// Starship's direct-folder scan of file names,
/// folder names and extensions.
/// Why:
/// Manifest presence checks go through this scan before any read.
pub mod what_the_working_folder_holds;

/// What:
/// Reads a file with Starship's non-blocking open and size precautions.
/// Why:
/// Every manifest and properties read uses these precautions.
pub mod reading_a_file_with_starships_bounds;

/// What:
/// Reads a named direct file after the folder scan sees it.
/// Why:
/// Starship's `read_file_from_pwd` combines the scan with a bounded read.
pub mod reading_a_current_folder_file;

/// What:
/// Finds a program on the snapshot's `PATH`.
/// Why:
/// A child is started by its resolved path,
/// never by a bare name.
pub mod finding_a_program_on_the_search_path;

/// What:
/// The shared switch that ends running children.
/// Why:
/// The caller ends a slow reading when a command starts or a new prompt appears.
pub mod children_the_caller_can_end;

/// What:
/// Runs one child command with Starship's precautions and the caller's end switch.
/// Why:
/// Every tool-version command goes through this runner.
pub mod running_a_child_command;

/// What:
/// Runs a list of commands and returns the first successful output.
/// Why:
/// `c` and `terraform` each have two or three fallback commands.
pub mod trying_tool_commands_in_order;

/// What:
/// Starship's shared package version cleanup.
/// Why:
/// Every package manifest's raw version passes through it.
pub mod cleaning_a_package_version;

/// What:
/// Reads the C compiler version and compiler name in Starship's order.
/// Why:
/// The `c` segment tries `cc`,
/// `gcc` and `clang` and shows which answered.
pub mod reading_the_c_compiler_version;

/// What:
/// Reads the Gradle wrapper version from its properties file.
/// Why:
/// The `gradle` segment runs no command.
pub mod reading_the_gradle_version;

/// What:
/// Reads the Terraform workspace without running a command.
/// Why:
/// Starship's default Terraform text needs only the workspace.
pub mod reading_the_terraform_workspace;

/// What:
/// Reads the Terraform or OpenTofu version from the two commands.
/// Why:
/// Starship runs them only when a format asks for the version.
pub mod reading_the_terraform_version;

/// What:
/// Reads the package version from `Cargo.toml`.
/// Why:
/// `Cargo.toml` is the first manifest in Starship's package order.
pub mod reading_the_cargo_toml_version;

/// What:
/// Reads the Nimble package version through `nimble dump --json`.
/// Why:
/// It is the one package getter that starts a child command.
pub mod reading_the_nimble_version;

/// What:
/// Reads the package version from `package.json`.
/// Why:
/// It carries Starship's private and placeholder rules.
pub mod reading_the_package_json_version;

/// What:
/// Reads the package version from the Deno and JSR manifests.
/// Why:
/// Four names share Starship's fourth package getter.
pub mod reading_the_deno_or_jsr_version;

/// What:
/// Reads the package version from `pyproject.toml`.
/// Why:
/// It covers PEP 621 static,
/// hatchling dynamic and Poetry versions.
pub mod reading_the_pyproject_toml_version;

/// What:
/// Reads the package version from `setup.cfg`.
/// Why:
/// It is the sixth manifest in Starship's package order.
pub mod reading_the_setup_cfg_version;

/// What:
/// Reads the package versions from `composer.json` and `vpkg.json`.
/// Why:
/// Both are strict JSON manifests sharing one reader.
pub mod reading_versions_from_json_manifests;

/// What:
/// Reads the package version from `gradle.properties` or a Gradle build script.
/// Why:
/// Starship reads those three files in order.
pub mod reading_the_gradle_manifest_version;

/// What:
/// Reads the package version from `pom.xml`.
/// Why:
/// It ignores a property reference and reads only the root version element.
pub mod reading_the_maven_pom_version;

/// What:
/// Reads the package versions from the five YAML manifests.
/// Why:
/// All five share the first-document `version` key.
pub mod reading_the_yaml_manifest_versions;

/// What:
/// Reads the package versions from the seven small text manifests.
/// Why:
/// Each has its own line or assignment pattern in Starship.
pub mod reading_the_small_text_manifest_versions;

/// What:
/// Tries every package manifest getter in Starship's order.
/// Why:
/// This is the one entry point the `package` segment calls.
pub mod reading_the_package_version;
