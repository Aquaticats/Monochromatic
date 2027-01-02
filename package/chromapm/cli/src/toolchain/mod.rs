//! What:
//! The toolchain half of `chromapm`:
//! the plan and lock files,
//! and the commands that read,
//! check,
//! install
//!           and update what they describe (`install --lockfile-only`,
//! `install --lockfile-only --frozen-lockfile`,
//! `install`,
//! `list`,
//! `update`,
//! `bin`).
//! Why:
//! chromapm owns the toolchain plan (`chromapm.plan.jsonc`,
//! written by people) and the lock
//!           (`chromapm.lock.json`,
//! written only here),
//! so the modules live together under one directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // toolchain/index.ts
//! export * from './model.ts';
//! export * from './plan.ts';
//! export * from './lock.ts';
//! ```

/// The newest finished copy of a repository-published tool across both toolchain roots.
pub mod across_roots;

/// The two install options that write failed tools and hold back their lock rows.
pub mod a_failed_tool_keeps_its_old_row;

/// The plan and lock agreement validator and the offline projection.
pub mod agree;

/// The cache,
/// store and build folders of the package managers.
pub mod cache_folders;

/// `bin`:
/// the program directories as JSON.
pub mod bin_paths;

/// Judging manifest bytes against the workspace catalog for the Git wrapper.
mod catalog_specifiers;

/// The command-line grammar and dispatch of the toolchain verbs.
pub mod commands;

/// The declared grammar of every toolchain verb:
/// its name,
/// visible aliases and argument builder,
/// re-exported by `commands`.
mod verb_grammar;

/// The declared grammar of the verbs that answer a question another program asks.
mod verb_grammar_of_questions_other_programs_ask;

/// The bundle of seams every provider,
/// observer and resolver receives.
pub mod context;

/// The nouns beside the counts in command summaries.
mod counted_nouns;

/// The error type and its exit codes.
pub mod error;

/// The exposure directory,
/// postinstall links and postinstall commands.
pub mod exposure;

/// SHA-256 helpers.
pub mod hash;

/// The digest bytes used by download and cache verification.
#[cfg(test)]
mod hash_tests;

/// The network seam:
/// the trait and its bounds,
/// the real client over `hyper`,
/// and the clients that refuse.
/// Each client lives in a file of its own under `src/toolchain/http/`.
pub mod http;

/// The switch from a tool's route to its installer.
pub mod install;

/// The `archive` route.
pub mod install_archive;

/// The `deb` route.
pub mod install_deb;

/// The `ar` and `data.tar` reader of a Debian package.
mod deb_archive;

/// The unit tests of the `deb` route and its package reader.
#[cfg(test)]
mod install_deb_tests;

/// The `bin-sourced` route.
pub mod install_bin;

/// The cargo routes.
pub mod install_cargo;

/// What a build from a Git source leaves at the version's name,
/// and when that build counts as finished.
pub mod cargo_git;

/// What an `install` argument names:
/// an id the plan holds,
/// or a request to add to the plan,
/// with its route and its binaries.
pub mod install_argument;

/// Appending entries to the plan's text with its comments,
/// trailing commas and order kept.
pub mod plan_insert;

/// Setting one plan entry's request to another request,
/// with every other byte of the file kept.
pub mod plan_request_rewrite;

/// Where `cargo-binstall` tools live,
/// and which version of a repository-published one runs.
pub mod cargo_installs;

/// The routes through pnpm,
/// uv and go.
pub mod install_managers;

/// What this tool installed for a row through a manager,
/// and the retirement of it when the row leaves.
pub mod manager_installs;

/// Reads of other folders run side by side on the process's bounded blocking pool.
mod the_reads_of_other_folders_side_by_side;

/// The Rust toolchain and Android SDK routes.
pub mod install_rust_android;

/// Downloads,
/// extraction and links shared by the installers.
pub mod install_support;

/// What:
/// The directory this run reads as this account's process table,
/// which a build made for controls takes from a variable of its own.
/// Why:
/// The staging of an archive and the cleanup of a version directory both read a process's record,
/// and a control that drives the built program poses a process this machine has none of through this one seam
/// (`test-seams`;
/// `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theProcessTable } from './the-process-table-this-run-reads.ts';
/// ```
pub(crate) mod the_process_table_this_run_reads;

/// The staging directory and completion marker of an archive install.
pub mod archive_staging;

/// The pnpm relink of a copied folder,
/// which the background worker runs.
mod background_package_relink;
/// The repair library's two calls behind that relink,
/// on the one system the library is written for.
#[cfg(target_os = "linux")]
mod background_package_relink_library;
/// The background fetch record,
/// its lock and error,
/// and the worker process.
mod fetch_record;
/// The record lock and the one place that starts a worker.
mod fetch_scheduling;
/// The worker process of a background fetch.
mod fetch_worker;
/// Starts the fetch worker as a detached process.
mod start_the_fetch_worker;
/// The `.modules.yaml` virtual store check of a copied folder.
mod the_virtual_store_a_copied_folder_names;

/// The per-tree launcher for repository-published tools.
pub mod launcher;

/// `use`:
/// switch a tool's program link to a build of the checkout,
/// or back to the released program.
pub mod use_program;

/// The check that a launcher's records never lead back to the launcher or in a circle,
/// so a launcher never starts itself.
pub mod launcher_chain;

/// Whether a path is unreachable because the repository's link to the 860 drive dangles,
/// by asking the installed check once.
pub mod repository_link_cause;

/// What a launcher runs when its record's program is gone:
/// the program under `current`,
/// or the sentence that names both versions and the command that fixes it.
pub mod launcher_current_link;

/// Which `chromapm` a launcher is a copy of:
/// the newest installed one,
/// or the running program when it belongs to no install.
pub mod launcher_source;

/// Where tools install and how their binaries are found.
pub mod layout;

/// The link `~/.local/bin/chromapm` makes to the newest installed copy,
/// and the folders a new terminal begins with.
pub mod the_link_that_puts_chromapm_on_a_new_terminals_path;

/// Reading a scope's plan and lock together.
pub mod load;

/// The check that every declared bin name fits the longest name the exposure folder's file system holds.
mod the_bin_names_the_exposure_folder_can_hold;

/// The record of which declared programs an archive install placed,
/// and the question a finished copy answers with it.
pub mod the_programs_a_finished_install_recorded;

/// What:
/// The answer to that check's one question,
/// the folder's name limit,
/// which a build made for controls can plant.
/// Why:
/// The check's claim is that the limit is the file system's,
/// and a control cannot make this machine's file system answer anything but 255 bytes without a mount.
/// A shipped build holds no plant at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantingTheFoldersNameLimit } from './a-control-plants-a-name-limit.ts';
/// ```
mod a_control_plants_a_name_limit;
/// Re-exports the plant a control makes for its own thread.
#[cfg(test)]
pub(crate) use self::a_control_plants_a_name_limit::planting_the_folders_name_limit;

/// The lock file:
/// build,
/// render,
/// parse,
/// digest.
pub mod lock;

/// `install --lockfile-only` and `install --lockfile-only --frozen-lockfile`.
pub mod lock_cmd;

/// The shared data model and its JSON decoding.
pub mod model;

/// Decoding the plan and lock JSON into the model.
pub mod model_decode;

/// The checks the decoders share.
pub mod model_decode_support;

/// Encoding the model back to JSON in the lock's key order.
pub mod model_encode;

/// What is installed now,
/// per route,
/// and the status report.
pub mod observe;

/// Cargo's own install record (`.crates.toml`) as crate,
/// version and binaries.
pub mod cargo_record;

/// Finding the old copies of this repository's own tools in the shared cargo bin directory,
/// and deciding which links move and which copies go.
pub mod old_copies;

/// Carrying out the plan for the old copies:
/// re-point the links,
/// then remove the copy and its cargo record.
pub mod old_copy_apply;

/// The lines and labels an old copy or an older managed copy is reported with.
mod words_about_an_old_copy;

/// The places that can hold a link to an old copy,
/// and the scan for links to one file.
pub mod old_copy_places;

/// The removal of an old copy in the cargo bin directory and of an older managed version.
pub mod old_copy_remove;

/// The older managed copies of this repository's tools in the root that does not hold the newest copy.
pub mod managed_losers;

/// The record of the folders this tool installed for.
pub mod installed_folders;

/// The worktrees of the repository and the lock file of each.
pub mod worktrees;

/// The cleanup of version directories no lock names.
pub mod prune_cargo;
/// The marker file an install leaves in the store,
/// its name and its path,
/// and the two writes this tool makes to it.
pub mod the_marker_an_install_leaves;
/// How a path is written into the settings of those two unit files,
/// and the refusal of a path a unit file cannot carry.
pub mod the_unit_grammar_a_path_goes_into;
/// The two user unit files that make a manager start the cleanup pass when that marker appears.
pub mod the_units_that_start_the_pass;

/// The newest-only install layout of the archive-route tools this repository publishes.
pub mod published_archive;

/// The names the plan and the lock may use as directory names.
pub mod segment;

/// The program,
/// the verb and the scope word of the command a printed remedy names.
pub mod the_command_a_remedy_prints;

/// Readers for the text other tools print,
/// and the version comparison.
pub mod parse_output;

/// The plan file reader.
pub mod plan;

/// The request text of a plan entry.
pub mod request;

/// Revisions,
/// the scope's OS lock and the atomic publish of the lock.
pub mod publish;

/// The seam for starting programs.
pub mod runner;

/// The repository and global scopes and their paths.
pub mod scope;

/// The tools the account already has in its default toolchain store,
/// which an install into another data folder reuses read-only.
mod the_accounts_installed_tools;

/// The launchers and links the reused account tools get.
mod making_the_reused_links;

/// The controls of reusing tools the account already has.
#[cfg(all(test, unix))]
mod the_accounts_installed_tools_tests;

/// The `list` command.
pub mod status_cmd;

/// What:
/// The four shell texts `chromapm init <shell>` prints,
/// one for bash,
/// one for fish,
/// one for PowerShell 7 and one for zsh.
/// Why:
/// The shell hooks read the folder list and the allowed copy without a program,
/// and their text lives in files with each shell's own extension.
pub mod the_shell_hooks_of_a_checkouts_folder_list;

/// What:
/// What `chromapm` hands the package that puts its hook into start files.
/// Why:
/// Every rule about start files stands in that package,
/// and this module names the tool and the commands that may offer the list.
pub mod offering_to_every_shell;

/// What:
/// The one list of folders a checkout adds to `PATH`,
/// its checked read,
/// and the finder `allow` and `forbid` use from the current folder upward.
/// Why:
/// The shell hooks read the list under the checkout and compare it with the allowed copy under the person's state folder,
/// so the list is built and checked in one place beside the install that writes it.
pub mod the_folders_a_checkout_adds_to_path;

/// What:
/// The allowed copies of the folder lists a person allowed on this computer.
/// Why:
/// `install` copies its own list there,
/// `allow` asks and copies one,
/// and `forbid` removes the copy and the empty folders around it.
pub mod the_lists_a_person_allowed;

/// What:
/// The private record that lets one folder borrow another folder's allowance,
/// and the per-folder marker that forbids borrowing.
/// Why:
/// The shell hooks and `doctor` read these records from the person's state folder,
/// so no `.git` file decides who may borrow.
pub mod the_borrowed_allowance_of_a_folder;

/// What:
/// Where the allowed copies and the records of forbidding stand.
/// Why:
/// Both are written below one private folder in the person's state folder.
pub mod where_a_persons_allowances_stand;

/// What:
/// Says which folder-list rule holds at the folder a person stands in.
/// Why:
/// `doctor` reports whether the folders on PATH come from the checkout's own allowed list,
/// a borrowed record's matching list,
/// or the donor's allowed list.
pub mod the_rule_that_holds_where_a_person_stands;

/// The tool environment (`ANDROID_HOME` and the like) as a generated JSON declaration.
pub mod tool_env;

/// The `current` link beside the versions of a tool whose variable names its folder.
pub mod the_current_link_beside_versions;

/// What:
/// The package and build state a copy of a checkout may leave out.
/// Why:
/// The Git wrapper calls `chromapm leaves-out` on the add's waiting path.
pub mod leaves_out;

/// What:
/// The package links one folder gives another,
/// for a merge build folder.
/// Why:
/// The Git program asks chromapm for them instead of knowing a package manager.
pub mod package_links;

/// The `install` command.
pub mod sync;

/// Running the cleanup of old copies after `install` and printing its lines.
pub mod sync_old_copies;

/// The processes of this account that execute or map a copy an install would remove.
/// Their paths keep a copy a running process still uses,
/// and a later install removes it once none does.
mod the_processes_using_a_copy;

/// The wording of what `install` prints for a sync.
pub mod sync_report_text;
/// The unit tests of the process scan and the fake process table the controls read.
#[cfg(test)]
mod the_processes_using_a_copy_tests;

/// CI detection by the rules of `ci-info`,
/// which pnpm uses.
pub mod ci_detect;

/// The `update` command.
pub mod update;

/// Which plan tools a named `update` resolves.
pub mod update_select;

/// The Android command-line tools and conda package resolvers.
pub mod update_android_conda;

/// The GitHub release resolver.
pub mod update_github;

/// Choosing the release asset of one platform.
pub mod update_github_assets;

/// The Go runtime,
/// Go module and Zig resolvers.
pub mod update_go_zig;

/// The Temurin JDK and AWS CLI resolvers.
pub mod update_java_aws;

/// The npm,
/// PyPI and crates.io resolvers.
pub mod update_registry;

/// The resolver types,
/// fetch helpers and the route switch.
pub mod update_resolve;

/// The Rust channel and Node.js resolvers.
pub mod update_rust_node;

/// Small named helpers shared by the toolchain modules.
pub mod util;

/// The `store status` command.
pub mod verify_archive;

/// Test fixtures shared by the toolchain unit tests.
#[cfg(test)]
mod fixtures;

/// Read the installed packages only while choosing sources for install and list.
mod system_packages;

/// Checks of installed package selection on a private host.
#[cfg(all(test, target_os = "linux"))]
mod system_packages_tests;

/// The unit tests of the network seam.
#[cfg(test)]
mod http_tests;

/// The unit tests of what a question this command ended at its deadline does to each place that reads it.
#[cfg(test)]
mod the_two_questions_end_at_their_deadline_tests;

/// The unit tests of `list`.
#[cfg(test)]
mod status_tests;

/// Test doubles for the runner and the network.
#[cfg(test)]
mod fakes;

/// The one writer of the program files the unit tests start.
#[cfg(test)]
mod fixture_programs;

/// The unit tests of the plan reader.
#[cfg(test)]
mod plan_tests;

/// The unit tests of the lock file and the agreement validator.
#[cfg(test)]
mod lock_tests;

/// The unit tests of scopes,
/// layout and the binary search.
#[cfg(test)]
mod layout_tests;

/// The unit tests of `bin`.
#[cfg(test)]
mod bin_paths_tests;

/// The unit tests of `install --lockfile-only`,
/// `install --lockfile-only --frozen-lockfile` and publishing.
#[cfg(test)]
mod lock_cmd_tests;

/// The unit tests of the output readers.
#[cfg(test)]
mod parse_output_tests;

/// Test-only counters of the reads and starts one run makes.
#[cfg(test)]
mod the_calls_a_run_makes;

/// The controls of the calls an idle install makes.
#[cfg(all(test, unix))]
mod an_idle_install_makes_only_the_calls_its_known_need_asks_for_tests;

/// The controls of the folder record a manager retirement reads.
#[cfg(all(test, unix))]
mod the_locks_a_manager_retirement_reads_tests;

/// The unit tests of the observers and the status report.
#[cfg(test)]
mod observe_tests;

/// The unit tests of every installer.
#[cfg(test)]
mod install_tests;

/// The unit tests of a build from a Git source:
/// what a failed build leaves and what `list` reads of it.
#[cfg(test)]
mod cargo_git_tests;

/// One control per install route for the rule that a tool is installed only when what the plan exposes for it exists,
/// and that a failed install of the route does not read as one.
#[cfg(test)]
mod the_routes_a_failed_install_cannot_read_as_installed_tests;

/// The controls of a `rustup-components` row,
/// which is read from the toolchain its channel names:
/// one per state,
/// the answers that are not component names,
/// and the install step that adds only a missing part.
#[cfg(test)]
mod a_rustup_components_row_is_read_from_the_toolchain_its_channel_names_tests;

/// The unit tests of the record of manager installs,
/// its retirement and the programs no record names.
#[cfg(test)]
mod manager_installs_tests;

/// The unit tests of the Rust component and target reconciler.
#[cfg(test)]
mod install_rust_android_tests;

/// The controls of the machine-global option that makes a Rust row's toolchain rustup's default.
#[cfg(test)]
mod the_accounts_default_toolchain_tests;

/// The unit tests of the completion marker the `android-sdk` route writes last,
/// and of what an install ended before that marker leaves behind.
#[cfg(test)]
mod the_android_marker_an_install_writes_last_tests;

/// The unit tests of what an `android-sdk` copy a package step did not finish is read as,
/// by `list` and by the install that follows it,
/// when every program the row declares landed before the step ended.
#[cfg(test)]
mod the_packages_a_failed_package_step_left_tests;

/// The unit tests of `install`,
/// the exposure directory and the postinstall steps.
#[cfg(test)]
mod sync_tests;

/// The unit tests of what an `install` argument names and of adding it to the plan.
#[cfg(test)]
mod install_argument_tests;

/// The unit tests of appending entries to a plan's text.
#[cfg(test)]
mod plan_insert_tests;

/// The unit tests of the farm link to the running `chromapm`.
#[cfg(test)]
mod exposure_tests;

/// The controls of what a rebuild of the exposure farm removes,
/// spares and names.
#[cfg(test)]
mod the_farm_removal_spares_and_names_tests;

/// The controls of this repository's own `rust` row:
/// an install of it names no unresolved bin,
/// and a bin no route provides is still named.
#[cfg(test)]
mod the_repository_rust_row_names_no_unresolved_bin_tests;

/// The controls of the same row against a machine holding exactly what it declares:
/// the programs its own components install,
/// and what an install asks the manager for.
#[cfg(test)]
mod the_rust_rows_own_toolchain_holds_every_bin_it_declares_tests;

/// The unit tests of the `github:` resolver's `tagPrefix` option.
#[cfg(test)]
mod update_github_prefix_tests;

/// The unit tests of one `update` over several `tagPrefix` declarations of one repository:
/// the release list is read once per page for the run,
/// and a later update reads it again.
#[cfg(test)]
mod update_github_release_list_read_once_tests;
/// The unit tests of every resolver.
#[cfg(test)]
mod update_resolve_tests;

/// The unit tests of `update`.
#[cfg(test)]
mod update_tests;

/// The controls of one `update`'s first pass over independent registries:
/// the three package registries answer at the same time,
/// one service takes its lookups in plan order and one at a time,
/// every answer locks under the tool that asked for it,
/// and an exact request asks no registry.
#[cfg(test)]
mod independent_registries_share_the_first_pass_tests;

/// The unit tests of the CI detection and of `install` resolving or refusing a plan that is ahead of the lock.
#[cfg(test)]
mod sync_resolve_tests;

/// The unit tests of `update <tool>...`.
#[cfg(test)]
mod update_named_tests;

/// The unit tests of the request text.
#[cfg(test)]
mod request_tests;

/// The unit tests of `store status`.
#[cfg(test)]
mod verify_archive_tests;

/// The unit tests of the shared helpers.
#[cfg(test)]
mod util_tests;

/// Test doubles for `cargo binstall --root`.
#[cfg(test)]
mod fakes_cargo;

/// The unit tests of the version-keyed cargo installs and the older-lock warnings.
#[cfg(test)]
mod cargo_installs_tests;
/// Unit tests of writing down a background download.
#[cfg(all(test, unix))]
mod fetch_scheduling_tests;

/// The record of postinstall links made,
/// and the retirement of those the lock no longer declares.
pub mod postinstall_links;

/// What:
/// The one lock on a scope's launchers and the links that reach them,
/// and the lock a read-merge-write of the record of postinstall links takes.
/// Why:
/// Two runs of one scope write the same launcher names and link names,
/// and the wait,
/// the holder's record and the refusal are written once here.
pub mod an_exclusive_lock;

/// What:
/// The bytes of one record file,
/// read whole only while the file is no larger than a caller's bound.
/// Why:
/// A record another program can grow must never hold a command that reads it.
pub mod a_record_read_with_a_bound;

/// What:
/// Removing one entry of a folder only while it still is the entry that was judged:
/// the identity a judgement keeps,
/// the second name a hard link gives it,
/// and the repair of the hidden names a kill leaves.
/// Why:
/// A name is not its entry,
/// and an unlink of a name another program has taken removes a file this tool never judged.
pub mod taking_an_entry_aside;

/// What:
/// The one place that says what the folders under `.cache` are called,
/// the new names and the older ones kept as links during the first step of the decision.
/// Why:
/// Every path,
/// message and test asks this module,
/// so the names cannot drift apart.
pub mod the_folder_names;

/// What:
/// The one phase `install` writes the launchers and the links in:
/// the postinstall links,
/// the exposure folder,
/// and the retirement of a launcher,
/// its record and its links once the lock no longer declares its tool.
/// Why:
/// All three decide about the same names,
/// so all three happen under the one lock on them.
pub mod links_and_launchers;

/// No compiler starts on this computer unless the run was told to:
/// the option,
/// the answer of an installer that could only build,
/// and what is reported for such a tool.
pub mod compiling_on_this_computer;

/// The folder of stand-ins that refuse every compiler a `uv` source build might start,
/// and the environment that puts it first on `PATH`.
pub mod the_folder_that_refuses_compilers;

/// The failure of a repository crate whose `cargo binstall` found no usable release archive.
pub mod binstall_no_archive;

/// The unit tests of the retirement of stale postinstall links.
#[cfg(all(test, unix))]
mod postinstall_links_tests;

/// The unit tests of the retirement of a launcher,
/// its record and the links that reach it.
#[cfg(all(test, unix))]
mod links_and_launchers_tests;

/// The unit tests of the one lock on the launchers and links,
/// and of the record's own lock.
#[cfg(all(test, unix))]
mod an_exclusive_lock_tests;

/// The unit tests of the judgement of an entry,
/// of taking it aside by a hard link and of the hidden names a kill leaves.
#[cfg(all(test, unix))]
mod taking_an_entry_aside_tests;

/// The unit tests of the `cargo binstall` command:
/// which crates may fall back to compiling.
#[cfg(test)]
mod install_cargo_tests;

/// The unit tests of the rule that no compiler starts unless the run was told to,
/// and of what is reported for a tool that stays behind.
#[cfg(all(test, unix))]
mod compiling_on_this_computer_tests;

/// The unit tests of the newest-only layout for archive-route tools this repository publishes.
#[cfg(test)]
mod published_archive_tests;

/// The unit tests of the order a recovery's newest-only rule keeps:
/// the link is moved before the older version is removed,
/// and what the report says about the version that went.
#[cfg(all(test, unix))]
mod a_recovery_moves_current_before_it_removes_an_older_version_tests;

/// The unit tests of the launcher's decision.
#[cfg(test)]
mod launcher_tests;

/// The unit tests of which `chromapm` a launcher is a copy of.
#[cfg(test)]
mod launcher_source_tests;

/// The unit tests of the cleanup of unnamed cargo versions.
#[cfg(test)]
mod prune_cargo_tests;

/// The unit tests of the removal of the version directories every other route installs into.
#[cfg(test)]
mod the_version_directories_under_the_toolchain_root_tests;

/// The unit tests of the names that become directory names.
#[cfg(test)]
mod segment_tests;

/// The unit tests of the reader of cargo's install record.
#[cfg(test)]
mod cargo_record_tests;

/// The unit tests of the cleanup of old copies of this repository's tools.
#[cfg(all(test, unix))]
mod old_copies_tests;

/// The unit tests of the places searched for links to an old copy.
#[cfg(all(test, unix))]
mod old_copy_places_tests;

/// The unit tests of the newest-across-both-roots rule for this repository's tools.
#[cfg(all(test, unix))]
mod across_roots_tests;

/// The unit tests of the reader of the plan's bin names against the exposure folder's file system.
#[cfg(test)]
mod the_bin_names_the_exposure_folder_can_hold_tests;

/// The unit tests of how an archive install becomes visible (staging,
/// the completion marker,
/// and what a failed install leaves).
#[cfg(test)]
mod archive_install_tests;

/// The unit tests of the publish step:
/// the one exchange that replaces a copy,
/// the two renames a file system without it needs,
/// and what a kill at each of those steps leaves behind.
#[cfg(test)]
mod archive_staging_tests;

/// The unit tests of what an install says about the copies a killed install left:
/// the publish it finished,
/// the copy it leaves beside a hidden name whose installer may still run,
/// the hidden directory it removed,
/// and the copy a failed download leaves on disk.
#[cfg(test)]
mod the_sentences_about_a_killed_install_tests;

/// The unit tests of the tool environment declaration.
#[cfg(test)]
mod tool_env_tests;

/// The controls of the `current` link beside the versions of a tool whose variable names its folder.
#[cfg(test)]
mod the_current_link_beside_versions_tests;
