/**
 The site-publish workflow against the tasks it calls.

 The workflow (`.github/workflows/site-publish.yml`) and this package's publish tasks were written by two separate
 rounds against one design, and nothing compared them: the `aws` job ran `publish:aws -- --build <id>` while that
 task refuses to run without `--bucket` and `--release-assets`, every artifact carried the build from a folder the
 build never writes, the sweep's report was uploaded from a folder the sweep never writes, and the package's task
 list was not declared in a file the workflow's runner read. Each of those stops the first real publish, which is
 the owner's, so this suite makes the comparison instead: it reads the workflow and asserts, call by call, the
 options the called task requires, the task file the CLI loads, and the files each job hands the next.

 Where a requirement can be read from the task's own code it is read from there rather than restated here, so a task
 that gains a required option reddens this suite. `publish:aws` goes further: its own parser is imported from the built
 artifact and run against a complete call and against the same call with one flag removed, which is what proves the
 reading below finds exactly what that parser enforces.

 The package's task definitions are read from its own `BUILD`, which holds the scripts the workflow runs and the
 task names its Pants target addresses spell with dots, so this suite reads both the package's target list and the
 workflow's invocations.

 Every assertion carries the sentence a failure should print, because the harness reports a thrown error's message
 and takes no second argument to `expect`. The readers use string scans rather than regular expressions: the
 workflow is a file this suite reads in one pass, and `no-restricted-syntax/no-regex` asks a reader for a scan or a
 parser rather than a pattern.

 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path/posix';
import { fileURLToPath, } from 'node:url';
import { isDeepStrictEqual, } from 'node:util';

import {
  UsageError,
  awsPublishOptions,
} from '../dist/final/node/index.mjs';

//region Where the two sides live

/**
 The folder of the package this suite belongs to, which every path in the task sources is written against.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 The repository root, four folders above this suite.
 */
const REPOSITORY_FOLDER = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The built tree every publish task reads, as the workflow spells it.

 Each publish task resolves `dist` against the package folder (`publish/manifest-task.ts` `DEFAULT_DIST_DIR`,
 `publish/aws-task.ts` `PACKAGE_ROOT`), and a Pants package target or direct node program resolves its script from
 that same package folder, so a tree one job hands another has the same path on both sides.
 */
const SITE_TREE = join(
  'package',
  'ssg',
  'aquati.cat',
  'dist',
);

/**
 The workflow this suite reads.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_FOLDER,
  '.github',
  'workflows',
  'site-publish.yml',
);

/**
 The program the workflow's release job runs, which packs the archive.
 */
const RELEASE_PROGRAM_PATH = join(
  REPOSITORY_FOLDER,
  'package',
  'monorepo-task',
  'core-exec',
  'src',
  'site-publish-create-release.ts',
);

/**
 The workflow's whole text, read once.
 */
const workflowText = await readFile(
  WORKFLOW_PATH,
  'utf8',
);

/**
 The characters a flag word is written with after its two dashes.
 */
const FLAG_WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz-';

/**
 The characters a workflow key, an input name or a task name is written with.
 */
const KEY_WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789-';

/**
 The Pants invocation of a generated package target, as the workflow writes it.
 */
const EXPORT_CODEGEN_PREFIX = 'pants --no-pantsd export-codegen //package/ssg/aquati.cat:';

/**
 The Pants invocation of a node script with runtime arguments, as the workflow writes it.
 */
const RUN_NODE_PREFIX = 'pants --no-pantsd run //:node -- ';

/**
 The prefix the workflow spells a package script path with from the repository root.
 */
const PACKAGE_SCRIPT_PREFIX = 'package/ssg/aquati.cat/';

/**
 The `with:` key of a step, at the depth dprint gives it.
 */
const WITH_KEY_LINE = '      with:';

/**
 The depth an input of a step's `with:` block stands at.
 */
const INPUT_KEY_DEPTH = 8;

//endregion Where the two sides live

//region Reading text without a pattern

/**
 Counts the spaces a line starts with.

 @param line - the line to read

 @returns how many spaces stand before its first other character
 */
function leadingSpaces(line: string,): number {
  /**
   The spaces counted so far.
   */
  let count = 0;
  while (line[count] === ' ') count += 1;
  return count;
}

/**
 Whether a word holds only characters it may hold, and holds some.

 @param text - the word to read

 @param allowed - every character the word may hold

 @returns true when the word is not empty and holds nothing else
 */
function isWordOf({
  text,
  allowed,
}: {
  readonly text: string;
  readonly allowed: string;
},): boolean {
  if (text === '') return false;
  for (const character of text) {
    if (!allowed.includes(character,)) return false;
  }
  return true;
}

/**
 Reads the words of one line of text, which are separated by single spaces.

 @param text - the text to split

 @returns the words, in order, with no empty word
 */
function wordsOf({ text }: { readonly text: string; },): readonly string[] {
  return text.split(' ',)
    .filter(function isWord(word,) {
      return word !== '';
    },);
}

/**
 Reads the quoted word that stands after one anchor in a module's text.

 @param source - the module's text

 @param anchor - the text that introduces the word

 @param absentMessage - what the failure says when the anchor or its quotes are absent, naming the rule the
 module broke

 @returns the word between the quotes after the anchor

 @throws Error with absentMessage when the anchor or its closing quote is absent
 */
function quotedAfter({
  source,
  anchor,
  absentMessage,
}: {
  readonly source: string;
  readonly anchor: string;
  readonly absentMessage: string;
},): string {
  /**
   Where the anchor stands, or -1 when it is absent.
   */
  const at = source.indexOf(anchor,);
  if (at === (-1)) throw new Error(absentMessage,);
  /**
   Where the word inside the quotes starts.
   */
  const from = at + anchor.length;
  /**
   Where it ends.
   */
  const to = source.indexOf('\'', from,);
  if (to === (-1)) throw new Error(absentMessage,);
  return source.slice(
    from,
    to,
  );
}

//endregion Reading text without a pattern

//region Assertions that carry their reason

/**
 Fails the test with the sentence a reader needs, when the condition does not hold.

 @param condition - what must be true

 @param message - what was compared, and why it must hold

 @throws Error when the condition is false
 */
function requireTrue({
  condition,
  message,
}: {
  readonly condition: boolean;
  readonly message: string;
},): void {
  if (!condition) throw new Error(message,);
}

/**
 Fails the test unless two values are deeply equal, printing both and the reason.

 @param actual - what the workflow or a module says

 @param expected - what it must say

 @param message - what was compared, and why it must hold

 @throws Error when the two differ
 */
function requireEqual({
  actual,
  expected,
  message,
}: {
  readonly actual: unknown;
  readonly expected: unknown;
  readonly message: string;
},): void {
  if (!isDeepStrictEqual(
    actual,
    expected,
  )) {
    throw new Error(
      `${message}. It has ${JSON.stringify(actual,)} and must have ${JSON.stringify(expected,)}.`,
    );
  }
}

/**
 Fails the test unless a list holds one value, printing the list and the reason.

 @param list - what the workflow or a module says

 @param item - what the list must hold

 @param message - what was compared, and why it must hold

 @throws Error when the list does not hold the value
 */
function requireIncludes({
  list,
  item,
  message,
}: {
  readonly list: readonly string[];
  readonly item: string;
  readonly message: string;
},): void {
  if (!list.includes(item,)) {
    throw new Error(
      `${message}. It holds ${JSON.stringify(list,)} and must hold ${JSON.stringify(item,)}.`,
    );
  }
}

/**
 Runs one call and answers what it threw, or undefined when it returned.

 @param call - the call expected to throw

 @returns the thrown value, or undefined when the call returned
 */
function thrownBy({ call }: { readonly call: () => void; },): unknown {
  try {
    call();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Assertions that carry their reason

//region Reading a task's own option contract

/**
 One flag a task refuses to run without, and the source text that proves the refusal is still there.

 The text is matched, not the line number: a moved guard keeps this row alive, and a deleted one fails it.
 */
type GuardFlag = {
  readonly flag: string;
  readonly module: string;
  readonly text: string;
};

/**
 What one task the workflow calls needs from its caller.

 `optionsModule` is empty only for a task that reads no option at all.
 */
type TaskContract = {
  readonly task: string;
  readonly optionsModule: string;
  readonly accepts: 'spec-map' | 'flag-literals' | 'none';
  readonly requiredByRequireOption: readonly string[];
  readonly requiredByGuard: readonly GuardFlag[];
};

/**
 The contract of every task the workflow calls, read from the module that states it.

 A publish task states an option it refuses to run without through `requireOption`, and the options it accepts
 through its own spec map (`parseOptions`); the sweep states them as the flag words its reader looks for; the Caddy
 block suite reads no flag and takes one optional positional path.
 */
const TASK_CONTRACTS: readonly TaskContract[] = [
  {
    task: 'publish:manifest',
    optionsModule: 'publish/manifest-task.ts',
    accepts: 'spec-map',
    requiredByRequireOption: ['--build',],
    requiredByGuard: [],
  },
  {
    task: 'publish:verify',
    optionsModule: 'publish/verify-task.ts',
    accepts: 'spec-map',
    // `--base` is refused inside the assertions rather than at the parse, because `--only-content` runs without it.
    requiredByRequireOption: ['--build',],
    requiredByGuard: [
      {
        flag: '--base',
        module: 'publish/verify-remote.ts',
        text: 'no --base was given',
      },
    ],
  },
  {
    task: 'publish:aws',
    optionsModule: 'publish/aws-publish.ts',
    accepts: 'spec-map',
    requiredByRequireOption: [
      '--build',
      '--bucket',
      '--release-assets',
    ],
    requiredByGuard: [],
  },
  {
    task: 'publish:fastly',
    optionsModule: 'publish/fastly-task.ts',
    accepts: 'spec-map',
    requiredByRequireOption: ['--build',],
    requiredByGuard: [],
  },
  {
    task: 'test:sweep',
    optionsModule: 'sweep/read-the-sweep-command-line.ts',
    accepts: 'flag-literals',
    requiredByRequireOption: [],
    requiredByGuard: [
      {
        flag: '--dist',
        module: 'sweep/read-the-sweep-command-line.ts',
        text: '--dist names the built tree to sweep',
      },
    ],
  },
  {
    task: 'test:caddy-block',
    optionsModule: '',
    accepts: 'none',
    requiredByRequireOption: [],
    requiredByGuard: [],
  },
];

/**
 Reads one file of the package, by its path from the package folder.

 @param path - package-relative path of the file to read

 @returns the file's text
 */
async function packageModuleText(path: string,): Promise<string> {
  return await readFile(
    join(
      PACKAGE_FOLDER,
      path,
    ),
    'utf8',
  );
}

/**
 Reads the flags a module states through `requireOption`, which is how a task refuses to run without one.

 The flag is the one written after each `requireOption({` and before that call's closing bracket, so a flag a module
 only mentions in a message is not read.

 @param source - the module's text

 @returns the flags, in source order
 */
function requiredFlagsOf(source: string,): readonly string[] {
  /**
   Every flag read so far.
   */
  const flags: string[] = [];
  /**
   The call each reading starts after.
   */
  const anchor = 'requireOption({';
  /**
   The text that introduces the flag inside that call.
   */
  const introducer = 'flag: \'';
  /**
   How far past the call's start its flag may stand.
   */
  const window = 300;
  for (let at = source.indexOf(anchor,); at !== (-1); at = source.indexOf(anchor, at + anchor.length,)) {
    /**
     Where this call names its flag, or -1 when the next call's flag came first.
     */
    const introduced = source.indexOf(introducer, at,);
    if (introduced === (-1)) break;
    /**
     How far past the call's start its flag stands.
     */
    const distance = introduced - at;
    if (distance > window) continue;
    /**
     Where the flag's own text starts.
     */
    const from = introduced + introducer.length;
    /**
     Where it ends.
     */
    const to = source.indexOf('\'', from,);
    if (to === (-1)) break;
    flags.push(source.slice(
      from,
      to,
    ),);
  }
  return flags;
}

/**
 Reads the flags a module's own `parseOptions` spec map declares.

 The map is the region from its `_OPTIONS: ReadonlyMap` declaration to the `new Map([` block's close, which is the
 `],` that starts its own line, and a flag is a quoted word starting with two dashes inside that region.

 @param source - the module's text

 @returns the flags, in source order
 */
function specMapFlagsOf(source: string,): readonly string[] {
  /**
   Where the map's declaration starts, or -1 when the module declares none.
   */
  const declared = source.indexOf('_OPTIONS: ReadonlyMap',);
  if (declared === (-1)) return [];
  /**
   Where the map's own entries start.
   */
  const opened = source.indexOf('new Map([', declared,);
  /**
   Where they end: the map's own close stands at the start of a line, while each flag's array closes deeper.
   */
  const closed = opened === (-1) ? -1 : source.indexOf('\n],', opened,);
  if ((opened === (-1)) || (closed === (-1))) return [];
  return quotedFlagsOf({ text: source.slice(
    opened,
    closed,
  ), },);
}

/**
 Reads the flag words a module looks for on its command line.

 @param source - the module's text

 @returns the flags, in source order
 */
function lookedForFlagsOf(source: string,): readonly string[] {
  /**
   Every flag read so far.
   */
  const flags: string[] = [];
  /**
   The text that introduces a flag inside a reader's own call.
   */
  const introducer = 'flag: \'';
  for (let at = source.indexOf(introducer,); at !== (-1); at = source.indexOf(introducer, at + introducer.length,)) {
    /**
     Where the flag's own text starts.
     */
    const from = at + introducer.length;
    /**
     Where it ends.
     */
    const to = source.indexOf('\'', from,);
    if (to === (-1)) break;
    /**
     The word between the quotes.
     */
    const word = source.slice(
      from,
      to,
    );
    if (word.startsWith('--',)) flags.push(word,);
  }
  return flags;
}

/**
 Reads every quoted flag word in one region of a module's text.

 @param text - the region to read

 @returns each word between a quote that introduces a flag and the quote that closes it, in source order
 */
function quotedFlagsOf({ text }: { readonly text: string; },): readonly string[] {
  /**
   Every flag read so far.
   */
  const flags: string[] = [];
  /**
   The quote and dashes that introduce a flag.
   */
  const introducer = '\'--';
  for (let at = text.indexOf(introducer,); at !== (-1); at = text.indexOf(introducer, at + 1,)) {
    /**
     Where the flag's own text starts.
     */
    const from = at + 1;
    /**
     Where it ends.
     */
    const to = text.indexOf('\'', from,);
    if (to === (-1)) break;
    flags.push(text.slice(
      from,
      to,
    ),);
    at = to;
  }
  return flags;
}

/**
 Reads the flags one task accepts, from the place its own code states them.

 @param contract - the task whose module is read

 @returns the accepted flags, in the order the module states them
 */
async function acceptedFlagsOf(contract: TaskContract,): Promise<readonly string[]> {
  if (contract.accepts === 'none') return [];
  const source = await packageModuleText(contract.optionsModule,);
  return contract.accepts === 'spec-map' ? specMapFlagsOf(source,) : lookedForFlagsOf(source,);
}

//endregion Reading a task's own option contract

//region Reading the workflow

/**
 One step of the workflow, as its own lines.
 */
type WorkflowStep = {
  readonly job: string;
  readonly lines: readonly string[];
};

/**
 Marks a workflow line that opens no job.
 */
const LINE_OPENS_NO_JOB: unique symbol = Symbol('workflow line opens no job',);

/**
 Reads the job key a line opens, when it opens one.

 A job is a two-space key under `jobs:` whose name is lowercase letters, digits and dashes.

 @param line - the line to read

 @returns the job's name, or {@link LINE_OPENS_NO_JOB} when the line opens no job
 */
function jobOfLine({ line }: { readonly line: string; },): string | typeof LINE_OPENS_NO_JOB {
  /**
   Whether the line is indented exactly as a job key is.
   */
  const indented = leadingSpaces(line,) === 2;
  if (!indented) return LINE_OPENS_NO_JOB;
  if (!line.endsWith(':',)) return LINE_OPENS_NO_JOB;
  /**
   The name between the line's indentation and its colon.
   */
  const name = line.slice(
    2,
    -1,
  );
  return isWordOf({
    text: name,
    allowed: KEY_WORD_CHARACTERS,
  },)
    ? name
    : LINE_OPENS_NO_JOB;
}

/**
 Marks the reader standing between steps, with no step open.
 */
const NO_STEP_OPEN: unique symbol = Symbol('workflow reader stands between steps',);

/**
 Splits the workflow into its steps, each keeping the job it belongs to.

 Only what this suite reads is parsed: a job is a two-space key under `jobs:`, and a step starts with a four-space
 `- ` line. A line inside a step body that starts with a dash is indented deeper and stays with its step.

 @param workflow - the workflow's text

 @returns every step, in file order
 */
function stepsOf({ workflow }: { readonly workflow: string; },): readonly WorkflowStep[] {
  /**
   Every step read so far.
   */
  const steps: WorkflowStep[] = [];
  /**
   The job the lines being read belong to.
   */
  let job = '';
  /**
   Whether the reader has passed the `jobs:` key.
   */
  let insideJobs = false;
  /**
   The lines of the step being read, or {@link NO_STEP_OPEN} between steps.
   */
  let current: string[] | typeof NO_STEP_OPEN = NO_STEP_OPEN;
  /**
   Closes the step being read, when one is open.
   */
  function closeStep(): void {
    if (current === NO_STEP_OPEN) return;
    steps.push({
      job,
      lines: current,
    },);
    current = NO_STEP_OPEN;
  }
  for (const line of workflow.split('\n',)) {
    if (line === 'jobs:') {
      insideJobs = true;
      continue;
    }
    if (!insideJobs) continue;
    /**
     The job name this line opens, when it opens one.
     */
    const opened = jobOfLine({ line, },);
    if (opened !== LINE_OPENS_NO_JOB) {
      closeStep();
      job = opened;
      continue;
    }
    if (line.startsWith('    - ',)) {
      closeStep();
      current = [line,];
      continue;
    }
    if (current !== NO_STEP_OPEN) current.push(line,);
  }
  closeStep();
  return steps;
}

/**
 Removes the quotes YAML and the shell need, so a compared value is the value.

 @param value - a value as the workflow spells it

 @returns the value without one pair of surrounding quotes
 */
function unquoted(value: string,): string {
  if ((value.startsWith('"',) && value.endsWith('"',)) || (value.startsWith('\'',) && value.endsWith('\'',))) {
    return value.slice(
      1,
      -1,
    );
  }
  return value;
}

/**
 Marks a line of a `with:` block that opens no input.
 */
const LINE_OPENS_NO_INPUT: unique symbol = Symbol('with-block line opens no input',);

/**
 Reads one input of a step's `with:` block, when a line opens one.

 @param line - the line to read

 @returns the input's name and its value, or {@link LINE_OPENS_NO_INPUT} when the line opens no input
 */
function inputOfLine(
  { line }: { readonly line: string; },
): { readonly name: string; readonly value: string } | typeof LINE_OPENS_NO_INPUT {
  if (leadingSpaces(line,) !== INPUT_KEY_DEPTH) return LINE_OPENS_NO_INPUT;
  /**
   The line after its indentation.
   */
  const rest = line.slice(INPUT_KEY_DEPTH,);
  /**
   Where the input's name ends.
   */
  const colon = rest.indexOf(': ',);
  if (colon === (-1)) return LINE_OPENS_NO_INPUT;
  /**
   The name before the colon.
   */
  const name = rest.slice(
    0,
    colon,
  );
  if (!isWordOf({
    text: name,
    allowed: KEY_WORD_CHARACTERS,
  },)) return LINE_OPENS_NO_INPUT;
  return {
    name,
    value: rest.slice(colon + 2,),
  };
}

/**
 Marks the reader standing outside any block scalar of a `with:` block.
 */
const NO_BLOCK_SCALAR_OPEN: unique symbol = Symbol('with-block reader stands outside scalar',);

/**
 Reads the `with:` inputs of one step.

 @param step - the step to read

 @returns each input by name, or an empty map when the step has no `with:` block
 */
function withFieldsOf({ step }: { readonly step: WorkflowStep; },): ReadonlyMap<string, string> {
  /**
   Every input read so far.
   */
  const fields = new Map<string, string>();
  /**
   Where the `with:` block starts, or -1 when the step has none.
   */
  const opensAt = step.lines.indexOf(WITH_KEY_LINE,);
  if (opensAt === (-1)) return fields;
  /**
   The input name a block scalar belongs to, while one is being read.
   */
  let blockName: string | typeof NO_BLOCK_SCALAR_OPEN = NO_BLOCK_SCALAR_OPEN;
  /**
   The lines of that block scalar.
   */
  let blockLines: string[] = [];
  /**
   Closes the block scalar being read, when one is open.
   */
  function closeBlock(): void {
    if (blockName === NO_BLOCK_SCALAR_OPEN) return;
    fields.set(
      blockName,
      blockLines.join('\n',),
    );
    blockName = NO_BLOCK_SCALAR_OPEN;
    blockLines = [];
  }
  for (let index = opensAt + 1; index < step.lines.length; index += 1) {
    /**
     The line being read.
     */
    const line = step.lines[index] ?? '';
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    // A block scalar's own lines stand deeper than its key, and a blank or comment line inside one belongs to it.
    if ((blockName !== NO_BLOCK_SCALAR_OPEN)
      && ((trimmed === '') || trimmed.startsWith('#',) || (leadingSpaces(line,) > INPUT_KEY_DEPTH))) {
      blockLines.push(trimmed,);
      continue;
    }
    closeBlock();
    /**
     The input this line opens, when it opens one.
     */
    const input = inputOfLine({ line, },);
    if (input !== LINE_OPENS_NO_INPUT) {
      if (input.value === '|') {
        blockName = input.name;
        continue;
      }
      fields.set(
        input.name,
        unquoted(input.value,),
      );
      continue;
    }
    if ((trimmed === '') || trimmed.startsWith('#',)) continue;
    break;
  }
  closeBlock();
  return fields;
}

/**
 Marks a step that has no line for the key asked about.
 */
const STEP_HAS_NO_SUCH_KEY: unique symbol = Symbol('workflow step has no line for the key',);

/**
 What a report calls a step that has no `name`.
 */
const UNNAMED_STEP_LABEL = 'unnamed';

/**
 Reads the value of one step-level key, such as `uses`, `name` or `run`.

 A step's first key shares the line with its dash (`    - name: ...`) and every later one is indented six spaces, so
 both spellings are read here and the deeper keys of a `with:` or `run:` block are left to their own reader.

 @param step - the step to read

 @param key - the key whose line is read

 @returns the value, or {@link STEP_HAS_NO_SUCH_KEY} when the step has no such line
 */
function stepValueOf({
  step,
  key,
}: {
  readonly step: WorkflowStep;
  readonly key: string;
},): string | typeof STEP_HAS_NO_SUCH_KEY {
  /**
   The key written on the line that opens the step.
   */
  const withDash = `    - ${key}: `;
  /**
   The key written on a later line of the step.
   */
  const later = `      ${key}: `;
  for (const line of step.lines) {
    if (line.startsWith(withDash,)) return unquoted(line.slice(withDash.length,).trim(),);
    if (line.startsWith(later,)) return unquoted(line.slice(later.length,).trim(),);
  }
  return STEP_HAS_NO_SUCH_KEY;
}

/**
 One artifact a job uploads or downloads.
 */
type ArtifactMove = {
  readonly job: string;
  readonly action: 'upload' | 'download';
  readonly name: string;
  /**
   The `path` input, absent when the step names none.
   */
  readonly path?: string;
  readonly stepName: string;
};

/**
 Collects every artifact move of the workflow, in file order.

 @param steps - the workflow's steps

 @returns each move, in file order
 */
function artifactMovesOf({ steps }: { readonly steps: readonly WorkflowStep[]; },): readonly ArtifactMove[] {
  /**
   Every move read so far.
   */
  const moves: ArtifactMove[] = [];
  for (const step of steps) {
    /**
     The action the step runs, when it runs one.
     */
    const uses = stepValueOf({
      step,
      key: 'uses',
    },);
    if (uses === STEP_HAS_NO_SUCH_KEY) continue;
    /**
     Whether the step uploads, when it is an artifact action at all.
     */
    const uploads = uses.includes('upload-artifact',);
    /**
     Whether the step downloads an artifact instead of uploading one.
     */
    const downloads = uses.includes('download-artifact',);
    /**
     Whether the step touches an artifact at all.
     */
    const movesArtifact = uploads || downloads;
    if (!movesArtifact) continue;
    /**
     The step's `with:` inputs.
     */
    const fields = withFieldsOf({ step, },);
    /**
     The artifact name this move names.
     */
    const name = fields.get('name',);
    if (name === undefined) continue;
    /**
     The step's `path` input, when it names one.
     */
    const path = fields.get('path',);
    /**
     The step's `name`, when it has one.
     */
    const stepName = stepValueOf({
      step,
      key: 'name',
    },);
    moves.push({
      job: step.job,
      action: uploads ? 'upload' : 'download',
      name,
      ...(path === undefined ? {} : { path, }),
      stepName: stepName === STEP_HAS_NO_SUCH_KEY ? UNNAMED_STEP_LABEL : stepName,
    },);
  }
  return moves;
}

/**
 One call of this package's tasks, as the workflow writes it.
 */
type Invocation = {
  readonly job: string;
  readonly task: string;
  readonly words: readonly string[];
  readonly line: string;
  /**
   Position of the step that makes this call among the workflow's steps, so a step earlier in the same job can be
   found by its own position.
   */
  readonly stepIndex: number;
};

/**
 Reads every call of this package's tasks the workflow makes.

 A generated target is called as `pants --no-pantsd export-codegen //package/ssg/aquati.cat:<target>`, where the
 target spells the task name with dots; a task that needs runtime arguments is called as
 `pants --no-pantsd run //:node -- package/ssg/aquati.cat/<script> <words>`.

 @param steps - the workflow's steps

 @param scriptTasks - the task each package-relative node script belongs to

 @returns each call, in file order
 */
function invocationsOf({
  steps,
  scriptTasks,
}: {
  readonly steps: readonly WorkflowStep[];
  readonly scriptTasks: ReadonlyMap<string, string>;
},): readonly Invocation[] {
  /**
   Every call read so far.
   */
  const invocations: Invocation[] = [];
  for (const [stepIndex, step,] of steps.entries()) {
    for (const line of step.lines) {
      /**
       Whether this line calls a generated package target.
       */
      const targetAt = line.indexOf(EXPORT_CODEGEN_PREFIX,);
      if (targetAt !== (-1)) {
        /**
         The target name, with any trailing spaces removed.
         */
        const target = line.slice(targetAt + EXPORT_CODEGEN_PREFIX.length,)
          .trim()
          .split(' ',)[0] ?? '';
        invocations.push({
          job: step.job,
          task: target.replaceAll('.', ':',),
          words: [],
          line: line.trim(),
          stepIndex,
        },);
        continue;
      }
      /**
       Where this line runs a node script through the runnable system-binary target.
       */
      const runAt = line.indexOf(RUN_NODE_PREFIX,);
      if (runAt === (-1)) continue;
      /**
       Every word written after `--`.
       */
      const written = wordsOf({ text: line.slice(runAt + RUN_NODE_PREFIX.length,).trim(), },)
        .map(function withoutQuotes(word,) {
          return unquoted(word,);
        },);
      /**
       The same without the runtime's own flags, which stand before the script: a test file is started with a preload.
       */
      const words = written.slice(written.findIndex(function isNotRuntimeFlag(word,) {
        return !word.startsWith('--',);
      },),);
      /**
       The script word, which runs to the first space.
       */
      const scriptWord = words[0] ?? '';
      /**
       The package-relative script path the workflow names.
       */
      const script = scriptWord.startsWith(PACKAGE_SCRIPT_PREFIX,)
        ? scriptWord.slice(PACKAGE_SCRIPT_PREFIX.length,)
        : scriptWord;
      invocations.push({
        job: step.job,
        task: scriptTasks.get(script,) ?? script,
        words: words.slice(1,),
        line: line.trim(),
        stepIndex,
      },);
    }
  }
  return invocations;
}

/**
 Reads the flags among a call's words.

 @param words - everything written after the task name

 @returns the flags, in written order
 */
function flagsAmong({ words }: { readonly words: readonly string[]; },): readonly string[] {
  return words.filter(function isFlag(word,) {
    return word.startsWith('--',)
      && isWordOf({
        text: word.slice(2,),
        allowed: FLAG_WORD_CHARACTERS,
      },);
  },);
}

/**
 Marks a flag a call does not give a value: the flag is absent, or it is the last word.
 */
const FLAG_HAS_NO_VALUE: unique symbol = Symbol('task call gives the flag no value',);

/**
 Reads the value written after one flag.

 @param words - everything written after the task name

 @param flag - the flag whose value is read

 @returns the word after the flag, or {@link FLAG_HAS_NO_VALUE} when the flag is absent or last
 */
function valueOf({
  words,
  flag,
}: {
  readonly words: readonly string[];
  readonly flag: string;
},): string | typeof FLAG_HAS_NO_VALUE {
  /**
   Where the flag stands among the words, or -1 when it is absent.
   */
  const index = words.indexOf(flag,);
  if (index === (-1)) return FLAG_HAS_NO_VALUE;
  /**
   The word after the flag, which a call that ends on the flag does not have.
   */
  const next = words[index + 1];
  if (next === undefined) return FLAG_HAS_NO_VALUE;
  return next;
}

/**
 The workflow, split into the pieces this suite compares.
 */
const steps = stepsOf({ workflow: workflowText, },);

/**
 Every artifact the workflow uploads or downloads.
 */
const artifactMoves = artifactMovesOf({ steps, },);

//endregion Reading the workflow

//region Reading the programs a task runs

/**
 One program a task's own code starts, and the module that starts it.

 The module text is matched rather than the line number: a moved call keeps this row alive, and a deleted one fails it.
 */
type ProgramNeed = {
  readonly program: string;
  readonly module: string;
  readonly text: string;
};

/**
 The step that installs the repository's locked tools, as the workflow spells it.
 */
const REPO_TOOLS_ACTION = './.github/actions/repo-tools-setup';

/**
 The step that installs the Node and pnpm the lock names, as the workflow spells it.
 */
const PANTS_SETUP_ACTION = './.github/actions/pants-setup';

/**
 The dots a pnpm filter selector carries before or after a package name to take in its dependents or dependencies.
 */
const DEPENDENCY_DOTS = '...';

/**
 The programs the sweep starts, which its control starts too.
 */
const SWEEP_PROGRAMS: readonly ProgramNeed[] = [
  {
    program: 'caddy',
    module: 'sweep/serve-a-built-tree-with-caddy.ts',
    text: '    \'caddy\',',
  },
  {
    program: 'agent-browser',
    module: 'sweep/browse-with-agent-browser.ts',
    text: '    \'agent-browser\',',
  },
];

/**
 The programs each task's own code starts, keyed by the task whose body runs it.

 The workflow's Pants calls run each task's code with no program installed on `PATH` beyond what the job's setup
 steps put there, so a job that calls one of these tasks must install the program first. A task whose body starts
 nothing is absent.
 */
const TASK_PROGRAMS: ReadonlyMap<string, readonly ProgramNeed[]> = new Map([
  [
    'build:postprocess',
    [
      {
        program: 'pagefind',
        module: 'src/build/postprocess.ts',
        text: '    \'pagefind\',',
      },
    ],
  ],
  [
    'test:caddy-block',
    [
      {
        program: 'caddy',
        module: 'src/build/caddy-block.integration.test.ts',
        text: '    command: \'caddy\',',
      },
    ],
  ],
  [
    'test:sweep',
    SWEEP_PROGRAMS,
  ],
  // The control runs the sweep itself over its own fixtures, so it needs what the sweep needs.
  [
    'test:sweep:control',
    SWEEP_PROGRAMS,
  ],
]);

/**
 One target of the package, as its own `BUILD` declares it: only the fields this suite reads.
 */
type DeclaredTask = {
  readonly depends?: readonly string[];
  readonly run?: string;
};

/**
 Quoted strings in one text slice, in order.
 */
function quotedStringsIn(text: string,): readonly string[] {
  const values: string[] = [];
  let at = 0;
  while (at < text.length) {
    const start = text.indexOf('"', at,);
    if (start === (-1)) break;
    const end = text.indexOf('"', start + 1,);
    if (end === (-1)) break;
    values.push(text.slice(start + 1, end,),);
    at = end + 1;
  }
  return values;
}

/**
 Reads the target declarations a `BUILD` text holds: target names, string `args` scripts and `depends` lists.

 @param source - the package's BUILD text

 @returns each target declaration, as the fields this suite reads
 */
function declaredTasksOf(source: string,): Readonly<Record<string, DeclaredTask>> {
  const tasks: Record<string, { depends?: string[]; run?: string; }> = {};
  const openMarkers = ['adhoc_tool(', 'run_shell_command(',];
  const closeMarker = '\n)';
  let from = 0;
  while (from < source.length) {
    let open = -1;
    let openMarker = '';
    for (const marker of openMarkers) {
      const at = source.indexOf(marker, from,);
      if ((at !== (-1)) && ((open === (-1)) || (at < open))) {
        open = at;
        openMarker = marker;
      }
    }
    if (open === (-1)) break;
    const close = source.indexOf(closeMarker, open + openMarker.length,);
    if (close === (-1)) break;
    const block = source.slice(open, close + closeMarker.length,);
    // The formatter puts each item of a long list on its own line; this puts the list back on one.
    const lines = block
      .replaceAll(',\n    ]', ']',)
      .replaceAll('\n    ]', ']',)
      .replaceAll('\n        "', ' "',)
      .replaceAll("\n        '", " '",)
      .split('\n',);
    let name = '';
    let runnable = '';
    let argsText = '';
    let command = '';
    let dependsText = '';
    for (const line of lines) {
      const trimmed = line.trim();
      if (trimmed.startsWith('name="',)) name = trimmed.slice('name="'.length, -2,);
      else if (trimmed.startsWith('runnable="',)) runnable = trimmed.slice('runnable="'.length, -2,);
      else if (trimmed.startsWith('args=[',)) argsText = trimmed.slice('args=['.length,);
      else if (trimmed.startsWith('command=',)) {
        const parsed: unknown = JSON.parse(trimmed.slice('command='.length, -1,),);
        if ((typeof parsed) === 'string') command = parsed;
      }
      else if (trimmed.startsWith('execution_dependencies=[',)) dependsText = trimmed.slice('execution_dependencies=['.length,);
    }
    if (name === '') {
      from = close + closeMarker.length;
      continue;
    }
    const taskName = name.replaceAll('.', ':');
    const declaration: { depends?: string[]; run?: string; } = {};
    if (dependsText !== '') {
      const listEnd = dependsText.indexOf(']',);
      const raw = listEnd === (-1) ? dependsText : dependsText.slice(0, listEnd,);
      const deps = quotedStringsIn(raw,)
        .filter(function isLocal(dependency,) {
          return dependency.startsWith(':',)
            || dependency.startsWith(`//package/ssg/aquati.cat:`,);
        },)
        .map(function taskOfDependency(dependency,) {
          const local = dependency.startsWith(':',)
            ? dependency.slice(1,)
            : dependency.slice(`//package/ssg/aquati.cat:`.length,);
          return local.replaceAll('.', ':',);
        },);
      if (deps.length > 0) declaration.depends = deps;
    }
    const args = quotedStringsIn(argsText,);
    // A sandboxed target runs the sandbox setup first, and its own program stands after `-- node`.
    const sandboxed = args.indexOf('--',);
    // The runtime's own flags, as the preload of a test file, stand before the script.
    const firstArg = args.slice(sandboxed === (-1) ? 0 : sandboxed + 2,)
      .find(function isNotRuntimeFlag(word,) {
        return !word.startsWith('--',);
      },) ?? '';
    if ((runnable === '//:node') && firstArg.endsWith('.ts',))
      declaration.run = `node ${firstArg}`;
    let commandWords = command.split(' ').filter(function isWord(word: string,): boolean {
      return word !== '';
    },);
    if (commandWords[0] === 'exec')
      commandWords = commandWords.slice(1);
    if (commandWords.at(-1,) === '"$@"')
      commandWords = commandWords.slice(0, -1);
    const commandScript = commandWords[1] ?? '';
    if ((commandWords[0] === 'node') && commandScript.endsWith('.ts',))
      declaration.run = `node ${commandScript}`;
    tasks[taskName] = declaration;
    from = close + closeMarker.length;
  }
  return tasks;
}

/**
 The tasks the package's `BUILD` declares.
 */
const declaredTasks: Readonly<Record<string, DeclaredTask>> = declaredTasksOf(
  await readFile(join(PACKAGE_FOLDER, 'BUILD',), 'utf8',),
);

/**
 The task each package-relative node script belongs to, read from each task's own `run` text.
 */
const NODE_SCRIPT_PREFIX = 'node ';

/**
 The scripts tasks name under node, keyed by the package-relative path.
 */
const scriptTasks: ReadonlyMap<string, string> = new Map(Object.entries(declaredTasks,)
  .flatMap(function scriptEntry([task, declaration,],) {
    const run = declaration.run ?? '';
    return run.startsWith(NODE_SCRIPT_PREFIX,)
      ? [[run.slice(NODE_SCRIPT_PREFIX.length,), task,] as const,]
      : [];
  },),);

/**
 Every call of this package's tasks the workflow makes.
 */
const invocations = invocationsOf({
  steps,
  scriptTasks,
},);

/**
 The script of the whole-site build, which starts the scripts of other tasks rather than depending on them.
 */
const WHOLE_SITE_BUILD = 'src/build/build-the-site.ts';

/**
 Text of the whole-site build.
 */
const wholeSiteBuildText = await readFile(
  join(
    PACKAGE_FOLDER,
    WHOLE_SITE_BUILD,
  ),
  'utf8',
);

/**
 The tasks whose scripts the whole-site build starts, read from its calls, so that a removed call takes its task and
 the programs that task's code starts out of the build's reach.
 */
const tasksStartedByTheWholeSiteBuild: readonly string[] = [...scriptTasks,]
  .filter(function isStarted([script,],) {
    return wholeSiteBuildText.includes(`script('${script}',)`,);
  },)
  .map(function taskOf([, task,],) {
    return task;
  },);

/**
 Every task one workflow call starts: the task itself, then every task its `depends` names, in order.

 A package target hands its work to other targets through `execution_dependencies` (`BUILD`, `build`), so a target whose own body starts
 no program can still need one that a task it depends on starts.

 @param task - task name the workflow calls

 @returns the task and everything it depends on, with no name twice
 */
function tasksRunBy(task: string,): readonly string[] {
  /**
   Every task reached so far.
   */
  const reached: string[] = [];
  /**
   Tasks still to look through.
   */
  const pending = [task,];
  while (pending.length > 0) {
    /**
     The next task to look through.
     */
    const name = pending.shift() ?? '';
    if ((name === '') || reached.includes(name,)) continue;
    reached.push(name,);
    for (const dependency of declaredTasks[name]?.depends ?? []) pending.push(dependency,);
    const run = declaredTasks[name]?.run;
    if (run === `${NODE_SCRIPT_PREFIX}${WHOLE_SITE_BUILD}`) pending.push(...tasksStartedByTheWholeSiteBuild,);
    if (run !== undefined) {
      for (const [other, declaration,] of Object.entries(declaredTasks,)) {
        if ((other !== name) && (declaration.run === run)) pending.push(other,);
      }
    }
  }
  return reached;
}

/**
 The programs one workflow call needs, read from the tasks it runs.

 @param task - task name the workflow calls

 @returns each program that task or a task it depends on starts, in the order the table holds them
 */
function programsRunBy(task: string,): readonly ProgramNeed[] {
  return tasksRunBy(task,)
    .flatMap(function needsOf(name,) {
      return TASK_PROGRAMS.get(name,) ?? [];
    },);
}

/**
 Reads the tool names one step's `tools:` input asks for.

 @param step the step to read

 @returns the names, in the order the step writes them, empty for a step that takes no tools input
 */
function toolsOfStep({ step }: { readonly step: WorkflowStep; },): readonly string[] {
  /**
   The input as the step writes it.
   */
  const tools = withFieldsOf({ step, },)
    .get('tools',);
  if (tools === undefined) return [];
  return tools.split(' ',)
    .filter(function isName(name,) {
      return name !== '';
    },);
}

/**
 Reads the tool names every `repo-tools-setup` step of one job asks for, up to a given position.

 @param job the job to read

 @param before position of the step that must not come before an install

 @returns the names every earlier install step of that job asks for
 */
function toolsInstalledBefore({
  job,
  before,
}: {
  readonly job: string;
  readonly before: number;
},): readonly string[] {
  return steps.filter(function isEarlierInstallOfTheJob(candidate, index,) {
    return (candidate.job === job) && (index < before)
      && (stepValueOf({
        step: candidate,
        key: 'uses',
      },) === REPO_TOOLS_ACTION);
  },)
    .flatMap(function toolsOf(step,) {
      return toolsOfStep({ step, },);
    },);
}

/**
 Whether a step of one job that runs a named action stands before a position.

 @param job the job to read

 @param action the action the step runs

 @param before position of the step that must not come before it

 @returns true when one earlier step of that job runs the action
 */
function actionRunsBefore({
  job,
  action,
  before,
}: {
  readonly job: string;
  readonly action: string;
  readonly before: number;
},): boolean {
  return steps.some(function isEarlierStepOfTheJob(candidate, index,) {
    return (candidate.job === job) && (index < before)
      && (stepValueOf({
        step: candidate,
        key: 'uses',
      },) === action);
  },);
}

/**
 Reads the lock, so this suite asks it which tool names are npm packages rather than restating the routes.

 @returns the parsed `chromapm.lock.json`
 */
async function readLock(): Promise<unknown> {
  return JSON.parse(await readFile(
    join(
      REPOSITORY_FOLDER,
      'chromapm.lock.json',
    ),
    'utf8',
  ),) as unknown;
}

//endregion Reading the programs a task runs

//region The suite

await describe({
  name: '',
  children: [
    describe({
      name: 'the contract rows this suite compares against',
      children: [
        ...TASK_CONTRACTS.map(function rowTest(contract,) {
          return it({
            name: `${contract.task}: the module still states the flags this suite holds it to`,
            fn: async () => {
              if (contract.optionsModule === '') {
                requireEqual({
                  actual: contract.requiredByRequireOption,
                  expected: [],
                  message: `${contract.task} reads no option, so it can hold no required flag`,
                },);
                return;
              }
              /**
               The module's own text.
               */
              const source = await packageModuleText(contract.optionsModule,);
              // Read rather than listed here, so a task that gains a required option reddens this suite instead of
              // failing on the first real publish.
              requireEqual({
                actual: requiredFlagsOf(source,),
                expected: contract.requiredByRequireOption,
                message: `${contract.optionsModule} must refuse to run without exactly these flags, read from its own requireOption calls`,
              },);
              /**
               Every module this row's guards are written into, read once rather than inside the loop that reads them.
               */
              const guardedTexts = await Promise.all(contract.requiredByGuard.map(function moduleOf(guard,) {
                return packageModuleText(guard.module,);
              },),);
              for (const [index, guard,] of contract.requiredByGuard.entries()) {
                /**
                 The text of the module that guard is written into.
                 */
                const guarded = guardedTexts[index] ?? '';
                requireTrue({
                  condition: guarded.includes(guard.text,),
                  message: `${guard.module} must still refuse to run without ${guard.flag}, and the refusal's own words are '${guard.text}'`,
                },);
              }
            },
          },);
        },),
        it({
          name: 'publish:aws: the flags read from its source are the flags its own parser enforces',
          fn: async () => {
            /**
             A build id of the shape the build job stamps, which the parser does not read past.
             */
            const build = '2026.12.03.041500-4f3a1b2c9d0e';
            /**
             Every required flag with a value, as the workflow writes them.
             */
            const requiredValues = [
              ['--build', build,],
              ['--bucket', 'a-test-bucket',],
              ['--release-assets', 'release-assets',],
            ] as const;
            /**
             The words of a complete call.
             */
            const complete = requiredValues.flatMap(function pairOf([flag, value,],) {
              return [flag, value,];
            },);
            /**
             The flags the parser refuses to run without, as its own source states them.
             */
            const required = requiredValues.map(function flagOf([flag,],) {
              return flag;
            },);
            // The control this suite rests on: the parser accepts a complete call, so a refusal below is about the
            // flag that was left out and not about the call's shape.
            requireTrue({
              condition: thrownBy({
                call: function parseComplete() {
                  awsPublishOptions({ argv: complete, },);
                },
              },) === undefined,
              message: `publish:aws must accept the complete call the workflow makes (${complete.join(' ',)})`,
            },);
            requireEqual({
              actual: requiredFlagsOf(await packageModuleText('publish/aws-publish.ts',),),
              expected: required,
              message: 'publish/aws-publish.ts must refuse to run without exactly the flags this suite gives it',
            },);
            for (const [flag, value,] of requiredValues) {
              /**
               The same call with this one flag and its value left out.
               */
              const without = complete.filter(function isNotThis(word,) {
                return (word !== flag) && (word !== value);
              },);
              /**
               What the parser threw for that call.
               */
              const caught = thrownBy({
                call: function parseWithout() {
                  awsPublishOptions({ argv: without, },);
                },
              },);
              requireTrue({
                condition: caught instanceof UsageError,
                message: `publish:aws must refuse a call without ${flag}, and the workflow's call must give it that flag`,
              },);
              requireTrue({
                condition: (caught as Error).message.includes(flag,),
                message: `publish:aws's refusal for a call without ${flag} must name ${flag}: '${(caught as Error).message}'`,
              },);
            }
          },
        },),
      ],
    },),
    //endregion The contract rows are still the modules' own

    //region The workflow's calls

    describe({
      name: 'the workflow calls this package\'s tasks',
      children: [
        it({
          name: 'naming tasks the package declares, so Pants can start every one',
          fn: async () => {
            /**
             The task names `BUILD` declares.
             */
            const declared = Object.keys(declaredTasks,);
            /**
             The task names the workflow calls.
             */
            const called = invocations.map(function taskOf(invocation,) {
              return invocation.task;
            },);
            requireTrue({
              condition: called.length > 0,
              message: 'the workflow must call this package\'s tasks, and it calls none',
            },);
            for (const task of called) {
              requireIncludes({
                list: declared,
                item: task,
                message: `the workflow calls ${task}, so package/ssg/aquati.cat/BUILD must declare it`,
              },);
            }
          },
        },),
        it({
          name: 'giving each task every option it refuses to run without',
          fn: async () => {
            for (const contract of TASK_CONTRACTS) {
              /**
               Every call of this task.
               */
              const calls = invocations.filter(function isThisTask(invocation,) {
                return invocation.task === contract.task;
              },);
              requireTrue({
                condition: calls.length > 0,
                message: `the workflow must call ${contract.task}, which is a task of this package`,
              },);
              /**
               The flags this task cannot run without: the parse's own, then the guards inside the task.
               */
              const required = [
                ...contract.requiredByRequireOption,
                ...contract.requiredByGuard.map(function flagOf(guard,) {
                  return guard.flag;
                },),
              ];
              for (const invocation of calls) {
                for (const flag of required) {
                  requireIncludes({
                    list: flagsAmong({ words: invocation.words, },),
                    item: flag,
                    message: `${contract.task} refuses to run without ${flag}, and the ${invocation.job} job's call must give it: ${invocation.line}`,
                  },);
                }
              }
            }
          },
        },),
        it({
          name: 'giving each task only the options its own parser accepts',
          fn: async () => {
            /**
             The flags each task accepts, read from the module that states them, once for every row.
             */
            const acceptedByTask = await Promise.all(TASK_CONTRACTS.map(function flagsOf(contract,) {
              return acceptedFlagsOf(contract,);
            },),);
            for (const [row, contract,] of TASK_CONTRACTS.entries()) {
              /**
               The flags this task accepts.
               */
              const accepted = acceptedByTask[row] ?? [];
              for (const invocation of invocations.filter(function isThisTask(candidate,) {
                return candidate.task === contract.task;
              },)) {
                for (const flag of flagsAmong({ words: invocation.words, },)) {
                  requireIncludes({
                    list: accepted,
                    item: flag,
                    message: `${contract.task} refuses an option it does not declare, and the ${invocation.job} job gives it ${flag}: ${invocation.line}`,
                  },);
                }
              }
            }
          },
        },),
      ],
    },),
    //endregion The workflow's calls

    //region The programs the workflow's jobs install

    describe({
      name: 'the programs the workflow\'s jobs install',
      children: [
        it({
          name: 'installing the Fastly app in every job that publishes to Fastly',
          fn: async () => {
            /**
             The Fastly app's own package name: publish:fastly starts fastly-serve/node_modules/.bin/compute-js-static-publish,
             which only an install that includes this workspace package links (run 47503543569 failed with ENOENT on a
             filtered install of the site package alone).
             */
            const fastlyApp = (JSON.parse(
              await readFile(
                join(
                  PACKAGE_FOLDER,
                  'fastly-serve',
                  'package.json',
                ),
                'utf8',
              ),
            ) as { readonly name: string; }).name;
            /**
             Every job that calls publish:fastly.
             */
            const fastlyJobs = invocations
              .filter(function isFastlyPublish(invocation,) {
                return invocation.task === 'publish:fastly';
              },)
              .map(function jobOf(invocation,) {
                return invocation.job;
              },);
            requireTrue({
              condition: fastlyJobs.length > 0,
              message: 'the workflow must call publish:fastly, which is a task of this package',
            },);
            for (const job of fastlyJobs) {
              /**
               The job's Node and pnpm setup step, whose inputs choose what pnpm installs.
               */
              const setup = steps.find(function isSetupOfTheJob(step,) {
                return (step.job === job) && step.lines.some(function usesSetup(line,) {
                  return line.trim() === `uses: ${PANTS_SETUP_ACTION}`;
                },);
              },);
              requireTrue({
                condition: setup !== undefined,
                message: `the ${job} job runs publish:fastly, so it must set up Node and pnpm with ${PANTS_SETUP_ACTION}`,
              },);
              /**
               That step's inputs.
               */
              const fields = setup === undefined ? new Map<string, string>() : withFieldsOf({ step: setup, },);
              /**
               Whether the step installs the whole workspace, which links every workspace package.
               */
              const installsEverything = (fields.get('install-dependencies',) ?? 'true') !== 'false';
              /**
               The package names its filtered install selects, each selector's dependency dots taken off.
               */
              const selected = wordsOf({ text: fields.get('install-filter',) ?? '', },).map(function packageOf(selector,) {
                /**
                 The selector without the dots that ask for its dependents.
                 */
                const withoutLeading = selector.startsWith(DEPENDENCY_DOTS,)
                  ? selector.slice(DEPENDENCY_DOTS.length,)
                  : selector;
                return withoutLeading.endsWith(DEPENDENCY_DOTS,)
                  ? withoutLeading.slice(0, -DEPENDENCY_DOTS.length,)
                  : withoutLeading;
              },);
              requireTrue({
                condition: installsEverything || selected.includes(fastlyApp,),
                message: `the ${job} job runs publish:fastly, which starts fastly-serve/node_modules/.bin/compute-js-static-publish, so its install must include ${fastlyApp}`,
              },);
            }
          },
        },),
        it({
          name: 'holding each program a task runs to the code that still starts it, and to a name the install step accepts',
          fn: async () => {
            /**
             The install step's own set of tool names, which is what its `tools:` input takes.
             */
            const archivesSource = await readFile(
              join(
                REPOSITORY_FOLDER,
                'package',
                'monorepo-task',
                'core-exec',
                'src',
                'repo-tools-setup-archives.ts',
              ),
              'utf8',
            );
            /**
             Where the set is declared, and where it ends.
             */
            const opened = archivesSource.indexOf('export const KNOWN_TOOLS: ReadonlySet<string> = new Set([',);
            const closed = opened === (-1) ? -1 : archivesSource.indexOf(']);', opened,);
            requireTrue({
              condition: (opened !== (-1)) && (closed !== (-1)),
              message: 'repo-tools-setup-archives.ts must still declare KNOWN_TOOLS as a Set of names, which is the list of tools the action installs',
            },);
            /**
             Every line of the set's own text, of which each name must be one entry by itself.
             */
            const knownRegion = new Set(archivesSource.slice(opened, closed,)
              .split('\n',));
            /**
             Every module a called task starts its program in, named once.
             */
            const modulesStarted = [...new Set(
              [...TASK_PROGRAMS.values(),].flat()
                .map(function moduleOf(need,) {
                  return need.module;
                },),
            ),];
            /**
             Each module's own text, read once for every check below that reads that module.
             */
            const moduleTexts = new Map<string, string>(await Promise.all(
              modulesStarted.map(async function textOf(module,) {
                return [module, await packageModuleText(module,),] as const;
              },),
            ));
            for (const [task, needs,] of TASK_PROGRAMS) {
              for (const need of needs) {
                /**
                 The module that task's code starts the program in.
                 */
                const source = nonNullishOrThrow(moduleTexts.get(need.module,),);
                requireTrue({
                  condition: source.includes(need.text,),
                  message: `${need.module} must still start ${need.program} the way this suite reads it ('${need.text}'), because the ${task} task needs that program and the workflow installs it by that name`,
                },);
                requireTrue({
                  condition: knownRegion.has(`  '${need.program}',`,),
                  message: `./.github/actions/repo-tools-setup installs ${need.program} only when KNOWN_TOOLS holds that name as an entry of its own, and the workflow must install it for ${task}`,
                },);
              }
            }
          },
        },),
        it({
          name: 'installing every program a called task runs, in an earlier step of the same job',
          fn: async () => {
            /**
             Every program a called task runs that no earlier step of its own job installs, each with where it is needed.
             */
            const missing: string[] = [];
            /**
             Whether the workflow calls any task that needs a program at all, which is the control over an empty table.
             */
            let anyNeed = false;
            for (const invocation of invocations) {
              /**
               The tools every earlier install step of that job asks for.
               */
              const installed = toolsInstalledBefore({
                job: invocation.job,
                before: invocation.stepIndex,
              },);
              for (const need of programsRunBy(invocation.task,)) {
                anyNeed = true;
                if (!installed.includes(need.program,)) {
                  missing.push(`${invocation.job} runs ${invocation.task}, whose code starts ${need.program} (${need.module})`,);
                }
              }
            }
            // Every miss is named at once: a job that installs none of its programs must not hide the job after it.
            requireTrue({
              condition: missing.length === 0,
              message: `every program a task runs must be installed by an earlier step of the same job with ${REPO_TOOLS_ACTION}, and these are not: ${missing.join('; ',)}`,
            },);
            requireTrue({
              condition: anyNeed,
              message: 'a task the workflow calls must start a program from the lock, and none of them does: this suite would pass on a workflow that installs nothing',
            },);
          },
        },),
        it({
          name: 'reaching every task the program table names, from a task the workflow calls',
          fn: async () => {
            /**
             Every task the workflow calls, with everything each one depends on.
             */
            const reached = new Set(invocations.flatMap(function tasksOf(invocation,) {
              return tasksRunBy(invocation.task,);
            },),);
            for (const task of TASK_PROGRAMS.keys()) {
              requireTrue({
                condition: reached.has(task,),
                message: `this suite holds ${task} to installing the programs its code starts, so the workflow must reach it: directly, or through the depends of a task it calls`,
              },);
            }
          },
        },),
        it({
          name: 'running the Node setup before a step that installs an npm package',
          fn: async () => {
            /**
             The lock, whose `npm:` rows say which tool names npm installs.
             */
            const lock = await readLock() as { readonly tools?: Readonly<Record<string, unknown>>; };
            /**
             Every tool name the lock records as an npm package.
             */
            const npmToolNames = Object.keys(lock.tools ?? {},)
              .filter(function isNpmRow(row,) {
                return row.startsWith('npm:',);
              },)
              .map(function bareName(row,) {
                return row.slice('npm:'.length,);
              },);
            requireTrue({
              condition: npmToolNames.length > 0,
              message: 'chromapm.lock.json must record at least one npm: row, which is the route this suite holds the workflow to',
            },);
            /**
             Whether any job installs one of them, which is the control over a workflow that installs none.
             */
            let anyInstall = false;
            for (const [stepIndex, step,] of steps.entries()) {
              if (stepValueOf({
                step,
                key: 'uses',
              },) !== REPO_TOOLS_ACTION) continue;
              for (const tool of toolsOfStep({ step, },)) {
                if (!npmToolNames.includes(tool,)) continue;
                anyInstall = true;
                requireTrue({
                  condition: actionRunsBefore({
                    job: step.job,
                    action: PANTS_SETUP_ACTION,
                    before: stepIndex,
                  },),
                  message: `the ${step.job} job installs ${tool} with npm, which the Node that ${PANTS_SETUP_ACTION} installs carries, so that step must come before the install step`,
                },);
              }
            }
            requireTrue({
              condition: anyInstall,
              message: 'some job must install an npm-route tool, and none does: the build needs pagefind and the sweep needs agent-browser',
            },);
          },
        },),
      ],
    },),

    //endregion The programs the workflow's jobs install

    //region The files the workflow hands between jobs

    describe({
      name: 'the artifacts the workflow hands between jobs',
      children: [
        it({
          name: 'uploading the built tree from where the build writes it and downloading it where the tasks read it',
          fn: async () => {
            /**
             Every move of the build artifact.
             */
            const moves = artifactMoves.filter(function isTheBuild(move,) {
              return move.name === 'site-dist';
            },);
            requireTrue({
              condition: moves.length > 0,
              message: 'the workflow must move the build artifact, and it names none',
            },);
            for (const move of moves) {
              requireEqual({
                actual: move.path,
                expected: SITE_TREE,
                message: `the ${move.stepName} step of the ${move.job} job must name ${SITE_TREE}: every publish task resolves dist against the package folder, so a tree left at the workspace root is a tree no task reads`,
              },);
            }
            // The release job packs the archive from the same tree, so its program's constant is held to the same path.
            requireTrue({
              condition: (await readFile(
                RELEASE_PROGRAM_PATH,
                'utf8',
              )).includes(`const DIST_DIRECTORY = '${SITE_TREE}';`,),
              message: `the release job packs its archive from the tree the publish tasks read, so its program must hold const DIST_DIRECTORY = '${SITE_TREE}';`,
            },);
            requireTrue({
              condition: workflowText.includes(`node ${relative(REPOSITORY_FOLDER, RELEASE_PROGRAM_PATH,)}`,),
              message: `the workflow's release job must run ${relative(REPOSITORY_FOLDER, RELEASE_PROGRAM_PATH,)}, the program whose tree was just checked`,
            },);
          },
        },),
        it({
          name: 'downloading only artifacts some job uploads',
          fn: async () => {
            /**
             Every artifact name the workflow uploads.
             */
            const uploaded = artifactMoves.filter(function isUpload(move,) {
              return move.action === 'upload';
            },)
              .map(function nameOf(move,) {
                return move.name;
              },);
            /**
             Every move that downloads one.
             */
            const downloads = artifactMoves.filter(function isDownload(move,) {
              return move.action === 'download';
            },);
            requireTrue({
              condition: downloads.length > 0,
              message: 'the workflow must download an artifact, and it downloads none',
            },);
            for (const move of downloads) {
              requireIncludes({
                list: uploaded,
                item: move.name,
                message: `the ${move.stepName} step of the ${move.job} job downloads ${move.name}, so some job must upload an artifact by that name`,
              },);
            }
          },
        },),
        it({
          name: 'uploading the sweep report from the folder the sweep writes it to',
          fn: async () => {
            /**
             The sweep module, which decides where a report goes when the caller names no folder.
             */
            const sweepSource = await packageModuleText('sweep/read-the-sweep-command-line.ts',);
            /**
             The folder name that module defaults to, read from the module rather than repeated here.
             */
            const reportFolderName = quotedAfter({
              source: sweepSource,
              anchor: 'const DEFAULT_OUTPUT_FOLDER_NAME = \'',
              absentMessage: 'sweep/read-the-sweep-command-line.ts must still default its report folder by name, which is what the upload step is held to',
            },);
            /**
             The call that sweeps the downloaded build.
             */
            const sweepCall = invocations.find(function isTheSweep(invocation,) {
              return invocation.task === 'test:sweep';
            },);
            requireTrue({
              condition: sweepCall !== undefined,
              message: 'the workflow must sweep a build through test:sweep',
            },);
            /**
             The tree the sweep was pointed at, which it resolves against the package folder.
             */
            const distWord = valueOf({
              words: sweepCall?.words ?? [],
              flag: '--dist',
            },);
            requireTrue({
              condition: distWord !== FLAG_HAS_NO_VALUE,
              message: 'the call of test:sweep must name the tree to sweep with --dist',
            },);
            /**
             Where the sweep writes its report: beside the tree it swept.
             */
            const expected = join(
              dirname(SITE_TREE,),
              reportFolderName,
            );
            /**
             Every upload of the sweep's report.
             */
            const uploads = artifactMoves.filter(function isTheReport(move,) {
              return (move.action === 'upload') && (move.name === 'site-sweep-report');
            },);
            requireTrue({
              condition: uploads.length > 0,
              message: 'the workflow must upload the sweep report, which the release notes link',
            },);
            for (const upload of uploads) {
              requireEqual({
                actual: upload.path,
                expected,
                message: `the ${upload.stepName} step of the ${upload.job} job must name ${expected}: test:sweep writes its report beside the tree it sweeps, and the workflow pointed it at ${String(distWord,)} inside the package`,
              },);
            }
          },
        },),
        it({
          name: 'handing the mirror job the release assets its publish copies',
          fn: async () => {
            /**
             The publish:aws task's own module, whose rollback copy names the files it needs.
             */
            const source = await packageModuleText('publish/aws-publish.ts',);
            requireTrue({
              condition: source.includes('options.releaseAssets',),
              message: 'publish:aws must still read the release assets folder the workflow hands it',
            },);
            /**
             The step that gives publish:aws its --release-assets folder.
             */
            const awsCall = invocations.find(function isTheAwsCall(invocation,) {
              return invocation.task === 'publish:aws';
            },);
            requireTrue({
              condition: awsCall !== undefined,
              message: 'the workflow must publish the AWS mirror through publish:aws',
            },);
            /**
             The path the call hands over, which the task resolves against the package folder when relative.
             */
            const assetsWord = valueOf({
              words: awsCall?.words ?? [],
              flag: '--release-assets',
            },);
            /**
             Whether the call names any word for the folder at all.
             */
            const isGiven = assetsWord !== FLAG_HAS_NO_VALUE;
            /**
             Whether that word is a workflow expression the task cannot resolve.
             */
            const isRawExpression = (assetsWord !== FLAG_HAS_NO_VALUE) && assetsWord.startsWith('${{',);
            requireTrue({
              condition: isGiven,
              message: 'the call of publish:aws must give --release-assets a word that names the folder the release assets were downloaded into',
            },);
            requireTrue({
              condition: !isRawExpression,
              message: `the call of publish:aws must give --release-assets a word the task can resolve, and ${String(assetsWord,)} is a workflow expression the shell never expands`,
            },);
            /**
             Every download of the release assets artifact, into the folder the call names.
             */
            const downloads = artifactMoves.filter(function isReleaseAssets(move,) {
              return (move.action === 'download') && (move.name === 'site-release-assets');
            },);
            requireTrue({
              condition: downloads.length > 0,
              message: 'some job must download the site-release-assets artifact that carries the release\'s three files to publish:aws',
            },);
            for (const download of downloads) {
              requireEqual({
                actual: download.job,
                expected: awsCall?.job,
                message: `the ${download.stepName} step must run in the job that calls publish:aws, which is the job that copies these assets into the bucket's rollback prefix`,
              },);
            }
          },
        },),
      ],
    },),
    //endregion The files the workflow hands between jobs
  ],
},);

//endregion The suite
