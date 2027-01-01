// widening_flag_pairs.fixture.ts
// Fixture building, row construction and mark reading for `measure_the_widening_flag_pairs.ts`.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ALWAYS_LISTED_FILE,
  CONFIGURATION_WORDS,
  FILES_SOURCE_FLAGS,
  FIXTURE_FILE_TEXT,
  LISTS_FILES,
  MARKS,
  NAMES_A_RULE_FILE,
  type Mark,
  type RowWords,
  WIDENING_FLAGS,
} from './widening_flag_pairs.data.ts';

/**
 The fixture paths the runs need.
 */
export type FixturePaths = {
  readonly repository: string;
  readonly home: string;
  readonly ignoreRules: string;
  readonly configurationFile: string;
};

/**
 Builds the fixture: one folder that is a repository root, its parent holding one ignore rule, a home directory
 holding git's global ignore file, the rule file the command line names, and the configuration file.

 @param root - the empty folder to build in

 @returns the paths the runs need

 @internal
 */
export async function buildFixture({ root, }: { readonly root: string; },): Promise<FixturePaths> {
  /**
   Repository root inside the fixture.
   */
  const repository = join(
    root,
    'repository',
  );
  /**
   Home folder inside the fixture.
   */
  const home = join(
    root,
    'home',
  );
  /**
   Rule file named on the command line.
   */
  const ignoreRules = join(
    root,
    'ignore-rules.txt',
  );
  /**
   Ripgrep configuration file of the configuration arm.
   */
  const configurationFile = join(
    root,
    'ripgrep-configuration.txt',
  );
  await mkdir(
    join(
      repository,
      '.git',
      'info',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      home,
      '.config',
      'git',
    ),
    { recursive: true, },
  );
  // Every marked file holds a line no rule matches, so a printed mark is about the walk and not about a pattern.
  await Promise.all(MARKS.map(function writeMarked(mark: Mark,): Promise<void> {
    return writeFile(
      join(
        repository,
        mark.file,
      ),
      FIXTURE_FILE_TEXT,
    );
  },),);
  await writeFile(
    join(
      repository,
      ALWAYS_LISTED_FILE,
    ),
    FIXTURE_FILE_TEXT,
  );
  // One rule file per place, each naming one marked file and nothing else.
  await Promise.all([
    writeFile(
      join(
        repository,
        '.ignore',
      ),
      'dot-ignored.txt\n',
    ),
    writeFile(
      join(
        repository,
        '.gitignore',
      ),
      'vcs-ignored.txt\n',
    ),
    writeFile(
      join(
        repository,
        '.git',
        'info',
        'exclude',
      ),
      'exclude-ignored.txt\n',
    ),
    writeFile(
      join(
        home,
        '.config',
        'git',
        'ignore',
      ),
      'global-ignored.txt\n',
    ),
    writeFile(
      ignoreRules,
      'files-ignored.txt\n',
    ),
    // The parent directory's rule: ripgrep reads it only when it reads parent directories and their `.ignore` files.
    writeFile(
      join(
        root,
        '.ignore',
      ),
      'parent-ignored.txt\n',
    ),
    writeFile(
      configurationFile,
      `${CONFIGURATION_WORDS.join('\n',)}\n`,
    ),
  ],);
  return {
    repository,
    home,
    ignoreRules,
    configurationFile,
  };
}

/**
 One simple row of the first arm: listed files and the words that follow.

 @param words - words given to ripgrep

 @returns the row without configuration words
 */
function plainRow(words: readonly string[],): RowWords {
  return { arguments: words, };
}

/**
 One configuration-arm row: listed files, the rule file and the words that follow, with the configuration words.

 @param words - words after the rule file

 @returns the row with configuration words
 */
function configuredRow(words: readonly string[],): RowWords {
  return {
    arguments: words,
    configurationWords: [...CONFIGURATION_WORDS,],
  };
}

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

 @internal
 */
export function rowsToMeasure({ ruleFile, }: { readonly ruleFile: string; },): readonly RowWords[] {
  /**
   Words that give ripgrep the fixture's rule file.
   */
  const ruleFileWords: readonly string[] = [
    NAMES_A_RULE_FILE,
    ruleFile,
  ];
  /**
   Rows of the first two arms.
   */
  const measuredArms: RowWords[] = WIDENING_FLAGS.flatMap(
    function flagRows(flag: typeof WIDENING_FLAGS[number],): RowWords[] {
      /**
       Pair rows of this flag with every other flag.
       */
      const pairs: RowWords[] = WIDENING_FLAGS.flatMap(
        function pairRows(other: typeof WIDENING_FLAGS[number],): RowWords[] {
          if (other === flag) {
            return [];
          }
          /**
           Row that names the rule file of the `files` source beside both flags.
           */
          const pair: RowWords = plainRow([
            LISTS_FILES,
            ...ruleFileWords,
            flag,
            other,
          ],);
          /**
           Whether this pair mentions one of the two flags that govern the `files` source.
           */
          const mentionsTheFilesSource = (FILES_SOURCE_FLAGS as readonly string[]).includes(flag,)
            || (FILES_SOURCE_FLAGS as readonly string[]).includes(other,);
          if (!mentionsTheFilesSource) {
            return [pair,];
          }
          return [
            pair,
            plainRow([
              LISTS_FILES,
              flag,
              other,
            ],),
          ];
        },
      );
      return [
        plainRow([
          LISTS_FILES,
          ...ruleFileWords,
          flag,
        ],),
        plainRow([
          LISTS_FILES,
          flag,
        ],),
        ...pairs,
      ];
    },
  );
  /**
   Configuration-arm rows with `--no-config` in both orders beside every flag but itself.
   */
  const configuredPairs: RowWords[] = WIDENING_FLAGS.flatMap(
    function configuredFlagRows(flag: typeof WIDENING_FLAGS[number],): RowWords[] {
      if (flag === '--no-config') {
        return [];
      }
      return [
        configuredRow([
          LISTS_FILES,
          ...ruleFileWords,
          '--no-config',
          flag,
        ],),
        configuredRow([
          LISTS_FILES,
          ...ruleFileWords,
          flag,
          '--no-config',
        ],),
      ];
    },
  );
  return [
    ...measuredArms,
    configuredRow([
      LISTS_FILES,
      ...ruleFileWords,
    ],),
    ...configuredPairs,
  ];
}

/**
 Reads the marks out of one run's output: a printed path that equals a mark's file names that mark.

 @param stdout - the run's standard output

 @param marks - the marks of the fixture

 @returns the printed marks, in the marks' own order

 @internal
 */
export function printedMarksOf({
  stdout,
  marks,
}: {
  readonly stdout: string;
  readonly marks: readonly Mark[];
},): readonly string[] {
  /**
   Output lines of the run.
   */
  const rawLines: readonly string[] = stdout.split('\n',);
  /**
   Trimmed output lines.
   */
  const lines: readonly string[] = rawLines.map(function trimLine(line: string,): string {
    return line.trim();
  },);
  /**
   Output lines as a set of printed paths.
   */
  const printed: ReadonlySet<string> = new Set(lines,);
  /**
   Marks whose file was printed.
   */
  const present: readonly Mark[] = marks.filter(function markPrinted(mark: Mark,): boolean {
    return printed.has(mark.file,);
  },);
  return present.map(function markName(mark: Mark,): string {
    return mark.part;
  },);
}
