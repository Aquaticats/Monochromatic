/**
 Compares every Pants target the generator emits for one package or the root
 against `task-run` on the same commit, each runner in a fresh copy of the
 checkout.

 The comparison snapshots both copies after the run and reports files whose
 contents differ. Differences that are only an absolute copy path or a
 generated timestamp are named separately from real differences, using the
 same text with each copy root replaced by a placeholder and timestamp tokens
 replaced by another placeholder.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-await-in-loop -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */

import {
  spawn,
} from 'node:child_process';
import {
  createHash,
} from 'node:crypto';
import {
  constants as fsConstants,
  createReadStream,
  type Dirent,
  type Stats,
} from 'node:fs';
import {
  access,
  chmod,
  copyFile,
  lstat,
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  constants as osConstants,
  homedir,
} from 'node:os';
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve as resolvePath,
  sep,
} from 'node:path';

import {
  getStaticTOMLValue,
  parseTOML,
} from '@monochromatic-dev/toml-edit-core/ts';

import {
  writeBuilds,
} from './commands.ts';
import {
  findRepositoryRoot,
  generateRepository,
  type Generation,
} from './repository.ts';
import type {
  TaskPlan,
  TomlTable,
} from './types.ts';
import {
  simpleArgv,
  targetName,
} from './words.ts';

//region Constants

/**
 Directory names never walked or compared because they hold checkout metadata,
 tool caches, dependency links, Cargo build outputs or the Pants work directory.
 */
const IGNORED_DIRECTORIES = new Set([
  '.cache',
  '.git',
  '.pants.d',
  'node_modules',
  'target',
]);

/**
 Path prefix of Pants' export materialization, which is not a task's own file.
 */
const PANTS_EXPORT_PREFIX = 'dist/codegen/';

/**
 Directory names not searched for nested dependency link trees.
 */
const UNSEARCHED_DIRECTORY_NAMES = new Set([
  '.cache',
  '.git',
  '.pants.d',
  '.turbo',
  'build',
  'coverage',
  'dist',
  'target',
]);

/**
 Package build output folder names copied from the source checkout.
 */
const BUILD_OUTPUT_DIRECTORY_NAMES = [
  'dist',
  'target',
] as const;

/**
 Repository-relative package paths named in one task plan.
 */
const PACKAGE_PATH_REFERENCE_PATTERN = /package\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+/gu;

/**
 Trailing comment pnpm writes in its command shims with the target it runs.
 */
const CMD_SHIM_TARGET_MARKER = '# cmd-shim-target=';

/**
 Default time allowed to a watch task, in seconds, before the comparison ends it.
 */
export const DEFAULT_WATCH_TIMEOUT_SECONDS = 15;

/**
 Grace period after a timeout signal before the process group is killed, in milliseconds.
 */
export const KILL_GRACE_MILLISECONDS = 2_000;

/**
 Signals that end a comparison and the process groups of the arms it started.
 */
const ENDING_SIGNALS = [
  'SIGTERM',
  'SIGINT',
  'SIGHUP',
] as const;

/**
 Offset a shell adds to the signal number that ended a process.
 */
const SIGNAL_STATUS_OFFSET = 128;

/**
 Largest file read for path and timestamp classification, in bytes.
 */
const MAX_CLASSIFIABLE_FILE_BYTES = 4 * 1_024
  * 1_024;

/**
 Status reported by the shell for a command ended by a timeout.
 */
const TIMED_OUT_STATUS = 124;

/**
 Exit status Pants' command-line process returns when an adhoc tool fails.
 */
const PANTS_ENGINE_FAILURE_EXIT = 1;

/**
 Package or root file naming comparison masks.
 */
const COMPARE_CONFIG_FILE_NAME = 'pants-compare.json';

/**
 Environment variable telling a fake runner arm that it is probed.
 */
const PROBE_CAPTURE_ENV = 'PANTS_BUILD_COMPARE_PROBE_CAPTURE';

/**
 Environment variable a shell shim uses to keep the original PATH for the handler.
 */
const PROBE_ORIGINAL_PATH_ENV = 'PANTS_BUILD_COMPARE_PROBE_ORIGINAL_PATH';

/**
 Commands installed as probe shims in addition to the planned executables.
 */
const PROBE_BASE_COMMANDS = [
  'node',
  'bash',
  'sh',
];

/**
 Arguments of the Git config query Pants runs itself before a workspace task.
 */
const PANTS_GIT_CONFIG_ARGS = [
  'config',
  '-lz',
  '--show-origin',
  '--no-includes',
  '--show-scope',
  '--name-only',
] as const;


/**
 Environment names that differ only because the probe harness runs the command.
 */
const PROBE_ENV_IGNORED_NAMES = new Set([
  '_',
  'SHLVL',
]);

/**
 Pants extra environment names rendered on every target beside the plan's own values.
 */
const PANTS_BASE_ENV_NAMES = [
  'PATH',
  'HOME',
  'CARGO_HOME',
  'RUSTUP_HOME',
];

/**
 Folder of the repository's Mise environment files under `.config/mise`.
 */
const MISE_CONF_DIRECTORY = join(
  '.config',
  'mise',
  'conf.d',
);

/**
 Folder under node_modules where the logger writes its day folders and stamp.
 */
const LOGGER_DIRECTORY_NAME = '.monochromatic';

/**
 Logger day folder name pattern.
 */
const LOGGER_DAY_DIRECTORY_PATTERN = /^\d{4}-\d{2}-\d{2}$/u;

//endregion Constants

//region Types

/**
 How one file changed from the copy's baseline.
 */
export type FileChangeState = 'unchanged' | 'changed' | 'added' | 'removed';

/**
 Whether a difference is only a copy path, a timestamp, both, or a real difference.
 */
export type FileDifferenceClassification =
  | 'real'
    | 'masked'
    | 'absolute-path-only'
    | 'timestamp-only'
    | 'absolute-path-and-timestamp-only';

/**
 One file whose content differs between the two runner copies.
 */
export type CompareFileDifference = {
  /**
   Repository-relative path of the file.
   */
  readonly path: string;
  /**
   Change state in the task-run copy.
   */
  readonly taskRun: FileChangeState;
  /**
   Change state in the Pants copy.
   */
  readonly pants: FileChangeState;
  /**
   How the two contents differ.
   */
  readonly classification: FileDifferenceClassification;
};

/**
 Outcome of comparing one generated task.
 */
export type CompareTaskResult = {
  /**
   Mise task name of the compared task.
   */
  readonly taskName: string;
  /**
   Mise task spec, with `//package/<path>:` or `//:` before the task name.
   */
  readonly spec: string;
  /**
   Pants target address of the compared task.
   */
  readonly address: string;
  /**
   Whether the task was compared, probed, skipped or is marked unsupported.
   */
  readonly status: 'compared' | 'probed' | 'skipped' | 'unsupported';
  /**
   Exit status of the task-run arm, or null when it did not exit.
   */
  readonly taskRunExit: number | null;
  /**
   Exit status of the Pants arm, or null when it did not exit.
   */
  readonly pantsExit: number | null;
  /**
   Whether the task-run arm was ended by the comparison timeout.
   */
  readonly taskRunTimedOut: boolean;
  /**
   Whether the Pants arm was ended by the comparison timeout.
   */
  readonly pantsTimedOut: boolean;
  /**
   Files that differ after the two arms ran.
   */
  readonly differences: readonly CompareFileDifference[];
  /**
   Differences between the command and environment each probed arm would start.
   */
  readonly probeDifferences?: readonly string[];
  /**
   Environment variables only the machine's ambient environment carries, not the task.
   */
  readonly probeAmbientDifferences?: readonly string[];
  /**
   Reason a task was skipped, such as its manual tag.
   */
  readonly skipReason?: string;
  /**
   Reason the generator marks the task unsupported.
   */
  readonly unsupportedReason?: string;
  /**
   Log path for the task-run arm.
   */
  readonly taskRunLog?: string;
  /**
   Log path for the Pants arm.
   */
  readonly pantsLog?: string;
};

/**
 Complete comparison report.
 */
export type CompareResult = {
  /**
   Scope compared, a package path or `root`.
   */
  readonly scope: string;
  /**
   Per-task comparison results in generator order.
   */
  readonly tasks: readonly CompareTaskResult[];
  /**
   Whether any compared task had a status mismatch or a real file difference.
   */
  readonly mismatched: boolean;
};

/**
 Options for running the comparison.
 */
export type CompareOptions = {
  /**
   Source checkout whose HEAD commit is copied for both arms.
   */
  readonly rootDir: string;
  /**
   Repository-relative package path to compare, or null for the root tasks.
   */
  readonly packagePath: string | null;
  /**
   Task-name filters, each an exact name or a prefix ending in `*`.
   */
  readonly only?: readonly string[];
  /**
   Directory under which the temporary fresh copies are created.
   */
  readonly workDir: string;
  /**
   Directory for per-arm logs, or omitted to put them under the temporary work directory.
   */
  readonly logDir?: string;
  /**
   Maximum seconds one non-watch arm may run, or omitted to use the plan timeout.
   */
  readonly timeoutSeconds?: number;
  /**
   Maximum seconds one watch arm may run.
   */
  readonly watchTimeoutSeconds?: number;
  /**
   Executable invoked for the task-run arm, or omitted to run the copy's task CLI source with node.
   */
  readonly taskRunCommand?: string;
  /**
   Executable invoked for the Pants arm.
   */
  readonly pantsCommand?: string;
  /**
   Whether to probe each selected task's command and environment instead of running it.
   */
  readonly probe?: boolean;
  /**
   Receives one progress line when each selected task starts and when it ends.
   */
  readonly reportProgress?: (line: string) => void;
};

/**
 Kind of changing field a package asks the comparison to mask.
 */
export type CompareFieldMaskKind = 'timestamp' | 'generated-id' | 'listing-order';

/**
 One package mask rule naming fields in matching files.
 */
export type CompareFieldMask = {
  /**
   Repository-relative path globs whose files the rule covers.
   */
  readonly paths: readonly string[];
  /**
   Field or assignment names, or `*` for every line of the file.
   */
  readonly fields: readonly string[];
  /**
   How the field changes between runs.
   */
  readonly kind: CompareFieldMaskKind;
};

/**
 Package mask configuration read from `pants-compare.json`.
 */
export type CompareMaskConfig = {
  /**
   Field rules applied to text files before comparing them.
   */
  readonly maskFields: readonly CompareFieldMask[];
  /**
   Repository-relative path globs whose differences are classified masked.
   */
  readonly maskPaths: readonly string[];
};

/**
 One probed command invocation and its environment.
 */
type ProbeInvocation = {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<Record<string, string>>;
};

/**
 The executable work one probed command starts after removing runner wrappers.
 */
type ProbeComparableCommand =
  | {
    readonly kind: 'argv';
    readonly command: string;
    readonly args: readonly string[];
  }
    | {
      readonly kind: 'script';
      readonly script: string;
    }
    | {
      readonly kind: 'node-inline';
      readonly body: string;
      readonly trailingArgs: readonly string[];
    };

/**
 Snapshot entry for one path after a run.
 */
type SnapshotEntry =
  | {
    readonly kind: 'file';
    readonly hash: string;
    readonly size: number;
  }
    | {
      readonly kind: 'symlink';
      readonly target: string;
    };

/**
 Result of running one child command.
 */
type CommandRun = {
  readonly exit: number | null;
  readonly timedOut: boolean;
  readonly signal: string | null;
  readonly startError?: string;
};

//endregion Types

//region Text classification

/**
 Replace occurrences of each copy root with one placeholder.

 @param text - file text

 @param root - absolute copy root

 @returns text with the root replaced
 */
function replaceRoot({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): string {
  /**
   normalized value computed for this task.
   */
  const normalized = root.endsWith(sep,) ? root.slice(
    0,
    -1,
  ) : root;
  return text.split(normalized,)
    .join('<COPY_ROOT>',);
}

/**
 Replace timestamp tokens with one placeholder, keeping their key labels.

 @param text - file text

 @returns text with timestamp values replaced
 */
export function normalizeTimestamps(text: string,): string {
  return text
    .replaceAll(
    /\b\d{4}-\d{2}-\d{2}[T ]\d{2}[:-]\d{2}[:-]\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /\b(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun), \d{2} (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \d{4} \d{2}:\d{2}:\d{2} GMT\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /\b\d{4}-\d{2}-\d{2}\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /(?<prefix>["']?(?:mtime|timestamp|builtAt|generatedAt|createdAt|updatedAt)["']?\s*[:=]\s*)["']?\d+(?:\.\d+)?["']?/giu,
    '$<prefix><TIMESTAMP>',
    );
}

/**
 Escape one literal string for use inside a regular expression.

 @param text - literal text

 @returns escaped pattern source
 */
function escapeRegExp(text: string,): string {
  return text.replaceAll(
    /[.*+?^${}()|[\]\\]/gu,
    String.raw`\$&`,
  );
}

/**
 Convert one repository path glob to a regular expression.

 @param glob - glob with `**`, `*` and `?`

 @returns anchored regular expression
 */
function globToRegExp(glob: string,): RegExp {
  /**
   pattern source built one character at a time.
   */
  let source = '^';
  for (let index = 0; index < glob.length; index += 1) {
    /**
     current glob character.
     */
    const char = glob[index] ?? '';
    if (char === '*') {
      if (glob[index + 1] === '*') {
        source += '.*';
        index += 1;
        if (glob[index + 1] === '/') {
          index += 1;
        }
      }
      else {
        source += '[^/]*';
      }
      continue;
    }
    if (char === '?') {
      source += '[^/]';
      continue;
    }
    source += escapeRegExp(char,);
  }
  return new RegExp(
    `${source}$`,
    'u',
  );
}

/**
 Whether one repository-relative path matches any pattern.

 @param path - repository-relative POSIX path

 @param globs - candidate globs

 @returns true when one glob matches
 */
function matchesAnyGlob({
  path,
  globs,
}: {
  readonly path: string;
  readonly globs: readonly string[];
},): boolean {
  return globs.some(function matches(glob: string,): boolean {
    return globToRegExp(glob,)
      .test(path,);
  },);
}

/**
 Read an array of strings from a compare configuration value.

 @param value - raw JSON value

 @param label - field name for the error message

 @returns the strings

 @throws When the value is not a string array
 */
function stringArrayFromConfig({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
},): string[] {
  if (!Array.isArray(value,)) {
    throw new Error(`${label} must be an array of strings`,);
  }
  return value.map(function toText(entry: unknown,): string {
    if ((typeof entry) !== 'string') {
      throw new Error(`${label} must hold only strings`,);
    }
    return entry;
  },);
}

/**
 Read one package's or the root's comparison mask configuration.

 @param rootDir - repository root

 @param packagePath - package path, or null for the root config

 @returns parsed mask configuration, or empty masks when the file is absent

 @throws When the file is malformed
 */
async function readCompareMasks({
  rootDir,
  packagePath,
}: {
  readonly rootDir: string;
  readonly packagePath: string | null;
},): Promise<CompareMaskConfig> {
  /**
   path of the optional configuration file.
   */
  const configPath = join(
    rootDir,
    packagePath ?? '',
    COMPARE_CONFIG_FILE_NAME,
  );
  /**
   configuration text, when the file exists.
   */
  let text = '';
  try {
    text = await readFile(
      configPath,
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return {
        maskFields: [],
        maskPaths: [],
      };
    }
    throw error;
  }
  /**
   parsed JSON value.
   */
  let parsed: unknown = undefined;
  try {
    parsed = JSON.parse(text,);
  }
  catch (error) {
    throw new Error(
      `cannot parse ${configPath}: ${String(error,)}`,
      { cause: error, },
    );
  }
  if ((typeof parsed) !== 'object') {
    throw new Error(`${configPath} must hold a JSON object`,);
  }
  if (parsed === null) {
    throw new Error(`${configPath} must hold a JSON object`,);
  }
  /**
   top-level object.
   */
  const record = parsed as Record<string, unknown>;
  /**
   masked path globs.
   */
  const maskPaths = record.maskPaths === undefined
    ? []
    : stringArrayFromConfig({
      value: record.maskPaths,
      label: `${configPath}: maskPaths`,
    },);
  /**
   raw field masks.
   */
  const rawFieldMasks = record.maskFields === undefined
    ? []
    : record.maskFields;
  if (!Array.isArray(rawFieldMasks,)) {
    throw new Error(`${configPath}: maskFields must be an array`,);
  }
  /**
   validated field masks.
   */
  const maskFields = rawFieldMasks.map(function validateMask(entry: unknown,): CompareFieldMask {
    if (((typeof entry) !== 'object') || (entry === null)) {
      throw new Error(`${configPath}: each maskFields entry must be an object`,);
    }
    /**
     one raw mask rule.
     */
    const mask = entry as Record<string, unknown>;
    /**
     rule kind.
     */
    const { kind, } = mask;
    if ((kind !== 'timestamp')
      && (kind !== 'generated-id')
      && (kind !== 'listing-order')) {
      throw new Error(`${configPath}: maskFields kind must be timestamp, generated-id or listing-order`,);
    }
    return {
      paths: stringArrayFromConfig({
        value: mask.paths,
        label: `${configPath}: maskFields paths`,
      },),
      fields: stringArrayFromConfig({
        value: mask.fields,
        label: `${configPath}: maskFields fields`,
      },),
      kind,
    };
  },);
  return {
    maskFields,
    maskPaths,
  };
}

/**
 Mask scalar values under named fields in one text.

 @param text - file text

 @param fields - field or assignment names

 @param kind - mask kind written into the placeholder

 @returns text with matching values masked
 */
function maskScalarFields({
  text,
  fields,
  kind,
}: {
  readonly text: string;
  readonly fields: readonly string[];
  readonly kind: string;
},): string {
  /**
   masked text.
   */
  let result = text;
  for (const field of fields) {
    if (field === '*') {
      continue;
    }
    /**
     pattern matching one named scalar field or const assignment.
     */
    const pattern = new RegExp(
      `(?<![\\w$-])(?<prefix>(?:["']?)${escapeRegExp(field,)}(?:["']?)\\s*[:=]\\s*)(?<value>'(?:\\\\.|[^'\\\\])*'|"(?:\\\\.|[^"\\\\])*"|\`(?:\\\\.|[^\`\\\\])*\`|-?\\d+(?:\\.\\d+)?(?:[eE][+-]?\\d+)?|true|false|null)`,
      'gu',
    );
    result = result.replaceAll(
      pattern,
      `$<prefix>"<MASKED:${kind}>"`,
    );
  }
  return result;
}

/**
 Find the closing bracket matching one opening bracket, respecting quoted strings.

 @param text - file text

 @param openIndex - index of the opening bracket

 @returns index of the matching closing bracket, or -1
 */
function matchingBracketIndex({
  text,
  openIndex,
}: {
  readonly text: string;
  readonly openIndex: number;
},): number {
  /**
   opening bracket character.
   */
  const opening = text[openIndex] ?? '';
  /**
   matching closing bracket character.
   */
  const close = opening === '[' ? ']' : '}';
  /**
   current nesting depth.
   */
  let depth = 0;
  /**
   active quote character, when inside a string.
   */
  let quote: string | null = null;
  for (let index = openIndex; index < text.length; index += 1) {
    /**
     current character.
     */
    const char = text[index] ?? '';
    if (quote !== null) {
      if (char === '\\') {
        index += 1;
      }
      else if (char === quote) {
        quote = null;
      }
      continue;
    }
    if ((char === '\'')
      || (char === '"')
      || (char === '`')) {
      quote = char;
      continue;
    }
    if ((char === '[') || (char === '{')) {
      depth += 1;
      continue;
    }
    if ((char === ']') || (char === '}')) {
      depth -= 1;
      if ((depth === 0) && (char === close)) {
        return index;
      }
    }
  }
  return -1;
}

/**
 Split the inside of a bracket block on top-level commas.

 @param text - bracket interior

 @returns trimmed non-empty element strings
 */
function splitTopLevelElements(text: string,): string[] {
  /**
   elements collected so far.
   */
  const elements: string[] = [];
  /**
   start index of the current element.
   */
  let start = 0;
  /**
   bracket nesting depth inside the block.
   */
  let depth = 0;
  /**
   active quote character, when inside a string.
   */
  let quote: string | null = null;
  for (let index = 0; index < text.length; index += 1) {
    /**
     current character.
     */
    const char = text[index] ?? '';
    if (quote !== null) {
      if (char === '\\') {
        index += 1;
      }
      else if (char === quote) {
        quote = null;
      }
      continue;
    }
    if ((char === '\'')
      || (char === '"')
      || (char === '`')) {
      quote = char;
      continue;
    }
    if ((char === '[')
      || (char === '{')
      || (char === '(')) {
      depth += 1;
      continue;
    }
    if ((char === ']')
      || (char === '}')
      || (char === ')')) {
      depth -= 1;
      continue;
    }
    if ((char === ',') && (depth === 0)) {
      /**
       trimmed element before the comma.
       */
      const element = text.slice(
        start,
        index,
      )
        .trim();
      if (element !== '') {
        elements.push(element,);
      }
      start = index + 1;
    }
  }
  /**
   final trimmed element.
   */
  const last = text.slice(start,)
    .trim();
  if (last !== '') {
    elements.push(last,);
  }
  return elements;
}

/**
 Canonicalize one named listing field, or every line for `*`, by sorting.

 @param text - file text

 @param field - field or assignment name, or `*`

 @returns text with the listing canonicalized
 */
function canonicalizeListingField({
  text,
  field,
}: {
  readonly text: string;
  readonly field: string;
},): string {
  if (field === '*') {
    /**
     trailing newline state.
     */
    const trailingNewline = text.endsWith('\n',);
    /**
     lines of the file.
     */
    const lines = (trailingNewline
      ? text.slice(
        0,
        -1,
      )
      : text)
      .split('\n',)
      .toSorted();
    return `${lines.join('\n',)}${trailingNewline ? '\n' : ''}`;
  }
  /**
   pattern finding the named field assignment.
   */
  const pattern = new RegExp(
    `(?<![\\w$-])(?:["']?)${escapeRegExp(field,)}(?:["']?)\\s*[:=]\\s*`,
    'gu',
  );
  /**
   replacements as start, end and replacement text.
   */
  const replacements: {
    readonly start: number;
    readonly end: number;
    readonly text: string;
  }[] = [];
  for (const match of text.matchAll(pattern,)) {
    /**
     index where the field value starts.
     */
    const matchIndex = match.index ?? 0;
    /**
     matched field assignment text.
     */
    const matchedText = match[0] ?? '';
    /**
     index where the field value starts.
     */
    const valueStart = matchIndex + matchedText.length;
    /**
     first value character.
     */
    const opening = text[valueStart] ?? '';
    if ((opening !== '[') && (opening !== '{')) {
      continue;
    }
    /**
     index of the matching closing bracket.
     */
    const closeIndex = matchingBracketIndex({
      text,
      openIndex: valueStart,
    },);
    if (closeIndex === (-1)) {
      continue;
    }
    /**
     sorted top-level elements of the bracketed value.
     */
    const sorted = splitTopLevelElements(text.slice(
      valueStart + 1,
      closeIndex,
    ),)
      .toSorted();
    replacements.push({
      start: valueStart,
      end: closeIndex + 1,
      text: `${opening}${sorted.join(',\n',)}${opening === '[' ? ']' : '}'}`,
    },);
  }
  /**
   rebuilt text from the end so offsets stay valid.
   */
  let result = text;
  for (const replacement of replacements.toReversed()) {
    result = `${result.slice(
      0,
      replacement.start,
    )}${replacement.text}${result.slice(replacement.end,)}`;
  }
  return result;
}

/**
 Apply a package's field masks to one repository-relative path's text.

 @param text - file text

 @param path - repository-relative path

 @param masks - mask configuration

 @returns masked text
 */
function applyFieldMasks({
  text,
  path,
  masks,
}: {
  readonly text: string;
  readonly path: string;
  readonly masks: CompareMaskConfig;
},): string {
  /**
   masked text.
   */
  let result = text;
  for (const mask of masks.maskFields) {
    if (!matchesAnyGlob({
      path,
      globs: mask.paths,
    },)) {
      continue;
    }
    if (mask.kind === 'listing-order') {
      for (const field of mask.fields) {
        result = canonicalizeListingField({
          text: result,
          field,
        },);
      }
      continue;
    }
    result = maskScalarFields({
      text: result,
      fields: mask.fields,
      kind: mask.kind,
    },);
  }
  return result;
}

/**
 Classify two differing texts by whether only copy paths, timestamps or named masked fields differ.

 @param leftText - text from the first copy

 @param rightText - text from the second copy

 @param leftRoot - absolute root of the first copy

 @param rightRoot - absolute root of the second copy

 @param path - repository-relative path used for package mask globs

 @param masks - package mask configuration

 @returns classification of the difference
 */
export function classifyTextDifference({
  leftText,
  rightText,
  leftRoot,
  rightRoot,
  path,
  masks,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly leftRoot: string;
  readonly rightRoot: string;
  readonly path?: string;
  readonly masks?: CompareMaskConfig;
},): FileDifferenceClassification {
  /**
   leftPath value computed for this task.
   */
  const leftPath = replaceRoot({
    text: leftText,
    root: leftRoot,
  },);
  /**
   rightPath value computed for this task.
   */
  const rightPath = replaceRoot({
    text: rightText,
    root: rightRoot,
  },);
  if (leftPath === rightPath) {
    return 'absolute-path-only';
  }
  /**
   leftNormalized value computed for this task.
   */
  const leftNormalized = normalizeTimestamps(leftPath,);
  /**
   rightNormalized value computed for this task.
   */
  const rightNormalized = normalizeTimestamps(rightPath,);
  if (leftNormalized === rightNormalized) {
    /**
     pathChanged value computed for this task.
     */
    const pathChanged = (leftPath !== leftText) || (rightPath !== rightText);
    return pathChanged ? 'absolute-path-and-timestamp-only' : 'timestamp-only';
  }
  if ((path !== undefined) && (masks !== undefined)) {
    /**
     left text after package masks.
     */
    const leftMasked = applyFieldMasks({
      text: leftNormalized,
      path,
      masks,
    },);
    /**
     right text after package masks.
     */
    const rightMasked = applyFieldMasks({
      text: rightNormalized,
      path,
      masks,
    },);
    if (leftMasked === rightMasked) {
      return 'masked';
    }
  }
  return 'real';
}

//endregion Text classification

//region Process execution

/**
 Processes of live comparison arms, so an ending signal can end their process groups.
 */
const liveArms = new Set<ReturnType<typeof spawn>>();

/**
 Signal that ended the running comparison, or null before one ends it.
 */
const comparisonEndingState: {
  signal: NodeJS.Signals | null;
} = {
  signal: null,
};

/**
 Raised when a termination signal ends a running comparison.
 */
class ComparisonEndedError extends Error {
  /**
   Signal that ended the comparison.
   */
  readonly signal: NodeJS.Signals;

  /**
   @param signal - signal that ended the comparison
   */
  constructor({ signal }: { readonly signal: NodeJS.Signals },) {
    super(`comparison ended by ${signal}`,);
    this.name = 'ComparisonEndedError';
    this.signal = signal;
  }
}

/**
 Throw when a termination signal has ended the running comparison.

 @returns nothing

 @throws ComparisonEndedError when a termination signal has ended the comparison
 */
function throwIfComparisonEnded(): void {
  /**
   Signal that ended the comparison.
   */
  const { signal, } = comparisonEndingState;
  if (signal !== null) {
    throw new ComparisonEndedError({ signal, },);
  }
}

/**
 Install handlers that end every live arm's process group when a termination signal
 reaches the comparison.

 @returns guard removing the handlers when the comparison ends
 */
function installTerminationHandlers(): Disposable {
  /**
   Handlers installed by this comparison, so they can be removed again.
   */
  const installed = ENDING_SIGNALS.map(function install(signal,) {
    /**
     End every live arm's process group and mark the comparison as ended by this signal.

     @returns nothing
     */
    function endComparison(): void {
      if (comparisonEndingState.signal !== null) {
        return;
      }
      comparisonEndingState.signal = signal;
      /**
       Live arm processes whose groups are ended by this signal.
       */
      const arms = [...liveArms,];
      for (const child of arms) {
        killChildGroup({
          child,
          signal: 'SIGTERM',
        },);
      }
      if (arms.length === 0) {
        return;
      }
      setTimeout(
        function forceKillArms(): void {
          for (const child of arms) {
            killChildGroup({
              child,
              signal: 'SIGKILL',
            },);
          }
        },
        KILL_GRACE_MILLISECONDS,
      );
    }
    process.on(
      signal,
      endComparison,
    );
    return {
      signal,
      handler: endComparison,
    };
  },);
  return {
    [Symbol.dispose](): void {
      for (const {
        signal,
        handler,
      } of installed) {
        process.removeListener(
          signal,
          handler,
        );
      }
      comparisonEndingState.signal = null;
    },
  };
}

/**
 Kill a child and its process group.

 @param child - started child process

 @param signal - signal to send

 @returns nothing
 */
function killChildGroup({
  child,
  signal,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly signal: NodeJS.Signals;
},): void {
  if ((child.pid === undefined) || child.killed) {
    return;
  }
  if (process.platform === 'win32') {
    child.kill(signal,);
    return;
  }
  try {
    process.kill(
      -child.pid,
      signal,
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
      child.kill(signal,);
    }
  }
}

/**
 Run one child command with its output written to a log file and an optional deadline.

 @param command - executable to start

 @param args - argument words

 @param cwd - working directory

 @param env - process environment

 @param logPath - file receiving combined standard output and error

 @param timeoutSeconds - deadline in seconds, or null for no comparison deadline

 @returns exit status, timeout and start error
 */
async function runCommand({
  command,
  args,
  cwd,
  env,
  logPath,
  timeoutSeconds,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: NodeJS.ProcessEnv;
  readonly logPath: string;
  readonly timeoutSeconds: number | null;
},): Promise<CommandRun> {
  throwIfComparisonEnded();
  await mkdir(
    dirname(logPath,),
    { recursive: true, },
  );
  /**
   log value computed for this task.
   */
  const log = await open(
    logPath,
    'w',
  );
  if (comparisonEndingState.signal !== null) {
    await log.close();
    throwIfComparisonEnded();
  }
  /**
   child value computed for this task.
   */
  const child = spawn(
    command,
    [...args,],
    {
      cwd,
      env,
      detached: process.platform !== 'win32',
      stdio: [
        'ignore',
        log.fd,
        log.fd,
      ],
    },
  );
  liveArms.add(child,);
  /**
   timedOut value computed for this task.
   */
  let timedOut = false;
  /**
   killTimer value computed for this task.
   */
  let killTimer: ReturnType<typeof setTimeout> | undefined = undefined;
  /**
   timeoutTimer value computed for this task.
   */
  const timeoutTimer = timeoutSeconds === null
    ? undefined
    : setTimeout(
      function timeOut(): void {
        timedOut = true;
        killChildGroup({
          child,
          signal: 'SIGTERM',
        },);
        killTimer = setTimeout(
          function forceKill(): void {
            killChildGroup({
              child,
              signal: 'SIGKILL',
            },);
          },
          KILL_GRACE_MILLISECONDS,
        );
      },
      Math.max(
        0,
        timeoutSeconds,
      ) * 1_000,
    );
  /**
   state value computed for this task.
   */
  const state: {
    startError?: string;
  } = {};
  /**
   exit value computed for this task.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exit = await new Promise<number | null>(function waitForChild(resolve,) {
    child.once(
      'error',
      function onError(error: unknown,): void {
        state.startError = String(error,);
        resolve(null,);
      },
    );
    child.once(
      'close',
      function onClose(code: number | null,): void {
        resolve(code,);
      },
    );
  },);
  if (timeoutTimer !== undefined) {
    clearTimeout(timeoutTimer,);
  }
  if (killTimer !== undefined) {
    clearTimeout(killTimer,);
  }
  liveArms.delete(child,);
  await log.close();
  throwIfComparisonEnded();
  return {
    exit: timedOut ? TIMED_OUT_STATUS : exit,
    timedOut,
    signal: child.signalCode,
    ...(state.startError === undefined ? {} : { startError: state.startError, }),
  };
}

/**
 Run git and return its exit status and output.

 @param args - git argument words

 @param cwd - working directory

 @returns exit status and combined output
 */
async function gitCommand({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<{
  readonly exit: number | null;
  readonly output: string;
}> {
  /**
   child value computed for this task.
   */
  const child = spawn(
    'git',
    [...args,],
    {
      cwd,
      env: {
        ...process.env,
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_TERMINAL_PROMPT: '0',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   chunks value computed for this task.
   */
  const chunks: Buffer[] = [];
  child.stdout
    ?.on(
    'data',
    function collect(chunk: Buffer,): void {
      chunks.push(chunk,);
    },
    );
  child.stderr
    ?.on(
    'data',
    function collect(chunk: Buffer,): void {
      chunks.push(chunk,);
    },
    );
  /**
   exit value computed for this task.
   */
  // oxlint-disable-next-line promise/avoid-new -- git is a child process reporting its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exit = await new Promise<number | null>(function waitForGit(resolve,) {
    child.once(
      'error',
      function onError(): void {
        resolve(null,);
      },
    );
    child.once(
      'close',
      function onClose(code: number | null,): void {
        resolve(code,);
      },
    );
  },);
  return {
    exit,
    output: Buffer.concat(chunks,)
      .toString('utf8',),
  };
}

//endregion Process execution

//region Leftover processes

/**
 Kill every process whose working directory is inside one of the given roots.

 A task ended by the comparison deadline can leave descendants that escaped
 the killed process group, such as Pants sandbox processes or a watch build;
 killing them keeps them from writing into a copy while it is snapshotted or
 removed.

 @param roots - absolute directory roots whose processes to kill

 @returns nothing
 */
async function killProcessesUnderRoots({ roots }: {
  readonly roots: readonly string[];
},): Promise<void> {
  if (process.platform !== 'linux') {
    return;
  }
  /**
   Numeric entries of the process table.
   */
  let entries: string[] = [];
  try {
    entries = await readdir('/proc',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
    return;
  }
  /**
   Paths normalized without a trailing separator, one per root.
   */
  const normalizedRoots = roots.map(function withoutTrailingSep(root: string,) {
    return root.endsWith(sep,) ? root.slice(
      0,
      -1,
    ) : root;
  },);
  for (const entry of entries) {
    if (!/^\d+$/u.test(entry,)) {
      continue;
    }
    /**
     Process identifier parsed from the directory name.
     */
    const pid = Number(entry,);
    if (pid === process.pid) {
      continue;
    }
    /**
     Absolute working directory of the process, or null when unreadable.
     */
    let cwd: string | null = null;
    try {
      cwd = await readlink(`/proc/${entry}/cwd`,);
    }
    catch (error) {
      if (((error as NodeJS.ErrnoException).code !== 'ENOENT')
        && ((error as NodeJS.ErrnoException).code !== 'ESRCH')
        && ((error as NodeJS.ErrnoException).code !== 'EACCES')
        && ((error as NodeJS.ErrnoException).code !== 'EPERM')) {
        throw error;
      }
      cwd = null;
    }
    if (cwd === null) {
      continue;
    }
    /**
     Whether the working directory lies inside one of the roots.
     */
    const inside = normalizedRoots.some(function containsRoot(root: string,) {
      return (cwd === root) || cwd.startsWith(`${root}${sep}`,);
    },);
    if (!inside) {
      continue;
    }
    try {
      process.kill(
        pid,
        'SIGKILL',
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
        throw error;
      }
    }
  }
}

//endregion Leftover processes

//region Fresh copies

/**
 Compute a relative path, using `.` for the folder itself so a link can point at
 the directory that contains it.

 @param from - directory the relative path starts at

 @param to - destination path

 @returns relative path or `.`
 */
function relativePathOrDot({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): string {
  /**
   relative path between the two locations.
   */
  const path = relative(
    from,
    to,
  );
  return path === '' ? '.' : path;
}

/**
 Resolve one symbolic link copied from the source checkout as a link inside the
 fresh copy for targets within the source, and as an absolute link otherwise.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - link path in the source checkout

 @param destPath - link path in the fresh copy

 @returns nothing
 */
async function copySymlink({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  /**
   rawTarget value computed for this task.
   */
  const rawTarget = await readlink(sourcePath,);
  /**
   resolvedTarget value computed for this task.
   */
  const resolvedTarget = resolvePath(
    dirname(sourcePath,),
    rawTarget,
  );
  /**
   relativeTarget value computed for this task.
   */
  const relativeTarget = relative(
    sourceRoot,
    resolvedTarget,
  );
  /**
   insideSource value computed for this task.
   */
  const insideSource = (relativeTarget === '')
    || ((relativeTarget !== '..')
      && (!relativeTarget.startsWith(`..${sep}`,))
      && (!isAbsolute(relativeTarget,)));
  /**
   target value computed for this task.
   */
  let target = '';
  if (insideSource) {
    target = relativePathOrDot({
      from: dirname(destPath,),
      to: join(
        destRoot,
        relativeTarget,
      ),
    },);
  }
  else {
    try {
      target = await realpath(resolvedTarget,);
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
        throw error;
      }
      target = resolvedTarget;
    }
  }
  await symlink(
    target,
    destPath,
  );
}

/**
 Rewrite one pnpm command shim's relative target so it resolves from the fresh
 copy instead of the source checkout.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - shim path in the source checkout

 @param destPath - shim path in the fresh copy

 @returns rewritten shim text, or null when the file is not a command shim
 */
async function rewrittenCmdShimTextOf({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<string | null> {
  /**
   sourceText value computed for this task.
   */
  const sourceText = await readFile(
    sourcePath,
    'utf8',
  );
  /**
   markerIndex value computed for this task.
   */
  const markerIndex = sourceText.lastIndexOf(CMD_SHIM_TARGET_MARKER,);
  if (markerIndex === (-1)) {
    return null;
  }
  /**
   lineEnd value computed for this task.
   */
  const lineEnd = sourceText.indexOf(
    '\n',
    markerIndex,
  );
  /**
   rawTargetSlice value computed for this task.
   */
  const rawTargetSlice = sourceText.slice(
    markerIndex + CMD_SHIM_TARGET_MARKER.length,
    lineEnd === (-1) ? undefined : lineEnd,
  );
  /**
   rawTarget value computed for this task.
   */
  const rawTarget = rawTargetSlice.trim();
  if (rawTarget === '') {
    return null;
  }
  /**
   sourceDir value computed for this task.
   */
  const sourceDir = dirname(sourcePath,);
  /**
   sourceTarget value computed for this task.
   */
  const sourceTarget = isAbsolute(rawTarget,)
    ? rawTarget
    : resolvePath(
      sourceDir,
      rawTarget,
    );
  /**
   relativeSourceTarget value computed for this task.
   */
  const relativeSourceTarget = relative(
    sourceRoot,
    sourceTarget,
  );
  /**
   insideSource value computed for this task.
   */
  const insideSource = (relativeSourceTarget === '')
    || ((relativeSourceTarget !== '..')
      && (!relativeSourceTarget.startsWith(`..${sep}`,))
      && (!isAbsolute(relativeSourceTarget,)));
  /**
   destTarget value computed for this task.
   */
  const destTarget = insideSource
    ? join(
      destRoot,
      relativeSourceTarget,
    )
    : sourceTarget;
  /**
   oldRelative value computed for this task.
   */
  const oldRelative = relativePathOrDot({
    from: sourceDir,
    to: sourceTarget,
  },)
    .split(sep,)
    .join('/',);
  /**
   newRelative value computed for this task.
   */
  const newRelative = relativePathOrDot({
    from: dirname(destPath,),
    to: destTarget,
  },)
    .split(sep,)
    .join('/',);
  if (oldRelative === newRelative) {
    return sourceText;
  }
  return sourceText.replaceAll(
    `'${oldRelative}'`,
    `'${newRelative}'`,
  );
}

/**
 Copy one regular file, rewriting pnpm command shim targets for the new location.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - source file

 @param destPath - destination file

 @returns nothing
 */
async function copyRegularFile({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  /**
   shimText value computed for this task.
   */
  const shimText = basename(dirname(sourcePath,),) === '.bin'
    ? await rewrittenCmdShimTextOf({
      sourceRoot,
      destRoot,
      sourcePath,
      destPath,
    },)
    : null;
  await (shimText === null
    ? copyFile(
      sourcePath,
      destPath,
      fsConstants.COPYFILE_FICLONE,
    )
    : writeFile(
      destPath,
      shimText,
    ));
  /**
   metadata value computed for this task.
   */
  const metadata = await lstat(sourcePath,);
  await chmod(
    destPath,
    metadata.mode,
  );
}

/**
 Whether one entry inside a node_modules logger folder holds logger logs or debris.

 @param parentName - folder name holding the entry

 @param entry - directory entry

 @returns true for day folders, retention stamps, log files and probe files
 */
function isLoggerLogEntry({
  parentName,
  entry,
}: {
  readonly parentName: string;
  readonly entry: Dirent;
},): boolean {
  if (parentName !== LOGGER_DIRECTORY_NAME) {
    return false;
  }
  /**
   directory entry name.
   */
  const { name, } = entry;
  if (entry.isDirectory()) {
    return LOGGER_DAY_DIRECTORY_PATTERN.test(name,);
  }
  return (name === '.logger-retention-sweep')
    || name.endsWith('.log.jsonl',)
    || name.endsWith('.probe.tmp',);
}

/**
 Read one directory's entries, treating an unreadable logger folder as empty.

 @param sourcePath - directory being copied

 @returns directory entries
 */
async function copyDirectoryEntries(sourcePath: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      sourcePath,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    /**
     error code reported by the operating system.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code === 'EACCES')
      && (basename(sourcePath,) === LOGGER_DIRECTORY_NAME)) {
      return [];
    }
    throw error;
  }
}

/**
 Copy a directory tree preserving links as described by {@link copySymlink}.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - source directory

 @param destPath - destination directory

 @returns nothing
 */
async function copyDirectoryTree({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  await mkdir(
    destPath,
    { recursive: true, },
  );
  /**
   entries value computed for this task.
   */
  const entries = (await copyDirectoryEntries(sourcePath,))
    .toSorted(function byName(
      left,
      right,
    ) {
      return left.name
        .localeCompare(right.name,);
    },);
  /**
   name of the directory holding these entries.
   */
  const parentName = basename(sourcePath,);
  for (const entry of entries) {
    if (isLoggerLogEntry({
      parentName,
      entry,
    },)) {
      continue;
    }
    /**
     from value computed for this task.
     */
    const from = join(
      sourcePath,
      entry.name,
    );
    /**
     to value computed for this task.
     */
    const to = join(
      destPath,
      entry.name,
    );
    if (entry.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
    else if (entry.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
    else if (entry.isFile()) {
      await copyRegularFile({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
  }
}

/**
 List every package folder's node_modules directory plus the root one.

 @param sourceRoot - source checkout root

 @returns repository-relative node_modules directories that exist
 */
async function nodeModulesDirectories(sourceRoot: string,): Promise<string[]> {
  /**
   found value computed for this task.
   */
  const found: string[] = [];
  /**
   rootModules value computed for this task.
   */
  const rootModules = join(
    sourceRoot,
    'node_modules',
  );
  try {
    await lstat(rootModules,);
    found.push('node_modules',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }
  /**
   stack value computed for this task.
   */
  const stack: string[] = ['package',];
  while (stack.length > 0) {
    /**
     relativeDir value computed for this task.
     */
    const relativeDir = stack.pop();
    if (relativeDir === undefined) {
      continue;
    }
    /**
     entries value computed for this task.
     */
    let entries: Dirent[] = [];
    try {
      entries = await readdir(
        join(
          sourceRoot,
          relativeDir,
        ),
        { withFileTypes: true, },
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
        continue;
      }
      throw error;
    }
    for (const entry of entries) {
      if (!entry.isDirectory()) {
        continue;
      }
      /**
       childRelative value computed for this task.
       */
      const childRelative = join(
        relativeDir,
        entry.name,
      );
      if (entry.name === 'node_modules') {
        try {
          await lstat(join(
            sourceRoot,
            childRelative,
          ),);
          found.push(childRelative,);
        }
        catch (error) {
          if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
            throw error;
          }
        }
        continue;
      }
      if (UNSEARCHED_DIRECTORY_NAMES.has(entry.name,)) {
        continue;
      }
      stack.push(childRelative,);
    }
  }
  return found;
}

/**
 Copy every dependency link tree from the source checkout into a fresh copy.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @returns nothing
 */
async function copyNodeModules({
  sourceRoot,
  destRoot,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
},): Promise<void> {
  for (const relativePath of await nodeModulesDirectories(sourceRoot,)) {
    /**
     sourcePath value computed for this task.
     */
    const sourcePath = join(
      sourceRoot,
      relativePath,
    );
    /**
     destPath value computed for this task.
     */
    const destPath = join(
      destRoot,
      relativePath,
    );
    /**
     metadata value computed for this task.
     */
    const metadata = await lstat(sourcePath,);
    if (metadata.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
    else if (metadata.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
  }
}

/**
 Read a path's metadata, answering null when the path does not exist.

 @param path - filesystem path

 @returns metadata, or null when the path is absent
 */
async function lstatWhenPresent(path: string,): Promise<Stats | null> {
  try {
    return await lstat(path,);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return null;
    }
    throw error;
  }
}

/**
 List the build output folders the requested packages have in the source checkout.

 @param sourceRoot - source checkout root

 @param packagePaths - repository-relative package paths whose outputs are needed

 @returns repository-relative build output directories that exist
 */
async function buildOutputDirectories({
  sourceRoot,
  packagePaths,
}: {
  readonly sourceRoot: string;
  readonly packagePaths: readonly string[];
},): Promise<string[]> {
  /**
   found value computed for this task.
   */
  const found: string[] = [];
  for (const packagePath of [...packagePaths,].toSorted()) {
    for (const directoryName of BUILD_OUTPUT_DIRECTORY_NAMES) {
      /**
       relativePath value computed for this task.
       */
      const relativePath = join(
        packagePath,
        directoryName,
      );
      /**
       metadata value computed for this task.
       */
      const metadata = await lstatWhenPresent(join(
        sourceRoot,
        relativePath,
      ),);
      if (metadata === null) {
        continue;
      }
      if (metadata.isDirectory() || metadata.isSymbolicLink()) {
        found.push(relativePath,);
      }
    }
  }
  return found;
}

/**
 Copy the requested packages' build output folders (`dist` and Cargo's `target`)
 from the source checkout into a fresh copy, so both arms start from the built
 tree the project's rule asks for without copying unrelated packages' outputs.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param packagePaths - repository-relative package paths whose outputs are needed

 @returns nothing
 */
async function copyBuildOutputs({
  sourceRoot,
  destRoot,
  packagePaths,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly packagePaths: readonly string[];
},): Promise<void> {
  for (const relativePath of await buildOutputDirectories({
    sourceRoot,
    packagePaths,
  },)) {
    /**
     sourcePath value computed for this task.
     */
    const sourcePath = join(
      sourceRoot,
      relativePath,
    );
    /**
     destPath value computed for this task.
     */
    const destPath = join(
      destRoot,
      relativePath,
    );
    /**
     metadata value computed for this task.
     */
    const metadata = await lstat(sourcePath,);
    if (metadata.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
    else if (metadata.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
  }
}

/**
 Create a fresh copy of the source HEAD commit and prepare its generated files,
 dependency links and build outputs.

 @param sourceRoot - source checkout root

 @param destRoot - directory to create for the copy

 @returns nothing
 */
async function createFreshCopy({
  sourceRoot,
  destRoot,
  packagePaths = [],
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly packagePaths?: readonly string[];
},): Promise<void> {
  /**
   head value computed for this task.
   */
  const head = await gitCommand({
    args: [
      '-C',
      sourceRoot,
      'rev-parse',
      'HEAD',
    ],
    cwd: sourceRoot,
  },);
  if (head.exit !== 0) {
    throw new Error(`cannot read source HEAD for ${sourceRoot}: ${head.output
      .trim()}`,);
  }
  /**
   commit value computed for this task.
   */
  const commit = head.output
    .trim();
  /**
   cloned value computed for this task.
   */
  const cloned = await gitCommand({
    args: [
      'clone',
      '--shared',
      '--no-checkout',
      sourceRoot,
      destRoot,
    ],
    cwd: sourceRoot,
  },);
  if (cloned.exit !== 0) {
    throw new Error(`cannot create fresh copy at ${destRoot}: ${cloned.output
      .trim()}`,);
  }
  /**
   checkedOut value computed for this task.
   */
  const checkedOut = await gitCommand({
    args: [
      '-C',
      destRoot,
      'checkout',
      '--detach',
      commit,
    ],
    cwd: destRoot,
  },);
  if (checkedOut.exit !== 0) {
    throw new Error(`cannot check out ${commit} at ${destRoot}: ${checkedOut.output
      .trim()}`,);
  }
  await copyNodeModules({
    sourceRoot,
    destRoot,
  },);
  await copyBuildOutputs({
    sourceRoot,
    destRoot,
    packagePaths,
  },);
  writeBuilds({ rootDir: destRoot, },);
}

/**
 Make every directory in one tree writable so removal can unlink its entries.

 @param path - file, link or directory path

 @returns nothing
 */
async function makeTreeWritable({ path, }: {
  readonly path: string;
},): Promise<void> {
  /**
   metadata for the path, when it still exists.
   */
  let metadata: Stats | undefined = undefined;
  try {
    metadata = await lstat(path,);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return;
    }
    throw error;
  }
  if (metadata === undefined) {
    return;
  }
  if (!metadata.isDirectory()) {
    return;
  }
  try {
    await chmod(
      path,
      0o700,
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return;
    }
    throw error;
  }
  /**
   children of the directory.
   */
  let entries: Dirent[] = [];
  try {
    entries = await readdir(
      path,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return;
    }
    throw error;
  }
  for (const entry of entries) {
    await makeTreeWritable({ path: join(
      path,
      entry.name,
    ), },);
  }
}

/**
 Remove one file, link or directory tree, widening permissions only after a
 refused removal such as Pants' read-only sandbox input folders.

 @param path - path to remove

 @returns nothing
 */
async function forceRemoveTree({ path, }: {
  readonly path: string;
},): Promise<void> {
  try {
    await rm(
      path,
      {
        recursive: true,
        force: true,
      },
    );
    return;
  }
  catch (error) {
    /**
     error code reported by the operating system.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code !== 'EACCES') && (code !== 'EPERM')) {
      throw error;
    }
  }
  await makeTreeWritable({ path, },);
  await rm(
    path,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Remove a fresh copy created for one arm.

 @param destRoot - fresh copy root

 @returns nothing
 */
async function removeFreshCopy({ destRoot, }: {
  readonly destRoot: string;
},): Promise<void> {
  await killProcessesUnderRoots({
    roots: [destRoot],
  },);
  await forceRemoveTree({ path: destRoot, },);
}

/**
 Create a fresh copy for one arm and dispose of it when the scope ends.

 @param sourceRoot - source checkout root

 @param destRoot - directory to create for the copy

 @param packagePaths - repository-relative package paths whose build outputs are needed

 @returns the copy root and an async disposer removing the worktree
 */
async function useFreshCopy({
  sourceRoot,
  destRoot,
  packagePaths = [],
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly packagePaths?: readonly string[];
},): Promise<{
  readonly root: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await createFreshCopy({
    sourceRoot,
    destRoot,
    packagePaths,
  },);
  return {
    root: destRoot,
    async [Symbol.asyncDispose](): Promise<void> {
      await removeFreshCopy({ destRoot, },);
    },
  };
}

/**
 Create a temporary directory under the scratch parent and remove it when the scope ends.

 @param parent - directory holding the temporary directory

 @returns temporary path and an async disposer removing it
 */
async function useWorkDir({ parent, }: {
  readonly parent: string;
},): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    parent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   path value computed for this task.
   */
  const path = await mkdtemp(join(
    parent,
    'pants-compare-',
  ),);
  await chmod(
    path,
    0o700,
  );
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await forceRemoveTree({ path, },);
    },
  };
}

//endregion Fresh copies

//region Snapshots

/**
 Hash one regular file with SHA-256.

 @param path - file to hash

 @returns hex digest
 */
async function hashFile(path: string,): Promise<string> {
  /**
   hash value computed for this task.
   */
  const hash = createHash('sha256',);
  for await (const chunk of createReadStream(path,)) {
    hash.update(chunk as Buffer,);
  }
  return hash.digest('hex',);
}

/**
 Walk one copy and record its files and symbolic links, skipping ignored tool
 metadata directories.

 @param root - fresh copy root

 @returns snapshot entries keyed by repository-relative POSIX path
 */
async function snapshotTree(root: string,): Promise<Map<string, SnapshotEntry>> {
  /**
   entriesOut value computed for this task.
   */
  const entriesOut = new Map<string, SnapshotEntry>();
  /**
   Visit one directory in the snapshot walk.

   @param relativeDir - directory path relative to the copy root

   @returns nothing
   */
  async function visit(relativeDir: string,): Promise<void> {
    /**
     absoluteDir value computed for this task.
     */
    const absoluteDir = relativeDir === '' ? root : join(
      root,
      relativeDir,
    );
    /**
     entries value computed for this task.
     */
    const entries = await readdir(
      absoluteDir,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       relativePath value computed for this task.
       */
      const relativePath = relativeDir === ''
        ? entry.name
        : `${relativeDir}/${entry.name}`;
      if (IGNORED_DIRECTORIES.has(entry.name,)
        || (relativePath === 'dist/codegen')
        || relativePath.startsWith(PANTS_EXPORT_PREFIX,)) {
        continue;
      }
      /**
       absolutePath value computed for this task.
       */
      const absolutePath = join(
        root,
        relativePath,
      );
      /**
       metadata value computed for this task.
       */
      const metadata = await lstat(absolutePath,);
      if (metadata.isSymbolicLink()) {
        entriesOut.set(
          relativePath,
          {
            kind: 'symlink',
            target: await readlink(absolutePath,),
          },
        );
      }
      else if (metadata.isDirectory()) {
        await visit(relativePath,);
      }
      else if (metadata.isFile()) {
        entriesOut.set(
          relativePath,
          {
            kind: 'file',
            hash: await hashFile(absolutePath,),
            size: metadata.size,
          },
        );
      }
    }
  }
  await visit('',);
  return entriesOut;
}

/**
 Compare one path's snapshot entry against the baseline.

 @param entry - current entry, when the path exists

 @param baseline - baseline entry, when the path existed before the task

 @returns change state
 */
function changeState({
  entry,
  baseline,
}: {
  readonly entry: SnapshotEntry | undefined;
  readonly baseline: SnapshotEntry | undefined;
},): FileChangeState {
  if (entry === undefined) {
    return baseline === undefined ? 'unchanged' : 'removed';
  }
  if (baseline === undefined) {
    return 'added';
  }
  if (entry.kind !== baseline.kind) {
    return 'changed';
  }
  if ((entry.kind === 'file') && (baseline.kind === 'file')) {
    return entry.hash === baseline.hash ? 'unchanged' : 'changed';
  }
  if ((entry.kind === 'symlink') && (baseline.kind === 'symlink')) {
    return entry.target === baseline.target ? 'unchanged' : 'changed';
  }
  return 'changed';
}

/**
 Whether two snapshot entries have identical content and kind.

 @param left - one entry

 @param right - the other entry

 @returns true when the entries match
 */
function sameEntry({
  left,
  right,
}: {
  readonly left: SnapshotEntry | undefined;
  readonly right: SnapshotEntry | undefined;
},): boolean {
  if ((left === undefined) || (right === undefined)) {
    return left === right;
  }
  if (left.kind !== right.kind) {
    return false;
  }
  if ((left.kind === 'file') && (right.kind === 'file')) {
    return left.hash === right.hash;
  }
  if ((left.kind === 'symlink') && (right.kind === 'symlink')) {
    return left.target === right.target;
  }
  return false;
}

/**
 Classify a pair of added files whose paths differ only by timestamp tokens.

 @param taskRunRoot - task-run copy root

 @param pantsRoot - Pants copy root

 @param taskRunEntry - task-run file entry

 @param pantsEntry - Pants file entry

 @param taskRunPath - task-run repository-relative path

 @param pantsPath - Pants repository-relative path

 @param masks - package mask configuration

 @returns classification when the contents agree apart from paths, timestamps and masked fields, otherwise undefined
 */
async function classifyTimestampedPathPair({
  taskRunRoot,
  pantsRoot,
  taskRunEntry,
  pantsEntry,
  taskRunPath,
  pantsPath,
  masks,
}: {
  readonly taskRunRoot: string;
  readonly pantsRoot: string;
  readonly taskRunEntry: SnapshotEntry;
  readonly pantsEntry: SnapshotEntry;
  readonly taskRunPath: string;
  readonly pantsPath: string;
  readonly masks?: CompareMaskConfig;
},): Promise<FileDifferenceClassification | undefined> {
  if ((taskRunEntry.kind !== 'file') || (pantsEntry.kind !== 'file')
    || (taskRunEntry.size > MAX_CLASSIFIABLE_FILE_BYTES)
    || (pantsEntry.size > MAX_CLASSIFIABLE_FILE_BYTES)) {
    return undefined;
  }
  /**
   task-run file bytes.
   */
  const leftBytes = await readFile(join(
    taskRunRoot,
    taskRunPath,
  ),);
  /**
   Pants file bytes.
   */
  const rightBytes = await readFile(join(
    pantsRoot,
    pantsPath,
  ),);
  if (leftBytes.includes(0,) || rightBytes.includes(0,)) {
    return undefined;
  }
  /**
   task-run file text.
   */
  const leftText = leftBytes.toString('utf8',);
  /**
   Pants file text.
   */
  const rightText = rightBytes.toString('utf8',);
  /**
   Content classification with each copy root replaced.
   */
  const contentClassification = classifyTextDifference({
    leftText,
    rightText,
    leftRoot: taskRunRoot,
    rightRoot: pantsRoot,
    path: normalizeTimestamps(taskRunPath,),
    ...(masks === undefined ? {} : { masks, }),
  },);
  if (contentClassification === 'real') {
    return undefined;
  }
  if (leftText === rightText) {
    return 'timestamp-only';
  }
  if (contentClassification === 'absolute-path-only') {
    return 'absolute-path-and-timestamp-only';
  }
  return contentClassification;
}

/**
 Compare two snapshots and classify each differing file.

 @param taskRunRoot - task-run copy root

 @param pantsRoot - Pants copy root

 @param baseline - snapshot before the task ran

 @param taskRunSnapshot - snapshot after the task-run arm

 @param pantsSnapshot - snapshot after the Pants arm

 @param masks - package mask configuration

 @returns differing files in sorted path order
 */
async function compareSnapshots({
  taskRunRoot,
  pantsRoot,
  baseline,
  taskRunSnapshot,
  pantsSnapshot,
  masks,
}: {
  readonly taskRunRoot: string;
  readonly pantsRoot: string;
  readonly baseline: ReadonlyMap<string, SnapshotEntry>;
  readonly taskRunSnapshot: ReadonlyMap<string, SnapshotEntry>;
  readonly pantsSnapshot: ReadonlyMap<string, SnapshotEntry>;
  readonly masks?: CompareMaskConfig;
},): Promise<CompareFileDifference[]> {
  /**
   paths value computed for this task.
   */
  const paths = [...new Set([
    ...taskRunSnapshot.keys(),
    ...pantsSnapshot.keys(),
  ],),].toSorted();
  /**
   differences value computed for this task.
   */
  const differences: CompareFileDifference[] = [];
  /**
   Paths already paired with a timestamped counterpart in the other copy.
   */
  const handledPaths = new Set<string>();
  /**
   Added Pants paths keyed by timestamp-normalized path.
   */
  const pantsAddedByNormalized = new Map<string, string>();
  for (const [pantsPath, entry,] of pantsSnapshot) {
    if (baseline.has(pantsPath,) || taskRunSnapshot.has(pantsPath,)) {
      continue;
    }
    /**
     Timestamp-normalized Pants path.
     */
    const normalized = normalizeTimestamps(pantsPath,);
    if ((entry.kind === 'file') && (!pantsAddedByNormalized.has(normalized,))) {
      pantsAddedByNormalized.set(
        normalized,
        pantsPath,
      );
    }
  }
  for (const [taskRunPath, entry,] of taskRunSnapshot) {
    if (baseline.has(taskRunPath,) || pantsSnapshot.has(taskRunPath,)) {
      continue;
    }
    /**
     Timestamp-normalized task-run path.
     */
    const normalized = normalizeTimestamps(taskRunPath,);
    /**
     Matching added Pants path, when present.
     */
    const pantsPath = pantsAddedByNormalized.get(normalized,);
    if ((pantsPath === undefined) || (pantsPath === taskRunPath)) {
      continue;
    }
    /**
     Pants snapshot entry for the paired path.
     */
    const pantsEntry = pantsSnapshot.get(pantsPath,);
    if (pantsEntry === undefined) {
      continue;
    }
    /**
     Classification of the paired files.
     */
    const pairClassification = await classifyTimestampedPathPair({
      taskRunRoot,
      pantsRoot,
      taskRunEntry: entry,
      pantsEntry,
      taskRunPath,
      pantsPath,
      ...(masks === undefined ? {} : { masks, }),
    },);
    if (pairClassification === undefined) {
      continue;
    }
    /**
     final classification of the paired files.
     */
    const classification = (masks !== undefined)
      && matchesAnyGlob({
        path: normalized,
        globs: masks.maskPaths,
      },)
      ? 'masked'
      : pairClassification;
    handledPaths.add(taskRunPath,);
    handledPaths.add(pantsPath,);
    pantsAddedByNormalized.delete(normalized,);
    differences.push({
      path: normalized,
      taskRun: 'added',
      pants: 'added',
      classification,
    },);
  }
  for (const path of paths) {
    if (handledPaths.has(path,)) {
      continue;
    }
    /**
     left value computed for this task.
     */
    const left = taskRunSnapshot.get(path,);
    /**
     right value computed for this task.
     */
    const right = pantsSnapshot.get(path,);
    if (sameEntry({
      left,
      right,
    },)) {
      continue;
    }
    /**
     classification value computed for this task.
     */
    let classification: FileDifferenceClassification = 'real';
    if ((left !== undefined) && (right !== undefined)
      && (left.kind === 'file')
      && (right.kind === 'file')
      && (left.size <= MAX_CLASSIFIABLE_FILE_BYTES)
      && (right.size <= MAX_CLASSIFIABLE_FILE_BYTES)) {
      /**
       leftBytes value computed for this task.
       */
      const leftBytes = await readFile(join(
        taskRunRoot,
        path,
      ),);
      /**
       rightBytes value computed for this task.
       */
      const rightBytes = await readFile(join(
        pantsRoot,
        path,
      ),);
      if ((!leftBytes.includes(0,)) && (!rightBytes.includes(0,))) {
        classification = classifyTextDifference({
          leftText: leftBytes.toString('utf8',),
          rightText: rightBytes.toString('utf8',),
          leftRoot: taskRunRoot,
          rightRoot: pantsRoot,
          path,
          ...(masks === undefined ? {} : { masks, }),
        },);
      }
    }
    else if ((left !== undefined) && (right !== undefined)
      && (left.kind === 'symlink')
      && (right.kind === 'symlink')) {
      /**
       leftTarget value computed for this task.
       */
      const leftTarget = replaceRoot({
        text: left.target,
        root: taskRunRoot,
      },);
      /**
       rightTarget value computed for this task.
       */
      const rightTarget = replaceRoot({
        text: right.target,
        root: pantsRoot,
      },);
      if (leftTarget === rightTarget) {
        classification = 'absolute-path-only';
      }
    }
    if ((masks !== undefined)
      && matchesAnyGlob({
        path,
        globs: masks.maskPaths,
      },)) {
      classification = 'masked';
    }
    differences.push({
      path,
      taskRun: changeState({
        entry: left,
        baseline: baseline.get(path,),
      },),
      pants: changeState({
        entry: right,
        baseline: baseline.get(path,),
      },),
      classification,
    },);
  }
  differences.sort(function byPath(
    left,
    right,
  ) {
    if (left.path < right.path) {
      return -1;
    }
    if (left.path > right.path) {
      return 1;
    }
    return 0;
  },);
  return differences;
}

//endregion Snapshots

//region Task selection

/**
 Whether one task name passes the requested filters.

 @param taskName - mise task name

 @param only - exact names or prefix patterns ending in `*`

 @returns true when no filter is given or one matches
 */
function matchesOnly({
  taskName,
  only,
}: {
  readonly taskName: string;
  readonly only: readonly string[];
},): boolean {
  if (only.length === 0) {
    return true;
  }
  return only.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('*',)) {
      return taskName.startsWith(pattern.slice(
        0,
        -1,
      ),);
    }
    return taskName === pattern;
  },);
}

/**
 One task selected for comparison.
 */
type SelectedTask = {
  readonly taskName: string;
  readonly spec: string;
  readonly taskRunSpec: string;
  readonly address: string;
  readonly plan: TaskPlan;
};

/**
 Packages whose build outputs one comparison needs.

 @param packagePath - compared package path, or null for root tasks

 @param generation - generated repository holding package metadata

 @param selectedTasks - tasks selected for the comparison

 @returns sorted repository-relative package paths
 */
function buildOutputPackagePathsFor({
  packagePath,
  generation,
  selectedTasks,
}: {
  readonly packagePath: string | null;
  readonly generation: Generation;
  readonly selectedTasks: readonly SelectedTask[];
},): string[] {
  /**
   packages value computed for this task.
   */
  const packages = new Set<string>();
  if ((packagePath !== null) && (packagePath !== '')) {
    packages.add(packagePath,);
  }
  /**
   knownPackages value computed for this task.
   */
  const knownPackages = new Set(
    generation.packageInfo
      .keys(),
  );
  for (const selected of selectedTasks) {
    /**
     planText value computed for this task.
     */
    const planText = JSON.stringify(selected.plan,);
    for (const match of planText.matchAll(PACKAGE_PATH_REFERENCE_PATTERN,)) {
      /**
       candidate value computed for this task.
       */
      const [candidate,] = match;
      if ((candidate !== undefined) && knownPackages.has(candidate,)) {
        packages.add(candidate,);
      }
    }
  }
  /**
   pending value computed for this task.
   */
  const pending = [...packages,];
  while (pending.length > 0) {
    /**
     current value computed for this task.
     */
    const current = pending.pop();
    if (current === undefined) {
      continue;
    }
    /**
     package metadata for the current package.
     */
    const info = generation.packageInfo
      .get(current,);
    for (const dependency of info?.workspaceDeps ?? []) {
      if (packages.has(dependency,)) {
        continue;
      }
      packages.add(dependency,);
      pending.push(dependency,);
    }
  }
  return [...packages,].toSorted();
}

/**
 Select the tasks the generator emits for one scope.

 @param rootDir - repository root

 @param packagePath - package path, or null for root tasks

 @param only - task-name filters

 @returns selected tasks in generator order
 */
export function selectCompareTasks({
  rootDir,
  packagePath,
  only = [],
  generation,
}: {
  readonly rootDir: string;
  readonly packagePath: string | null;
  readonly only?: readonly string[];
  readonly generation?: Generation;
},): SelectedTask[] {
  /**
   generated repository value computed for this task.
   */
  const repository = generation ?? generateRepository(rootDir,);
  /**
   plans value computed for this task.
   */
  const plans = packagePath === null
    ? repository.rootPlans
    : new Map(
      [...repository.packagePlans
        .entries(),]
        .filter(function inPackage(entry: readonly [
          string,
          TaskPlan,
        ],) {
          return entry[0]
            .startsWith(`${packagePath}\0`,);
        },)
        .map(function withoutPackage(entry: readonly [
          string,
          TaskPlan,
        ],) {
          return [
            entry[0]
              .slice(packagePath.length + 1,),
            entry[1],
          ] as const;
        },),
    );
  /**
   selected value computed for this task.
   */
  const selected: SelectedTask[] = [];
  for (const [taskName, plan] of plans) {
    if (!matchesOnly({
      taskName,
      only,
    },)) {
      continue;
    }
    selected.push({
      taskName,
      spec: packagePath === null ? `//:${taskName}` : `//${packagePath}:${taskName}`,
      taskRunSpec: packagePath === null ? taskName : `//${packagePath}:${taskName}`,
      address: packagePath === null
        ? `//:${targetName(taskName,)}`
        : `//${packagePath}:${targetName(taskName,)}`,
      plan,
    },);
  }
  return selected;
}

//endregion Task selection

//region Environment and arms

/**
 Repository Mise environment values, PATH entries and variable names for one checkout.
 */
type MiseEnvironment = {
  readonly values: Readonly<Record<string, string>>;
  readonly pathEntries: readonly string[];
  readonly names: ReadonlySet<string>;
};

/**
 Read and decode one TOML file, returning null when it is absent.

 @param path - file path

 @returns decoded table, or null
 */
async function readOptionalTomlTable(path: string,): Promise<TomlTable | null> {
  /**
   Text the file holds.
   */
  let text = '';
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return null;
    }
    throw error;
  }
  return getStaticTOMLValue(parseTOML(text,),) as TomlTable;
}

/**
 Canonical home folder a Mise template's `canonicalize` filter names.

 @returns canonical home folder path
 */
async function canonicalHomeDirectory(): Promise<string> {
  /**
   Environment that spells the home folder.
   */
  const { HOME, } = process.env;
  /**
   Home folder as the environment spells it.
   */
  const home = HOME ?? homedir();
  try {
    return await realpath(home,);
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    return home;
  }
}

/**
 Expand the Mise template forms the root environment uses.

 @param text - template text

 @param configRoot - absolute config root

 @param home - home folder spelling

 @param canonicalHome - canonical home folder

 @returns expanded text
 */
function expandMiseEnvironmentTemplate({
  text,
  configRoot,
  home,
  canonicalHome,
}: {
  readonly text: string;
  readonly configRoot: string;
  readonly home: string;
  readonly canonicalHome: string;
},): string {
  /**
   Template with the config root expanded.
   */
  const expandedRoot = text.replaceAll(
    '{{config_root}}',
    configRoot,
  );
  /**
   Template with the canonical home expanded.
   */
  const expandedCanonical = expandedRoot.replaceAll(
    /\{\{\s*env\.HOME\s*\|\s*canonicalize\s*\}\}/gu,
    canonicalHome,
  );
  return expandedCanonical.replaceAll(
    /\{\{\s*env\.HOME\s*\}\}/gu,
    home,
  );
}

/**
 Read the environment a checkout's Mise configuration defines for one task.

 @param rootDir - checkout root

 @param packagePath - package path, or null for the root config

 @param taskName - selected task name, when its own env table is part of the definition

 @returns values, PATH entries and variable names
 */
async function miseEnvironmentOf({
  rootDir,
  packagePath,
  taskName,
}: {
  readonly rootDir: string;
  readonly packagePath: string | null;
  readonly taskName?: string;
},): Promise<MiseEnvironment> {
  /**
   Values declared by Mise configuration.
   */
  const values: Record<string, string> = {};
  /**
   PATH entries declared by Mise configuration.
   */
  const pathEntries: string[] = [];
  /**
   Variable names declared by Mise configuration.
   */
  const names = new Set<string>();
  /**
   Environment that spells the home folder.
   */
  const { HOME, } = process.env;
  /**
   Home folder spelled by the environment.
   */
  const home = HOME ?? homedir();
  /**
   Canonical home folder.
   */
  const canonicalHome = await canonicalHomeDirectory();

  /**
   Read one TOML file's env table into the accumulator.

   @param path - file path

   @param configRoot - absolute config root the file's templates name

   @param includeTaskEnv - whether the selected task's own env table counts

   @returns nothing
   */
  async function addConfigFile({
    path,
    configRoot,
    includeTaskEnv,
  }: {
    readonly path: string;
    readonly configRoot: string;
    readonly includeTaskEnv: boolean;
  },): Promise<void> {
    /**
     Decoded table, when the file exists.
     */
    const table = await readOptionalTomlTable(path,);
    if (table === null) {
      return;
    }
    /**
     Raw env table.
     */
    const env = ((typeof table.env) === 'object') && (table.env !== null)
      ? table.env as TomlTable
      : {};
    for (const [key, value] of Object.entries(env,)) {
      if (key === '_') {
        if (((typeof value) === 'object') && (value !== null)) {
          /**
           Mise special entries under `_`.
           */
          const special = value as TomlTable;
          if (Array.isArray(special.path,)) {
            for (const entry of special.path) {
              if ((typeof entry) === 'string') {
                pathEntries.push(entry,);
              }
            }
            names.add('PATH',);
          }
        }
        continue;
      }
      if (key.startsWith('_',)) {
        continue;
      }
      if (((typeof value) === 'string')
        || ((typeof value) === 'number')
        || ((typeof value) === 'boolean')) {
        values[key] = expandMiseEnvironmentTemplate({
          text: String(value,),
          configRoot,
          home,
          canonicalHome,
        },);
        names.add(key,);
      }
    }
    if (includeTaskEnv
      && (taskName !== undefined)
      && ((typeof table.tasks) === 'object')
      && (table.tasks !== null)) {
      /**
       Task tables declared by the file.
       */
      const tasks = table.tasks as TomlTable;
      if (Object.hasOwn(
        tasks,
        taskName,
      )) {
        /**
         Selected task's own table.
         */
        const taskTable = tasks[taskName];
        if (((typeof taskTable) === 'object') && (taskTable !== null)) {
          /**
           Selected task's own env table.
           */
          const taskEnv = (taskTable as TomlTable).env;
          if (((typeof taskEnv) === 'object') && (taskEnv !== null)) {
            for (const key of Object.keys(taskEnv as TomlTable,)) {
              names.add(key,);
            }
          }
        }
      }
    }
  }

  /**
   Entries of the conf.d directory, when it exists.
   */
  let confEntries: Dirent[] = [];
  try {
    confEntries = await readdir(
      join(
        rootDir,
        MISE_CONF_DIRECTORY,
      ),
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }
  for (const configEntry of confEntries
    .filter(function isToml(candidate: Dirent,): boolean {
      if (!candidate.isFile()) {
        return false;
      }
      /**
       Candidate entry name.
       */
      const { name, } = candidate;
      return name.endsWith('.toml',);
    },)
    .toSorted(function byName(
      left: Dirent,
      right: Dirent,
    ): number {
      /**
       Left entry name.
       */
      const leftName = left.name;
      /**
       Right entry name.
       */
      const rightName = right.name;
      return leftName.localeCompare(rightName,);
    },)) {
    await addConfigFile({
      path: join(
        rootDir,
        MISE_CONF_DIRECTORY,
        configEntry.name,
      ),
      configRoot: rootDir,
      includeTaskEnv: false,
    },);
  }
  await addConfigFile({
    path: join(
      rootDir,
      'mise.toml',
    ),
    configRoot: rootDir,
    includeTaskEnv: (packagePath === null) || (packagePath === ''),
  },);
  if ((packagePath !== null) && (packagePath !== '')) {
    await addConfigFile({
      path: join(
        rootDir,
        packagePath,
        'mise.toml',
      ),
      configRoot: join(
        rootDir,
        packagePath,
      ),
      includeTaskEnv: true,
    },);
  }
  return {
    values,
    pathEntries,
    names,
  };
}

/**
 Names a Pants target's `extra_env_vars` declares.

 @param plan - selected task plan

 @returns declared environment variable names
 */
function pantsDefinedEnvironmentNames(plan: TaskPlan,): Set<string> {
  /**
   Declared environment names, including nested planned steps.
   */
  const names = new Set([
    ...PANTS_BASE_ENV_NAMES,
    ...Object.keys(plan.extraEnv,),
    ...(plan.extraEnvNames ?? []),
  ],);
  for (const step of plan.steps ?? []) {
    if (step.plan !== undefined) {
      for (const name of pantsDefinedEnvironmentNames(step.plan,)) {
        names.add(name,);
      }
    }
  }
  return names;
}

/**
 Build the process environment for one fresh copy, adding the copy's node_modules
 bins, the Mise configuration's PATH entries and environment values, and the
 source checkout's chromapm exposure links before inherited PATH.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @returns environment for the arm
 */
async function environmentFor({
  sourceRoot,
  copyRoot,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
},): Promise<NodeJS.ProcessEnv> {
  /**
   pathKey value computed for this task.
   */
  const pathKey = Object.keys(process.env,)
    .find(function pathKey(key: string,): boolean {
      return key.toLowerCase() === 'path';
    },)
    ?? 'PATH';
  /**
   inheritedPath value computed for this task.
   */
  const inheritedPath = process.env[pathKey] ?? '';
  /**
   Mise configuration for the fresh copy.
   */
  const mise = await miseEnvironmentOf({
    rootDir: copyRoot,
    packagePath: null,
  },);
  /**
   directories value computed for this task.
   */
  const directories: string[] = [];
  for (const entry of mise.pathEntries) {
    /**
     Absolute or copy-relative PATH entry.
     */
    const directory = isAbsolute(entry,)
      ? entry
      : join(
        copyRoot,
        entry,
      );
    if (!directories.includes(directory,)) {
      directories.push(directory,);
    }
  }
  for (const directory of [
    join(
      copyRoot,
      'node_modules',
      '.bin',
    ),
    join(
      sourceRoot,
      '.cache',
      'chromapm-bin',
    ),
  ]) {
    if (!directories.includes(directory,)) {
      directories.push(directory,);
    }
  }
  for (const relativeModules of await nodeModulesDirectories(copyRoot,)) {
    /**
     bin value computed for this task.
     */
    const bin = join(
      copyRoot,
      relativeModules,
      '.bin',
    );
    if (!directories.includes(bin,)) {
      directories.push(bin,);
    }
  }
  directories.push(inheritedPath,);
  /**
   trusted value computed for this task.
   */
  const trusted = process.env
    .MISE_TRUSTED_CONFIG_PATHS;
  return {
    ...process.env,
    ...mise.values,
    [pathKey]: directories.join(sep === '\\' ? ';' : ':',),
    MISE_TRUSTED_CONFIG_PATHS: (trusted === undefined) || (trusted === '')
      ? copyRoot
      : `${copyRoot}:${trusted}`,
  };
}

/**
 Run one task through the task-run arm in its fresh copy.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @param selected - task being compared

 @param options - comparison options

 @param logPath - log file for this arm

 @param timeoutSeconds - deadline in seconds

 @param probeCapturePath - capture file or variable marker for probe mode

 @returns command run result
 */
async function runTaskRunArm({
  sourceRoot,
  copyRoot,
  selected,
  options,
  logPath,
  timeoutSeconds,
  probeCapturePath,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
  readonly selected: SelectedTask;
  readonly options: CompareOptions;
  readonly logPath: string;
  readonly timeoutSeconds: number;
  readonly probeCapturePath?: string;
},): Promise<CommandRun> {
  /**
   base environment for this arm.
   */
  const baseEnv = await environmentFor({
    sourceRoot,
    copyRoot,
  },);
  /**
   env value computed for this task.
   */
  const env = probeCapturePath === undefined
    ? baseEnv
    : {
      ...baseEnv,
      [PROBE_CAPTURE_ENV]: probeCapturePath,
    };
  /**
   command value computed for this task.
   */
  const command = options.taskRunCommand ?? process.execPath;
  /**
   args value computed for this task.
   */
  const args = options.taskRunCommand === undefined
    ? [
      join(
        copyRoot,
        'package',
        'monorepo-task',
        'cli',
        'src',
        'run.ts',
      ),
      selected.taskRunSpec,
    ]
    : [selected.taskRunSpec,];
  return runCommand({
    command,
    args,
    cwd: copyRoot,
    env,
    logPath,
    timeoutSeconds,
  },);
}

/**
 Read a failed Pants process's own exit status from its log.

 Pants returns exit status 1 whenever an adhoc tool fails and prints the tool's
 own exit status in its `ProcessExecutionFailure` line, so comparing task
 statuses uses that status when the log names one.

 @param exit - Pants command exit status

 @param logPath - log file of the Pants arm

 @returns the failed tool's exit status, or the Pants status when none is named
 */
async function pantsTaskExitStatus({
  exit,
  logPath,
}: {
  readonly exit: number | null;
  readonly logPath: string;
},): Promise<number | null> {
  if (exit !== PANTS_ENGINE_FAILURE_EXIT) {
    return exit;
  }
  /**
   Log text written by the Pants command.
   */
  const text = await readFile(
    logPath,
    'utf8',
  );
  /**
   Matches of Pants' process-failure line, with the tool's own status.
   */
  const matches = [...text.matchAll(
    /^ProcessExecutionFailure: Process '.*' failed with exit code (?<exitCode>-?\d+)\.\r?$/gmu,
  ),];
  /**
   Last failure line, when there is one.
   */
  const lastMatch = matches.at(
    -1,
  );
  if (lastMatch === undefined) {
    return exit;
  }
  /**
   Named groups captured on that failure line.
   */
  const { groups } = lastMatch;
  if (groups === undefined) {
    return exit;
  }
  /**
   Tool exit status captured by the last failure line.
   */
  const { exitCode: captured } = groups;
  if (captured === undefined) {
    return exit;
  }
  /**
   Parsed tool exit status.
   */
  const parsed = Number(captured,);
  return Number.isInteger(parsed,) ? parsed : exit;
}

/**
 Run one task through the Pants arm in its fresh copy.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @param selected - task being compared

 @param options - comparison options

 @param logPath - log file for this arm

 @param timeoutSeconds - deadline in seconds

 @param sandboxRoot - directory Pants puts this arm's sandboxes under

 @param probeCapturePath - capture file or variable marker for probe mode

 @returns command run result
 */
async function runPantsArm({
  sourceRoot,
  copyRoot,
  selected,
  options,
  logPath,
  timeoutSeconds,
  sandboxRoot,
  probeCapturePath,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
  readonly selected: SelectedTask;
  readonly options: CompareOptions;
  readonly logPath: string;
  readonly timeoutSeconds: number;
  readonly sandboxRoot: string;
  readonly probeCapturePath?: string;
},): Promise<CommandRun> {
  /**
   base environment for this arm.
   */
  const baseEnv = await environmentFor({
    sourceRoot,
    copyRoot,
  },);
  /**
   env value computed for this task.
   */
  const env = probeCapturePath === undefined
    ? baseEnv
    : {
      ...baseEnv,
      [PROBE_CAPTURE_ENV]: probeCapturePath,
    };
  /**
   storeDir value computed for this task.
   */
  const storeDir = join(
    dirname(copyRoot,),
    `${selected.address
      .replaceAll(
        /[^A-Za-z0-9_.-]/gu,
        '_',
      )}-pants-store`,
  );
  /**
   command value computed for this task.
   */
  const command = options.pantsCommand ?? 'pants';
  /**
   args value computed for this task.
   */
  const args = [
    '--no-pantsd',
    `--local-store-dir=${storeDir}`,
    `--local-execution-root-dir=${sandboxRoot}`,
    'export-codegen',
    selected.address,
  ];
  /**
   Raw runner result of the Pants command.
   */
  const run = await runCommand({
    command,
    args,
    cwd: copyRoot,
    env,
    logPath,
    timeoutSeconds,
  },);
  return {
    ...run,
    exit: await pantsTaskExitStatus({
      exit: run.exit,
      logPath,
    },),
  };
}

//endregion Environment and arms

//region Probe mode

/**
 Quote one path for a POSIX shell command.

 @param text - path or word

 @returns single-quoted shell word
 */
function shellQuote(text: string,): string {
  /**
   escaped single quote in POSIX shell single-quoted text.
   */
  const escapedQuote = `'\\''`;
  return `'${text.replaceAll(
    '\'',
    escapedQuote,
  )}'`;
}

/**
 Source of the probe handler that records one command invocation as JSON.

 @returns Node module text
 */
function probeHandlerSource(): string {
  return `import { appendFileSync } from 'node:fs'

const capturePath = process.argv[2] ?? ''
const command = process.argv[3] ?? ''
const args = process.argv.slice(4)
if ((args.length === 1) && ((args[0] === '--version') || (args[0] === '-Version') || (args[0] === '-version'))) {
  process.exit(0)
}
const originalPathName = ${JSON.stringify(PROBE_ORIGINAL_PATH_ENV)}
const env = {}
for (const key of Object.keys(process.env).toSorted()) {
  const value = process.env[key]
  if (value !== undefined) {
    env[key] = value
  }
}
const originalPath = env[originalPathName]
if (originalPath !== undefined) {
  env.PATH = originalPath
  delete env[originalPathName]
}
appendFileSync(capturePath, JSON.stringify({ command, args, cwd: process.cwd(), env }) + '\\n')
`;
}

/**
 Find one host program on PATH, or in the standard system bins.

 @param name - executable name

 @returns absolute path of the program, or undefined when no directory holds it
 */
async function findProbeHostProgram({ name, }: {
  readonly name: string;
},): Promise<string | undefined> {
  /**
   PATH name in the host environment.
   */
  const pathKey = Object.keys(process.env,)
    .find(function pathKey(key: string,): boolean {
      return key.toLowerCase() === 'path';
    },)
    ?? 'PATH';
  /**
   Host PATH delimiter.
   */
  const delimiter = sep === '\\' ? ';' : ':';
  /**
   Host PATH directories followed by the standard system bins.
   */
  const directories = [
    ...(process.env[pathKey] ?? '').split(delimiter,),
    '/usr/bin',
    '/bin',
  ];
  for (const directory of directories) {
    if (directory === '') {
      continue;
    }
    /**
     Candidate program path.
     */
    const candidate = join(
      directory,
      name,
    );
    try {
      /**
       Candidate metadata, following a symlink.
       */
      const metadata = await stat(candidate,);
      if (!metadata.isFile()) {
        continue;
      }
      await access(
        candidate,
        fsConstants.X_OK,
      );
      return candidate;
    }
    catch (error) {
      /**
       Error code reported by the operating system.
       */
      const { code, } = error as NodeJS.ErrnoException;
      if ((code === 'ENOENT')
        || (code === 'EACCES')
        || (code === 'ENOTDIR')) {
        continue;
      }
      throw error;
    }
  }
  return undefined;
}

/**
 Source of a shell probe shim that runs the body through a restricted host bash
 with only the probe shims on PATH, so every inner command hits its stand-in.

 @param binDirectory - directory holding every probe shim

 @param shellPath - absolute path of the host bash

 @returns shell script text
 */
function probeShellShimSource({
  binDirectory,
  shellPath,
}: {
  readonly binDirectory: string;
  readonly shellPath: string;
},): string {
  return [
    '#!/bin/sh',
    `if [ "\${${PROBE_ORIGINAL_PATH_ENV}+set}" != set ]; then`,
    `  ${PROBE_ORIGINAL_PATH_ENV}=$PATH`,
    `  export ${PROBE_ORIGINAL_PATH_ENV}`,
    'fi',
    `PATH=${shellQuote(binDirectory,)}`,
    'export PATH',
    `exec ${shellQuote(shellPath,)} -r "$@"`,
    '',
  ].join('\n',);
}

/**
 Source of a mise probe shim that lets a task-run `mise run` handover reach
 the task body with only the probe shims on PATH while recording every other
 mise invocation.

 @param binDirectory - directory holding every probe shim

 @param misePath - absolute path of the host mise

 @param nodePath - absolute path of the Node executable running the handler

 @param handlerPath - probe handler module

 @param capturePath - file the handler appends records to

 @returns shell script text
 */
function probeMiseShimSource({
  binDirectory,
  misePath,
  nodePath,
  handlerPath,
  capturePath,
}: {
  readonly binDirectory: string;
  readonly misePath: string;
  readonly nodePath: string;
  readonly handlerPath: string;
  readonly capturePath: string;
},): string {
  return [
    '#!/bin/sh',
    'if [ "$1" = "run" ]; then',
    `  if [ "\${${PROBE_ORIGINAL_PATH_ENV}+set}" != set ]; then`,
    `    ${PROBE_ORIGINAL_PATH_ENV}=$PATH`,
    `    export ${PROBE_ORIGINAL_PATH_ENV}`,
    '  fi',
    `  PATH=${shellQuote(binDirectory,)}`,
    '  export PATH',
    `  exec ${shellQuote(misePath,)} "$@"`,
    'fi',
    `exec ${shellQuote(nodePath,)} ${shellQuote(handlerPath,)} ${shellQuote(capturePath,)} ${shellQuote('mise',)} "$@"`,
    '',
  ].join('\n',);
}

/**
 Source of one probe shim selecting its recording or wrapper-running form.

 @param name - command name

 @param binDirectory - directory holding every probe shim

 @param shellPath - absolute path of the host bash

 @param misePath - absolute path of the host mise, when a mise shim is needed

 @param nodePath - absolute path of the Node executable running the handler

 @param handlerPath - probe handler module

 @param capturePath - file the handler appends records to

 @returns shell script text
 */
function probeShimSource({
  name,
  binDirectory,
  shellPath,
  misePath,
  nodePath,
  handlerPath,
  capturePath,
}: {
  readonly name: string;
  readonly binDirectory: string;
  readonly shellPath: string;
  readonly misePath: string | undefined;
  readonly nodePath: string;
  readonly handlerPath: string;
  readonly capturePath: string;
},): string {
  if ((name === 'bash') || (name === 'sh')) {
    return probeShellShimSource({
      binDirectory,
      shellPath,
    },);
  }
  if (name === 'mise') {
    if (misePath === undefined) {
      throw new Error('probe mise shim needs a host mise path',);
    }
    return probeMiseShimSource({
      binDirectory,
      misePath,
      nodePath,
      handlerPath,
      capturePath,
    },);
  }
  return `#!/bin/sh\nexec ${shellQuote(nodePath,)} ${shellQuote(handlerPath,)} ${shellQuote(capturePath,)} ${shellQuote(name,)} "$@"\n`;
}

/**
 Collect command names that probe shims must intercept for one selected task.

 @param rootDir - repository root

 @param selected - task being compared

 @returns executable names
 */
async function probeCommandNames({
  rootDir,
  selected,
}: {
  readonly rootDir: string;
  readonly selected: SelectedTask;
},): Promise<string[]> {
  /**
   names collected.
   */
  const names = new Set(PROBE_BASE_COMMANDS,);
  /**
   Add one executable word when it is a bare command name.

   @param word - executable word

   @returns nothing
   */
  function addWord(word: string,): void {
    /**
     whether the word names a command resolvable through PATH.
     */
    const bare = (word !== '')
      && (!word.includes('/',))
      && (!word.includes('\\',));
    if (bare) {
      names.add(word,);
    }
  }
  /**
   Add every command in one plan and its steps.

   @param plan - task plan

   @returns nothing
   */
  function addPlan(plan: TaskPlan,): void {
    if (plan.kind === 'node-inline') {
      names.add('node',);
    }
    /**
     command words of the plan.
     */
    const argv = plan.kind === 'argv' ? plan.argv ?? [] : plan.args ?? [];
    if (argv[0] !== undefined) {
      addWord(argv[0],);
    }
    for (const step of plan.steps ?? []) {
      if (step.argv?.[0] !== undefined) {
        addWord(step.argv[0],);
      }
      if (step.plan !== undefined) {
        addPlan(step.plan,);
      }
    }
  }
  addPlan(selected.plan,);
  try {
    /**
     root BUILD text listing every generated system_binary target.
     */
    const rootBuild = await readFile(
      join(
        rootDir,
        'BUILD',
      ),
      'utf8',
    );
    for (const match of rootBuild.matchAll(/binary_name\s*=\s*"(?<name>[^"]+)"/gu,)) {
      /**
       binary name captured from the generated root BUILD.
       */
      const name = match.groups
        ?.name;
      if ((name !== undefined) && (name !== 'mise')) {
        addWord(name,);
      }
    }
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }
  return [...names,].toSorted();
}

/**
 Create the probe handler file under the comparison work directory.

 @param probeDir - directory owning probe scripts and capture files

 @returns handler file path
 */
async function writeProbeHandler({ probeDir, }: {
  readonly probeDir: string;
},): Promise<string> {
  await mkdir(
    probeDir,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   handler path.
   */
  const handlerPath = join(
    probeDir,
    'probe-capture.mjs',
  );
  await writeFile(
    handlerPath,
    probeHandlerSource(),
    {
      mode: 0o700,
    },
  );
  return handlerPath;
}

/**
 Install executable probe shims into every node_modules bin folder that could
 resolve one of the selected commands.

 @param copyRoot - fresh copy root

 @param handlerPath - capture handler module

 @param capturePath - file the handler appends records to

 @param commandNames - command names to intercept

 @returns nothing
 */
async function installProbeShims({
  copyRoot,
  handlerPath,
  capturePath,
  commandNames,
}: {
  readonly copyRoot: string;
  readonly handlerPath: string;
  readonly capturePath: string;
  readonly commandNames: readonly string[];
},): Promise<void> {
  /**
   command names as a set for local bin filtering.
   */
  const wanted = new Set(commandNames,);
  /**
   root bin directory always receives every shim.
   */
  const rootBin = join(
    copyRoot,
    'node_modules',
    '.bin',
  );
  await mkdir(
    rootBin,
    { recursive: true, },
  );
  /**
   other bin directories found in the copy.
   */
  const otherBins = new Set<string>();
  for (const relativeModules of await nodeModulesDirectories(copyRoot,)) {
    otherBins.add(join(
      copyRoot,
      relativeModules,
      '.bin',
    ),);
  }
  otherBins.delete(rootBin,);
  /**
   Host bash that shell shims run task bodies with.
   */
  const shellPath = await findProbeHostProgram({ name: 'bash', },);
  if (shellPath === undefined) {
    throw new Error('probe shims need an executable bash on PATH',);
  }
  /**
   Host bash path after the presence check, so the nested installer sees a string.
   */
  const shellProgram: string = shellPath;
  /**
   Host mise that lets the task-run handover wrapper run its task body.
   */
  const misePath = await findProbeHostProgram({ name: 'mise', },);
  if (commandNames.includes('mise',) && (misePath === undefined)) {
    throw new Error('probe shims need an executable mise on PATH',);
  }
  if (misePath !== undefined) {
    wanted.add('mise',);
  }
  /**
   one node_modules bin directory's shadowing entries.

   @param binDir - bin directory path

   @param names - command names to replace

   @returns nothing
   */
  async function installInto({
    binDir,
    names,
  }: {
    readonly binDir: string;
    readonly names: readonly string[];
  },): Promise<void> {
    for (const name of names) {
      /**
       shim path.
       */
      const shimPath = join(
        binDir,
        name,
      );
      await rm(
        shimPath,
        { force: true, },
      );
      /**
       Shim script text.
       */
      const shimSource = probeShimSource({
        name,
        binDirectory: rootBin,
        shellPath: shellProgram,
        misePath,
        nodePath: process.execPath,
        handlerPath,
        capturePath,
      },);
      await writeFile(
        shimPath,
        shimSource,
        { mode: 0o755, },
      );
      await chmod(
        shimPath,
        0o755,
      );
    }
  }
  await installInto({
    binDir: rootBin,
    names: [...wanted,],
  },);
  for (const binDir of otherBins) {
    /**
     entries already present in this bin directory.
     */
    let entries: string[] = [];
    try {
      entries = await readdir(binDir,);
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
        continue;
      }
      throw error;
    }
    /**
     entries that shadow a wanted command.
     */
    const shadowing = entries.filter(function isWanted(entry: string,): boolean {
      return wanted.has(entry,);
    },);
    if (shadowing.length > 0) {
      await installInto({
        binDir,
        names: shadowing,
      },);
    }
  }
}

/**
 Read probe capture records written by one arm.

 @param capturePath - capture file path

 @returns parsed invocations
 */
async function readProbeCapture(capturePath: string,): Promise<ProbeInvocation[]> {
  /**
   capture text.
   */
  let text = '';
  try {
    text = await readFile(
      capturePath,
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return [];
    }
    throw error;
  }
  return text.split('\n',)
    .filter(function nonEmpty(line: string,): boolean {
      return line.trim() !== '';
    },)
    .map(function parseLine(line: string,): ProbeInvocation {
      return JSON.parse(line,) as ProbeInvocation;
    },);
}

/**
 Whether a probed invocation is Pants or runner scaffolding rather than task work.

 @param invocation - captured invocation

 @returns true for no-op wrapper and sandbox setup commands
 */
function probeInvocationIsNoise(invocation: ProbeInvocation,): boolean {
  /**
   executable basename.
   */
  const command = basename(invocation.command,);
  /**
   captured arguments.
   */
  const { args, } = invocation;
  /**
   number of captured arguments.
   */
  const argumentCount = args.length;
  if ((command === 'node')
    && (argumentCount === 2)
    && (args[0] === '-e')
    && ((args[1] ?? '') === '')) {
    return true;
  }
  if ((command === 'git')
    && (argumentCount === PANTS_GIT_CONFIG_ARGS.length)
    && PANTS_GIT_CONFIG_ARGS.every(function sameGitConfigArg(
      arg: string,
      index: number,
    ): boolean {
      return args[index] === arg;
    },)) {
    return true;
  }
  if (((command === 'sh') || (command === 'bash'))
    && (argumentCount === 2)
    && (args[0] === '-c')
    && (args[1] === 'true')) {
    return true;
  }
  return args
    .some(function mentionsSandboxSetup(
      arg: string,
    ): boolean {
      return arg.includes('monorepo-task/pants-build/src/sandbox-setup.ts',);
    },);
}

/**
 List the command invocations a task plan itself starts, excluding dependency
 tasks it only waits for.

 @param plan - task plan to inspect

 @returns command words of the plan's own steps
 */
function probePlanCommands(plan: TaskPlan,): {
  readonly command: string;
  readonly args: readonly string[];
}[] {
  /**
   Commands the plan itself starts.
   */
  const commands: {
    readonly command: string;
    readonly args: readonly string[];
  }[] = [];
  if (plan.kind === 'argv') {
    /**
     Planned argv words.
     */
    const { argv, } = plan;
    if (argv?.[0] !== undefined) {
      commands.push({
        command: argv[0],
        args: argv.slice(1,),
      },);
    }
  }
  else if (plan.kind === 'node-inline') {
    commands.push({
      command: 'node',
      args: plan.args ?? [],
    },);
  }
  else if (plan.kind === 'sequence') {
    for (const step of plan.steps ?? []) {
      if (step.kind === 'argv') {
        /**
         Step argv words.
         */
        const { argv, } = step;
        if (argv?.[0] !== undefined) {
          commands.push({
            command: argv[0],
            args: argv.slice(1,),
          },);
        }
      }
      else if (step.plan !== undefined) {
        commands.push(...probePlanCommands(step.plan,),);
      }
      else if ((step.kind === 'node-inline') && (step.argv?.[0] !== undefined)) {
        /**
         Step argv words.
         */
        const { argv, } = step;
        commands.push({
          command: 'node',
          args: argv.slice(1,),
        },);
      }
    }
  }
  return commands;
}

/**
 Remove the task-run prelude and block wrapper from an inline Node script when present.

 @param script - captured node `-e` script text

 @returns script body without the task-run wrapper
 */
function stripTaskRunNodeWrapper(script: string,): string {
  /**
   Whether the script starts with the task-run prelude bindings.
   */
  const hasPrelude = script.startsWith("\nconst { execFileSync, spawn } = await import('node:child_process')",);
  if (!hasPrelude) {
    return script;
  }
  /**
   Position where task-run opens its block around the task body.
   */
  const blockStart = script.indexOf('\n{\n',);
  if ((blockStart === (-1)) || (!script.endsWith('\n\n}\n',))) {
    return script;
  }
  return script.slice(
    blockStart + 3,
    -4,
  );
}

/**
 Turn one captured command into the executable work it starts, ignoring runner wrappers.

 @param command - captured command name

 @param args - captured argument words

 @returns comparable command
 */
function comparableProbeCommand({
  command,
  args,
}: {
  readonly command: string;
  readonly args: readonly string[];
},): ProbeComparableCommand {
  /**
   Executable basename without any directory.
   */
  const base = basename(command,);
  if ((base === 'bash') || (base === 'sh')) {
    /**
     Position of the shell `-c` option carrying the script text.
     */
    const scriptIndex = args.indexOf('-c',);
    /**
     Script word after `-c`.
     */
    const script = scriptIndex === (-1) ? undefined : args[scriptIndex + 1];
    if (script !== undefined) {
      /**
       Trimmed script text.
       */
      const trimmed = script.trim();
      /**
       Simple argv words of the script, when the script needs no shell syntax.
       */
      const words = simpleArgv(trimmed,);
      if ((words !== null) && (words[0] !== undefined)) {
        return {
          kind: 'argv',
          command: words[0],
          args: words.slice(1,),
        };
      }
      return {
        kind: 'script',
        script: trimmed,
      };
    }
  }
  if ((base === 'node')
    && (args[0] === '--input-type=module-typescript')
    && (args[1] === '-e')
    && (args[2] !== undefined)) {
    return {
      kind: 'node-inline',
      body: stripTaskRunNodeWrapper(args[2],),
      trailingArgs: args.slice(3,),
    };
  }
  return {
    kind: 'argv',
    command,
    args,
  };
}

/**
 Serialize a comparable command as a stable comparison key.

 @param command - comparable command

 @returns JSON key
 */
function comparableProbeCommandKey(command: ProbeComparableCommand,): string {
  return JSON.stringify(command,);
}

/**
 Whether one absolute PATH entry names a folder that exists.

 @param entry - absolute PATH entry

 @returns true when the entry exists or cannot be checked for a reason other than absence
 */
async function probePathEntryExists(entry: string,): Promise<boolean> {
  try {
    await access(entry,);
    return true;
  }
  catch (error) {
    /**
     Error code reported by the operating system.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code === 'ENOENT') || (code === 'ENOTDIR')) {
      return false;
    }
    return true;
  }
}

/**
 Normalize one probed invocation against its copy root.

 @param invocation - raw captured invocation

 @param copyRoot - fresh copy root

 @returns normalized invocation
 */
async function normalizeProbeInvocation({
  invocation,
  copyRoot,
}: {
  readonly invocation: ProbeInvocation;
  readonly copyRoot: string;
},): Promise<ProbeInvocation> {
  /**
   Pants shim directory prepended to PATH, which is runner scaffolding.
   */
  const { _PANTS_SHIM_ROOT: pantsShimRoot, } = invocation.env;
  /**
   Copy cache directory Mise adds to PATH, which is runner scaffolding.
   */
  const copyCacheRoot = join(
    copyRoot,
    '.cache',
  );
  /**
   normalized environment entries.
   */
  const env: Record<string, string> = {};
  for (const key of Object.keys(invocation.env,)
    .toSorted()) {
    if (key.startsWith('PANTS_BUILD_COMPARE_PROBE',)
      || PROBE_ENV_IGNORED_NAMES.has(key,)) {
      continue;
    }
    /**
     value under this key.
     */
    const value = invocation.env[key];
    if (value === undefined) {
      continue;
    }
    if (key.toLowerCase() === 'path') {
      /**
       PATH delimiter of the host platform.
       */
      const delimiter = sep === '\\' ? ';' : ':';
      /**
       Normalized PATH entries kept for comparison.
       */
      const keptEntries: string[] = [];
      for (const entry of value.split(delimiter,)) {
        if ((pantsShimRoot !== undefined)
          && ((entry === pantsShimRoot)
            || entry.startsWith(`${pantsShimRoot}${sep}`,))) {
          continue;
        }
        if ((entry === copyCacheRoot)
          || entry.startsWith(`${copyCacheRoot}${sep}`,)) {
          continue;
        }
        if (isAbsolute(entry,) && (!(await probePathEntryExists(entry,)))) {
          continue;
        }
        keptEntries.push(replaceRoot({
          text: entry,
          root: copyRoot,
        },),);
      }
      env[key] = keptEntries.join(delimiter,);
      continue;
    }
    /**
     Relative value resolved against the invocation working directory.
     */
    const normalizedValue = value.startsWith('.',)
      ? resolvePath(
        invocation.cwd,
        value,
      )
      : value;
    env[key] = replaceRoot({
      text: normalizedValue,
      root: copyRoot,
    },);
  }
  return {
    command: replaceRoot({
      text: invocation.command,
      root: copyRoot,
    },),
    args: invocation.args
      .map(function normalizeArg(arg: string,): string {
        return replaceRoot({
          text: arg,
          root: copyRoot,
        },);
      },),
    cwd: replaceRoot({
      text: invocation.cwd,
      root: copyRoot,
    },),
    env,
  };
}

/**
 Render one invocation's command for a difference line.

 @param invocation - normalized invocation

 @returns command and arguments text
 */
function renderProbeCommand(invocation: ProbeInvocation,): string {
  return [
    invocation.command,
    ...invocation.args,
  ].join(' ',)
    .trim();
}

/**
 Split one normalized PATH value into sorted unique entries, treating entries
 that differ only by their copy root as equal.

 @param value - normalized PATH value

 @returns sorted unique PATH entries
 */
function normalizedPathEntries(value: string,): string[] {
  return [...new Set(value
    .split(':',)
    .map(function withoutTrailingSeparator(entry: string,): string {
      if (
        (entry.length > 1)
          && entry.endsWith('/',)
      ) {
        return entry.slice(
          0,
          -1,
        );
      }
      return entry;
    },)
    .filter(function nonEmpty(entry: string,): boolean {
      return entry !== '';
    },),),].toSorted();
}

/**
 Compare the commands and defined environment the two arms would start.

 @param taskRunInvocations - task-run arm captures

 @param taskRunRoot - task-run copy root

 @param pantsInvocations - Pants arm captures

 @param pantsRoot - Pants copy root

 @param taskRunDefinedNames - environment names the repository Mise configuration sets

 @param plan - selected task plan

 @returns differences that fail the probe and ambient-only differences
 */
async function compareProbeInvocations({
  taskRunInvocations,
  taskRunRoot,
  pantsInvocations,
  pantsRoot,
  taskRunDefinedNames,
  plan,
}: {
  readonly taskRunInvocations: readonly ProbeInvocation[];
  readonly taskRunRoot: string;
  readonly pantsInvocations: readonly ProbeInvocation[];
  readonly pantsRoot: string;
  readonly taskRunDefinedNames: ReadonlySet<string>;
  readonly plan: TaskPlan;
},): Promise<{
  readonly differences: readonly string[];
  readonly ambientDifferences: readonly string[];
}> {
  /**
   Environment names the Pants target's extra_env_vars declares.
   */
  const pantsDefinedNames = pantsDefinedEnvironmentNames(plan,);
  /**
   Command invocations the selected task itself plans.
   */
  const expectedCommands = probePlanCommands(plan,);
  /**
   Whether one invocation matches one planned command.

   @param invocation - captured invocation

   @param command - planned command words

   @returns true when command and arguments match
   */
  function invocationMatchesCommand({
    invocation,
    command,
  }: {
    readonly invocation: ProbeInvocation;
    readonly command: {
      readonly command: string;
      readonly args: readonly string[];
    };
  },): boolean {
    /**
     Comparable work of the captured invocation.
     */
    const invocationComparable = comparableProbeCommand({
      command: invocation.command,
      args: invocation.args,
    },);
    /**
     Comparable work of the planned command.
     */
    const plannedComparable = comparableProbeCommand({
      command: command.command,
      args: command.args,
    },);
    return comparableProbeCommandKey(invocationComparable,)
      === comparableProbeCommandKey(plannedComparable,);
  }
  /**
   Whether any captured invocation matches one of the task's own planned commands.
   */
  const hasPlannedInvocation = [
    ...taskRunInvocations,
    ...pantsInvocations,
  ].some(function planned(invocation: ProbeInvocation,): boolean {
    return expectedCommands.some(function matches(command,) {
      return invocationMatchesCommand({
        invocation,
        command,
      },);
    },);
  },);
  /**
   Whether one invocation is one of the task's own commands rather than a
   dependency task or a runner wrapper.

   @param invocation - captured invocation

   @returns true when it is the task's own command
   */
  function commandIsOwn(invocation: ProbeInvocation,): boolean {
    if (expectedCommands.length === 0) {
      return true;
    }
    return expectedCommands.some(function matches(command,) {
      return invocationMatchesCommand({
        invocation,
        command,
      },);
    },);
  }
  /**
   Canonicalize and sort one arm's invocations.

   @param invocations - raw captures

   @param root - copy root

   @returns normalized invocations in stable order
   */
  async function normalizedList({
    invocations,
    root,
  }: {
    readonly invocations: readonly ProbeInvocation[];
    readonly root: string;
  },): Promise<ProbeInvocation[]> {
    /**
     Invocations kept before normalization.
     */
    const kept = invocations
      .filter(function notNoise(invocation: ProbeInvocation,): boolean {
        if (probeInvocationIsNoise(invocation,)) {
          return false;
        }
        if (!hasPlannedInvocation) {
          return true;
        }
        return commandIsOwn(invocation,);
      },);
    /**
     Normalized invocations.
     */
    const normalized = await Promise.all(kept.map(async function normalize(
      invocation: ProbeInvocation,
    ): Promise<ProbeInvocation> {
      return await normalizeProbeInvocation({
        invocation,
        copyRoot: root,
      },);
    },),);
    return normalized
      .toSorted(function byInvocation(
        left: ProbeInvocation,
        right: ProbeInvocation,
      ): number {
        /**
         left sort key.
         */
        const leftKey = JSON.stringify([
          comparableProbeCommandKey(comparableProbeCommand({
            command: left.command,
            args: left.args,
          },),),
          left.cwd,
        ],);
        /**
         right sort key.
         */
        const rightKey = JSON.stringify([
          comparableProbeCommandKey(comparableProbeCommand({
            command: right.command,
            args: right.args,
          },),),
          right.cwd,
        ],);
        if (leftKey < rightKey) {
          return -1;
        }
        return leftKey > rightKey ? 1 : 0;
      },);
  }
  /**
   normalized task-run invocations.
   */
  const left = await normalizedList({
    invocations: taskRunInvocations,
    root: taskRunRoot,
  },);
  /**
   normalized Pants invocations.
   */
  const right = await normalizedList({
    invocations: pantsInvocations,
    root: pantsRoot,
  },);
  /**
   differences found.
   */
  const differences: string[] = [];
  /**
   ambient-only differences found.
   */
  const ambientDifferences: string[] = [];
  if (left.length !== right.length) {
    differences.push(`command count differs: task-run ${String(left.length,)} commands, pants ${String(right.length,)} commands`,);
  }
  /**
   longest invocation list.
   */
  const count = Math.max(
    left.length,
    right.length,
  );
  for (let index = 0; index < count; index += 1) {
    /**
     task-run invocation at this position.
     */
    const leftInvocation = left[index];
    /**
     Pants invocation at this position.
     */
    const rightInvocation = right[index];
    if (leftInvocation === undefined) {
      if (rightInvocation !== undefined) {
        differences.push(`command only in pants: ${renderProbeCommand(rightInvocation,)}`,);
      }
      continue;
    }
    if (rightInvocation === undefined) {
      differences.push(`command only in task-run: ${renderProbeCommand(leftInvocation,)}`,);
      continue;
    }
    /**
     Comparable work of each invocation.
     */
    const leftComparable = comparableProbeCommand({
      command: leftInvocation.command,
      args: leftInvocation.args,
    },);
    /**
     Comparable work of the Pants invocation.
     */
    const rightComparable = comparableProbeCommand({
      command: rightInvocation.command,
      args: rightInvocation.args,
    },);
    /**
     whether command, working directory or arguments differ.
     */
    const commandDiffers = (leftInvocation.cwd !== rightInvocation.cwd)
      || (comparableProbeCommandKey(leftComparable,)
        !== comparableProbeCommandKey(rightComparable,));
    if (commandDiffers) {
      differences.push(`command differs: task-run ${renderProbeCommand(leftInvocation,)}; pants ${renderProbeCommand(rightInvocation,)}`,);
    }
    /**
     environment keys present in either invocation.
     */
    const envKeys = [...new Set([
      ...Object.keys(leftInvocation.env,),
      ...Object.keys(rightInvocation.env,),
    ],),].toSorted();
    /**
     Defined environment keys whose presence or value differs.
     */
    const differingKeys = [...taskRunDefinedNames,]
      .filter(function definedEnvDiffers(key: string,): boolean {
        /**
         Whether the Pants invocation carries this variable.
         */
        const pantsHas = Object.hasOwn(
          rightInvocation.env,
          key,
        );
        /**
         Whether the Pants target's extra_env_vars declares this variable.
         */
        const pantsDeclares = pantsDefinedNames.has(key,);
        if ((!pantsDeclares) || (!pantsHas)) {
          return true;
        }
        /**
         Value in the task-run invocation.
         */
        const leftValue = leftInvocation.env[key];
        /**
         Value in the Pants invocation.
         */
        const rightValue = rightInvocation.env[key];
        if ((leftValue === undefined) || (rightValue === undefined)) {
          return leftValue !== rightValue;
        }
        if (key.toLowerCase() === 'path') {
          /**
           Sorted unique task-run PATH entries.
           */
          const leftEntries = normalizedPathEntries(leftValue,);
          /**
           Sorted unique Pants PATH entries.
           */
          const rightEntries = normalizedPathEntries(rightValue,);
          if (leftEntries.length !== rightEntries.length) {
            return true;
          }
          return leftEntries.some(function entryDiffers(
            entry: string,
            entryIndex: number,
          ): boolean {
            return entry !== rightEntries[entryIndex];
          },);
        }
        return leftValue !== rightValue;
      },)
      .toSorted();
    if (differingKeys.length > 0) {
      differences.push(`environment differs (${differingKeys.join(', ',)}): ${renderProbeCommand(leftInvocation,)}`,);
    }
    /**
     Ambient keys present in either capture but defined by neither side.
     */
    const ambientKeys = envKeys.filter(function ambientOnly(key: string,): boolean {
      return (!taskRunDefinedNames.has(key,))
        && (!pantsDefinedNames.has(key,))
        && (leftInvocation.env[key] !== rightInvocation.env[key]);
    },);
    if (ambientKeys.length > 0) {
      ambientDifferences.push(`ambient-only environment (${ambientKeys.join(', ',)}): ${renderProbeCommand(leftInvocation,)}`,);
    }
  }
  return {
    differences,
    ambientDifferences,
  };
}

//endregion Probe mode

//region Comparison run

/**
 Whether one comparison result entry counts as a mismatch.

 @param task - task result

 @returns true for a status mismatch or a real file or probe difference
 */
function compareTaskIsMismatched(task: CompareTaskResult,): boolean {
  if ((task.status === 'unsupported') || (task.status === 'skipped')) {
    return false;
  }
  if ((task.taskRunExit !== task.pantsExit)
    || (task.taskRunTimedOut !== task.pantsTimedOut)) {
    return true;
  }
  if (task.status === 'probed') {
    /**
     probe differences recorded for this task.
     */
    const probeDifferences = task.probeDifferences ?? [];
    return probeDifferences.length > 0;
  }
  return task.differences
    .some(function realDifference(difference: CompareFileDifference,): boolean {
      return difference.classification === 'real';
    },);
}

/**
 Run the comparison for one package or the root tasks.

 @param options - comparison options

 @returns per-task results and overall mismatch status
 */
export async function compareRunners(options: CompareOptions,): Promise<CompareResult> {
  /**
   sourceRoot value computed for this task.
   */
  const sourceRoot = resolvePath(options.rootDir,);
  /**
   scope value computed for this task.
   */
  const scope = options.packagePath ?? 'root';
  /**
   workspace value computed for this task.
   */
  await using workspace = await useWorkDir({ parent: options.workDir, },);
  /**
   workDir value computed for this task.
   */
  const workDir = workspace.path;
  /**
   Frozen source snapshot that nothing outside this comparison writes.
   */
  await using sourceSnapshot = await useFreshCopy({
    sourceRoot,
    destRoot: join(
      workDir,
      'source-snapshot',
    ),
    packagePaths: [],
  },);
  /**
   Source root of every task copy, captured once before any task runs.
   */
  const taskSourceRoot = sourceSnapshot.root;
  /**
   generation value computed for this task.
   */
  const generation = generateRepository(taskSourceRoot,);
  /**
   selectedTasks value computed for this task.
   */
  const selectedTasks = selectCompareTasks({
    rootDir: taskSourceRoot,
    packagePath: options.packagePath,
    only: options.only ?? [],
    generation,
  },);
  /**
   Packages whose build outputs both arms need.
   */
  const buildOutputPackagePaths = buildOutputPackagePathsFor({
    packagePath: options.packagePath,
    generation,
    selectedTasks,
  },);
  await copyBuildOutputs({
    sourceRoot,
    destRoot: taskSourceRoot,
    packagePaths: buildOutputPackagePaths,
  },);
  /**
   masks value computed for this task.
   */
  const masks = await readCompareMasks({
    rootDir: sourceRoot,
    packagePath: options.packagePath,
  },);
  /**
   logDir value computed for this task.
   */
  const logDir = options.logDir ?? join(
    workDir,
    'logs',
  );
  await mkdir(
    logDir,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   results value computed for this task.
   */
  const results: CompareTaskResult[] = [];
  /**
   Report one progress line when a caller asked for progress output.

   @param line - line naming the selected task and its state

   @returns nothing
   */
  function reportProgress(line: string,): void {
    options.reportProgress?.(line,);
  }
  /**
   Add one finished task to the results and report its summary line.

   @param result - result of the finished task

   @returns nothing
   */
  function addResult(result: CompareTaskResult,): void {
    results.push(result,);
    reportProgress(`progress ${scope}: ${formatTaskReportLines(result,)[0] ?? result.spec}`,);
  }
  for (const selected of selectedTasks) {
    reportProgress(`progress ${scope}: starting ${selected.spec}`,);
    if (selected.plan
      .kind
      === 'unsupported') {
      addResult({
        taskName: selected.taskName,
        spec: selected.spec,
        address: selected.address,
        status: 'unsupported',
        taskRunExit: null,
        pantsExit: null,
        taskRunTimedOut: false,
        pantsTimedOut: false,
        differences: [],
        ...(selected.plan
          .reason
          === undefined ? {} : { unsupportedReason: selected.plan
            .reason, }),
      },);
      continue;
    }
    /**
     Whether the generator tags this target manual.
     */
    /**
     generator plan for this selected target.
     */
    const { plan, } = selected;
    /**
     tags the generator attached to this target.
     */
    const planTags = plan.tags ?? [];
    /**
     whether the target carries the manual tag.
     */
    const taggedManual = planTags.includes('manual',);
    if (taggedManual && (options.probe !== true)) {
      addResult({
        taskName: selected.taskName,
        spec: selected.spec,
        address: selected.address,
        status: 'skipped',
        taskRunExit: null,
        pantsExit: null,
        taskRunTimedOut: false,
        pantsTimedOut: false,
        differences: [],
        skipReason: 'manual tag',
      },);
      continue;
    }
    /**
     safeName value computed for this task.
     */
    const safeName = selected.address
      .replaceAll(
      /[^A-Za-z0-9_.-]/gu,
      '_',
      );
    /**
     taskRunRoot value computed for this task.
     */
    const taskRunRoot = join(
      workDir,
      `${safeName}-task-run`,
    );
    /**
     pantsRoot value computed for this task.
     */
    const pantsRoot = join(
      workDir,
      `${safeName}-pants`,
    );
    /**
     pantsSandboxRoot value computed for this task.
     */
    const pantsSandboxRoot = join(
      workDir,
      `${safeName}-pants-sandboxes`,
    );
    /**
     taskRunLog value computed for this task.
     */
    const taskRunLog = join(
      logDir,
      `${safeName}-task-run.log`,
    );
    /**
     pantsLog value computed for this task.
     */
    const pantsLog = join(
      logDir,
      `${safeName}-pants.log`,
    );
    /**
     timeoutSeconds value computed for this task.
     */
    const timeoutSeconds = selected.plan
      .watch
      ? (options.watchTimeoutSeconds ?? DEFAULT_WATCH_TIMEOUT_SECONDS)
      : (options.timeoutSeconds
        ?? selected.plan
          .timeout);
    /**
     taskRunCopy value computed for this task.
     */
    await using taskRunCopy = await useFreshCopy({
      sourceRoot: taskSourceRoot,
      destRoot: taskRunRoot,
      packagePaths: buildOutputPackagePaths,
    },);
    /**
     pantsCopy value computed for this task.
     */
    await using pantsCopy = await useFreshCopy({
      sourceRoot: taskSourceRoot,
      destRoot: pantsRoot,
      packagePaths: buildOutputPackagePaths,
    },);
    if (options.probe === true) {
      /**
       probeDir value computed for this task.
       */
      const probeDir = join(
        workDir,
        `${safeName}-probe`,
      );
      /**
       handlerPath value computed for this task.
       */
      const handlerPath = await writeProbeHandler({ probeDir, },);
      /**
       commandNames value computed for this task.
       */
      const commandNames = await probeCommandNames({
        rootDir: sourceRoot,
        selected,
      },);
      /**
       task-run capture file.
       */
      const taskRunCapture = join(
        probeDir,
        'task-run.jsonl',
      );
      /**
       Pants capture file.
       */
      const pantsCapture = join(
        probeDir,
        'pants.jsonl',
      );
      await installProbeShims({
        copyRoot: taskRunCopy.root,
        handlerPath,
        capturePath: taskRunCapture,
        commandNames,
      },);
      await installProbeShims({
        copyRoot: pantsCopy.root,
        handlerPath,
        capturePath: pantsCapture,
        commandNames,
      },);
      /**
       taskRunRun value computed for this task.
       */
      const taskRunRun = await runTaskRunArm({
        sourceRoot,
        copyRoot: taskRunCopy.root,
        selected,
        options,
        logPath: taskRunLog,
        timeoutSeconds,
        probeCapturePath: taskRunCapture,
      },);
      await killProcessesUnderRoots({ roots: [taskRunCopy.root,], },);
      /**
       pantsRun value computed for this task.
       */
      const pantsRun = await runPantsArm({
        sourceRoot,
        copyRoot: pantsCopy.root,
        selected,
        options,
        logPath: pantsLog,
        timeoutSeconds,
        sandboxRoot: pantsSandboxRoot,
        probeCapturePath: pantsCapture,
      },);
      await killProcessesUnderRoots({
        roots: [
          pantsCopy.root,
          pantsSandboxRoot,
        ],
      },);
      /**
       Mise environment the task is defined with.
       */
      const miseDefined = await miseEnvironmentOf({
        rootDir: taskSourceRoot,
        packagePath: options.packagePath,
        taskName: selected.taskName,
      },);
      /**
       Probe comparison result for this task.
       */
      const probeComparison = await compareProbeInvocations({
        taskRunInvocations: await readProbeCapture(taskRunCapture,),
        taskRunRoot: taskRunCopy.root,
        pantsInvocations: await readProbeCapture(pantsCapture,),
        pantsRoot: pantsCopy.root,
        taskRunDefinedNames: miseDefined.names,
        plan: selected.plan,
      },);
      addResult({
        taskName: selected.taskName,
        spec: selected.spec,
        address: selected.address,
        status: 'probed',
        taskRunExit: taskRunRun.exit,
        pantsExit: pantsRun.exit,
        taskRunTimedOut: taskRunRun.timedOut,
        pantsTimedOut: pantsRun.timedOut,
        differences: [],
        probeDifferences: probeComparison.differences,
        probeAmbientDifferences: probeComparison.ambientDifferences,
        taskRunLog,
        pantsLog,
      },);
      continue;
    }
    /**
     baseline value computed for this task.
     */
    const baseline = await snapshotTree(taskRunCopy.root,);
    /**
     taskRunRun value computed for this task.
     */
    const taskRunRun = await runTaskRunArm({
      sourceRoot,
      copyRoot: taskRunCopy.root,
      selected,
      options,
      logPath: taskRunLog,
      timeoutSeconds,
    },);
    await killProcessesUnderRoots({ roots: [taskRunCopy.root,], },);
    /**
     pantsRun value computed for this task.
     */
    const pantsRun = await runPantsArm({
      sourceRoot,
      copyRoot: pantsCopy.root,
      selected,
      options,
      logPath: pantsLog,
      timeoutSeconds,
      sandboxRoot: pantsSandboxRoot,
    },);
    await killProcessesUnderRoots({
      roots: [
        pantsCopy.root,
        pantsSandboxRoot,
      ],
    },);
    /**
     taskRunSnapshot value computed for this task.
     */
    const taskRunSnapshot = await snapshotTree(taskRunCopy.root,);
    /**
     pantsSnapshot value computed for this task.
     */
    const pantsSnapshot = await snapshotTree(pantsCopy.root,);
    /**
     differences value computed for this task.
     */
    const differences = await compareSnapshots({
      taskRunRoot: taskRunCopy.root,
      pantsRoot: pantsCopy.root,
      baseline,
      taskRunSnapshot,
      pantsSnapshot,
      masks,
    },);
    addResult({
      taskName: selected.taskName,
      spec: selected.spec,
      address: selected.address,
      status: 'compared',
      taskRunExit: taskRunRun.exit,
      pantsExit: pantsRun.exit,
      taskRunTimedOut: taskRunRun.timedOut,
      pantsTimedOut: pantsRun.timedOut,
      differences,
      taskRunLog,
      pantsLog,
    },);
  }
  /**
   mismatched value computed for this task.
   */
  const mismatched = results.some(compareTaskIsMismatched,);
  return {
    scope,
    tasks: results,
    mismatched,
  };
}

//endregion Comparison run

//region Report and CLI

/**
 Format one task's result as report lines.

 @param task - per-task comparison result

 @returns report lines for that task
 */
function formatTaskReportLines(task: CompareTaskResult,): string[] {
  if (task.status === 'unsupported') {
    return [`unsupported ${task.spec}: ${task.unsupportedReason ?? 'no reason recorded'}`,];
  }
  if (task.status === 'skipped') {
    return [`skipped ${task.spec}: ${task.skipReason ?? 'manual tag'}`,];
  }
  /**
   taskRunStatus value computed for this task.
   */
  const taskRunStatus = task.taskRunTimedOut
    ? `timed out (${String(task.taskRunExit,)})`
    : String(task.taskRunExit,);
  /**
   pantsStatus value computed for this task.
   */
  const pantsStatus = task.pantsTimedOut
    ? `timed out (${String(task.pantsExit,)})`
    : String(task.pantsExit,);
  if (task.status === 'probed') {
    /**
     probe differences on this task.
     */
    const probeDifferences = task.probeDifferences ?? [];
    /**
     Ambient-only differences on this task.
     */
    const probeAmbientDifferences = task.probeAmbientDifferences ?? [];
    /**
     lines value computed for this task.
     */
    const lines: string[] = [`probed ${task.spec}: task-run exit ${taskRunStatus}, pants exit ${pantsStatus}, ${String(probeDifferences.length,)} probe differences`,];
    for (const difference of probeDifferences) {
      lines.push(`  probe difference: ${difference}`,);
    }
    for (const difference of probeAmbientDifferences) {
      lines.push(`  ${difference}`,);
    }
    return lines;
  }
  /**
   lines value computed for this task.
   */
  const lines: string[] = [`task ${task.spec}: task-run exit ${taskRunStatus}, pants exit ${pantsStatus}, ${String(task.differences
    .length,)} differing files`,];
  for (const difference of task.differences) {
    lines.push(`  ${difference.path}: task-run ${difference.taskRun}, pants ${difference.pants}, ${difference.classification}`,);
  }
  return lines;
}

/**
 Format the comparison result as plain report lines.

 @param result - comparison result

 @returns report text ending in a newline
 */
export function formatCompareReport(result: CompareResult,): string {
  /**
   compared value computed for this task.
   */
  const compared = result.tasks
    .filter(function isCompared(task) {
      return task.status === 'compared';
    },);
  /**
   probed value computed for this task.
   */
  const probed = result.tasks
    .filter(function isProbed(task) {
      return task.status === 'probed';
    },);
  /**
   skipped value computed for this task.
   */
  const skipped = result.tasks
    .filter(function isSkipped(task) {
      return task.status === 'skipped';
    },);
  /**
   unsupported value computed for this task.
   */
  const unsupported = result.tasks
    .filter(function isUnsupported(task) {
      return task.status === 'unsupported';
    },);
  /**
   mismatch count for the summary line.
   */
  const mismatchedCount = result.tasks
    .filter(compareTaskIsMismatched,)
    .length;
  /**
   lines value computed for this task.
   */
  const lines: string[] = [
    `compare ${result.scope}: ${String(compared.length,)} compared, ${String(probed.length,)} probed, ${String(skipped.length,)} skipped, ${String(unsupported.length,)} unsupported, ${String(mismatchedCount,)} mismatched`,
  ];
  for (const task of result.tasks) {
    lines.push(...formatTaskReportLines(task,),);
  }
  return `${lines.join('\n',)}\n`;
}

/**
 Usage text for the compare command.

 @returns usage lines
 */
export function compareUsage(): string {
  return [
    'usage: pants-build compare (--package <path> | --root-tasks) [options]',
    '  --repository <dir>        source checkout (defaults to this package repository)',
    '  --root <dir>              same as --repository when followed by a directory',
    '  --root-tasks              compare the root tasks instead of one package',
    '  --only <name-or-prefix*>  compare only matching task names; repeatable',
    '  --work-dir <dir>          parent for fresh copies (default ~/temp/agent)',
    '  --log-dir <dir>           keep per-arm logs in this directory',
    '  --timeout <seconds>       deadline for a non-watch arm',
    '  --watch-timeout <seconds> deadline for a watch arm',
    '  --task-run-command <exe>  override the task-run arm executable',
    '  --pants-command <exe>     override the Pants arm executable',
    '  --probe                   compare commands and environments without running tasks',
    '  --keep-work-dir           keep the temporary fresh copies',
  ].join('\n',);
}

/**
 Parsed compare command line.
 */
export type ParsedCompareCli = {
  readonly options: CompareOptions;
  readonly keepWorkDir: boolean;
  readonly help: boolean;
} | {
  readonly error: string;
};

/**
 Read the argument after one compare option.

 @param args - arguments after `compare`

 @param index - index of the option word

 @returns the following word, or null when absent
 */
function nextArgument({
  args,
  index,
}: {
  readonly args: readonly string[];
  readonly index: number;
},): string | null {
  /**
   Argument word after the option, or null when absent.
   */
  const value = args[index + 1] ?? null;
  return value;
}

/**
 Parse compare subcommand arguments.

 @param args - arguments after `compare`

 @returns parsed options or an error
 */
export function parseCompareCli(args: readonly string[],): ParsedCompareCli {
  /**
   packagePath value computed for this task.
   */
  let packagePath: string | null = null;
  /**
   rootTasks value computed for this task.
   */
  let rootTasks = false;
  /**
   rootDir value computed for this task.
   */
  let rootDir = findRepositoryRoot(import.meta.dirname,);
  /**
   workDir value computed for this task.
   */
  let workDir: string | null = null;
  /**
   logDir value computed for this task.
   */
  let logDir: string | null = null;
  /**
   timeoutSeconds value computed for this task.
   */
  let timeoutSeconds: number | null = null;
  /**
   watchTimeoutSeconds value computed for this task.
   */
  let watchTimeoutSeconds: number | null = null;
  /**
   taskRunCommand value computed for this task.
   */
  let taskRunCommand: string | null = null;
  /**
   pantsCommand value computed for this task.
   */
  let pantsCommand: string | null = null;
  /**
   only value computed for this task.
   */
  const only: string[] = [];
  /**
   keepWorkDir value computed for this task.
   */
  let keepWorkDir = false;
  /**
   probe value computed for this task.
   */
  let probe = false;
  /**
   help value computed for this task.
   */
  let help = false;
  for (let index = 0; index < args.length; index += 1) {
    /**
     word value computed for this task.
     */
    const word = args[index] ?? '';
    if ((word === '--help') || (word === '-h')) {
      help = true;
      continue;
    }
    if (word === '--package') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--package needs a package path', };
      }
      index += 1;
      if ((value === '.') || (value === '')) {
        rootTasks = true;
      }
      else {
        packagePath = value.replace(
          /\/+$/u,
          '',
        );
      }
      continue;
    }
    if (word === '--root-tasks') {
      rootTasks = true;
      continue;
    }
    if (word === '--root') {
      /**
       value value computed for this task.
       */
      const value = args[index + 1];
      if ((value === undefined) || value.startsWith('-',)) {
        rootTasks = true;
      }
      else {
        rootDir = resolvePath(value,);
        index += 1;
      }
      continue;
    }
    if (word === '--repository') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--repository needs a directory', };
      }
      index += 1;
      rootDir = resolvePath(value,);
      continue;
    }
    if (word === '--only') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--only needs a task name or prefix', };
      }
      index += 1;
      only.push(value,);
      continue;
    }
    if (word === '--work-dir') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--work-dir needs a directory', };
      }
      index += 1;
      workDir = resolvePath(value,);
      continue;
    }
    if (word === '--log-dir') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--log-dir needs a directory', };
      }
      index += 1;
      logDir = resolvePath(value,);
      continue;
    }
    if ((word === '--timeout') || (word === '--watch-timeout')) {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      /**
       number value computed for this task.
       */
      const number = value === null ? Number.NaN : Number(value,);
      if ((!Number.isFinite(number,)) || (number <= 0)) {
        return { error: `${word} needs a positive number of seconds`, };
      }
      index += 1;
      if (word === '--timeout') {
        timeoutSeconds = number;
      }
      else {
        watchTimeoutSeconds = number;
      }
      continue;
    }
    if ((word === '--task-run-command') || (word === '--pants-command')) {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: `${word} needs an executable`, };
      }
      index += 1;
      if (word === '--task-run-command') {
        taskRunCommand = value;
      }
      else {
        pantsCommand = value;
      }
      continue;
    }
    if (word === '--keep-work-dir') {
      keepWorkDir = true;
      continue;
    }
    if (word === '--probe') {
      probe = true;
      continue;
    }
    return { error: `unknown compare option: ${word}`, };
  }
  if (help) {
    return {
      options: {
        rootDir,
        packagePath: rootTasks ? null : packagePath,
        workDir: workDir ?? join(
          homedir(),
          'temp',
          'agent',
        ),
      },
      keepWorkDir,
      help,
    };
  }
  if (rootTasks && (packagePath !== null)) {
    return { error: 'choose either --package or --root-tasks, not both', };
  }
  if ((!rootTasks) && (packagePath === null)) {
    return { error: 'choose --package <path> or --root-tasks', };
  }
  return {
    options: {
      rootDir,
      packagePath: rootTasks ? null : packagePath,
      only,
      workDir: workDir ?? join(
        homedir(),
        'temp',
        'agent',
      ),
      ...(logDir === null ? {} : { logDir, }),
      ...(timeoutSeconds === null ? {} : { timeoutSeconds, }),
      ...(watchTimeoutSeconds === null ? {} : { watchTimeoutSeconds, }),
      ...(taskRunCommand === null ? {} : { taskRunCommand, }),
      ...(pantsCommand === null ? {} : { pantsCommand, }),
      ...(probe ? { probe, } : {}),
    },
    keepWorkDir,
    help,
  };
}

/**
 Write one progress line to standard output for the compare command line.

 @param line - progress line to write

 @returns nothing
 */
function writeProgressLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Run the compare command line.

 @param args - arguments after `compare`

 @returns process exit status
 */
export async function runCompareCli(args: readonly string[],): Promise<number> {
  /**
   parsed value computed for this task.
   */
  const parsed = parseCompareCli(args,);
  if ('error' in parsed) {
    console.error(parsed.error,);
    console.error(compareUsage(),);
    return 2;
  }
  if (parsed.help) {
    console.log(compareUsage(),);
    return 0;
  }
  /**
   Removes the termination signal handlers when the comparison ends.
   */
  using _terminationHandlers = installTerminationHandlers();
  try {
    /**
     result value computed for this task.
     */
    const result = await compareRunners({
      ...parsed.options,
      reportProgress: writeProgressLine,
    },);
    throwIfComparisonEnded();
    process.stdout
      .write(formatCompareReport(result,),);
    return result.mismatched ? 1 : 0;
  }
  catch (error) {
    if (error instanceof ComparisonEndedError) {
      return SIGNAL_STATUS_OFFSET + (osConstants.signals[error.signal] ?? 0);
    }
    throw error;
  }
}

export {
  compareSnapshots,
  createFreshCopy,
  removeFreshCopy,
  snapshotTree,
};

//endregion Report and CLI
