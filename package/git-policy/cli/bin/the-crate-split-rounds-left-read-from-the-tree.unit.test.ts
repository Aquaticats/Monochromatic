/**
 The planted controls of the crate split's thirteen round predicates: one fixture tree in the plan's end state that every
 round reads done from, one fault planted in a copy of it for each round, and one more for each place a later round
 closed, which the rounds it names must not read done through.

 The tree is the plan's end state and not a tree in transit
 (`doc/planning/cli-git-source-layout-target-tree.md`, sections "Move order", "Which libraries are lifted", "What the
 split's command reads once a library has left the crate" and "Round 8, the byte tests: three decisions taken ahead of its
 brief"):

 - every folder of the program stands at the whole path its placement names, under its group and with no level above it,
   and the four crate names the plan folds into the program are folders of the program rather than packages of their own;
 - the five libraries `layout-placement/the-libraries-the-split-lifts.json` names stand as packages of their own under
   `package/<job>/core-rust`, and no file the placing gives one of them stands under the program crate's `src`;
 - the program's manifest keeps its binary, its one test target and its release profile, holds a dependency line for each
   lifted library a program file names, and holds no line for a crate only a lifted library's file names;
 - the program's two layout allow lists and each lifted package's two hold no tolerated finding;
 - the ledger of test waits given no bound is empty with its guard standing in the program;
 - one file of the program declares the byte tests, which every other program file calls;
 - no re-export stands outside a mod.rs, in the program or in a lifted package.

 A predicate proved only by this checkout is proved by nothing: the tree changes under it every day, and a predicate that
 cannot be shown red could be a predicate that only ever prints done. So each round reads the same fixture twice, once
 untouched and once with the one thing it is about broken, and the fault is planted in a temporary folder of this test's
 own (`AGENTS.md` rule `THR`). Each fault's case runs the real command against its copy too, so the round's own line is
 shown printed as not done and the command's exit status is shown to be the refusal it promises.

 The copies the closes read are these: a sidecar nothing in its folder names, which the move must not treat as a file it
 followed; a program file under a folder of the right name in the wrong group; an old index file in a folder the move has
 emptied; and the list of lifted libraries that names no library, is not JSON, or is missing. Each of those turned a line
 green before the round that closed it, so its case here fails by name on that code.
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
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
import { roundNine, } from './the-crate-split-rounds-left-file-readings.ts';
import { entryLines, } from './the-crate-split-rounds-left-lines.ts';
import { standingAt, } from './native-folder-rule-tree.ts';
import {
  readEveryRound,
  type RoundReading,
} from './the-crate-split-rounds-left-predicates.ts';
import {
  type CommandOutcome,
  runCommand,
} from './native-verification-process.ts';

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
 The five libraries the plan lifts, in the order its own list gives them
 (`layout-placement/the-libraries-the-split-lifts.json`, whose lists the fixture copies here).

 The order is the plan's dependency order for round 5 as well, so a library may name the libraries above its own place in
 this list and none below it.
 */
const LIFTED_LIBRARIES: readonly string[] = [
  'disposable-test-folders',
  'parallel-work-within-a-budget',
  'dependent-version-bump-check',
  'starting-and-watching-programs',
  'fix-packages-after-copying-a-folder',
];

/**
 The four libraries the plan folds into the program, in the order the plan's list gives them.

 None of them is a package: every folder the placing gives one stands under a group of the program, so a row of the
 fixture's data names the folded crate and the file stands like any other program file.
 */
const FOLDED_LIBRARIES: readonly string[] = [
  'safe-file-saving',
  'linux-file-and-disk-calls',
  'text-time-and-log-line-formats',
  'talking-to-the-systemd-user-manager',
];

/**
 The group the fixture's first program folder stands under, which the placement data names for it.

 The program's folders stand in group folders one level deep, and a file under the right folder name in another group is
 one the whole path catches and a comparison of the last folder name does not.
 */
const PROGRAM_GROUP = 'understanding_the_git_command_you_typed';

/**
 The folder the fixture places its first program module in, which round 7 reads at its whole path.
 */
const PLACED_PROGRAM_FOLDER = 'reading_the_command';

/**
 The name of the program module that stands in that folder, which the data keys one row by.
 */
const PLACED_PROGRAM_MODULE = 'one_module';

/**
 The second group the placement data names, which is where the fault of the wrong group plants a file.
 */
const OTHER_PROGRAM_GROUP = 'running_every_check_in_order';

/**
 The folder the fixture's checks live in, which stands under the second group.
 */
const CHECK_FOLDER = 'guarding_the_tree';

/**
 The folder the placement data names no group for, which is where the fixture keeps a program file under its own name.
 */
const UNGROUPED_FOLDER = 'repairing_installed_packages';

/**
 The group the file that declares the byte tests stands under.
 */
const BYTE_TESTS_GROUP = 'waits_logs_names_and_checksums_used_everywhere';

/**
 The folder the file that declares the byte tests stands in.
 */
const BYTE_TESTS_FOLDER = 'reading_the_bytes';

/**
 The name of the module that declares the byte tests, which is the one shared file round 8 reads done from.
 */
const BYTE_TESTS_MODULE = 'the_bytes_of_a_line';

/**
 The file the crate's published names stand in, which round 8 reads a published name's one line against.
 */
const PUBLISHED_NAMES_PATH = 'package/git-policy/cli/src/source_guard/items_nameable_from_outside_release.txt';

/**
 The module path the fixture's published name is listed under: the module of the file that declares it, read from the
 crate's library root, which a fixture with no `lib.rs` reads as its whole source root.
 */
const PUBLISHED_NAME_MODULE_PATH = `${PROGRAM_GROUP}::${PLACED_PROGRAM_FOLDER}::${PLACED_PROGRAM_MODULE}`;

/**
 The fixture's list of published names: the one name a release publishes out of the module beside it, kept as one line that
 calls the shared byte test.

 The list is what round 8 excuses a declaration by, so the fixture holds one: a fixture that excused nothing would prove
 exit 0 on a tree short of the plan's end, which keeps three published names as one-line calls.
 */
const FIXTURE_PUBLISHED_NAMES = `# The names another crate can reach, which this release publishes.\n${PUBLISHED_NAME_MODULE_PATH} fn is_slash\n`;

/**
 The name of the module a case writes into the program crate's `src` while the placement gives it to a lifted library, which
 is the state of a tree before that library's lift.
 */
const TRANSIT_MODULE = 'a_holder_of_a_file';

/**
 The name of the module that holds step 2's and step 4's named shapes, which rounds 1 and 4 read them from.
 */
const SHAPES_MODULE = 'the_shapes_of_a_command';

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
 The folder the test-folders library's own module stands in, inside the library's package.
 */
const TEST_FOLDERS_LIBRARY_FOLDER = 'folders_child_processes_and_sinks_a_test_throws_away';

/**
 The module of the test-folders library the fixture's placement data names.

 Round 10 reads a library lifted only when a row of the plan's data gives it a file: a manifest and source of the
 library's own are two of the facts of a lift, and the row is the one that says which files the library takes.
 */
const TEST_FOLDERS_LIBRARY_MODULE = 'test_support';

/**
 The folder the test-folders library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_TEST_FOLDERS_LIBRARY = 'disposable_test_folders';

/**
 The library whose files the fixture places in the library's own package, beside the test-folders library.

 Round 5 needs a file the placing gives a lifted library, and the plan's end state leaves every one of those in the
 library's package, so this library's one module stands there and in no folder of the program crate.
 */
const PARALLEL_LIBRARY = 'parallel-work-within-a-budget';

/**
 The folder the parallel-work library's own module stands in, inside the library's package.
 */
const PARALLEL_LIBRARY_FOLDER = 'running_jobs_side_by_side';

/**
 The module of the parallel-work library the fixture's placement data names.
 */
const PARALLEL_LIBRARY_MODULE = 'shared';

/**
 The folder the parallel-work library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_PARALLEL_LIBRARY = 'parallel_work_within_a_budget';

/**
 The library that reads the version of a dependency, which the fixture's program depends on by a manifest line.
 */
const VERSION_LIBRARY = 'dependent-version-bump-check';

/**
 The folder that library's own module stands in, inside its package.
 */
const VERSION_LIBRARY_FOLDER = 'reading_a_version';

/**
 The module of that library the fixture's placement data names.
 */
const VERSION_LIBRARY_MODULE = 'version_of_a_dependency';

/**
 The folder that library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_VERSION_LIBRARY = 'dependent_version_bump_check';

/**
 The library that starts and watches programs, whose package holds a module of its own.
 */
const PROGRAMS_LIBRARY = 'starting-and-watching-programs';

/**
 The folder that library's own module stands in, inside its package.
 */
const PROGRAMS_LIBRARY_FOLDER = 'starting_a_program';

/**
 The module of that library the fixture's placement data names.
 */
const PROGRAMS_LIBRARY_MODULE = 'starting_a_program';

/**
 The folder that library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_PROGRAMS_LIBRARY = 'starting_and_watching_programs';

/**
 The last library the plan lifts, which repairs an installed package after a folder is copied.
 */
const PACKAGES_LIBRARY = 'fix-packages-after-copying-a-folder';

/**
 The folder that library's own module stands in, inside its package.
 */
const PACKAGES_LIBRARY_FOLDER = 'relinking_a_package';

/**
 The module of that library the fixture's placement data names.
 */
const PACKAGES_LIBRARY_MODULE = 'relinking_a_package';

/**
 The folder that library stands under until its lift, spelled as that crate's name spells it.
 */
const SPELLED_PACKAGES_LIBRARY = 'fix_packages_after_copying_a_folder';

/**
 The folded library whose one folder the fixture places under the group the byte tests stand in.
 */
const SAVING_LIBRARY = 'safe-file-saving';

/**
 The folder the folded saving library's file stands in, under its group.
 */
const SAVING_LIBRARY_FOLDER = 'saving_a_file';

/**
 The folded library whose one folder the fixture places under the shelf its own crate names.
 */
const DISK_LIBRARY = 'linux-file-and-disk-calls';

/**
 The folder the folded disk library's file stands in, under its group.
 */
const DISK_LIBRARY_FOLDER = 'reading_a_disk';

/**
 The group the folded disk library's folder stands under, which is the shelf the plan's own file names after that crate.
 */
const DISK_GROUP = 'linux_file_and_disk_calls';

/**
 The folded library that formats the text of a line.
 */
const LINE_FORMAT_LIBRARY = 'text-time-and-log-line-formats';

/**
 The folder the folded line-format library's file stands in, under its group.
 */
const LINE_FORMAT_LIBRARY_FOLDER = 'formatting_a_line';

/**
 The folded library that asks the account's user manager for something.
 */
const MANAGER_LIBRARY = 'talking-to-the-systemd-user-manager';

/**
 The folder the folded manager library's file stands in, under its group.
 */
const MANAGER_LIBRARY_FOLDER = 'asking_the_manager';

/**
 The group the folded manager library's folder stands under.
 */
const MANAGER_GROUP = 'the_background_commit_helper';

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
 The placement rows the fixture's data holds: one for every Rust file of the program, and one for every file a lifted
 library's package holds.

 A row names the crate, the target folder and the file name, and a row that names a crate the plan folds into the program
 places a program file: the file stands at `src/<the shelf its group file names>/<folder>/<file>.rs`, or at
 `src/<folder>/<file>.rs` for a folder the data puts directly under `src`. A row that names a lifted library places the
 file inside that library's package, at `src/<folder>/<file>.rs` and with no group above it.
 */
const FIXTURE_PLACEMENT_ROWS: Readonly<Record<string, readonly [string, string, string]>> = {
  main: ['cli', '', 'main'],
  [PLACED_PROGRAM_MODULE]: ['cli', PLACED_PROGRAM_FOLDER, PLACED_PROGRAM_MODULE],
  [SHAPES_MODULE]: ['cli', PLACED_PROGRAM_FOLDER, SHAPES_MODULE],
  [BYTE_TESTS_MODULE]: ['cli', BYTE_TESTS_FOLDER, BYTE_TESTS_MODULE],
  another_module: ['cli', CHECK_FOLDER, 'another_module'],
  every_test_wait_is_bounded: ['cli', CHECK_FOLDER, 'every_test_wait_is_bounded'],
  fix_a_package: ['cli', UNGROUPED_FOLDER, 'fix_a_package'],
  shared: [PARALLEL_LIBRARY, PARALLEL_LIBRARY_FOLDER, PARALLEL_LIBRARY_MODULE],
  version_of_a_dependency: [VERSION_LIBRARY, VERSION_LIBRARY_FOLDER, VERSION_LIBRARY_MODULE],
  starting_a_program: [PROGRAMS_LIBRARY, PROGRAMS_LIBRARY_FOLDER, PROGRAMS_LIBRARY_MODULE],
  relinking_a_package: [PACKAGES_LIBRARY, PACKAGES_LIBRARY_FOLDER, PACKAGES_LIBRARY_MODULE],
  [TEST_FOLDERS_LIBRARY_MODULE]: [TEST_FOLDERS_LIBRARY, TEST_FOLDERS_LIBRARY_FOLDER, TEST_FOLDERS_LIBRARY_MODULE],
  saving_a_file: [SAVING_LIBRARY, SAVING_LIBRARY_FOLDER, 'saving_a_file'],
  free_space_on_a_disk: [DISK_LIBRARY, DISK_LIBRARY_FOLDER, 'free_space_on_a_disk'],
  text_of_a_line: [LINE_FORMAT_LIBRARY, LINE_FORMAT_LIBRARY_FOLDER, 'text_of_a_line'],
  asking_the_manager: [MANAGER_LIBRARY, MANAGER_LIBRARY_FOLDER, 'asking_the_manager'],
};

/**
 The fixture's group file: the shelf of every target folder its trees stand files in.

 Round 7 reads the whole path of a file from this file and from nothing else, so the fixture holds one. It carries the
 rows of the folders its tree stands files in, and a row for each crate name the data places, because the file answers
 both which shelf a folder stands under and which crates the split lifts.
 */
const FIXTURE_GROUP_FILE = `${JSON.stringify(
  {
    target_folders: {
      [`cli/${PLACED_PROGRAM_FOLDER}`]: {
        crate: 'cli',
        folder: PLACED_PROGRAM_FOLDER,
        stands_under: PROGRAM_GROUP,
        why: 'The fixture puts this folder under its group.',
        what_it_holds: 'The fixture\'s command-reading modules.',
      },
      [`cli/${CHECK_FOLDER}`]: {
        crate: 'cli',
        folder: CHECK_FOLDER,
        stands_under: OTHER_PROGRAM_GROUP,
        why: 'The fixture puts this folder under its group.',
        what_it_holds: 'The fixture\'s checks of the tree.',
      },
      [`cli/${BYTE_TESTS_FOLDER}`]: {
        crate: 'cli',
        folder: BYTE_TESTS_FOLDER,
        stands_under: BYTE_TESTS_GROUP,
        why: 'The fixture puts the one file that declares the byte tests under its group.',
        what_it_holds: 'The fixture\'s one shared file of byte tests.',
      },
      [`cli/${UNGROUPED_FOLDER}`]: {
        crate: 'cli',
        folder: UNGROUPED_FOLDER,
        stands_under: UNGROUPED_FOLDER,
        why: 'The fixture keeps this folder as an entry of one folder, which stands under its own name.',
        what_it_holds: 'The fixture\'s repair of an installed package.',
      },
      [`${SAVING_LIBRARY}/${SAVING_LIBRARY_FOLDER}`]: {
        crate: SAVING_LIBRARY,
        folder: SAVING_LIBRARY_FOLDER,
        stands_under: BYTE_TESTS_GROUP,
        why: 'The fixture folds this library into the program, so its folder stands under a group of the program.',
        what_it_holds: 'The fixture\'s saving of a file so a crash leaves no half file.',
      },
      [`${DISK_LIBRARY}/${DISK_LIBRARY_FOLDER}`]: {
        crate: DISK_LIBRARY,
        folder: DISK_LIBRARY_FOLDER,
        stands_under: DISK_GROUP,
        why: 'The fixture folds this library into the program, so its folder stands under a group of the program.',
        what_it_holds: 'The fixture\'s reading of the free space on a disk.',
      },
      [`${LINE_FORMAT_LIBRARY}/${LINE_FORMAT_LIBRARY_FOLDER}`]: {
        crate: LINE_FORMAT_LIBRARY,
        folder: LINE_FORMAT_LIBRARY_FOLDER,
        stands_under: BYTE_TESTS_GROUP,
        why: 'The fixture folds this library into the program, so its folder stands under a group of the program.',
        what_it_holds: 'The fixture\'s formatting of the text of a line.',
      },
      [`${MANAGER_LIBRARY}/${MANAGER_LIBRARY_FOLDER}`]: {
        crate: MANAGER_LIBRARY,
        folder: MANAGER_LIBRARY_FOLDER,
        stands_under: MANAGER_GROUP,
        why: 'The fixture folds this library into the program, so its folder stands under a group of the program.',
        what_it_holds: 'The fixture\'s asking the account\'s user manager for something.',
      },
      [`${TEST_FOLDERS_LIBRARY}/${TEST_FOLDERS_LIBRARY_FOLDER}`]: {
        crate: TEST_FOLDERS_LIBRARY,
        folder: TEST_FOLDERS_LIBRARY_FOLDER,
        stands_under: SPELLED_TEST_FOLDERS_LIBRARY,
        why: 'The fixture\'s test-folders library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s folders, children and sinks a test throws away.',
      },
      [`${PARALLEL_LIBRARY}/${PARALLEL_LIBRARY_FOLDER}`]: {
        crate: PARALLEL_LIBRARY,
        folder: PARALLEL_LIBRARY_FOLDER,
        stands_under: SPELLED_PARALLEL_LIBRARY,
        why: 'The fixture\'s parallel-work library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s jobs that run side by side.',
      },
      [`${VERSION_LIBRARY}/${VERSION_LIBRARY_FOLDER}`]: {
        crate: VERSION_LIBRARY,
        folder: VERSION_LIBRARY_FOLDER,
        stands_under: SPELLED_VERSION_LIBRARY,
        why: 'The fixture\'s version-bump library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s reading of the version of a dependency.',
      },
      [`${PROGRAMS_LIBRARY}/${PROGRAMS_LIBRARY_FOLDER}`]: {
        crate: PROGRAMS_LIBRARY,
        folder: PROGRAMS_LIBRARY_FOLDER,
        stands_under: SPELLED_PROGRAMS_LIBRARY,
        why: 'The fixture\'s programs library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s starting of a program and the watching of it.',
      },
      [`${PACKAGES_LIBRARY}/${PACKAGES_LIBRARY_FOLDER}`]: {
        crate: PACKAGES_LIBRARY,
        folder: PACKAGES_LIBRARY_FOLDER,
        stands_under: SPELLED_PACKAGES_LIBRARY,
        why: 'The fixture\'s packages library stands under its spelled folder until its lift.',
        what_it_holds: 'The fixture\'s relinking of an installed package.',
      },
    },
    libraries: {
      [TEST_FOLDERS_LIBRARY]: {
        spelled_as: SPELLED_TEST_FOLDERS_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The split lifts this library, so its folder stands inside its own package.',
      },
      [PARALLEL_LIBRARY]: {
        spelled_as: SPELLED_PARALLEL_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The split lifts this library, so its folder stands inside its own package.',
      },
      [VERSION_LIBRARY]: {
        spelled_as: SPELLED_VERSION_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The split lifts this library, so its folder stands inside its own package.',
      },
      [PROGRAMS_LIBRARY]: {
        spelled_as: SPELLED_PROGRAMS_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The split lifts this library, so its folder stands inside its own package.',
      },
      [PACKAGES_LIBRARY]: {
        spelled_as: SPELLED_PACKAGES_LIBRARY,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The split lifts this library, so its folder stands inside its own package.',
      },
      [SAVING_LIBRARY]: {
        spelled_as: 'safe_file_saving',
        stands: 'folded into the program',
        holds_target_folders: true,
        why: 'This library folds into the program, so no folder is named for it.',
      },
      [DISK_LIBRARY]: {
        spelled_as: DISK_GROUP,
        stands: 'folded into the program',
        holds_target_folders: true,
        why: 'This library folds into the program, so no folder is named for it.',
      },
      [LINE_FORMAT_LIBRARY]: {
        spelled_as: 'text_time_and_log_line_formats',
        stands: 'folded into the program',
        holds_target_folders: true,
        why: 'This library folds into the program, so no folder is named for it.',
      },
      [MANAGER_LIBRARY]: {
        spelled_as: 'talking_to_the_systemd_user_manager',
        stands: 'folded into the program',
        holds_target_folders: true,
        why: 'This library folds into the program, so no folder is named for it.',
      },
    },
  },
  undefined,
  2,
)}
`;

/**
 The plan's placement data as a fixture holds it: the rows above and one source folder the move has already emptied, so
 round 7 reads the table without reading a folder that stands.

 The emptied folder's key keeps the level the plan's own data spells its paths with, which is what lets round 7's line say
 that no release file stands under it. The fixture carries no `after_adopted_crates.program_groups` map: the shelf of each
 target folder is the project's own file's business, and a fixture whose only group map is the older one would be a tree
 no reading can place.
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
 The fixture's copy of the plan's decision about its libraries: the five the plan lifts, in its order, and the four it
 folds into the program.

 The lists are the real file's own, and the reading asks them in the order `layout-placement/README.md` gives. Rounds 10,
 11 and 13 read this list rather than every crate the placement data names.
 */
const FIXTURE_LIFTED_LIBRARIES = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [...LIFTED_LIBRARIES,],
    'folded into the program': [...FOLDED_LIBRARIES,],
    decided: 'the fixture\'s copy of the plan\'s own list',
  },
  undefined,
  2,
)}
`;

/**
 The path of the program's file-loop allow list, which round 3 reads and a case plants an index item in.
 */
const PROGRAM_FILE_RULE_LIST = 'package/git-policy/cli/layout-allow-list/file-rule.txt';

/**
 The path of the program's folder-rule allow list, which round 9 reads and a case plants a finding in.
 */
const PROGRAM_FOLDER_RULE_LIST = 'package/git-policy/cli/layout-allow-list/folder-rule.txt';

/**
 The path of the plan's list of lifted libraries, which rounds 3, 5, 9, 10, 11 and 13 read.
 */
const LIFTED_LIBRARIES_LIST = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The path of the plan's placement data, which rounds 5, 7, 8, 10, 11 and 13 read.
 */
const PLACEMENT_DATA = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The program's manifest, which rounds 10, 11 and 13 read.
 */
const PROGRAM_MANIFEST = 'package/git-policy/cli/Cargo.toml';

/**
 The fixture's program module the shapes of step 2 and step 4 stand in, which rounds 1 and 4 read their names from.

 Its declarations are the five names of step 2 and the four shapes of step 4, so a fault takes a declaration away and the
 round that reads it turns red.
 */
const FIXTURE_SHAPES_SOURCE = `//! The shapes a command hands on, which step 2's named changes and step 4's call changes stand in.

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

/// The settings and attributes files a scope is built from.
pub fn from_variables(
    system_default: Option<String>,
    system_attributes: Option<String>,
) -> ConversionEnvironment {
    return ConversionEnvironment {
        step_record: CurrentStepRecord { step: system_default.unwrap_or_default() },
    };
}

/// The copy of a file that never overwrites one, which step 2 gives the error type the plan names.
pub fn copy_file_exclusive() -> Result<(), std::io::Error> {
    return Ok(());
}

/// The rename that refuses to replace what stands at the destination.
pub fn rename_noreplace() {}

/// The hint a failing engine gets.
pub fn engine_failure_hint() {}

/// The hint a push carries.
pub fn push_hint_field() {}

/// The facts a worktree command states.
pub mod worktree_command_facts {}

/// The action a caller builds to run after a stopped step, which is step 4's fifth call change.
pub trait AfterTheStop {
    fn after_the_stop(&self);
}

/// The watcher of a stopped step, which takes the action its caller builds.
pub fn watch(waiting_for: String, after_the_stop: Option<&dyn AfterTheStop>) {}
`;

/**
 The fixture's first program module, which names the library the program depends on and declares its own sidecar.
 */
const FIXTURE_PROGRAM_SOURCE = `//! A module the plan places in the program crate, which names the library the program depends on.

use monochromatic_dependent_version_bump_check::reading_a_version::version_of_a_dependency;

/// One number the program names.
pub const ONE: u8 = 1;

/// A call the program makes.
pub fn thing() {}

/// The version this module asks the library for.
pub fn version() -> u8 {
    return version_of_a_dependency();
}

/// The controls of this module, named here because a sidecar follows its subject.
#[path = "one_module_tests.rs"]
mod one_module_tests;

/// The published name the release keeps, as one line that calls the shared byte test, which the plan excuses.
pub fn is_slash(byte: &u8) -> bool {
    return crate::${BYTE_TESTS_GROUP}::${BYTE_TESTS_FOLDER}::${BYTE_TESTS_MODULE}::is_slash(byte);
}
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
 The fixture's crate root of the program, which stands at the crate's own root and holds nothing another round reads.
 */
const FIXTURE_PROGRAM_MAIN = `//! The program the crate builds, which step 11 keeps as what is left.

/// One number the program's own root names.
pub const VERSION: u8 = 1;
`;

/**
 The fixture's one file that declares the byte tests, which every program file calls and no lifted package repeats.

 Its four bodies are the four one-line tests debt ledger item 12 counts, so the file is the round's shared home.
 */
const FIXTURE_BYTE_TESTS_SOURCE = `//! The one file of the program that declares the byte tests every caller shares.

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
 The folded saving library's one program file, which stands under the group its row's shelf names.
 */
const FIXTURE_SAVING_SOURCE = `//! A file the plan folds into the program, whose folder the data sends under a group.

/// One number this file names.
pub const SAVED: u8 = 1;
`;

/**
 The folded disk library's one file, which stands under the shelf its own crate names.
 */
const FIXTURE_DISK_SOURCE = `//! A file the plan folds into the program, whose folder the data sends under a group.

/// One number this file names.
pub const FREE: u8 = 1;
`;

/**
 The folded line-format library's one file.
 */
const FIXTURE_LINE_FORMAT_SOURCE = `//! A file the plan folds into the program, whose folder the data sends under a group.

/// One number this file names.
pub const FORMATTED: u8 = 1;
`;

/**
 The folded manager library's one file.
 */
const FIXTURE_MANAGER_SOURCE = `//! A file the plan folds into the program, whose folder the data sends under a group.

/// One number this file names.
pub const ASKED: u8 = 1;
`;

/**
 The binstall metadata step 11 keeps in the program's manifest, which a case takes away to show that the reading finds it
 gone.

 It is a table of the manifest rather than a line, because a reading that asked for the word `binstall` anywhere in the file
 would read a comment about it as the table itself.
 */
const FIXTURE_BINSTALL_SECTION = `[package.metadata.binstall]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ target }-v{ version }.tar.gz"

`;

/**
 The fixture's program manifest: the sections step 11 keeps, a line for each lifted library a program file names, and no
 line for a crate only a lifted library's file names.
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
${FIXTURE_BINSTALL_SECTION}[dependencies]
serde = "1"
monochromatic-${VERSION_LIBRARY} = "=0.0.0"

[profile.release]
opt-level = 3
`;

/**
 The fixture's file-loop allow list: notes and no tolerated finding, which is round 3 read done.
 */
const FIXTURE_FILE_RULE = `# The file loops the program's allow list tolerates.
# The plan's end state leaves no finding of this rule tolerated, so this list holds no entry.
`;

/**
 The fixture's folder-rule allow list: notes and no tolerated finding, which is round 9 read done.
 */
const FIXTURE_FOLDER_RULE = `# The folder, link and file-list findings the program's allow list tolerates.
# The plan's end state leaves no finding of this rule tolerated, so this list holds no entry.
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
 The fixture's ledger of unbounded waits: notes and no entry, which is round 12 read done.
 */
const FIXTURE_WAIT_LEDGER = `# The child waits of this crate's test sources that are given no bound yet.
#
# One line per site.  The guard reads this file with every other file of the folder.
`;

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 One lifted package's file-loop allow list, which the round that lifts the library writes beside its crate.

 The plan gives each lifted package the two layout rules with allow lists of its own, and the plan's end state leaves both
 empty of a tolerated finding.

 @param library - the library whose list this is

 @returns the list's whole text
 */
function liftedFileRule({ library, }: {
  readonly library: string;
},): string {
  return `# The file loops the ${library} package's allow list tolerates.\n`
    + '# The plan\'s end state leaves no finding of this rule tolerated, so this list holds no entry.\n';
}

/**
 One lifted package's folder-rule allow list, which the round that lifts the library writes beside its crate.

 @param library - the library whose list this is

 @returns the list's whole text
 */
function liftedFolderRule({ library, }: {
  readonly library: string;
},): string {
  return `# The folder, link and file-list findings the ${library} package's allow list tolerates.\n`
    + '# The plan\'s end state leaves no finding of this rule tolerated, so this list holds no entry.\n';
}

/**
 One lifted package's crate root, which declares a number its own module reaches by the crate's own name.

 @param library - the library whose crate root this is

 @returns the crate root's whole text
 */
function liftedLibraryRoot({ library, }: {
  readonly library: string;
},): string {
  return `//! The crate root of the ${library} library, which the plan lifts out of the program.\n\n`
    + '/// One number this library\'s own files reach.\npub const LIFTED: u8 = 1;\n';
}

/**
 One lifted package's manifest, which step 10 gives a path dependency pinned to one version for every library crate its
 files name, and which names no crate of the program.

 The version-bump library's file names the parallel-work library's crate, so its manifest owes that crate an entry; every
 other package's files name their own crate alone.

 @param library - the library whose manifest this is

 @returns the manifest's whole text
 */
function liftedLibraryManifest({ library, }: {
  readonly library: string;
},): string {
  /**
   The dependency the library's files owe an entry for, and no entry for a package whose files name no other library.
   */
  const dependencies = library === VERSION_LIBRARY
    ? `\n[dependencies]\nmonochromatic-${PARALLEL_LIBRARY} = { path = "../../${PARALLEL_LIBRARY}/core-rust", version = `
      + `"=0.0.0" }\n`
    : '';
  return `[package]\nname = "monochromatic-${library}"\nversion = "0.0.0"\n${dependencies}`;
}

/**
 One lifted package's page, whose first paragraph step 10 asks to be the library's job line.

 @param library - the library whose page this is

 @returns the page's whole text
 */
function liftedLibraryReadme({ library, }: {
  readonly library: string;
},): string {
  return `# monochromatic-${library}\n\nThe job the ${library} library does, in one paragraph.\n`;
}

/**
 One lifted package's task file, which step 10 asks for like a sibling package's.

 @param library - the library whose task file this is

 @returns the file's whole text
 */
function liftedLibraryMise({ library, }: {
  readonly library: string;
},): string {
  return `[tasks.lint]\ndescription = "cargo check the monochromatic-${library} crate (no codegen)"\n`
    + 'run = "cargo check"\n';
}

/**
 The path one lifted package's manifest stands at.

 @param library - the library whose package it is

 @returns the path under the repository root
 */
function liftedLibraryManifestPath({ library, }: {
  readonly library: string;
},): string {
  return `package/${library}/core-rust/Cargo.toml`;
}

/**
 The path one lifted package's crate root stands at.

 @param library - the library whose package it is

 @returns the path under the repository root
 */
function liftedLibraryRootPath({ library, }: {
  readonly library: string;
},): string {
  return `package/${library}/core-rust/src/lib.rs`;
}

/**
 The path one file the placing gives a lifted library stands at inside its package.

 @param library - the library whose package it is

 @param folder - the target folder the row names

 @param module - the file name the row names, without the Rust ending

 @returns the path under the repository root
 */
function liftedLibraryFilePath({
  library,
  folder,
  module,
}: {
  readonly library: string;
  readonly folder: string;
  readonly module: string;
},): string {
  return `package/${library}/core-rust/src/${folder}/${module}.rs`;
}

/**
 Every file the fixture tree holds, in the order they are written.

 The list is the whole of the tree: a case that plants a fault adds a file, changes one of these, or removes one, and
 nothing else differs between the two readings.
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: 'monochromatic-lint.config.jsonc',
      text: FIXTURE_CONFIGURATION,
    },
    {
      path: PLACEMENT_DATA,
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: PROGRAM_MANIFEST,
      text: FIXTURE_PROGRAM_MANIFEST,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
      text: FIXTURE_GROUP_FILE,
    },
    {
      path: LIFTED_LIBRARIES_LIST,
      text: FIXTURE_LIFTED_LIBRARIES,
    },
    {
      path: PROGRAM_FILE_RULE_LIST,
      text: FIXTURE_FILE_RULE,
    },
    {
      path: PROGRAM_FOLDER_RULE_LIST,
      text: FIXTURE_FOLDER_RULE,
    },
    {
      path: 'package/git-policy/cli/src/main.rs',
      text: FIXTURE_PROGRAM_MAIN,
    },
    {
      path: PUBLISHED_NAMES_PATH,
      text: FIXTURE_PUBLISHED_NAMES,
    },
    {
      path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${PLACED_PROGRAM_MODULE}.rs`,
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
      path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
      text: FIXTURE_SHAPES_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${BYTE_TESTS_GROUP}/${BYTE_TESTS_FOLDER}/${BYTE_TESTS_MODULE}.rs`,
      text: FIXTURE_BYTE_TESTS_SOURCE,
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
      path: `package/git-policy/cli/src/${BYTE_TESTS_GROUP}/${SAVING_LIBRARY_FOLDER}/saving_a_file.rs`,
      text: FIXTURE_SAVING_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${DISK_GROUP}/${DISK_LIBRARY_FOLDER}/free_space_on_a_disk.rs`,
      text: FIXTURE_DISK_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${BYTE_TESTS_GROUP}/${LINE_FORMAT_LIBRARY_FOLDER}/text_of_a_line.rs`,
      text: FIXTURE_LINE_FORMAT_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${MANAGER_GROUP}/${MANAGER_LIBRARY_FOLDER}/asking_the_manager.rs`,
      text: FIXTURE_MANAGER_SOURCE,
    },
    ...LIFTED_LIBRARIES.flatMap(function filesOf(library) {
      return [
        {
          path: liftedLibraryManifestPath({ library, },),
          text: liftedLibraryManifest({ library, },),
        },
        {
          path: `package/${library}/core-rust/README.md`,
          text: liftedLibraryReadme({ library, },),
        },
        {
          path: `package/${library}/core-rust/mise.toml`,
          text: liftedLibraryMise({ library, },),
        },
        {
          path: liftedLibraryRootPath({ library, },),
          text: liftedLibraryRoot({ library, },),
        },
        {
          path: `package/${library}/core-rust/layout-allow-list/file-rule.txt`,
          text: liftedFileRule({ library, },),
        },
        {
          path: `package/${library}/core-rust/layout-allow-list/folder-rule.txt`,
          text: liftedFolderRule({ library, },),
        },
      ];
    },),
    {
      path: liftedLibraryFilePath({
        library: TEST_FOLDERS_LIBRARY,
        folder: TEST_FOLDERS_LIBRARY_FOLDER,
        module: TEST_FOLDERS_LIBRARY_MODULE,
      },),
      text: `//! The module the test-folders library's package holds.

use crate::LIFTED;

/// One folder a test throws away.
pub fn a_folder_a_test_throws_away() -> u8 {
    return LIFTED;
}
`,
    },
    {
      path: liftedLibraryFilePath({
        library: PARALLEL_LIBRARY,
        folder: PARALLEL_LIBRARY_FOLDER,
        module: PARALLEL_LIBRARY_MODULE,
      },),
      text: `//! The module the parallel-work library's package holds, whose jobs run side by side.

use sysinfo::System;

use crate::LIFTED;

/// How much memory the machine has, which the library reads with its own crate's dependency.
pub fn total_memory() -> u64 {
    let system = System::new();
    return system.total_memory();
}

/// One number this module names, which the library's own crate root holds.
pub fn lifted() -> u8 {
    return LIFTED;
}
`,
    },
    {
      path: liftedLibraryFilePath({
        library: VERSION_LIBRARY,
        folder: VERSION_LIBRARY_FOLDER,
        module: VERSION_LIBRARY_MODULE,
      },),
      text: `//! The module the version-bump library's package holds.

use monochromatic_parallel_work_within_a_budget::running_jobs_side_by_side::shared::total_memory;

use crate::LIFTED;

/// One version this module reads.
pub fn version_of_a_dependency() -> u8 {
    return LIFTED;
}
`,
    },
    {
      path: liftedLibraryFilePath({
        library: PROGRAMS_LIBRARY,
        folder: PROGRAMS_LIBRARY_FOLDER,
        module: PROGRAMS_LIBRARY_MODULE,
      },),
      text: `//! The module the programs library's package holds.

use crate::LIFTED;

/// One program this module starts.
pub fn starting_a_program() -> u8 {
    return LIFTED;
}

/// The library's own copy of one byte test, which the plan lets a lifted library keep.
pub fn is_space(byte: &u8) -> bool {
    return *byte == b' ';
}
`,
    },
    {
      path: liftedLibraryFilePath({
        library: PACKAGES_LIBRARY,
        folder: PACKAGES_LIBRARY_FOLDER,
        module: PACKAGES_LIBRARY_MODULE,
      },),
      text: `//! The module the packages library's package holds.

use crate::LIFTED;

/// One package this module relinks.
pub fn relinking_a_package() -> u8 {
    return LIFTED;
}
`,
    },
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

 @param mode - the file's mode, when it is a program rather than a text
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
 The program manifest's dependency table's one entry, naming a crate.

 @param crate - the crate the entry names

 @returns the line, which a manifest's dependency table reads
 */
function dependencyOn({ crate, }: {
  readonly crate: string;
},): string {
  return `${crate} = "0.30"\n`;
}

/**
 The fixture's program manifest with one dependency line added to its dependency table.

 A crate the program depends on is written inside `[dependencies]`, and a line anywhere else of the manifest is no
 dependency line: a fault planted after `[profile.release]` would plant a key of the release profile and turn no reading
 of the dependency table red.

 @param crate - the crate the line names

 @returns the manifest's whole text

 @example
 ```ts
 const text = programManifestDependingOn({ crate: 'sysinfo' });
 ```
 */
function programManifestDependingOn({ crate, }: {
  readonly crate: string;
},): string {
  return FIXTURE_PROGRAM_MANIFEST.replace(
    '[dependencies]\n',
    `[dependencies]\n${dependencyOn({ crate, },)}`,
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
 The fixture's program manifest without the binstall metadata step 11 keeps, which a case plants to show that the reading
 finds the table's absence.

 @returns the manifest's whole text
 */
function programManifestWithoutBinstall(): string {
  return FIXTURE_PROGRAM_MANIFEST.replace(
    FIXTURE_BINSTALL_SECTION,
    '',
  );
}

/**
 The thirteen faults, one for each round of the order.

 Two of them are round 5's, because that line counts two kinds of use a library file may write, and each is planted in a
 lifted package's own file: the plan's end state leaves no file the placing gives a lifted library under the program
 crate's `src`, so the state a crate-side library file once held cannot stand here.

 The rounds each fault turns red are measured, and a line is named for every round it turned: a lift that loses its
 manifest is read by round 10 or 11 and by round 13, which reads that every library the plan names stands, and a list of
 lifted libraries that cannot be used leaves the crate names that fold into the program unread as well, so round 7's
 whole-path comparison no longer knows where a folded library's folder stands.
 */
const PLANTED_FAULTS: readonly PlantedFault[] = [
  {
    round: 1,
    breaks: 'the copy-file change is renamed, so one of step 2\'s named changes is absent',
    red: [1,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
        text: FIXTURE_SHAPES_SOURCE.replace('copy_file_exclusive', 'copy_a_file_that_never_overwrites',),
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
        path: PROGRAM_FILE_RULE_LIST,
        text: `${FIXTURE_FILE_RULE}file-uses ${PLACED_PROGRAM_FOLDER} ${PLACED_PROGRAM_MODULE} -> ${SHAPES_MODULE}\n`,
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
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
        text: FIXTURE_SHAPES_SOURCE.replace('pub struct NextCommand {', 'pub struct WhatRunsNextAhread {',),
      },);
    },
  },
  {
    round: 5,
    breaks: 'a file the placing gives a lifted library names the program',
    red: [5, 11,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryFilePath({
          library: PARALLEL_LIBRARY,
          folder: PARALLEL_LIBRARY_FOLDER,
          module: PARALLEL_LIBRARY_MODULE,
        },),
        text: `//! The module the parallel-work library's package holds.

use sysinfo::System;

use monochromatic_git_policy_cli::${PROGRAM_GROUP}::${PLACED_PROGRAM_FOLDER}::${PLACED_PROGRAM_MODULE}::ONE;

/// How much memory the machine has.
pub fn total_memory() -> u64 {
    let system = System::new();
    return system.total_memory();
}
`,
      },);
    },
  },
  {
    round: 5,
    breaks: 'a file the placing gives a lifted library names a library the order puts below its own',
    red: [5, 11,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryFilePath({
          library: VERSION_LIBRARY,
          folder: VERSION_LIBRARY_FOLDER,
          module: VERSION_LIBRARY_MODULE,
        },),
        text: `//! The module the version-bump library's package holds.

use monochromatic_fix_packages_after_copying_a_folder::${PACKAGES_LIBRARY_FOLDER}::${PACKAGES_LIBRARY_MODULE}::relinking_a_package;

/// One version this module reads.
pub fn version_of_a_dependency() -> u8 {
    return relinking_a_package();
}
`,
      },);
    },
  },
  {
    round: 6,
    breaks: 'a file that is no mod.rs re-exports a name',
    red: [6,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${PLACED_PROGRAM_MODULE}.rs`,
        text: `${FIXTURE_PROGRAM_SOURCE}\npub use crate::${PROGRAM_GROUP}::${PLACED_PROGRAM_FOLDER}::${PLACED_PROGRAM_MODULE}::thing;\n`,
      },);
    },
  },
  {
    round: 6,
    breaks: 'a lifted library\'s lib.rs re-exports a name, which the plan says no library lib.rs does',
    red: [6,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryRootPath({ library: PACKAGES_LIBRARY, },),
        text: `${liftedLibraryRoot({ library: PACKAGES_LIBRARY, },)}pub use crate::LIFTED as LIFTED_AT_THE_ROOT;\n`,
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
        path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/another_module.rs`,
        text: `${FIXTURE_ANOTHER_MODULE}\npub fn is_space(byte: &u8) -> bool {\n    return *byte == b' ';\n}\n`,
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
        path: PROGRAM_FOLDER_RULE_LIST,
        text: `${FIXTURE_FOLDER_RULE}missing-link ${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER} -> ${PLACED_PROGRAM_FOLDER}\n`,
      },);
    },
  },
  {
    round: 10,
    breaks: 'the test-folders library holds a file that declares no package',
    red: [10, 11, 13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryManifestPath({ library: TEST_FOLDERS_LIBRARY, },),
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
        path: liftedLibraryManifestPath({ library: PROGRAMS_LIBRARY, },),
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
    breaks: 'the program still depends on a crate the libraries took',
    red: [13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: PROGRAM_MANIFEST,
        text: programManifestDependingOn({ crate: 'sysinfo', },),
      },);
    },
  },
  {
    round: 1,
    breaks: 'one of step 2\'s names stands only in a comment, so no line of the code declares it',
    red: [1,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
        text: FIXTURE_SHAPES_SOURCE.replace(
          'pub mod worktree_command_facts {}',
          '// worktree_command_facts is not declared here any more: this line only spells the name.',
        ),
      },);
    },
  },
  {
    round: 4,
    breaks: 'the after-stop action the caller builds is renamed',
    red: [4,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
        text: FIXTURE_SHAPES_SOURCE.replaceAll('AfterTheStop', 'AfterStopX',)
          .replaceAll('after_the_stop', 'after_stop_x',),
      },);
    },
  },
  {
    round: 5,
    breaks: 'a lifted file names a module of the program through its own crate root',
    red: [5,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryFilePath({
          library: PACKAGES_LIBRARY,
          folder: PACKAGES_LIBRARY_FOLDER,
          module: PACKAGES_LIBRARY_MODULE,
        },),
        text: `//! The module the packages library's package holds.

use crate::${PROGRAM_GROUP}::${PLACED_PROGRAM_FOLDER}::${PLACED_PROGRAM_MODULE}::ONE;

/// One package this module relinks.
pub fn relinking_a_package() -> u8 {
    return ONE;
}
`,
      },);
    },
  },
  {
    round: 10,
    breaks: 'the test-folders library holds no README.md beside its manifest',
    red: [10, 11,],
    async plant(root) {
      await rm(join(
        root,
        `package/${TEST_FOLDERS_LIBRARY}/core-rust`,
        'README.md',
      ),);
    },
  },
  {
    round: 11,
    breaks: 'a library\'s manifest holds no path dependency pinned to one version for a crate its files name',
    red: [11,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryManifestPath({ library: VERSION_LIBRARY, },),
        text: `[package]\nname = "monochromatic-${VERSION_LIBRARY}"\nversion = "0.0.0"\n`,
      },);
    },
  },
  {
    round: 11,
    breaks: 'a library\'s manifest depends on the program',
    red: [5, 11,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryManifestPath({ library: PACKAGES_LIBRARY, },),
        text: `${liftedLibraryManifest({ library: PACKAGES_LIBRARY, },)}\n`
          + '[dependencies.monochromatic-git-policy-cli]\npath = "../.."\n',
      },);
    },
  },
  {
    round: 11,
    breaks: 'a file of a lifted package writes the program crate\'s name',
    red: [5, 11,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: liftedLibraryFilePath({
          library: PACKAGES_LIBRARY,
          folder: PACKAGES_LIBRARY_FOLDER,
          module: PACKAGES_LIBRARY_MODULE,
        },),
        text: `//! The module the packages library's package holds.

use monochromatic_git_policy_cli::${PROGRAM_GROUP}::${PLACED_PROGRAM_FOLDER}::${PLACED_PROGRAM_MODULE}::ONE;

/// One package this module relinks.
pub fn relinking_a_package() -> u8 {
    return ONE;
}
`,
      },);
    },
  },
  {
    round: 12,
    breaks: 'a lift wrote a ledger folder of its own into its package',
    red: [12,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/${PROGRAMS_LIBRARY}/core-rust/src/source_guard/test_waits_not_yet_bounded/one_folder.txt`,
        text: 'one_module.rs|thing|wait_with_output|a ledger nothing reads\n',
      },);
    },
  },
  {
    round: 13,
    breaks: 'the program\'s manifest lost the binstall metadata step 11 keeps',
    red: [13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: PROGRAM_MANIFEST,
        text: programManifestWithoutBinstall(),
      },);
    },
  },
  {
    round: 8,
    breaks: 'a published name keeps a body of its own instead of one line that calls the shared test',
    red: [8,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${PLACED_PROGRAM_MODULE}.rs`,
        text: FIXTURE_PROGRAM_SOURCE.replace(
          `return crate::${BYTE_TESTS_GROUP}::${BYTE_TESTS_FOLDER}::${BYTE_TESTS_MODULE}::is_slash(byte);`,
          'return *byte == b\'/\';',
        ),
      },);
    },
  },
];

/**
 The faults the places a later round closed are planted against, each in the fixture tree above.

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
    red: [7, 8,],
    async plant(root) {
      await rm(join(
        root,
        'package/git-policy/cli/src',
        PROGRAM_GROUP,
        PLACED_PROGRAM_FOLDER,
        `${PLACED_PROGRAM_MODULE}.rs`,
      ),);
      await writeFixtureFile({
        root,
        path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${PLACED_PROGRAM_MODULE}.rs`,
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
        path: LIFTED_LIBRARIES_LIST,
        text: `${JSON.stringify(
          {
            'lifted, in the order of the lifts': [],
            'folded into the program': [...FOLDED_LIBRARIES,],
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
    red: [3, 5, 7, 9, 10, 11, 13,],
    async plant(root) {
      await writeFixtureFile({
        root,
        path: LIFTED_LIBRARIES_LIST,
        text: '{"lifted, in the order of the lifts": [}\n',
      },);
    },
  },
  {
    round: 13,
    breaks: 'the list of lifted libraries is missing',
    red: [3, 5, 7, 9, 10, 11, 13,],
    async plant(root) {
      await rm(join(
        root,
        LIFTED_LIBRARIES_LIST,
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

 @param readings - the thirteen readings of one tree

 @returns the numbers of the rounds that read not done, or that read done from a count of nothing
 */
function notDone(readings: readonly {
  readonly number: number;
  readonly done: boolean;
  readonly read: { readonly count: number }
}[],): readonly number[] {
  return readings
    .filter(function open(reading) {
      return (!reading.done) || (reading.read.count === 0);
    },)
    .map(function numberOf(reading) {
      return reading.number;
    },);
}

/**
 The lines a command printed, with the blank ones left out.

 @param outcome - what the command answered

 @returns its output's lines, each without the spaces around it

 @example
 ```ts
 const lines = commandLinesOf({ outcome });
 ```
 */
function commandLinesOf({ outcome, }: {
  readonly outcome: CommandOutcome;
},): readonly string[] {
  return outcome.stdout.split('\n',)
    .map(function trimmed(line) {
      return line.trim();
    },)
    .filter(function isLine(line) {
      return line !== '';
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

/**
 Read the thirteen rounds of one copy of the baseline and run the real command against the same copy.

 One copy serves both, so a case that asserts how a round reads and how the command prints it pays for one plant and one
 walk of the tree.

 @param root - the copy's root

 @returns the thirteen readings, and what the command answered for the same tree

 @example
 ```ts
 const both = await withPlantedTree({ name: 'split-left-round-3-', read: readRoundsAndTheCommand });
 ```
 */
async function readRoundsAndTheCommand(root: string,): Promise<{
  readonly readings: readonly RoundReading[];
  readonly outcome: CommandOutcome;
}> {
  /**
   The thirteen readings of this copy.
   */
  const readings = await readEveryRound({ root, },);
  /**
   What the command answered for the same copy.
   */
  const outcome = await runTheCommand(root,);
  return {
    readings,
    outcome,
  };
}

/**
 The repository this test file stands in: the crate's `bin` folder sits four levels below the root, and the two controls
 below read this checkout rather than a fixture, because what they prove is which files of it stand.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The four `uses` links of the program crate that the folder rule reported and no loop of folders held, each written from
 the repository root the way the allow list writes it.

 Three point at `src/testing`, whose module `lib.rs` declares under a test gate, so it is no source folder of the crate;
 the fourth points at `src/lock`, and no production module of `src/worktree_clone_removal_cancel` names that folder.
 */
const THE_FOUR_DEAD_LINKS = [
  'package/git-policy/cli/src/checkout_boot_units/uses/testing',
  'package/git-policy/cli/src/the_dataset_the_checkout_sits_on/uses/testing',
  'package/git-policy/cli/src/worktree_clone_removal_cancel/uses/testing',
  'package/git-policy/cli/src/worktree_clone_removal_cancel/uses/lock',
] as const;

/**
 The four lines the folder rule's allow list held for those four links, each the exact key of the one finding it
 tolerated, in the order the list wrote them.
 */
const THE_FOUR_DEAD_ALLOW_LIST_LINES = [
  'link src/checkout_boot_units/uses/testing not-a-source-folder',
  'link src/the_dataset_the_checkout_sits_on/uses/testing not-a-source-folder',
  'link src/worktree_clone_removal_cancel/uses/testing not-a-source-folder',
  'unused-link src/worktree_clone_removal_cancel/uses/lock',
] as const;

/**
 How many findings round 9's line says the folder rule's allow list still tolerates.

 @param reason - round 9's own sentence

 @returns the count the sentence printed, and 0 for the sentence a list with no entry prints

 @example
 ```ts
 const count = findingsStillTolerated({ reason: roundNineReading.reason });
 ```
 */
function findingsStillTolerated({ reason, }: { readonly reason: string },): number {
  /**
   The count the sentence's first word spells, which is `no` for a list with no entry.
   */
  const said = Math.trunc(Number(reason.split(' ',)[0],),);
  return Number.isNaN(said,) ? 0 : said;
}

await describe({
  name: 'the planted controls of the split\'s thirteen round predicates',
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
      name: 'round 3 reads done on a file-rule allow list that tolerates an index item, which is no file loop',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of round 3 for a fixture whose file-loop allow list holds one entry of the rule's other finding.
         */
        const readings = await withPlantedTree({
          name: 'split-left-index-item-file-rule-',
          plant: async function oneIndexItem(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_RULE_LIST,
              text: `${FIXTURE_FILE_RULE}index-item ${TEST_TARGET_PATH} private-use-std::ffi::OsString\n`,
            },);
          },
          read: readRounds,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[2]?.done,).toBe(true,);
        expect(readings[2]?.read.count,).toBe(FIXTURE_FILE_RULE_LISTS,);
        expect(readings[2]?.reason,).toContain('holds 1 entries, none of them a file loop',);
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
        expect(readings[11]?.reason,).toBe('the ledger of unbounded waits is empty and its guard stands; '
          + 'it does not read whether the guard\'s scan reaches the lifted packages\' sources',);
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
           The readings and the command's own answer, both of one copy this case planted the fault in.
           */
          const {
            readings,
            outcome,
          } = await withPlantedTree({
            name: `split-left-round-${String(fault.round,)}-`,
            plant: fault.plant,
            read: readRoundsAndTheCommand,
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
          /**
           The command's lines for that copy, blank ones left out.
           */
          const lines = commandLinesOf({ outcome, },);
          expect(outcome.status,).toBe(1,);
          expect(lines,).toHaveLength(14,);
          for (const round of fault.red) {
            expect(lines[round - 1],).toContain(`round ${String(round,)} `,);
            expect(lines[round - 1],).toContain('not done',);
          }
          expect(lines[13],).toBe(
            `thirteen rounds: ${String(13 - fault.red.length,)} read done, ${String(fault.red.length,)} not done`,
          );
        },
      },);
    },),

    //endregion One planted fault per round

    //region The places a later round closed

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
      name: 'round 8 reads done on a declaration that stands in a file the placing gives a lifted library, and names '
        + 'the excuse',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of a copy in which one file of the program crate's `src` is one the placing gives a lifted library,
         which is the state of a tree before that library's lift: the plan lets such a file keep its own byte test.
         */
        const readings = await withPlantedTree({
          name: 'split-left-round-8-library-site-',
          plant: async function aLibrarySite(root) {
            /**
             The plan's placement data, with the row that gives one program file to a lifted library.
             */
            const data = JSON.parse(FIXTURE_PLACEMENTS,) as {
              after_the_reformat: { placements: Record<string, readonly string[]> }
            };
            data.after_the_reformat.placements[TRANSIT_MODULE] = [
              PROGRAMS_LIBRARY,
              PROGRAMS_LIBRARY_FOLDER,
              TRANSIT_MODULE,
            ];
            await writeFixtureFile({
              root,
              path: PLACEMENT_DATA,
              text: `${JSON.stringify(
                data,
                undefined,
                2,
              )}\n`,
            },);
            await writeFixtureFile({
              root,
              path: `package/git-policy/cli/src/${OTHER_PROGRAM_GROUP}/${CHECK_FOLDER}/${TRANSIT_MODULE}.rs`,
              text: `//! A file the placing gives a lifted library, whose own copy of one byte test the plan excuses.\n\n`
                + `/// One copy of a byte test.\npub fn is_space(byte: &u8) -> bool {\n    return *byte == b' ';\n}\n`,
            },);
          },
          read: readRounds,
        },);
        expect(readings[7]?.done,).toBe(true,);
        expect(readings[7]?.reason,).toContain('declaration stands in a file the placement gives a library the split lifts',);
      },
    },),

    it({
      name: 'every line whose reading leaves a part of its round unread ends with that part named',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of an untouched copy, whose every line is the one the command prints.
         */
        const readings = await withPlantedTree({ name: 'split-left-unread-parts-', read: readRounds, },);
        /**
         The unread part each line ends with, by the round its line is.
         */
        const endings: readonly (readonly [number, string])[] = [
          [1, 'it reads a declaration of each name and not where a moved item stands',],
          [3, 'it does not read the index-item entries of the same lists, which no step of the plan names',],
          [4, 'it reads the after-stop action as either the trait or the parameter, and does not read that the watcher\'s '
            + 'signature lost its lock ledger or that its caller sweeps after the stop',],
          [5, 'it does not read whether a lifted package builds without the program',],
          [6, 'it reads a pub use in a lib.rs, the crate\'s root or a lifted package\'s, and not one inside a mod.rs',],
          [9, 'it reads the allow lists and not the folders\' file lists, the uses/ links and the group summaries '
            + 'themselves, which the folder rule reports',],
          [10, 'it does not read whether the package builds, lints and passes its tests from its own manifest, nor '
            + 'whether its README states its job without naming the wrapper',],
          [11, 'it does not read whether the package builds, lints and passes its tests from its own manifest, nor '
            + 'whether its README states its job without naming the wrapper',],
          [12, 'it does not read whether the guard\'s scan reaches the lifted packages\' sources',],
          [13, 'it does not read that the test target it finds is the one the built program\'s tests run in, nor what '
            + 'the sections it finds hold',],
        ];
        for (const [round, ending,] of endings) {
          expect([
            round,
            readings[round - 1]?.reason.trim()
              .endsWith(ending,),
          ],).toEqual([
            round,
            true,
          ],);
        }
      },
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
        const lines = commandLinesOf({ outcome, },);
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

    //endregion The places a later round closed

    //region The fifth shape of round 4, read as the plan asks it

    it({
      name: 'round 4 reads done when only the trait is renamed and the parameter the action is handed by stands',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of a copy whose after-stop action is handed in by the parameter alone, which is the first of the two
         spellings the plan's one change may be written with.
         */
        const readings = await withPlantedTree({
          name: 'split-left-round-4-trait-renamed-',
          plant: async function traitRenamed(root) {
            await writeFixtureFile({
              root,
              path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
              text: FIXTURE_SHAPES_SOURCE.replaceAll('AfterTheStop', 'AfterStopX',),
            },);
          },
          read: readRounds,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[3]?.done,).toBe(true,);
        expect(readings[3]?.reason,).toContain('5 call shapes are declared',);
      },
    },),

    it({
      name: 'round 4 reads done when only the parameter is renamed and the trait the action is built as stands',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The readings of a copy whose after-stop action is handed in as the trait alone, which is the second of the two
         spellings.
         */
        const readings = await withPlantedTree({
          name: 'split-left-round-4-parameter-renamed-',
          plant: async function parameterRenamed(root) {
            await writeFixtureFile({
              root,
              path: `package/git-policy/cli/src/${PROGRAM_GROUP}/${PLACED_PROGRAM_FOLDER}/${SHAPES_MODULE}.rs`,
              text: FIXTURE_SHAPES_SOURCE.replaceAll('after_the_stop', 'after_stop_x',),
            },);
          },
          read: readRounds,
        },);
        expect(notDone(readings,),).toEqual([],);
        expect(readings[3]?.done,).toBe(true,);
        expect(readings[3]?.reason,).toContain('5 call shapes are declared',);
      },
    },),

    //endregion The fifth shape of round 4, read as the plan asks it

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
        const lines = commandLinesOf({ outcome, },);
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
            reason: 'no re-export stands outside a mod.rs',
          },
        },);
        expect(line,).toBe(
          'round 6 split-flat-re-exports: not done (read 0 source files; nothing was read, so nothing is proved; '
            + 'no re-export stands outside a mod.rs)',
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

    //region The four dead links this round deleted

    // The folder rule reported four findings that no loop of folders held, and the allow list tolerated them: three
    // links into a folder of test-only modules, which no production module may name, and one link into a folder its
    // folder's code does not use. Deleting a link and the line that tolerates it is one act, so these two cases read
    // this checkout: the first that neither stands any more, the second that round 9 counts four fewer findings than
    // the same list with those four lines written back into it. The first is red on a tree that still holds a link or
    // a line. The second holds the relation between round 9's count and the list's entry lines, so it is green before
    // and after the deletion.

    it({
      name: 'the four dead uses/ links stand in no folder, and the allow list holds no line for them',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         What stands at those four paths, one answer each, read without following a link: an empty answer is the absence
         the round that deletes the link leaves, and any other names what still stands.
         */
        const standing = await Promise.all(THE_FOUR_DEAD_LINKS.map(async function looksAt(link) {
          /**
           What the file system holds at that path.
           */
          const found = await standingAt(join(REPOSITORY_ROOT, link,),);
          return found.kind === 'absent' ? '' : `${link} stands as ${found.kind}`;
        },),);
        expect(standing.filter(function stands(said) {
          return said !== '';
        },).join('\n',),).toBe('',);
        /**
         The allow list's entry lines, as round 9 reads them.
         */
        const entries = entryLines({
          text: await readFile(join(
            REPOSITORY_ROOT,
            PROGRAM_FOLDER_RULE_LIST,
          ), 'utf8',),
        },);
        expect(THE_FOUR_DEAD_ALLOW_LIST_LINES.filter(function isStillListed(line) {
          return entries.includes(line,);
        },).join('\n',),).toBe('',);
      },
    },),

    it({
      name: 'round 9 counts the data lines of the allow list, and four more with the four dead lines written back',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The allow list's whole text, which the copy below carries unchanged beside the four lines this round deleted.
         */
        const text = await readFile(join(
          REPOSITORY_ROOT,
          PROGRAM_FOLDER_RULE_LIST,
        ), 'utf8',);
        /**
         What round 9 answers for this checkout.
         */
        const tip = await roundNine({ root: REPOSITORY_ROOT, },);
        /**
         How many allow-list entries the checkout still holds; round 9 reads done once the list is empty.
         */
        const tipEntryCount = entryLines({ text, },).length;
        expect(findingsStillTolerated({ reason: tip.reason, },),).toBe(tipEntryCount,);
        expect(tip.done,).toBe(tipEntryCount === 0,);
        /**
         The one folder this case writes, holding that list and nothing else.
         */
        await using scratch = await scratchFolder({ name: 'split-left-four-dead-lines-', },);
        await writeFixtureFile({
          root: scratch.path,
          path: PROGRAM_FOLDER_RULE_LIST,
          text: `${text}\n${THE_FOUR_DEAD_ALLOW_LIST_LINES.join('\n',)}\n`,
        },);
        /**
         What round 9 answers for the same list with the four lines written back, which is the tree before the change.
         */
        const restored = await roundNine({ root: scratch.path, },);
        expect(
          findingsStillTolerated({ reason: restored.reason, },)
            - findingsStillTolerated({ reason: tip.reason, },),
        ).toBe(THE_FOUR_DEAD_ALLOW_LIST_LINES.length,);
      },
    },),

    //endregion The four dead links this round deleted
  ],
},);
