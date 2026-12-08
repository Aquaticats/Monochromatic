/**
 The planted controls of the crate split's thirteen round predicates: one fixture tree every round reads done from, one
 fault planted in a copy of it for each round, and one more for each of the five places a later round closed, which the
 rounds it names must not read done through.

 A predicate proved only by this checkout is proved by nothing: the tree changes under it every day, and a predicate that
 cannot be shown red could be a predicate that only ever prints done. So each round reads the same fixture twice, once
 untouched and once with the one thing it is about broken, and the fault is planted in a temporary folder of this test's
 own (`AGENTS.md` rule `THR`).

 The copies the closes read are these: a sidecar nothing in its folder names, which the move must not treat as a file it
 followed; a program file under a folder of the right name in the wrong group; an old index file in a folder the move has
 emptied; and the list of lifted libraries that names no library, is not JSON, or is missing. Each of those turned a line
 green before the round that closed it, so its case here fails by name on that code.
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { lineOf, } from './the-crate-split-rounds-left-read-from-the-tree.ts';
import { readEveryRound, } from './the-crate-split-rounds-left-predicates.ts';
import { runCommand, } from './native-verification-process.ts';

/**
 Every `it` body that reads a fixture starts the repository linter, so this file runs one case at a time rather than
 starting a linter per round at once.
 */
const ONE_AT_A_TIME = 1;

/**
 Minutes one case may take: a fixture read is the linter plus a walk of twenty files.
 */
const CASE_MINUTES = 5;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one case may take.
 */
const CASE_TIMEOUT_MS = CASE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The eight libraries the plan's placement data names, whose package folders step 10 lifts.
 */
const LIBRARIES: readonly string[] = [
  'dependent-version-bump-check',
  'fix-packages-after-copying-a-folder',
  'linux-file-and-disk-calls',
  'parallel-work-within-a-budget',
  'safe-file-saving',
  'starting-and-watching-programs',
  'talking-to-the-systemd-user-manager',
  'text-time-and-log-line-formats',
];

/**
 The folder the fixture places its library file in, which the file stands in so round 7 reads it placed.
 */
const PLACED_LIBRARY_FOLDER = 'running_jobs_side_by_side';

/**
 The folder the fixture places its program file in, which the file stands in so round 7 reads it placed.
 */
const PLACED_PROGRAM_FOLDER = 'reading_the_command';

/**
 The group the fixture's program folder stands under, which the placement data names for it.

 The program's folders stand in group folders one level deep, and a file under the right folder name in another group is
 one the whole path catches and a comparison of the last folder name does not.
 */
const PROGRAM_GROUP = 'understanding_the_git_command_you_typed';

/**
 The second group the placement data names, which is where the fault of the wrong group plants a file.
 */
const OTHER_PROGRAM_GROUP = 'running_every_check_in_order';

/**
 The folder the fixture's checks live in, which stands under the second group.
 */
const CHECK_FOLDER = 'guarding_the_tree';

/**
 The folder the placement data names no group for, which is where the fixture keeps a program file the line's group
 sentence counts.
 */
const UNGROUPED_FOLDER = 'repairing_installed_packages';

/**
 The program's test target, whose name ends in `_tests.rs` and which the fixture's manifest names by its path.
 */
const TEST_TARGET_FILE = 'a_test_target_tests.rs';

/**
 The sidecar the test target declares, which follows the target where the program's manifest names it.
 */
const TEST_TARGET_SIDECAR = 'a_test_target_control_tests.rs';

/**
 The test target's path under the crate's `src` folder, which the fixture's file and its manifest both name.
 */
const TEST_TARGET_PATH = `${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/${TEST_TARGET_FILE}`;

/**
 The paths the fixture's manifest names as its test targets.
 */
const FIXTURE_TEST_TARGETS: readonly string[] = [`src/${TEST_TARGET_PATH}`,];

/**
 The library of test helpers step 9 lifts, which the plan names `disposable-test-folders`.
 */
const TEST_FOLDERS_LIBRARY = 'disposable-test-folders';

/**
 The folder the test-folders library's own file stands in, inside the library's package.
 */
const TEST_FOLDERS_LIBRARY_FOLDER = 'folders_child_processes_and_sinks_a_test_throws_away';

/**
 The module of the test-folders library the fixture's placement data names.

 Round 10 reads a library lifted only when a row of the plan's data gives it a file: a manifest and source of the
 library's own are two of the four facts of a lift, and the row is the one that says which files the library takes. So
 the fixture's data names this module, and the file stands in the library's package where a lift leaves it, never under
 the program crate's `src`.
 */
const TEST_FOLDERS_LIBRARY_MODULE = 'test_support';

/**
 The crate root the fixture's placements name, and the library one of its files is placed in.

 This library is not the one the fixture's decision lifts: a library file standing under the program crate's `src` folder
 is exactly the state a lift ends, so the crate a file is placed in and the crate the decision lifts are two.
 */
const FIXTURE_LIBRARY = 'parallel-work-within-a-budget';

/**
 The library the fixture's decision lifts, which holds a manifest and source of its own and has no file standing in the
 program crate.

 Round 5 needs a library file standing under `src` to count, and rounds 10 and 11 read a library lifted only when its files
 have left, so one fixture cannot serve both out of one library.
 */
const FIXTURE_LIFTED_LIBRARY = 'text-time-and-log-line-formats';

/**
 The linter configuration a fixture is read with.

 Only `rust/max-lines` is enabled, because that rule is the one round 2 counts; a fixture that enabled the repository's
 whole rule set would report every finding of every rule and hide which reading a case moved.
 */
const FIXTURE_CONFIGURATION = `[
  {
    "name": "rust",
    "files": ["**/*.rs"],
    "rules": {
      "rust/max-lines": { "severity": "error", "max": 300 }
    }
  }
]
`;

/**
 The placement rows the fixture's data holds: every crate the split names, the program's files under a group and in a
 folder the data does not group, and a library's file under its own crate.
 */
const FIXTURE_PLACEMENT_ROWS: Readonly<Record<string, readonly [string, string, string]>> = {
  shared: [FIXTURE_LIBRARY, PLACED_LIBRARY_FOLDER, 'shared',],
  one_module: ['cli', PLACED_PROGRAM_FOLDER, 'one_module',],
  another_module: ['cli', CHECK_FOLDER, 'another_module',],
  every_test_wait_is_bounded: ['cli', CHECK_FOLDER, 'every_test_wait_is_bounded',],
  fix_a_package: ['cli', UNGROUPED_FOLDER, 'fix_a_package',],
  text_of_a_line: ['text-time-and-log-line-formats', 'formatting_a_line', 'text_of_a_line',],
  version_of_a_dependency: ['dependent-version-bump-check', 'reading_a_version', 'version_of_a_dependency',],
  relinking_a_package: ['fix-packages-after-copying-a-folder', 'relinking_a_package', 'relinking_a_package',],
  free_space_on_a_disk: ['linux-file-and-disk-calls', 'reading_a_disk', 'free_space_on_a_disk',],
  saving_a_file: ['safe-file-saving', 'saving_a_file', 'saving_a_file',],
  starting_a_program: ['starting-and-watching-programs', 'starting_a_program', 'starting_a_program',],
  asking_the_manager: ['talking-to-the-systemd-user-manager', 'asking_the_manager', 'asking_the_manager',],
  [TEST_FOLDERS_LIBRARY_MODULE]: [TEST_FOLDERS_LIBRARY, TEST_FOLDERS_LIBRARY_FOLDER, TEST_FOLDERS_LIBRARY_MODULE,],
};

/**
 The folder the fixture's library file stands in, spelled as a module name where the crate name carries hyphens.
 */
const SPELLED_FIXTURE_LIBRARY = 'parallel_work_within_a_budget';

/**
 The folder the fixture's test-folders library stands under until its lift, spelled as that file's own name spells it.
 */
const SPELLED_TEST_FOLDERS_LIBRARY = 'disposable_test_folders';

/**
 The folder the fixture's lifted library's one module stands in, inside the library's package.
 */
const FIXTURE_LIFTED_LIBRARY_FOLDER = 'formatting_a_line';

/**
 The folder the fixture's lifted library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_FIXTURE_LIFTED_LIBRARY = 'text_time_and_log_line_formats';

/**
 The fixture's group file: the shelf of every target folder its trees stand files in.

 Round 7 reads the whole path of a file from this file and from nothing else, so the fixture holds one. It carries the rows
 of the folders its tree stands files in, which is what the reading asks it; a fixture's group file needs no row for a
 folder nothing stands in, and the check that asks for one runs on this checkout alone
 (`bin/the-group-of-each-target-folder.unit.test.ts`).

 The test-folders library's folder has its row and its library entry too, because the fixture's placement data names a
 module of that library: a library the split lifts stands under the folder its own row spells, and a tree whose group file
 left that row out would be one round 7 reads not done.
 */
const FIXTURE_GROUP_FILE = `${JSON.stringify(
  {
    target_folders: {
      [`cli/${PLACED_PROGRAM_FOLDER}`]: {
        crate: 'cli',
        folder: PLACED_PROGRAM_FOLDER,
        stands_under: PROGRAM_GROUP,
        why: 'The fixture puts this folder under its group.',
        what_it_holds: 'The fixture\'s command-reading module.',
      },
      [`cli/${CHECK_FOLDER}`]: {
        crate: 'cli',
        folder: CHECK_FOLDER,
        stands_under: OTHER_PROGRAM_GROUP,
        why: 'The fixture puts this folder under its group.',
        what_it_holds: 'The fixture\'s checks of the tree.',
      },
      [`cli/${UNGROUPED_FOLDER}`]: {
        crate: 'cli',
        folder: UNGROUPED_FOLDER,
        stands_under: UNGROUPED_FOLDER,
        why: 'The fixture keeps this folder as an entry of one folder, which stands under its own name.',
        what_it_holds: 'The fixture\'s repair of an installed package.',
      },
      [`${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}`]: {
        crate: FIXTURE_LIBRARY,
        folder: PLACED_LIBRARY_FOLDER,
        stands_under: SPELLED_FIXTURE_LIBRARY,
        why: 'The fixture\'s library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s jobs that run side by side.',
      },
      [`${TEST_FOLDERS_LIBRARY}/${TEST_FOLDERS_LIBRARY_FOLDER}`]: {
        crate: TEST_FOLDERS_LIBRARY,
        folder: TEST_FOLDERS_LIBRARY_FOLDER,
        stands_under: SPELLED_TEST_FOLDERS_LIBRARY,
        why: 'The fixture\'s test-folders library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s folders, children and sinks a test throws away.',
      },
      [`${FIXTURE_LIFTED_LIBRARY}/${FIXTURE_LIFTED_LIBRARY_FOLDER}`]: {
        crate: FIXTURE_LIFTED_LIBRARY,
        folder: FIXTURE_LIFTED_LIBRARY_FOLDER,
        stands_under: SPELLED_FIXTURE_LIFTED_LIBRARY,
        why: 'The fixture\'s lifted library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s one module of the library the decision lifts.',
      },
    },
    libraries: {
      [FIXTURE_LIBRARY]: {
        spelled_as: SPELLED_FIXTURE_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The fixture\'s library stands under its spelled folder until its lift.',
      },
      [TEST_FOLDERS_LIBRARY]: {
        spelled_as: SPELLED_TEST_FOLDERS_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The fixture\'s test-folders library stands under its spelled folder until its lift.',
      },
      [FIXTURE_LIFTED_LIBRARY]: {
        spelled_as: SPELLED_FIXTURE_LIFTED_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The fixture\'s lifted library stands under its spelled folder until its lift.',
      },
    },
  },
  undefined,
  2,
)}
`;

/**
 The plan's placement data as a fixture holds it: the rows above and a source folder the move has already emptied, so
 round 7 reads the table without reading a folder that stands.

 The fixture carries no `after_adopted_crates.program_groups` map: the shelf of each target folder is the project's own
 file's business, and a fixture whose only group map is the older one would be a tree no reading can place.
 */
const FIXTURE_PLACEMENTS = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: FIXTURE_PLACEMENT_ROWS,
      folder_placement: {
        'native/already_moved': [{ target: 'cli/later', files: 1, },],
      },
    },
  },
  undefined,
  2,
)}
`;

/**
 The fixture's decision about its libraries: one library is lifted, and no crate name folds into the program.

 The reading asks it in the order `layout-placement/README.md` gives, and round 11 reads this list rather than every crate
 the placement data names, so the fixture names one library and gives it a manifest and source of its own.
 */
const FIXTURE_LIFTED_LIBRARIES = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [FIXTURE_LIFTED_LIBRARY,],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The crate's one source file the fixture places in a library, holding every shape rounds 1, 4 and 8 read.

 Its five names are declarations rather than mentions, so a planted fault that takes one away takes the declaration too,
 and a reader comparing the fixture with the real crate sees the same shape.
 */
const FIXTURE_SHARED_SOURCE = `//! Shared shapes of the fixture tree.

/// What a command that only finishes hands back.
pub struct Finished {
    pub code: u8,
}

/// The command a step hands the top level to run next.
pub struct NextCommand {
    pub arguments: Vec<String>,
}

/// The step record this run is inside.
pub struct CurrentStepRecord {
    pub step: String,
}

/// The environment a scope is built from, which the call changes round 4 built.
pub struct ConversionEnvironment {
    pub step_record: CurrentStepRecord,
}

/// Where the settings and attributes files are found.
pub fn from_variables(
    system_default: Option<String>,
    system_attributes: Option<String>,
) -> ConversionEnvironment {
    return ConversionEnvironment {
        step_record: CurrentStepRecord { step: system_default.unwrap_or_default() },
    };
}

/// The copy of a file that never overwrites one.
pub fn copy_file_exclusive() {}

/// The rename that refuses to replace what stands at the destination.
pub fn rename_noreplace() {}

/// The hint a failing engine gets.
pub fn engine_failure_hint() {}

/// The hint a push carries.
pub fn push_hint_field() {}

/// The facts a worktree command states.
pub mod worktree_command_facts {}

/// Whether a byte ends a record.
pub fn is_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// Whether a byte ends a line.
pub fn is_line_feed_byte(byte: &u8) -> bool {
    return *byte == b'\\n';
}

/// Whether a byte separates a path.
pub fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Whether a byte separates two words.
pub fn is_space(byte: &u8) -> bool {
    return *byte == b' ';
}
`;

/**
 The fixture's source the plan places in the program crate, which round 6 and round 8 plant their faults in, and which
 names its sidecar the way the plan says a sidecar is named: "The `#[path = "..."]` line in the subject is the only place
 that names it."
 */
const FIXTURE_PROGRAM_SOURCE = `//! A module the plan places in the program crate.

/// One number the program names.
pub const ONE: u8 = 1;

/// A call the program makes.
pub fn thing() {}

/// The controls of this module, named here because a sidecar follows its subject.
#[path = "one_module_tests.rs"]
mod one_module_tests;
`;

/**
 The fixture's sidecar beside the program module, which follows the subject that names it.
 */
const FIXTURE_PROGRAM_SIDECAR = `//! The controls of the one module.

/// One control of the program module.
pub fn it_reads_one() {}
`;

/**
 The fixture's new index file, which the move writes in a folder whose files stand in place, so it is no old index file
 the move left behind.
 */
const FIXTURE_NEW_INDEX_FILE = `//! The index file of this folder, which the move wrote here.

pub mod one_module;
`;

/**
 The fixture's second program module, which round 2's fault grows past the line budget.
 */
const FIXTURE_ANOTHER_MODULE = `//! A second module the plan places in the check folder.

/// One number this module names.
pub const ANOTHER: u8 = 1;
`;

/**
 The fixture's module in a program folder the placement data gives no group, which stands directly under the crate's
 `src`.
 */
const FIXTURE_UNGROUPED_MODULE = `//! A module the plan places in a folder the data names no group for.

/// One number this module names.
pub const FIXED: u8 = 1;
`;

/**
 The fixture's test target, which the program's manifest names, whose name ends in `_tests.rs`, and which names its own
 sidecar with the `#[path]` line the plan gives a sidecar.
 */
const FIXTURE_TEST_TARGET = `//! The program's test target, which the manifest names by its path.

/// The controls of the test target itself.
#[path = "${TEST_TARGET_SIDECAR}"]
mod a_test_target_control_tests;
`;

/**
 The sidecar the fixture's test target declares, which follows the target.
 */
const FIXTURE_TEST_TARGET_SIDECAR = `//! The controls of the test target.

/// One control of the target.
pub fn it_runs_a_command() {}
`;

/**
 The fixture's subject of the wait guard, whose presence is what makes round 12's empty ledger a reading, and which names
 the guard with the `#[path]` line the plan gives a sidecar.
 */
const FIXTURE_WAIT_GUARD_SUBJECT = `//! The guard that reads the ledger of child waits given no bound.

/// One number the guard names.
pub const GUARD: u8 = 1;

#[path = "every_test_wait_is_bounded_tests.rs"]
mod every_test_wait_is_bounded_tests;
`;

/**
 The fixture's wait guard, which follows the subject beside it.
 */
const FIXTURE_WAIT_GUARD = `//! The controls of the wait guard.

/// One control of the ledger's reader.
pub fn it_reads_the_ledger() {}
`;

/**
 The fixture's program manifest: the sections step 11 keeps, and no library among its dependencies.
 */
const FIXTURE_PROGRAM_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"

${FIXTURE_TEST_TARGETS.map(function testTarget(path, index) {
  return `[[test]]\nname = "test_target_${String(index,)}"\npath = "${path}"\n`;
},).join('\n',)}
[dependencies]
serde = "1"

[profile.release]
opt-level = 3
`;

/**
 The fixture's file-loop allow list: one entry of the rule's other finding, and no `file-uses` line.

 The real list holds `index-item` lines today, so a fixture with no entry at all would not be the shape round 3 reads.
 */
const FIXTURE_FILE_RULE = `# The file loops the allow list tolerates.
index-item src/native/invocation/relay/mod.rs private-use-std::ffi::OsString
`;

/**
 The fixture's folder-rule allow list: notes and no tolerated finding, which is round 9 read done.
 */
const FIXTURE_FOLDER_RULE = `# The folder, link and file-list findings the allow list tolerates.
# A round that writes a folder's real list deletes its line here.
`;

/**
 The folder under the crate's source tree where the fixture's ledger files stand, which round 12 counts the entries of.

 The ledger is one file for each source folder, so the round reads the folder rather than a file named for the whole
 ledger, and a fixture that held one file would prove neither that the second file is read nor that a folder holding none
 reads done.
 */
const LEDGER_FOLDER_PATH = `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/test_waits_not_yet_bounded`;

/**
 The fixture's ledger folder's page, which says what its files hold and is no ledger file itself.
 */
const FIXTURE_WAIT_LEDGER_README = `# The unbounded test waits, one file for each source folder
\nThe guard reads every \`.txt\` file of this folder, and round 12 counts their entries.
`;

/**
 The names of the fixture's ledger files, one for each source folder it plants a site in, and the folder each names.

 Two of them, because a round that reads one file of the folder cannot tell a ledger of two files from a ledger of one.
 */
const FIXTURE_WAIT_LEDGERS: readonly string[] = [
  'one_folder.txt',
  'another_folder.txt',
];

/**
 The fixture's lifted package's file-loop allow list: the note a lift writes beside its crate, and no tolerated finding.

 The plan gives each lifted package the two layout rules with allow lists of its own, written by the round that lifts it,
 so a package that stands with no list of the rule is a tree short of the plan rather than a tidy one.
 */
const FIXTURE_LIFTED_FILE_RULE = `# The file loops this package's allow list tolerates.
`;

/**
 The fixture's lifted package's folder-rule allow list: the same note, and no tolerated finding.
 */
const FIXTURE_LIFTED_FOLDER_RULE = `# The folder, link and file-list findings this package's allow list tolerates.
`;

/**
 The fixture's ledger of unbounded waits: notes and no entry, which is round 12 read done.
 */
const FIXTURE_WAIT_LEDGER = `# The child waits of this crate's test sources that are given no bound yet.
#
# One line per site.  src/native/source_guard/every_test_wait_is_bounded_tests.rs reads this file.
`;

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Every file the fixture tree holds, in the order they are written.

 The list is the whole of the tree: a case that plants a fault adds a file, changes one of these, or removes one, and
 nothing else differs between the two readings.
 */
function fixtureFiles(): readonly FixtureFile[] {
  /**
   The library manifests, one for each library the plan names, each inside the package folder the owner answered for.
   */
  const libraryManifests = LIBRARIES.map(function manifestOf(library) {
    return {
      path: `package/${library}/core-rust/Cargo.toml`,
      text: `[package]\nname = "${library}"\nversion = "0.0.0"\n`,
    };
  },);
  return [
    {
      path: 'monochromatic-lint.config.jsonc',
      text: FIXTURE_CONFIGURATION,
    },
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: FIXTURE_PROGRAM_MANIFEST,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
      text: FIXTURE_GROUP_FILE,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      text: FIXTURE_LIFTED_LIBRARIES,
    },
    {
      path: 'package/git-policy/cli/layout-allow-list/file-rule.txt',
      text: FIXTURE_FILE_RULE,
    },
    {
      path: 'package/git-policy/cli/layout-allow-list/folder-rule.txt',
      text: FIXTURE_FOLDER_RULE,
    },
    {
      path: `package/git-policy/cli/src/${SPELLED_FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
      text: FIXTURE_SHARED_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
      text: FIXTURE_PROGRAM_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/one_module_tests.rs`,
      text: FIXTURE_PROGRAM_SIDECAR,
    },
    {
      path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/mod.rs`,
      text: FIXTURE_NEW_INDEX_FILE,
    },
    {
      path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/every_test_wait_is_bounded.rs`,
      text: FIXTURE_WAIT_GUARD_SUBJECT,
    },
    {
      path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/every_test_wait_is_bounded_tests.rs`,
      text: FIXTURE_WAIT_GUARD,
    },
    {
      path: `${LEDGER_FOLDER_PATH}/README.md`,
      text: FIXTURE_WAIT_LEDGER_README,
    },
    ...FIXTURE_WAIT_LEDGERS.map(function ledger(name) {
      return {
        path: `${LEDGER_FOLDER_PATH}/${name}`,
        text: FIXTURE_WAIT_LEDGER,
      };
    },),
    {
      path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/another_module.rs`,
      text: FIXTURE_ANOTHER_MODULE,
    },
    {
      path: `package/git-policy/cli/src/${TEST_TARGET_PATH}`,
      text: FIXTURE_TEST_TARGET,
    },
    {
      path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/${TEST_TARGET_SIDECAR}`,
      text: FIXTURE_TEST_TARGET_SIDECAR,
    },
    {
      path: `package/git-policy/cli/src/${UNGROUPED_FOLDER}/fix_a_package.rs`,
      text: FIXTURE_UNGROUPED_MODULE,
    },
    {
      path: `package/${FIXTURE_LIFTED_LIBRARY}/core-rust/src/lib.rs`,
      text: '//! The library the fixture\'s decision lifts, whose package holds source of its own.\n\npub const LIFTED: u8 = 1;\n',
    },
    {
      path: `package/${FIXTURE_LIFTED_LIBRARY}/core-rust/src/${FIXTURE_LIFTED_LIBRARY_FOLDER}/text_of_a_line.rs`,
      text: '//! The module the library the decision lifts takes, standing in the library\'s package where its placement puts it.\n\npub const LINE: u8 = 1;\n',
    },
    {
      path: `package/${FIXTURE_LIFTED_LIBRARY}/core-rust/layout-allow-list/file-rule.txt`,
      text: FIXTURE_LIFTED_FILE_RULE,
    },
    {
      path: `package/${FIXTURE_LIFTED_LIBRARY}/core-rust/layout-allow-list/folder-rule.txt`,
      text: FIXTURE_LIFTED_FOLDER_RULE,
    },
    {
      path: `package/${TEST_FOLDERS_LIBRARY}/core-rust/Cargo.toml`,
      text: `[package]\nname = "${TEST_FOLDERS_LIBRARY}"\nversion = "0.0.0"\n`,
    },
    {
      path: `package/${TEST_FOLDERS_LIBRARY}/core-rust/src/lib.rs`,
      text: '//! The test helpers step 9 lifts, whose package holds source of its own.\n\npub const HELD: u8 = 1;\n',
    },
    {
      path: `package/${TEST_FOLDERS_LIBRARY}/core-rust/src/${TEST_FOLDERS_LIBRARY_FOLDER}/${
        TEST_FOLDERS_LIBRARY_MODULE
      }.rs`,
      text: '//! The module the test-folders library takes, standing in the library\'s package as a lift leaves it.\n\n'
        + 'pub const BOUND: u8 = 1;\n',
    },
    ...libraryManifests,
  ];
}

/**
 The fixture's sidecars, which are the files whose names end in `_tests.rs`.
 */
const FIXTURE_SIDECARS: readonly string[] = fixtureFiles()
  .map(function pathOf(file) {
    return file.path;
  },)
  .filter(function isSidecar(path) {
    return path.endsWith('_tests.rs',);
  },);

/**
 The fixture's old index files, which are the `mod.rs` files of its folders.
 */
const FIXTURE_OLD_INDEX_FILES: readonly string[] = fixtureFiles()
  .map(function pathOf(file) {
    return file.path;
  },)
  .filter(function isOldIndex(path) {
    return path.endsWith('/mod.rs',);
  },);

/**
 Every file-loop allow list the fixture holds: the program's own, and the one each lifted package owes beside its crate.

 Round 3 reads them all, so its count is the number of files this ending names rather than a number written beside the
 fixture.
 */
const FIXTURE_FILE_RULE_LISTS: number = fixtureFiles()
  .map(function pathOf(file) {
    return file.path;
  },)
  .filter(function isAFileRuleList(path) {
    return path.endsWith('layout-allow-list/file-rule.txt',);
  },)
  .length;

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-left-fixture-' });
 ```
 */
async function scratchFolder({ name, }: {
  readonly name: string;
},) {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  return await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
}

/**
 Write one file of the fixture tree, making the folders above it first.

 @param root - the fixture's root

 @param path - the file's path under that root

 @param text - the file's whole text
 */
async function writeFixtureFile({
  root,
  path,
  text,
  mode,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
  readonly mode?: number;
},): Promise<void> {
  /**
   The file's absolute path.
   */
  const file = join(
    root,
    path,
  );
  await mkdir(dirname(file,), { recursive: true, },);
  await writeFile(
    file,
    text,
    mode === undefined ? 'utf8' : {
      encoding: 'utf8',
      mode,
    },
  );
}

/**
 Make the fixture tree every round reads done from.

 @param where - the folder this tree is written under

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path });
 ```
 */
async function makeFixture({ where, }: {
  readonly where: string;
},): Promise<string> {
  await Promise.all(fixtureFiles().map(async function written(file) {
    await writeFixtureFile({
      root: where,
      path: file.path,
      text: file.text,
    },);
  },),);
  return where;
}

/**
 Make a copy of the fixture tree, so a case that plants a fault cannot change what another case reads.

 @param source - the fixture's root

 @param where - the folder the copy is written under

 @returns the copy's root

 @example
 ```ts
 const planted = await copyFixture({ source: root, where: scratch.path });
 ```
 */
async function copyFixture({
  source,
  where,
}: {
  readonly source: string;
  readonly where: string;
},): Promise<string> {
  await cp(
    source,
    where,
    {
      recursive: true,
      verbatimSymlinks: true,
    },
  );
  return where;
}

/**
 One planted fault: which round it must turn red, what it does to the tree, and which rounds it turns red beside its own.
 */
type PlantedFault = {
  readonly round: number;
  /** What the case breaks, as its own name says it. */
  readonly breaks: string;
  /** The rounds this fault turns red, its own first. */
  readonly red: readonly number[];
  readonly plant: (root: string,) => Promise<void>;
};

/**
 The program manifest's dependency table's one entry, which round 13's fault adds a library to.
 */
function dependencyOn({ library, }: {
  readonly library: string;
},): string {
  return `monochromatic-${library} = "=0.0.0"\n`;
}

/**
 The fixture's program manifest with one dependency line added to its dependency table.

 A crate the program depends on is written inside `[dependencies]`, and a line anywhere else of the manifest is no
 dependency line: a fault planted after `[profile.release]` would plant a key of the release profile and turn no reading
 of the dependency table red.

 @param library - the library the line names, `monochromatic-<job>`

 @returns the manifest's whole text

 @example
 ```ts
 const text = programManifestDependingOn({ library: 'safe-file-saving' });
 ```
 */
function programManifestDependingOn({ library, }: {
  readonly library: string;
},): string {
  return FIXTURE_PROGRAM_MANIFEST.replace(
    '[dependencies]\n',
    `[dependencies]\n${dependencyOn({ library, },)}`,
  );
}

/**
 Three hundred and one lines of code, which is one line over the budget the linter rule names.

 @returns the text of a file the rule must report
 */
function overTheBudget(): string {
  /**
   One line per count, and no comment among them, so the linter counts every line as code.
   */
  const lines: string[] = [];
  for (let index = 1; index <= 301; index += 1)
    lines.push(`pub const BUDGET_${String(index,)}: u8 = ${String(index % 251,)};`,);
  return `${lines.join('\n',)}\n`;
}

/**
 The thirteen faults, one for each round of the order.
 */
const PLANTED_FAULTS: readonly PlantedFault[] = [
  {
    round: 1,
    breaks: 'the copy-file change is renamed, so one of step 2\'s named changes is absent',
    red: [1,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${SPELLED_FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
        text: FIXTURE_SHARED_SOURCE.replace('copy_file_exclusive', 'copy_a_file_that_never_overwrites',),
      },);
    },
  },
  {
    round: 2,
    breaks: 'one file holds 301 code lines',
    red: [2,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/another_module.rs`,
        text: overTheBudget(),
      },);
    },
  },
  {
    round: 3,
    breaks: 'a file loop is tolerated again',
    red: [3,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/layout-allow-list/file-rule.txt',
        text: `${FIXTURE_FILE_RULE}file-uses src/native/foundation shared -> one_module\n`,
      },);
    },
  },
  {
    round: 4,
    breaks: 'the command a step runs next is gone',
    red: [4,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${SPELLED_FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
        text: FIXTURE_SHARED_SOURCE.replace('pub struct NextCommand {', 'pub struct WhatRunsNextAhread {',),
      },);
    },
  },
  {
    round: 5,
    breaks: 'a file the plan places in a library names a module the plan places in the program',
    red: [5,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${SPELLED_FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
        text: `${FIXTURE_SHARED_SOURCE}\npub fn reaches_the_program() -> u8 {\n    return crate::one_module::ONE;\n}\n`,
      },);
    },
  },
  {
    round: 5,
    breaks: 'a library file writes a crate path no source of the placement data can place',
    red: [5,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${SPELLED_FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
        text: `${FIXTURE_SHARED_SOURCE}\npub fn reaches_nothing() -> u8 {\n    return crate::nowhere_at_all::STRAY;\n}\n`,
      },);
    },
  },
  {
    round: 6,
    breaks: 'a file that is no index file re-exports a name',
    red: [6,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
        text: `${FIXTURE_PROGRAM_SOURCE}\npub use crate::one_module::thing;\n`,
      },);
    },
  },
  {
    round: 7,
    breaks: 'a release file stands in a folder no source of the placement data knows',
    red: [7,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/src/nowhere_a_folder/stray.rs',
        text: '//! A module of a folder none of the four sources of a placement places.\n\npub const STRAY: u8 = 1;\n',
      },);
    },
  },
  {
    round: 8,
    breaks: 'one more copy of a byte test stands in a second file',
    red: [8,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
        text: `${FIXTURE_PROGRAM_SOURCE}\npub fn is_space(byte: &u8) -> bool {\n    return *byte == b' ';\n}\n`,
      },);
    },
  },
  {
    round: 9,
    breaks: 'a folder finding is tolerated again',
    red: [9,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/layout-allow-list/folder-rule.txt',
        text: `${FIXTURE_FOLDER_RULE}missing-link src/native/foundation -> src/native/one_module\n`,
      },);
    },
  },
  {
    round: 10,
    breaks: 'the test-folders library holds a file that declares no package',
    red: [10,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/${TEST_FOLDERS_LIBRARY}/core-rust/Cargo.toml`,
        text: '# a library the plan lifts declares a package of its own\n',
      },);
    },
  },
  {
    round: 11,
    breaks: 'the library the plan lifts declares no package, which leaves round 13 empty of proof',
    red: [11, 13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/${FIXTURE_LIFTED_LIBRARY}/core-rust/Cargo.toml`,
        text: '# a library the plan lifts declares a package of its own\n',
      },);
    },
  },
  {
    round: 12,
    breaks: 'a wait is given no bound again',
    red: [12,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `${LEDGER_FOLDER_PATH}/${FIXTURE_WAIT_LEDGERS[0]}`,
        text: `${FIXTURE_WAIT_LEDGER}one_module.rs|thing|wait_with_output|the round that mends it has not run\n`,
      },);
    },
  },
  {
    round: 13,
    breaks: 'the program still depends on a library',
    red: [13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/Cargo.toml',
        text: programManifestDependingOn({ library: FIXTURE_LIFTED_LIBRARY, },),
      },);
    },
  },
];

/**
 The faults the five places a later round closed are planted against, each in the fixture tree above.

 Every one of them is a state the reading before that round found nothing to say about: a sidecar it skipped, a file whose
 last folder name was right under a group that was not, an old index file it left out of its count, and a list of lifted
 libraries it did not read. A line that still reads done through one is the defect that round closed.
 */
const CLOSED_GAPS: readonly PlantedFault[] = [
  {
    round: 7,
    breaks: 'a sidecar stands where no file of its folder names a subject for it',
    red: [7,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${UNGROUPED_FOLDER}/a_sidecar_no_file_names_tests.rs`,
        text: '//! A sidecar no subject of its folder names.\n\n/// One control.\npub fn it_names_no_subject() {}\n',
      },);
    },
  },
  {
    round: 7,
    breaks: 'a sidecar stands beside a test target that no line of its folder names',
    red: [7,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/a_sidecar_beside_a_target_tests.rs`,
        text: '//! A sidecar beside the test target, which nothing there names.\n',
      },);
    },
  },
  {
    round: 7,
    breaks: 'a program file stands under a folder of the right name in the wrong group',
    red: [7,],
    async plant(root) {
      await rm(join(
        root,
        'package/git-policy/cli/src',
        PROGRAM_GROUP,
        PLACED_PROGRAM_FOLDER,
        'one_module.rs',
      ),);
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
        text: FIXTURE_PROGRAM_SOURCE,
      },);
    },
  },
  {
    round: 7,
    breaks: 'an old index file stands in a folder the move has emptied',
    red: [7,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/src/a_folder_the_move_emptied/mod.rs',
        text: FIXTURE_NEW_INDEX_FILE,
      },);
    },
  },
  {
    round: 10,
    breaks: 'the list of lifted libraries names no lifted library',
    red: [3, 5, 9, 10, 11, 13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
        text: `${JSON.stringify(
          {
            'lifted, in the order of the lifts': [],
            'folded into the program': [],
          },
          undefined,
          2,
        )}\n`,
      },);
    },
  },
  {
    round: 11,
    breaks: 'the list of lifted libraries is not JSON',
    red: [3, 5, 9, 10, 11, 13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
        text: '{"lifted, in the order of the lifts": [}\n',
      },);
    },
  },
  {
    round: 13,
    breaks: 'the list of lifted libraries is missing',
    red: [3, 5, 9, 10, 11, 13,],
    async plant(root) {
      await rm(join(
        root,
        'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      ),);
    },
  },
];

/**
 A stand-in for the repository linter that answered: it writes the one processing failure the real linter writes on this
 repository and exits 2, which is the shape a reading of round 2 has to take as an answer.
 */
const STAND_IN_LINTER_THAT_ANSWERS = `#!/bin/sh
# The stand-in the fixture runs instead of the repository linter: it answers with one processing failure and exits 2.
printf '%s\\n' '{"code":"core/processing-failure","message":"rust/avoidable-closure could not run this package","filename":"Cargo.toml"}'
exit 2
`;

/**
 A stand-in for the repository linter that could read nothing: it writes nothing on standard output, one line on standard
 error, and exits 2, which is a tool that answered nothing rather than a tree with no file over the budget.
 */
const STAND_IN_LINTER_THAT_ANSWERS_NOTHING = `#!/bin/sh
# The stand-in the fixture runs instead of the repository linter: it says the configuration could not be read and exits 2.
printf '%s\\n' 'stand-in linter: the configuration could not be read' >&2
exit 2
`;

/**
 The path the fixture's stand-in linter is written to, relative to the fixture's root.
 */
const STAND_IN_LINTER = 'stand-in-linter.sh';

/**
 The command's own program, which a case starts as a person would.
 */
const commandProgram = join(
  import.meta.dirname,
  'the-crate-split-rounds-left-read-from-the-tree.ts',
);

/**
 Every round number that read not done, in the order the readings were given.
 */
function notDone(readings: readonly { readonly number: number; readonly done: boolean; readonly read: { readonly count: number } }[],): readonly number[] {
  return readings
    .filter(function open(reading) {
      return (!reading.done) || (reading.read.count === 0);
    },)
    .map(function numberOf(reading) {
      return reading.number;
    },);
}

/**
 The folder the fixture every case copies is made in, which this file's own scope ends after the last case has run.
 */
await using baselineScratch = await scratchFolder({ name: 'split-left-baseline-', },);

/**
 The fixture every case copies, made once so thirteen cases pay for one tree.
 */
const baseline = await makeFixture({ where: join(
  baselineScratch.path,
  'tree',
), },);

/**
 Read something from a fresh copy of the baseline, with one fault planted in it when the case has one.

 The copy is removed when the case's own body returns, whether it returned an answer or threw, so a case leaves no folder
 of its own behind.

 @param name - what the copy is for, in the disposable folder's own name

 @param plant - the fault to plant in the copy before the body reads it, when the case plants one

 @param read - the case's body, handed the copy's root

 @returns whatever the body returned

 @example
 ```ts
 const readings = await withPlantedTree({ name: 'split-left-unplanted-', read: readRounds });
 ```
 */
async function withPlantedTree<Answer>({
  name,
  plant,
  read,
}: {
  readonly name: string;
  readonly plant?: (root: string,) => Promise<void>;
  readonly read: (root: string,) => Promise<Answer>;
},): Promise<Answer> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder this copy lives in, which this case's own scope ends.
   */
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The copy's root.
   */
  const root = await copyFixture({
    source: baseline,
    where: join(
      scratch.path,
      'tree',
    ),
  },);
  if (plant !== undefined)
    await plant(root,);
  return await read(root,);
}

/**
 Read the thirteen rounds of one copy of the baseline.

 @param root - the copy's root

 @returns the thirteen readings

 @example
 ```ts
 const readings = await withPlantedTree({ name: 'split-left-unplanted-', read: readRounds });
 ```
 */
async function readRounds(root: string,): ReturnType<typeof readEveryRound> {
  return await readEveryRound({ root, },);
}

/**
 Write one stand-in linter into a copy of the baseline, which a case about round 2 runs instead of the repository linter.

 @param root - the copy's root

 @param text - the stand-in's whole program

 @example
 ```ts
 await plantStandIn({ root, text: STAND_IN_LINTER_THAT_ANSWERS_NOTHING });
 ```
 */
async function plantStandIn({
  root,
  text,
}: {
  readonly root: string;
  readonly text: string;
},): Promise<void> {
  await writeFixtureFile({
    root,
    path: STAND_IN_LINTER,
    text,
    mode: 0o755,
  },);
}

/**
 Read the thirteen rounds of one copy of the baseline with a stand-in linter in place of the repository linter.

 @param root - the copy's root

 @returns the thirteen readings

 @example
 ```ts
 const readings = await withPlantedTree({ name: 'split-left-linter-silent-', read: readWithStandIn });
 ```
 */
async function readWithStandIn(root: string,): ReturnType<typeof readEveryRound> {
  return await readEveryRound({
    root,
    lintProgram: join(
      root,
      STAND_IN_LINTER,
    ),
  },);
}

/**
 Start the command the task runs, pointed at one copy of the tree, and answer what it printed and how it ended.

 @param root - the copy's root

 @returns what the command wrote and the status it ended with

 @example
 ```ts
 const outcome = await withPlantedTree({ name: 'split-left-command-', read: runTheCommand });
 ```
 */
async function runTheCommand(root: string,): ReturnType<typeof runCommand> {
  return await runCommand({
    command: process.execPath,
    args: [commandProgram, '--repository', root,],
    capture: true,
    allowFailure: true,
    deadlineMilliseconds: CASE_TIMEOUT_MS,
  },);
}

await describe({
  name: '',
  concurrency: ONE_AT_A_TIME,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region The unplanted fixture

    it({
      name: 'every one of the thirteen rounds reads done on the fixture with no fault planted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The thirteen readings of an untouched copy, so the baseline itself is proved rather than assumed.
         */
        const readings = await withPlantedTree({ name: 'split-left-unplanted-', read: readRounds, },);
        expect(readings,).toHaveLength(13,);
        expect(notDone(readings,),).toEqual([],);
        for (const reading of readings)
          expect(reading.read.count,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'round 3 reads done on a file-rule allow list that was read and holds no entry',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of round 3 for a fixture whose file-loop allow list holds no entry at all.
         */
        const readings = await withPlantedTree({
          name: 'split-left-empty-file-rule-',
          plant: async function emptied(root) {
            await writeFixtureFile({
              root,
              path: 'package/git-policy/cli/layout-allow-list/file-rule.txt',
              text: '# The file loops the allow list tolerates.\n',
            },);
          },
          read: readRounds,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[2]?.done,).toBe(true,);
        expect(readings[2]?.read.count,).toBe(FIXTURE_FILE_RULE_LISTS,);
        expect(readings[2]?.reason,).toContain('holds 0 entries, none of them a file loop',);
      },
    },),

    it({
      name: 'round 2 reads the linter answering with a processing failure, which is the shape this repository has',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The thirteen readings of a fixture whose linter exits 2 with one processing failure on its output.
         */
        const readings = await withPlantedTree({
          name: 'split-left-linter-answers-',
          plant: async function standIn(root) {
            await plantStandIn({
              root,
              text: STAND_IN_LINTER_THAT_ANSWERS,
            },);
          },
          read: readWithStandIn,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[1]?.reason,).toContain('it exited 2 with 1 finding of every rule',);
      },
    },),

    it({
      name: 'round 2 does not read done when the linter exits 2 with nothing on its output',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The thirteen readings of a fixture whose linter could read nothing.
         */
        const readings = await withPlantedTree({
          name: 'split-left-linter-silent-',
          plant: async function standIn(root) {
            await plantStandIn({
              root,
              text: STAND_IN_LINTER_THAT_ANSWERS_NOTHING,
            },);
          },
          read: readWithStandIn,
        },);
        expect(notDone(readings,),).toEqual([2,],);
        expect(readings[1]?.done,).toBe(false,);
        expect(readings[1]?.toolFailure,).toContain('ended with status 2 and no processing failure',);
        expect(readings[1]?.toolFailure,).toContain('the configuration could not be read',);
      },
    },),

    //endregion The unplanted fixture

    //region The ledger folder round 12 reads

    it({
      name: 'round 12 counts the entries of every file of the ledger folder and names each file that holds one',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of a copy whose ledger folder holds one entry in each of two files.
         */
        const readings = await withPlantedTree({
          name: 'split-left-round-12-two-ledgers-',
          plant: async function twoLedgers(root) {
            await writeFixtureFile({
              root,
              path: `${LEDGER_FOLDER_PATH}/${FIXTURE_WAIT_LEDGERS[0]}`,
              text: `${FIXTURE_WAIT_LEDGER}one_module.rs|thing|wait_with_output|the round that mends it has not run\n`,
            },);
            await writeFixtureFile({
              root,
              path: `${LEDGER_FOLDER_PATH}/${FIXTURE_WAIT_LEDGERS[1]}`,
              text: `${FIXTURE_WAIT_LEDGER}one_module.rs|thing|wait_with_output|the round that mends it has not run\n`,
            },);
          },
          read: readRounds,
        },);
        /**
         Round 12's line, which names the ledger folder and each of its files that still holds an entry.
         */
        const reason = readings[11]?.reason
          ?? '';
        expect(notDone(readings,),).toEqual([12,],);
        expect(readings[11]?.done,).toBe(false,);
        expect(reason,).toContain('2 waits are given no bound in',);
        expect(reason,).toContain(LEDGER_FOLDER_PATH,);
        for (const name of FIXTURE_WAIT_LEDGERS)
          expect(reason,).toContain(name,);
      },
    },),

    it({
      name: 'round 12 reads done when every file of the ledger folder holds no entry',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of a copy whose two ledger files hold notes and no entry, which is the state the last paying round
         leaves behind when it deletes its own file and the folder's page stays.
         */
        const readings = await withPlantedTree({
          name: 'split-left-round-12-empty-ledger-',
          read: readRounds,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[11]?.done,).toBe(true,);
        expect(readings[11]?.reason,).toBe('the ledger of unbounded waits is empty and its guard stands',);
      },
    },),

    //endregion The ledger folder round 12 reads

    //region One planted fault per round

    ...PLANTED_FAULTS.map(function caseOf(fault) {
      return it({
        name: `round ${String(fault.round,)} does not read done when ${fault.breaks}`,
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          /**
           The readings of a copy this case planted the fault in.
           */
          const readings = await withPlantedTree({
            name: `split-left-round-${String(fault.round,)}-`,
            plant: fault.plant,
            read: readRounds,
          },);
          expect(
            notDone(readings,),
          ).toEqual([...fault.red,],);
          /**
           The reading of the round this fault is about.
           */
          const reading = readings[fault.round - 1];
          expect(reading?.done,).toBe(false,);
          expect(reading?.reason.length,).toBeGreaterThan(0,);
        },
      },);
    },),

    //endregion One planted fault per round

    //region The five places a later round closed

    ...CLOSED_GAPS.map(function caseOf(fault) {
      return it({
        name: `round ${String(fault.round,)} does not read done when ${fault.breaks}`,
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          /**
           The readings of a copy this case planted the fault in.
           */
          const readings = await withPlantedTree({
            name: `split-left-closed-gap-${String(fault.round,)}-`,
            plant: fault.plant,
            read: readRounds,
          },);
          expect(notDone(readings,),).toEqual([...fault.red,],);
          expect(readings[fault.round - 1]?.done,).toBe(false,);
          expect(readings[fault.round - 1]?.reason.length,).toBeGreaterThan(0,);
        },
      },);
    },),

    it({
      name: 'round 7 counts the sidecars it read, those standing elsewhere and the old index files it found',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of an untouched copy, whose sidecars follow the subjects beside them and whose old index file
         stands in a folder that holds a file in place.
         */
        const readings = await withPlantedTree({
          name: 'split-left-sidecar-counts-',
          read: readRounds,
        },);
        /**
         The line round 7 printed, which names both counts.
         */
        const reason = readings[6]?.reason
          ?? '';
        expect(reason,).toContain(`${String(FIXTURE_SIDECARS.length,)} sidecars were read`,);
        expect(reason,).toContain(`${String(FIXTURE_OLD_INDEX_FILES.length,)} old index files were read`,);
        expect(reason,).toContain('none stands in a folder the move has emptied',);
      },
    },),

    it({
      name: 'round 7 reads the whole path of every file from the file that names each target folder\'s shelf, and how '
        + 'many files still stand under the level the plan\'s data spells its paths with',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of an untouched copy, whose files stand in the shelves its group file gives them.
         */
        const readings = await withPlantedTree({
          name: 'split-left-group-file-counts-',
          read: readRounds,
        },);
        /**
         The line round 7 printed, which names the file its whole paths come from and the level the tree still carries.
         */
        const reason = readings[6]?.reason
          ?? '';
        expect(reason,).toContain('every target folder a row names has its shelf in '
          + 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',);
        expect(reason,).toContain('no release file stands under the level native/ the plan\'s data spells its paths with',);
      },
    },),

    it({
      name: 'the command prints all thirteen lines and exits nonzero when the list of lifted libraries is not JSON',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The case that breaks the list, whose plant this case runs the whole command through.
         */
        const broken = CLOSED_GAPS.find(function isTheBrokenList(planted) {
          return planted.breaks === 'the list of lifted libraries is not JSON';
        },);
        expect(broken,).toBeDefined();
        if (broken === undefined)
          throw new Error('the case that breaks the list of lifted libraries is not in the list',);
        /**
         What the command answered for a copy whose list of lifted libraries is not JSON.
         */
        const outcome = await withPlantedTree({
          name: 'split-left-command-broken-list-',
          plant: broken.plant,
          read: runTheCommand,
        },);
        /**
         The command's output's lines, blank ones left out.
         */
        const lines = outcome.stdout.split('\n',)
          .map(function trimmed(line) {
            return line.trim();
          },)
          .filter(function isLine(line) {
            return line !== '';
          },);
        expect(outcome.status,).not.toBe(0,);
        expect(lines,).toHaveLength(14,);
        for (let round = 1; round <= 13; round += 1)
          expect(lines[round - 1],).toContain(`round ${String(round,)} `,);
        /**
         Round 11's line, which says the list's refusal rather than that a predicate threw.
         */
        const eleventh = lines[10] ?? '';
        expect(eleventh,).toContain('round 11 split-lift-<library>: not done',);
        expect(eleventh,).toContain('is not valid JSON',);
      },
    },),

    it({
      name: 'round 2 says the count is unknown when the linter itself failed, and never that no file is over the budget',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The thirteen readings of a fixture whose linter could read nothing.
         */
        const readings = await withPlantedTree({
          name: 'split-left-linter-reason-',
          plant: async function standIn(root) {
            await plantStandIn({
              root,
              text: STAND_IN_LINTER_THAT_ANSWERS_NOTHING,
            },);
          },
          read: readWithStandIn,
        },);
        /**
         The line round 2 printed, whose first clause is about the linter and not about the tree.
         */
        const reason = readings[1]?.reason
          ?? '';
        expect(readings[1]?.done,).toBe(false,);
        expect(reason,).not.toContain('reports no file over the budget',);
        expect(reason,).toContain('no count of the files over the code-line budget is known',);
      },
    },),

    //endregion The five places a later round closed

    //region The command a person runs

    it({
      name: 'the command prints one line per round, counts them, and exits zero on the fixture',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         What the command answered for the fixture.
         */
        const outcome = await withPlantedTree({
          name: 'split-left-command-',
          read: runTheCommand,
        },);
        /**
         Its output's lines, blank ones left out.
         */
        const lines = outcome.stdout.split('\n',)
          .map(function trimmed(line) {
            return line.trim();
          },)
          .filter(function isLine(line) {
            return line !== '';
          },);
        expect(outcome.status,).toBe(0,);
        expect(lines,).toHaveLength(14,);
        for (let round = 1; round <= 13; round += 1)
          expect(lines[round - 1],).toContain(`round ${String(round,)} `,);
        expect(lines[13],).toBe('thirteen rounds: 13 read done, 0 not done',);
      },
    },),

    it({
      name: 'the command exits nonzero and prints the round not done when a fault is planted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The fault this case plants, which is round 9's.
         */
        const fault = PLANTED_FAULTS.find(function isNinth(planted9) {
          return planted9.round === 9;
        },);
        expect(fault,).toBeDefined();
        if (fault === undefined)
          throw new Error('the round 9 fault this case plants is not in the list',);
        /**
         What the command answered for the planted copy.
         */
        const outcome = await withPlantedTree({
          name: 'split-left-command-planted-',
          plant: fault.plant,
          read: runTheCommand,
        },);
        expect(outcome.status,).not.toBe(0,);
        expect(outcome.stdout,).toContain('round 9 split-folder-lists-and-links: not done',);
        expect(outcome.stdout,).toContain('thirteen rounds: 12 read done, 1 not done',);
      },
    },),

    //endregion The command a person runs

    //region The line one reading prints

    it({
      name: 'a line names its round, its reading and how much was read, and never reads done on a reading of nothing',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A reading that found the round done but counted nothing, which is the shape a broken predicate has.
         */
        const line = lineOf({
          reading: {
            number: 6,
            round: 'split-flat-re-exports',
            done: true,
            read: {
              count: 0,
              noun: 'source files',
            },
            reason: 'no re-export stands outside an index file',
          },
        },);
        expect(line,).toBe(
          'round 6 split-flat-re-exports: not done (read 0 source files; nothing was read, so nothing is proved; '
            + 'no re-export stands outside an index file)',
        );
      },
    },),

    it({
      name: 'a line names the tool that failed apart from the finding it was read with',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A reading whose own tool refused, which is a refusal to read rather than a finding about the tree.
         */
        const line = lineOf({
          reading: {
            number: 2,
            round: 'split-oversized-files',
            done: false,
            read: {
              count: 3,
              noun: 'source files',
            },
            reason: '1 files are over the code-line budget: a.rs',
            toolFailure: 'monochromatic-lint could not run rust/max-lines, so the count is unknown',
          },
        },);
        expect(line,).toContain('; its tool failed: monochromatic-lint could not run rust/max-lines',);
      },
    },),

    //endregion The line one reading prints
  ],
},);
