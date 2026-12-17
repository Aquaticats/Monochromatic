// widening_flag_pairs.data.ts
// Flags, marks and fixture words `measure_the_widening_flag_pairs.ts` measures and checks.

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
export const WIDENING_FLAGS = [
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
export const HELP_EVIDENCE: readonly (readonly [
  string,
  string
])[] = [
  [
    '--hidden',
    'Search hidden files and directories.',
  ],
  [
    '-.',
    'Note that -./--hidden will include files and folders like .git',
  ],
  [
    '--no-hidden',
    'This flag can be disabled with --no-hidden.',
  ],
  [
    '--no-ignore',
    'This flag can be disabled with --ignore.',
  ],
  [
    '--no-ignore-dot',
    'This flag can be disabled with --ignore-dot.',
  ],
  [
    '--no-ignore-exclude',
    'This flag can be disabled with --ignore-exclude.',
  ],
  [
    '--no-ignore-files',
    'This flag can be disabled with --ignore-files.',
  ],
  [
    '--no-ignore-global',
    'This flag can be disabled with --ignore-global.',
  ],
  [
    '--no-ignore-parent',
    'This flag can be disabled with --ignore-parent.',
  ],
  [
    '--no-ignore-vcs',
    'This flag can be disabled with --ignore-vcs.',
  ],
  [
    '-u',
    'A single -u/--unrestricted flag is equivalent to --no-ignore.',
  ],
  [
    '-uu',
    'Two\n        -u/--unrestricted flags is equivalent to --no-ignore',
  ],
  [
    '-uuu',
    'The only filtering ripgrep still does when -uuu is given is to skip',
  ],
  [
    '--unrestricted',
    'This flag reduces the level of "smart" filtering.',
  ],
  [
    '--no-config',
    'When set, ripgrep will never read configuration files.',
  ],
];

/**
 One place ripgrep reads ignore rules from, with the file of the fixture it hides.
 The `part` is the name the crate's walk reader answers for that place (`WalkPart` in `src/walk_reader.rs`).
 */
export type Mark = {
  readonly part: string;
  readonly file: string;
};

/**
 The marks, one per part of the walk.
 Each marked file is named by exactly one rule file, and no rule names two of them, so a printed mark names the
 one place that was in force.
 */
export const MARKS: readonly Mark[] = [
  {
    part: 'hidden',
    file: '.hidden-marker.txt',
  },
  {
    part: 'dot',
    file: 'dot-ignored.txt',
  },
  {
    part: 'vcs',
    file: 'vcs-ignored.txt',
  },
  {
    part: 'exclude',
    file: 'exclude-ignored.txt',
  },
  {
    part: 'global',
    file: 'global-ignored.txt',
  },
  {
    part: 'files',
    file: 'files-ignored.txt',
  },
  {
    part: 'parent',
    file: 'parent-ignored.txt',
  },
];

/**
 A file the walk always lists, so a run that printed no mark is told apart from a run that walked nothing.
 */
export const ALWAYS_LISTED_FILE = 'plain.txt';

/**
 The words the fixture's ripgrep configuration file holds, one per line.
 They widen three different parts, and they stand in front of the command line, so a row of the configuration
 arm shows that a later command-line word narrows what the file turned on.
 */
export const CONFIGURATION_WORDS: readonly string[] = [
  '--hidden',
  '--no-ignore-dot',
  '--no-ignore-vcs',
];

/**
 The two flags that turn the `files` source (the rules in the files named by `--ignore-file`) off and on.
 These are the only flags whose effect depends on `--ignore-file` being named at all, which is why the rows that
 mention them are also measured without it.
 */
export const FILES_SOURCE_FLAGS = [
  '--no-ignore-files',
  '--ignore-files',
] as const;

/**
 The word that makes ripgrep list files instead of searching, so one run lists every file the walk found.
 */
export const LISTS_FILES = '--files';

/**
 The flag that gives ripgrep one rule file of its own, whose rules hide the `files` source's marked file.
 */
export const NAMES_A_RULE_FILE = '--ignore-file';

/**
 The long flags of `rg --help` that mention ignoring something without turning a source of the walk on or off,
 so that a name check on `ignore` does not read them as flags this table forgot.
 `--ignore-case` is `-i`'s long spelling, `--ignore-file` names the rule file of a source, and the other two only
 change what ripgrep prints.
 */
export const FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK = [
  '--ignore-case',
  '--ignore-file',
  '--ignore-file-case-insensitive',
  '--ignore-messages',
  '--no-ignore-file-case-insensitive',
  '--no-ignore-messages',
] as const;

/**
 Command-line slot holding the path of the real ripgrep to measure.
 */
export const RIPGREP_ARGUMENT = 2;

/**
 Bytes in one kibibyte.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Bytes in one mebibyte.
 */
const BYTES_PER_MEBIBYTE = 1_024;

/**
 Mebibytes one ripgrep run may print on standard output and standard error together.
 */
const MAX_OUTPUT_MEBIBYTES = 8;

/**
 Largest standard output or standard error one ripgrep run may print.
 */
export const MAX_OUTPUT_BYTES: number = (BYTES_PER_KIBIBYTE * BYTES_PER_MEBIBYTE) * MAX_OUTPUT_MEBIBYTES;

/**
 Text every marked and always-listed fixture file holds.
 */
export const FIXTURE_FILE_TEXT = 'needle\n';

/**
 The words of one row to measure: the arguments, and the configuration file's words when that arm read one.
 */
export type RowWords = {
  /**
   Words given to ripgrep after its program name.
   */
  readonly arguments: readonly string[];
  /**
   The configuration file's words ripgrep read for this row, absent when no file was read.
   */
  readonly configurationWords?: readonly string[];
};

/**
 One measured row: the arguments, the configuration file's words, and what the real tool did.
 */
export type Row = {
  /**
   What the real tool was given, after `--files --ignore-file <fixture>/ignore-rules.txt`.
   */
  readonly arguments: readonly string[];
  /**
   The configuration file's words ripgrep read for this row, absent when no file was read.
   */
  readonly configurationWords?: readonly string[];
  /**
   ripgrep's exit status: 0 when it walked, 2 when it refused the arguments before walking anything.
   */
  readonly exitCode: number;
  /**
   The marks the run printed, so the parts of the walk that were not in force.
   */
  readonly printedMarks: readonly string[];
  /**
   ripgrep's own words for a refused row, copied from the run. Absent when it walked.
   */
  readonly error?: string;
};
