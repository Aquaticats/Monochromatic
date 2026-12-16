#!/usr/bin/env node
/**
 Measures what the real ripgrep walks for every widening flag of its own help, for each flag alone and for every
 ordered pair of them, and writes the result to `table.json` beside this file.
 The crate's test `src/widening_flag_pair_tests.rs` reads that table and holds the walk reader against it.

 One row is one `rg --files` run over this generator's own fixture.
 The fixture hides exactly one file per place ripgrep reads ignore rules from, and one hidden file, so the names
 the run prints say which of those places was in force:
 nothing else can hide a marked file, and every marked file's name is the mark's own.

 Usage: `node measure_the_widening_flag_pairs.ts [path to the real ripgrep]`.
 Without an argument the first `rg` on `PATH` is measured, and a `search-shadow` link on `PATH` is refused,
 because a measurement of the shadow is not a measurement of ripgrep.
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir, } from 'node:os';
import { dirname, join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 The ripgrep flags `rg --help` of ripgrep 16.0.0 names for hidden files and for the six places it reads ignore
 rules from, with each source's negation, plus `-u` in its one, two and three letter forms, its long spelling,
 and `--no-config`.
 Taken from `rg --help` of the measured tool, never from memory: the run below compares this list with the help
 text and stops when a flag of it is missing there.

 `--ignore-file=PATH` is not in the list: it names the file of the `files` source rather than turning the source
 on or off, so this generator names one in the first arm's rows, which leaves `--no-ignore-files` and
 `--ignore-files` as the pair that turns that source off and on, and repeats the rows that mention those two flags
 without it, where the source governs nothing.
 */
const WIDENING_FLAGS = [
  '--hidden',
  '-.',
  '--no-hidden',
  '--no-ignore',
  '--ignore',
  '--no-ignore-dot',
  '--ignore-dot',
  '--no-ignore-exclude',
  '--ignore-exclude',
  '--no-ignore-files',
  '--ignore-files',
  '--no-ignore-global',
  '--ignore-global',
  '--no-ignore-parent',
  '--ignore-parent',
  '--no-ignore-vcs',
  '--ignore-vcs',
  '-u',
  '-uu',
  '-uuu',
  '--unrestricted',
  '--no-config',
] as const;

/**
 What `rg --help` must hold for each flag above, so a tool whose vocabulary moved stops this generator instead of
 producing a table about flags that no longer exist.
 The sentences are copied from the help output of ripgrep 16.0.0; a short spelling that the help names only in
 prose is checked by that prose.
 */
const HELP_EVIDENCE: ReadonlyArray<readonly [string, string,]> = [
  ['--hidden', 'Search hidden files and directories.',],
  ['-.', 'Note that -./--hidden will include files and folders like .git',],
  ['--no-hidden', 'This flag can be disabled with --no-hidden.',],
  ['--no-ignore', 'This flag can be disabled with --ignore.',],
  ['--no-ignore-dot', 'This flag can be disabled with --ignore-dot.',],
  ['--no-ignore-exclude', 'This flag can be disabled with --ignore-exclude.',],
  ['--no-ignore-files', 'This flag can be disabled with --ignore-files.',],
  ['--no-ignore-global', 'This flag can be disabled with --ignore-global.',],
  ['--no-ignore-parent', 'This flag can be disabled with --ignore-parent.',],
  ['--no-ignore-vcs', 'This flag can be disabled with --ignore-vcs.',],
  ['-u', 'A single -u/--unrestricted flag is equivalent to --no-ignore.',],
  ['-uu', 'Two\n        -u/--unrestricted flags is equivalent to --no-ignore',],
  ['-uuu', 'The only filtering ripgrep still does when -uuu is given is to skip',],
  ['--unrestricted', 'This flag reduces the level of "smart" filtering.',],
  ['--no-config', 'When set, ripgrep will never read configuration files.',],
];

/**
 One place ripgrep reads ignore rules from, with the file of the fixture it hides.
 The `part` is the name the crate's walk reader answers for that place (`WalkPart` in `src/walk_reader.rs`).
 */
type Mark = {
  part: string;
  file: string;
};

/**
 The marks, one per part of the walk.
 Each marked file is named by exactly one rule file, and no rule names two of them, so a printed mark names the
 one place that was in force.
 */
const MARKS: readonly Mark[] = [
  { part: 'hidden', file: '.hidden-marker.txt', },
  { part: 'dot', file: 'dot-ignored.txt', },
  { part: 'vcs', file: 'vcs-ignored.txt', },
  { part: 'exclude', file: 'exclude-ignored.txt', },
  { part: 'global', file: 'global-ignored.txt', },
  { part: 'files', file: 'files-ignored.txt', },
  { part: 'parent', file: 'parent-ignored.txt', },
];

/** A file the walk always lists, so a run that printed no mark is told apart from a run that walked nothing. */
const ALWAYS_LISTED_FILE = 'plain.txt';

/**
 The words the fixture's ripgrep configuration file holds, one per line.
 They widen three different parts, and they stand in front of the command line, so a row of the configuration
 arm shows that a later command-line word narrows what the file turned on.
 */
const CONFIGURATION_WORDS = ['--hidden', '--no-ignore-dot', '--no-ignore-vcs',];

/** One measured row: the arguments, the configuration file's words, and what the real tool did. */
type Row = {
  /** What the real tool was given, after `--files --ignore-file <fixture>/ignore-rules.txt`. */
  arguments: string[];
  /** The configuration file's words ripgrep read for this row, or `null` when no file was read. */
  configurationWords: string[] | null;
  /** ripgrep's exit status: 0 when it walked, 2 when it refused the arguments before walking anything. */
  exitCode: number;
  /** The marks the run printed, so the parts of the walk that were not in force. */
  printedMarks: string[];
  /** ripgrep's own words for a refused row, copied from the run. Absent when it walked. */
  error?: string;
};

/**
 Finds the real ripgrep to measure: the path given on the command line, or the first `rg` on `PATH`.

 @returns the absolute path of the program to run

 @throws when no `rg` is found
 */
function resolveRipgrep(): string {
  const given = process.argv[2];
  if (given !== undefined) {
    return realpathSync(given,);
  }
  const searchPath = process.env['PATH'] ?? '';
  for (const folder of searchPath.split(':',)) {
    if (folder === '') {
      continue;
    }
    const candidate = join(folder, 'rg',);
    const looked = spawnSync(candidate, ['--version',], { encoding: 'utf8', },);
    if (looked.error === undefined && looked.status === 0) {
      return candidate;
    }
  }
  throw new Error(
    'no real ripgrep found: pass the path of one as the only argument, for example `/usr/bin/rg`',
  );
}

/**
 Runs the measured tool once.

 @param ripgrep - absolute path of the real ripgrep
 @param words - every word after the program's name
 @param options - the folder to run in and the environment the run gets

 @returns the run's status, its standard output and its standard error
 */
function runRipgrep(
  ripgrep: string,
  words: string[],
  options: { workingDirectory: string; environment: Record<string, string>; },
): { status: number; stdout: string; stderr: string; } {
  const finished = spawnSync(ripgrep, words, {
    cwd: options.workingDirectory,
    env: options.environment,
    encoding: 'utf8',
    maxBuffer: 8 * 1024 * 1024,
  },);
  if (finished.error !== undefined) {
    throw new Error(`could not run ${ripgrep}: ${finished.error.message}`,);
  }
  return {
    status: finished.status ?? -1,
    stdout: finished.stdout ?? '',
    stderr: finished.stderr ?? '',
  };
}

/**
 The long flags of `rg --help` that mention ignoring something without turning a source of the walk on or off,
 so that a name check on `ignore` does not read them as flags this table forgot.
 `--ignore-case` is `-i`'s long spelling, `--ignore-file` names the rule file of a source, and the other two only
 change what ripgrep prints.
 */
const FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK = [
  '--ignore-case',
  '--ignore-file',
  '--ignore-file-case-insensitive',
  '--ignore-messages',
  '--no-ignore-file-case-insensitive',
  '--no-ignore-messages',
] as const;

/**
 Reads the version and the revision of the measured tool.

 @param ripgrep - absolute path of the real ripgrep

 @returns the three-part version and the revision when the tool prints one

 @throws when the output is a `search-shadow` link's, or holds no version line
 */
function measureVersion(ripgrep: string,): { version: string; revision: string | null; versionText: string; } {
  const printed = runRipgrep(ripgrep, ['--version',], {
    workingDirectory: dirname(ripgrep,),
    environment: { PATH: '/usr/bin:/bin', },
  },);
  if (/^search-shadow /m.test(printed.stdout,)) {
    throw new Error(
      `${ripgrep} is a search-shadow link, so a run of it measures the shadow and not ripgrep: pass the real tool's path`,
    );
  }
  const firstLine = printed.stdout.split('\n',)[0] ?? '';
  const matched = /^ripgrep (\d+\.\d+\.\d+)(?: \(rev ([0-9a-f]+)\))?/.exec(firstLine,);
  if (matched === null) {
    throw new Error(`no ripgrep version line in the output of ${ripgrep} --version: ${firstLine}`,);
  }
  return {
    version: matched[1] ?? '',
    revision: matched[2] ?? null,
    versionText: firstLine,
  };
}

/**
 Builds the fixture: one folder that is a repository root, its parent holding one ignore rule, a home directory
 holding git's global ignore file, the rule file the command line names, and the configuration file.

 @param root - the empty folder to build in

 @returns the paths the runs need
 */
function buildFixture(root: string,): {
  repository: string;
  home: string;
  ignoreRules: string;
  configurationFile: string;
} {
  const repository = join(root, 'repository',);
  const home = join(root, 'home',);
  const ignoreRules = join(root, 'ignore-rules.txt',);
  const configurationFile = join(root, 'ripgrep-configuration.txt',);
  mkdirSync(join(repository, '.git', 'info',), { recursive: true, },);
  mkdirSync(join(home, '.config', 'git',), { recursive: true, },);
  // Every marked file holds a line no rule matches, so a printed mark is about the walk and not about a pattern.
  for (const mark of MARKS) {
    writeFileSync(join(repository, mark.file,), 'needle\n',);
  }
  writeFileSync(join(repository, ALWAYS_LISTED_FILE,), 'needle\n',);
  // One rule file per place, each naming one marked file and nothing else.
  writeFileSync(join(repository, '.ignore',), 'dot-ignored.txt\n',);
  writeFileSync(join(repository, '.gitignore',), 'vcs-ignored.txt\n',);
  writeFileSync(join(repository, '.git', 'info', 'exclude',), 'exclude-ignored.txt\n',);
  writeFileSync(join(home, '.config', 'git', 'ignore',), 'global-ignored.txt\n',);
  writeFileSync(ignoreRules, 'files-ignored.txt\n',);
  // The parent directory's rule: ripgrep reads it only when it reads parent directories and their `.ignore` files.
  writeFileSync(join(root, '.ignore',), 'parent-ignored.txt\n',);
  writeFileSync(configurationFile, `${CONFIGURATION_WORDS.join('\n',)}\n`,);
  return { repository, home, ignoreRules, configurationFile, };
}

/**
 The two flags that turn the `files` source (the rules in the files named by `--ignore-file`) off and on.
 These are the only flags whose effect depends on `--ignore-file` being named at all, which is why the rows that
 mention them are also measured without it.
 */
const FILES_SOURCE_FLAGS = ['--no-ignore-files', '--ignore-files',] as const;

/** The word that makes ripgrep list files instead of searching, so one run lists every file the walk found. */
const LISTS_FILES = '--files';

/** The flag that gives ripgrep one rule file of its own, whose rules hide the `files` source's marked file. */
const NAMES_A_RULE_FILE = '--ignore-file';

/**
 Builds the rows to measure.

 The first arm names the rule file of the `files` source in every row, so a mark can appear for each of the seven
 parts. That arm holds every flag alone and every ordered pair of two different flags.
 The second arm repeats the flag-alone rows and the pairs that mention one of the two `files` flags without naming
 that rule file, because those are the only rows whose `files` mark can change with it: a flag that turns a source
 off has no effect on a walk that names no file of that source.
 The third arm was measured with a configuration file and holds its own words plus `--no-config` beside every other
 flag in both orders.

 @param ruleFile - the rule file's path in the fixture, as the runs name it

 @returns the words of each row, and the configuration file's words when that arm read one
 */
function rowsToMeasure(ruleFile: string,): Array<{ arguments: string[]; configurationWords: string[] | null; }> {
  const ruleFileWords = [NAMES_A_RULE_FILE, ruleFile,];
  const rows: Array<{ arguments: string[]; configurationWords: string[] | null; }> = [];
  for (const flag of WIDENING_FLAGS) {
    rows.push({ arguments: [LISTS_FILES, ...ruleFileWords, flag,], configurationWords: null, },);
    rows.push({ arguments: [LISTS_FILES, flag,], configurationWords: null, },);
    for (const other of WIDENING_FLAGS) {
      if (other === flag) {
        continue;
      }
      rows.push({ arguments: [LISTS_FILES, ...ruleFileWords, flag, other,], configurationWords: null, },);
      const mentionsTheFilesSource = (FILES_SOURCE_FLAGS as readonly string[]).includes(flag,)
        || (FILES_SOURCE_FLAGS as readonly string[]).includes(other,);
      if (mentionsTheFilesSource) {
        rows.push({ arguments: [LISTS_FILES, flag, other,], configurationWords: null, },);
      }
    }
  }
  rows.push({ arguments: [LISTS_FILES, ...ruleFileWords,], configurationWords: [...CONFIGURATION_WORDS,], },);
  for (const flag of WIDENING_FLAGS) {
    if (flag === '--no-config') {
      continue;
    }
    rows.push({ arguments: [LISTS_FILES, ...ruleFileWords, '--no-config', flag,], configurationWords: [...CONFIGURATION_WORDS,], },);
    rows.push({ arguments: [LISTS_FILES, ...ruleFileWords, flag, '--no-config',], configurationWords: [...CONFIGURATION_WORDS,], },);
  }
  return rows;
}

/**
 Reads the marks out of one run's output: a printed path that equals a mark's file names that mark.

 @param stdout - the run's standard output
 @param marks - the marks of the fixture

 @returns the printed marks, in the marks' own order
 */
function printedMarksOf(stdout: string, marks: readonly Mark[],): string[] {
  const printed = new Set(stdout.split('\n',).map((line,) => line.trim(),),);
  return marks.filter((mark,) => printed.has(mark.file,),).map((mark,) => mark.part,);
}

/**
 Checks that `rg --help` of the measured tool still holds each flag this table is about.

 @param ripgrep - absolute path of the real ripgrep

 @throws when the help text lacks a flag or one of the sentences the fixture's meaning rests on
 */
function checkHelp(ripgrep: string,): void {
  const help = runRipgrep(ripgrep, ['--help',], {
    workingDirectory: dirname(ripgrep,),
    environment: { PATH: '/usr/bin:/bin', },
  },).stdout;
  for (const flag of WIDENING_FLAGS) {
    if (flag.startsWith('--',) && !help.includes(flag,)) {
      throw new Error(`rg --help of ${ripgrep} does not name ${flag}`);
    }
  }
  for (const [flag, sentence,] of HELP_EVIDENCE) {
    if (!help.includes(sentence,)) {
      throw new Error(`rg --help of ${ripgrep} does not hold \`${sentence}\` beside ${flag}`);
    }
  }
  // What:     Every long flag of `rg --help` whose name mentions ignoring, minus the ones that are not about the walk,
  // must be one of this table's flags.
  // Why:      A tool that adds or renames an ignore source would otherwise leave the table quietly incomplete,
  // because the version gate only notices a new number.
  //
  // In TS you'd write (pseudocode):
  // ```ts
  // const named = [...help.matchAll(/^ +(--(?:no-)?ignore[a-z-]*)/gm)].map((match) => match[1]);
  // const missing = setMinus(new Set(named), new Set([...WIDENING_FLAGS, ...FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK]));
  // if (missing.size > 0) throw new Error(`rg --help of ${ripgrep} names ${[...missing].join(', ')} ...`);
  // ```
  const namedInHelp = new Set<string>();
  for (const match of help.matchAll(/^ {4}(--(?:no-)?ignore[a-z-]*)/gm,)) {
    namedInHelp.add(match[1] ?? '',);
  }
  const known = new Set<string>([...WIDENING_FLAGS, ...FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK,],);
  const forgotten = [...namedInHelp].filter((flag,) => !known.has(flag,),);
  if (forgotten.length > 0) {
    throw new Error(
      `rg --help of ${ripgrep} names ${forgotten.join(', ')}, which this table neither measures nor lists as not about the walk: add it to WIDENING_FLAGS and measure the table again`,
    );
  }
}

/**
 Runs every row and writes `table.json` beside this file.

 @returns the table's row count, for the log this generator prints
 */
function main(): number {
  const ripgrep = resolveRipgrep();
  const version = measureVersion(ripgrep,);
  checkHelp(ripgrep,);
  const root = mkdtempSync(join(tmpdir(), 'search-shadow-widening-flags-',),);
  try {
    const fixture = buildFixture(root,);
    const fixtureWords = (words: string[],): string[] =>
      words.map((word,) => word.replaceAll(root, '<fixture>',),);
    const rows: Row[] = [];
    // The configuration arm needs the variable set; the other arm measures a run that reads no file at all, which is
    // what `RIPGREP_CONFIG_PATH` being unset gives.
    const baseEnvironment = { PATH: '/usr/bin:/bin', HOME: fixture.home, };
    const counter = { walked: 0, refused: 0, };
    for (const row of rowsToMeasure(fixture.ignoreRules,)) {
      const environment = row.configurationWords === null
        ? baseEnvironment
        : { ...baseEnvironment, RIPGREP_CONFIG_PATH: fixture.configurationFile, };
      // The configuration words are never put on the command line: ripgrep reads them from the file itself, in front of
      // the row's own words, and that order is what the configuration arm measures.
      const run = runRipgrep(ripgrep, row.arguments, { workingDirectory: fixture.repository, environment, },);
      const measured: Row = {
        arguments: fixtureWords(row.arguments,),
        configurationWords: row.configurationWords,
        exitCode: run.status,
        printedMarks: printedMarksOf(run.stdout, MARKS,),
      };
      if (run.status === 0) {
        counter.walked += 1;
      } else {
        counter.refused += 1;
        measured.error = run.stderr.trim().split('\n',)[0] ?? '';
      }
      rows.push(measured,);
    }
    const table = {
      what: 'What the real ripgrep walked for every widening flag of its own help, alone and in every ordered pair.',
      measuredVersion: version.version,
      measuredRevision: version.revision,
      measuredVersionLine: version.versionText,
      measuredProgram: ripgrep,
      measuredAt: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z',),
      generator: 'package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts',
      measuredCommand: 'node package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts <path to the real rg>',
      fixture: {
        what: 'One repository root, its parent folder, and a home directory, each holding one rule file that names one marked file.',
        note: '<fixture> stands for the fixture folder the runs used; the walk reader never reads the value of --ignore-file.',
        alwaysListedFile: ALWAYS_LISTED_FILE,
        listsFiles: LISTS_FILES,
        namesARuleFile: [NAMES_A_RULE_FILE, '<fixture>/ignore-rules.txt',],
        filesSourceFlags: [...FILES_SOURCE_FLAGS,],
        configurationWords: CONFIGURATION_WORDS,
      },
      marks: MARKS,
      wideningFlags: [...WIDENING_FLAGS,],
      refusedRowCount: counter.refused,
      rowCount: rows.length,
      rows,
    };
    writeFileSync(
      join(dirname(fileURLToPath(import.meta.url,),), 'table.json',),
      `${JSON.stringify(table, null, 2,)}\n`,
    );
    process.stdout.write(
      `measured ripgrep ${version.version} at ${ripgrep}: ${rows.length} rows, `
        + `${counter.walked} walked and ${counter.refused} refused before any walk\n`,
    );
    return rows.length;
  } finally {
    // Only a folder this generator made is removed, so a mistyped path can never widen the deletion.
    if (root.startsWith(join(tmpdir(), 'search-shadow-widening-flags-',))) {
      rmSync(root, { recursive: true, force: true, },);
    }
  }
}

main();
