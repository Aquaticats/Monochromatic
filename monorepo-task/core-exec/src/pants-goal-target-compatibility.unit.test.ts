/**
 Guards that every Pants command a live page, rule file, unit template, workflow or source string names pairs a goal with
 a target whose committed `BUILD` entry takes that goal.

 The target kinds come from the `BUILD` files themselves, so no list of targets lives here. The goal sets are the
 installed Pants 2.34.0 behavior: `export-codegen` accepts `adhoc_tool` and the codegen kinds (its source warns with the
 target types that have a codegen source field, and `run_shell_command` is not one of them), while `run` accepts the
 runnable kinds (its `NoApplicableTargetsException` names them and excludes `adhoc_tool`).

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';

//region Constants

/**
 Repository root the test runs from.
 */
const REPOSITORY_ROOT = new URL('../../../../', import.meta.url,).pathname;

/**
 Target kinds `export-codegen` takes, from its source's warning listing every type with a codegen source field.
 */
const EXPORT_CODEGEN_KINDS: ReadonlySet<string> = new Set([
  'adhoc_tool',
  'experimental_wrap_as_resources',
  'file',
  'package_shell_command',
  'resource',
  'shell_command',
  'test_shell_command',
],);

/**
 Target kinds `run` takes, from its exception naming the field sets it accepts.
 */
const RUN_KINDS: ReadonlySet<string> = new Set([
  'package_shell_command',
  'run_shell_command',
  'shell_command',
  'system_binary',
  'test_shell_command',
],);

/**
 The Pants goals whose applicability by target kind is checked.
 */
const CHECKED_GOALS: ReadonlySet<string> = new Set([
  'export-codegen',
  'run',
]);

/**
 Historical record folders whose wording stays as written.
 */
const HISTORICAL_PREFIXES: readonly string[] = [
  'doc/decision/',
  'doc/audit/',
  'doc/handover/',
  'doc/planning/',
  'doc/research/',
  'doc/runbook/',
  'doc/troubleshooting/',
];

/**
 Folders and trees whose recorded or generated text stays as written.
 */
const EXCLUDED_PARTS: readonly string[] = [
  '/bundle/node/',
  '/dist/',
  '/fixtures/',
  '/src/merge/word_merge_corpus/',
  '/src/rust-source-fixtures/',
];

/**
 Characters allowed in a concrete Pants target address.
 */
const ADDRESS_CHARACTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_./:-';


/**
 Number of files read side by side.
 */
const READ_BATCH_SIZE = 128;

//endregion Constants

//region Reading BUILD targets

/**
 Whether a path is historical history or generated output whose wording is kept.

 @param repositoryPath - tracked path from the repository root

 @returns true when the guard does not scan the file
 */
function isOutsideLiveScope(repositoryPath: string,): boolean {
  if (repositoryPath.startsWith('package-paused/',) || repositoryPath.startsWith('package-deprecated/',))
    return true;
  if (HISTORICAL_PREFIXES.some(function hasPrefix(prefix,) {
    return repositoryPath.startsWith(prefix,);
  },))
    return true;
  if (repositoryPath.startsWith('dist/',) || repositoryPath.includes('/node_modules/',))
    return true;
  if (EXCLUDED_PARTS.some(function hasPart(part,) {
    return repositoryPath.includes(part,);
  },))
    return true;
  // Dated package records keep their original wording.
  return repositoryPath.startsWith('package/',) && holdsIsoDate(repositoryPath,);
}

/**
 Whether a path carries a `YYYY-MM-DD` date.

 @param text - text to inspect

 @returns true when ten consecutive characters look like a date
 */
function holdsIsoDate(text: string,): boolean {
  for (let start = 0; (start + 10) <= text.length; start += 1) {
    /**
     The window of ten characters.
     */
    const window = text.slice(start, start + 10,);
    if ((window[4] === '-') && (window[7] === '-')
      && window.slice(0, 4,)
        .split('',)
        .every(isDigit,)
      && window.slice(5, 7,)
        .split('',)
        .every(isDigit,)
      && window.slice(8, 10,)
        .split('',)
        .every(isDigit,))
      return true;
  }
  return false;
}

/**
 Whether one character is an ASCII digit.

 @param character - character to test

 @returns true for `0` to `9`
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 The target name written on one BUILD line, or the empty string when the line names none.

 @param line - one line of a BUILD file

 @returns the quoted name, or empty
 */
function targetNameOnLine(line: string,): string {
  /**
   Position of the `name` field.
   */
  const at = line.indexOf('name',);
  if (at === (-1))
    return '';
  /**
   Position of the `=` after it.
   */
  const equals = line.indexOf('=', at + 4,);
  if (equals === (-1))
    return '';
  /**
   Position of the opening quote.
   */
  const open = line.indexOf('"', equals + 1,);
  /**
   Position of the single opening quote.
   */
  const single = line.indexOf('\'', equals + 1,);
  if ((open === (-1)) && (single === (-1)))
    return '';
  /**
   Whether the name uses single quotes.
   */
  const singleQuoted = (single !== (-1)) && ((open === (-1)) || (single < open));
  /**
   The quote character.
   */
  const quote = singleQuoted ? '\'' : '"';
  /**
   Position of the opening quote.
   */
  const start = (singleQuoted ? single : open) + 1;
  /**
   Position of the closing quote.
   */
  const end = line.indexOf(quote, start,);
  return end === (-1) ? '' : line.slice(start, end,);
}

/**
 Every target address and kind a committed BUILD file declares.

 @param repositoryPath - repository-relative path of the BUILD file

 @param text - its text

 @returns target address to target kind
 */
function targetsOfBuildFile({
  repositoryPath,
  text,
}: {
  readonly repositoryPath: string;
  readonly text: string;
},): ReadonlyMap<string, string> {
  /**
   Targets found in this file.
   */
  const targets = new Map<string, string>();
  /**
   Package path before the file name, empty for the root BUILD.
   */
  const packagePath = repositoryPath.endsWith('/BUILD',)
    ? repositoryPath.slice(0, -'/BUILD'.length,)
    : '';
  /**
   The top-level declaration whose block is being read.
   */
  let currentKind = '';
  for (const line of text.split('\n',)) {
    if ((!line.startsWith(' ',)) && (!line.startsWith('\t',)) && (line !== '')) {
      /**
       Position of the opening parenthesis of a top-level declaration.
       */
      const open = line.indexOf('(',);
      currentKind = (open === (-1)) ? '' : line.slice(0, open,)
        .trim();
      /**
       Name on an inline declaration, such as `files(name="sources", ...)`.
       */
      const inlineName = targetNameOnLine(line,);
      if ((currentKind !== '') && (inlineName !== '')) {
        const address = packagePath === '' ? `//:${inlineName}` : `//${packagePath}:${inlineName}`;
        targets.set(address, currentKind,);
      }
      continue;
    }
    if (currentKind === '')
      continue;
    /**
     Name on a block's field line.
     */
    const name = targetNameOnLine(line,);
    if (name === '')
      continue;
    const address = packagePath === '' ? `//:${name}` : `//${packagePath}:${name}`;
    targets.set(address, currentKind,);
  }
  return targets;
}

//endregion Reading BUILD targets

//region Reading commands

/**
 Whether a character can continue a command word.

 @param character - character after `pants`

 @returns true when `pants` there is part of a longer word
 */
function isWordCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-');
}

/**
 Skips whitespace and command separators from one position, returning the next word.

 @param text - file text

 @param from - position to read from

 @returns the next word and the position just past it
 */
function nextWord({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): {
  readonly word: string;
  readonly end: number
} {
  /**
   Position of the next unread character.
   */
  const state = { cursor: from, };
  while (state.cursor < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[state.cursor] ?? '';
    if ((character !== ' ') && (character !== '\t') && (character !== '\n') && (character !== '\r'))
      break;
    state.cursor += 1;
  }
  /**
   Position where the word starts.
   */
  const start = state.cursor;
  while (state.cursor < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[state.cursor] ?? '';
    if ((character === ' ') || (character === '\t') || (character === '\n') || (character === '\r'))
      break;
    state.cursor += 1;
  }
  return {
    word: text.slice(start, state.cursor,),
    end: state.cursor,
  };
}

/**
 Whether a word is a concrete target address of the form `//package/path:target` or `//:target`.

 @param word - candidate word

 @returns true when every character is allowed and it names a target
 */
function isConcreteAddress(word: string,): boolean {
  if (!word.startsWith('//',))
    return false;
  /**
   Position of the colon that separates the package path from the target name.
   */
  const colon = word.indexOf(':', 2,);
  if ((colon === (-1)) || (colon === (word.length - 1)))
    return false;
  for (const character of word) {
    if (!ADDRESS_CHARACTERS.includes(character,))
      return false;
  }
  return true;
}

/**
 One Pants goal and target address a file text names.
 */
type CommandReference = {
  readonly goal: string;
  readonly address: string;
};

/**
 Every concrete Pants command reference in one file's text.

 @param text - file text

 @returns goal and target address pairs in order
 */
function commandReferencesOf(text: string,): readonly CommandReference[] {
  /**
   References found so far.
   */
  const found: CommandReference[] = [];
  /**
   Position searched from.
   */
  let cursor = 0;
  while (cursor < text.length) {
    /**
     Position of the next `pants` word.
     */
    const at = text.indexOf('pants', cursor,);
    if (at === (-1))
      break;
    cursor = at + 'pants'.length;
    /**
     Character before `pants`, empty at the start.
     */
    const before = at === 0 ? '' : text.charAt(at - 1,);
    /**
     Character after `pants`.
     */
    const after = text.charAt(cursor,);
    if (((before !== '') && isWordCharacter(before,)) || ((after !== '') && isWordCharacter(after,))
      || ((after !== ' ') && (after !== '\t') && (after !== '\n')))
      continue;
    /**
     Position to read the command's words from.
     */
    let position = cursor;
    /**
     Goal found after the options, empty until one is found.
     */
    let goal = '';
    while (position < text.length) {
      /**
       The next word.
       */
      const {
        word,
        end,
      } = nextWord({
        text,
        from: position,
      },);
      if (word === '')
        break;
      if ((!word.startsWith('-',)) && CHECKED_GOALS.has(word,)) {
        goal = word;
        position = end;
        break;
      }
      // A command runs to the end of its line or command separator; another `pants` starts another command.
      if (word.startsWith('-',) || ['&&', '||', ';',].includes(word,)) {
        position = end;
        continue;
      }
      break;
    }
    if (goal === '')
      continue;
    /**
     Position of the target after whitespace following the goal.
     */
    let targetStart = position;
    while (targetStart < text.length) {
      /**
       The character at the target start.
       */
      const character = text[targetStart] ?? '';
      if ((character !== ' ') && (character !== '\t') && (character !== '\n') && (character !== '\r'))
        break;
      targetStart += 1;
    }
    /**
     Position just past the target address characters.
     */
    let targetEnd = targetStart;
    while ((targetEnd < text.length) && ADDRESS_CHARACTERS.includes(text[targetEnd] ?? '',))
      targetEnd += 1;
    /**
     The target address after the goal.
     */
    const address = text.slice(targetStart, targetEnd,);
    if (isConcreteAddress(address,))
      found.push({
        goal,
        address,
      },);
  }
  return found;
}

//endregion Reading commands

//region Scanning the live scope

/**
 Tracked repository paths Git lists.

 @returns repository-relative paths
 */
function trackedPaths(): readonly string[] {
  /**
   What Git answered.
   */
  const listing = spawnSync(
    'git',
    [
      '-C',
      REPOSITORY_ROOT,
      'ls-files',
      '-z',
      '--',
      EXCLUDE_GAMES,
    ],
    {
      encoding: 'utf8',
      maxBuffer: 67_108_864,
    },
  );
  if (listing.status !== 0)
    throw new Error(`git ls-files failed: ${listing.stderr}`,);
  return listing.stdout.split('\0',)
    .filter(function isPath(path,) {
      return path !== '';
    },);
}

/**
 One goal paired with a target whose committed BUILD entry does not take it.
 */
type Violation = {
  readonly path: string;
  readonly goal: string;
  readonly address: string;
  readonly kind: string;
};

/**
 Whether a target kind takes a checked goal.

 @param kind - BUILD target kind

 @param goal - Pants goal

 @returns true when the goal takes that kind
 */
function goalTakesKind({
  kind,
  goal,
}: {
  readonly kind: string;
  readonly goal: string;
},): boolean {
  if (goal === 'export-codegen')
    return EXPORT_CODEGEN_KINDS.has(kind,);
  if (goal === 'run')
    return RUN_KINDS.has(kind,);
  return true;
}

/**
 Scans tracked live files against the committed BUILD target kinds.

 @returns every incompatible goal and target pair
 */
async function findViolations(): Promise<readonly Violation[]> {
  /**
   Tracked live paths.
   */
  const paths = trackedPaths()
    .filter(function inScope(path,) {
      return !isOutsideLiveScope(path,);
    },);
  /**
   Every target address's committed kind.
   */
  const targets = new Map<string, string>();
  /**
   Every live BUILD path.
   */
  const buildPaths = paths.filter(function isBuild(path,) {
    return (path.endsWith('/BUILD',)) || (path === 'BUILD');
  },);
  /**
   Every other live path.
   */
  const otherPaths = paths.filter(function isNotBuild(path,) {
    return !buildPaths.includes(path,);
  },);
  /**
   The violations found so far.
   */
  const violations: Violation[] = [];
  for (const [batchPaths, readBuilds,] of [
    [buildPaths, true,],
    [otherPaths, false,],
  ] as const) {
    for (let offset = 0; offset < batchPaths.length; offset += READ_BATCH_SIZE) {
      /**
       One batch of paths.
       */
      const batch = batchPaths.slice(offset, offset + READ_BATCH_SIZE,);
      /**
       Texts of the batch.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- files are read side by side in bounded batches, so one open-file limit is never crossed
      const texts = await Promise.all(batch.map(async function readOne(path,) {
        try {
          return {
            path,
            text: await readFile(join(REPOSITORY_ROOT, path,), 'utf8',),
          };
        }
        catch (error) {
          if ((Error.isError(error,)) && ('code' in error) && (error.code === 'EISDIR'))
            return {
              path,
              text: '',
            };
          throw error;
        }
      },),);
      for (const {
        path,
        text,
      } of texts) {
        if (text.includes('\0',))
          continue;
        if (readBuilds) {
          for (const [address, kind,] of targetsOfBuildFile({
            repositoryPath: path,
            text,
          },))
            targets.set(address, kind,);
          continue;
        }
        for (const reference of commandReferencesOf(text,)) {
          /**
           The committed kind of the referenced target, absent for an example target no BUILD declares.
           */
          const kind = targets.get(reference.address,);
          if (kind === undefined)
            continue;
          if (goalTakesKind({
            kind,
            goal: reference.goal,
          },))
            continue;
          violations.push({
            path,
            goal: reference.goal,
            address: reference.address,
            kind,
          },);
        }
      }
    }
  }
  return violations;
}

//endregion Scanning the live scope

await describe({
  name: '',
  children: [
    it({
      name: 'every live page, rule file, unit template, workflow and source string pairs each Pants goal with a target kind that takes it',
      fn: async () => {
        /**
         Every incompatible pair found in the live scope.
         */
        const violations = await findViolations();
        expect(
          violations.map(function lineOf(violation,) {
            return `${violation.path}: \`${violation.goal}\` does not take ${violation.address} (${violation.kind})`;
          },),
        ).toEqual([],);
      },
      timeout: 120_000,
    },),
  ],
},);
