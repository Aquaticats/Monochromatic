/**
 The planted controls of the crate split's thirteen round predicates: one fixture tree every round reads done from, and
 one fault planted in a copy of it for each round, which that round must not read done through.

 A predicate proved only by this checkout is proved by nothing: the tree changes under it every day, and a predicate that
 cannot be shown red could be a predicate that only ever prints done. So each of the thirteen reads the same fixture twice,
 once untouched and once with the one thing it is about broken, and the fault is planted in a temporary folder of this
 test's own (`AGENTS.md` rule `THR`).
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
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
 The library of test helpers step 9 lifts, which the plan names `disposable-test-folders`.
 */
const TEST_FOLDERS_LIBRARY = 'disposable-test-folders';

/**
 The crate root the fixture's placements name, and the library one of its files is placed in.
 */
const FIXTURE_LIBRARY = 'parallel-work-within-a-budget';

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
 The plan's placement data as a fixture holds it: every crate the split names, and a source folder the move has already
 emptied, so round 7 reads the table without reading a folder that stands.
 */
const FIXTURE_PLACEMENTS = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        shared: [FIXTURE_LIBRARY, PLACED_LIBRARY_FOLDER, 'shared',],
        one_module: ['cli', PLACED_PROGRAM_FOLDER, 'one_module',],
        every_test_wait_is_bounded_tests: ['cli', 'guarding_the_tree', 'every_test_wait_is_bounded_tests',],
        text_of_a_line: ['text-time-and-log-line-formats', 'formatting_a_line', 'text_of_a_line',],
        version_of_a_dependency: ['dependent-version-bump-check', 'reading_a_version', 'version_of_a_dependency',],
        relinking_a_package: ['fix-packages-after-copying-a-folder', 'relinking_a_package', 'relinking_a_package',],
        free_space_on_a_disk: ['linux-file-and-disk-calls', 'reading_a_disk', 'free_space_on_a_disk',],
        saving_a_file: ['safe-file-saving', 'saving_a_file', 'saving_a_file',],
        starting_a_program: ['starting-and-watching-programs', 'starting_a_program', 'starting_a_program',],
        asking_the_manager: ['talking-to-the-systemd-user-manager', 'asking_the_manager', 'asking_the_manager',],
      },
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
 the placement data names, so the fixture names one library and holds its manifest.
 */
const FIXTURE_LIFTED_LIBRARIES = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [FIXTURE_LIBRARY,],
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
 The fixture's source the plan places in the program crate, which round 6 and round 8 plant their faults in.
 */
const FIXTURE_PROGRAM_SOURCE = `//! A module the plan places in the program crate.

/// One number the program names.
pub const ONE: u8 = 1;

/// A call the program makes.
pub fn thing() {}
`;

/**
 The fixture's wait guard, whose presence is what makes round 12's empty ledger a reading.
 */
const FIXTURE_WAIT_GUARD = `//! The guard that reads the ledger of child waits given no bound.

/// One number the guard names.
pub const GUARD: u8 = 1;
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

[[test]]
name = "native_binary"
path = "tests/native_binary.rs"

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
      path: `package/git-policy/cli/src/${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
      text: FIXTURE_SHARED_SOURCE,
    },
    {
      path: `package/git-policy/cli/src/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
      text: FIXTURE_PROGRAM_SOURCE,
    },
    {
      path: 'package/git-policy/cli/src/source_guard/every_test_wait_is_bounded_tests.rs',
      text: FIXTURE_WAIT_GUARD,
    },
    {
      path: 'package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt',
      text: FIXTURE_WAIT_LEDGER,
    },
    {
      path: `package/${TEST_FOLDERS_LIBRARY}/core-rust/Cargo.toml`,
      text: `[package]\nname = "${TEST_FOLDERS_LIBRARY}"\nversion = "0.0.0"\n`,
    },
    ...libraryManifests,
  ];
}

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
        path: `package/git-policy/cli/src/${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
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
        path: 'package/git-policy/cli/src/over_the_budget_tests.rs',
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
        path: `package/git-policy/cli/src/${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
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
        path: `package/git-policy/cli/src/${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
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
        path: `package/git-policy/cli/src/${FIXTURE_LIBRARY}/${PLACED_LIBRARY_FOLDER}/shared.rs`,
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
        path: `package/git-policy/cli/src/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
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
        path: `package/git-policy/cli/src/${PLACED_PROGRAM_FOLDER}/one_module.rs`,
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
        path: `package/${FIXTURE_LIBRARY}/core-rust/Cargo.toml`,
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
        path: 'package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt',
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
        text: `${FIXTURE_PROGRAM_MANIFEST}${dependencyOn({ library: FIXTURE_LIBRARY, },)}`,
      },);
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
        expect(readings[2]?.read.count,).toBe(1,);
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
            await writeFixtureFile({
              root,
              path: STAND_IN_LINTER,
              text: STAND_IN_LINTER_THAT_ANSWERS,
              mode: 0o755,
            },);
          },
          read: async function rounds(root) {
            return await readEveryRound({
              root,
              lintProgram: join(
                root,
                STAND_IN_LINTER,
              ),
            },);
          },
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
            await writeFixtureFile({
              root,
              path: STAND_IN_LINTER,
              text: STAND_IN_LINTER_THAT_ANSWERS_NOTHING,
              mode: 0o755,
            },);
          },
          read: async function rounds(root) {
            return await readEveryRound({
              root,
              lintProgram: join(
                root,
                STAND_IN_LINTER,
              ),
            },);
          },
        },);
        expect(notDone(readings,),).toEqual([2,],);
        expect(readings[1]?.done,).toBe(false,);
        expect(readings[1]?.toolFailure,).toContain('ended with status 2 and no processing failure',);
        expect(readings[1]?.toolFailure,).toContain('the configuration could not be read',);
      },
    },),

    //endregion The unplanted fixture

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
