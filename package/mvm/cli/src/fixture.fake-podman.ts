/**
 Stand-in for the `podman` command used by this package's tests.

 Run through `MVM_PODMAN_COMMAND=[node, this file]`. It keeps a small image and
 container table in `MVM_FAKE_PODMAN_DIR/state.json`, appends every invocation
 to `calls.jsonl`, and answers the subcommands the Podman route uses.
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  appendFile,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { ReadonlyDeep, } from 'type-fest';
import { pauseStandIn, } from './fixture.stand-in-pause.ts';

//region Shapes

/**
 One image row in the stand-in's state.
 */
type FakeImage = {
  Created: number;
  RepoTags: string[];
};

/**
 One container row in the stand-in's state.
 */
type FakeContainer = {
  Image: string;
  Labels: Record<string, string>;
  Names: string[];
  State: string;
};

/**
 The stand-in's whole state.
 */
type FakeState = {
  builds: string[];
  containers: FakeContainer[];
  images: FakeImage[];
  /**
   Image names whose `build` a test wants refused.
   */
  refusedBuildsOf?: string[];
  /**
   Standard-error line a refused build writes instead of the stand-in's own,
   for a case that plants words a failure line must mask.
   */
  buildRefusalText?: string;
  /**
   Container names whose `rm --force` the stand-in refuses.
   */
  refusedRemovalsOf?: string[];
  /**
   Machine-traces removal script of each build, in build order.
   */
  builtTraces?: string[];
  /**
   Recipe script of each build, in build order.
   */
  builtRecipes?: string[];
  /**
   Compiler command lines each build's recipe asked for, in build order.
   */
  compilerInvocations?: number[];
};

//endregion Shapes

//region State

/**
 Directory holding the stand-in's state, from the environment.
 */
const stateDir = process.env
  .MVM_FAKE_PODMAN_DIR
  ?? '';

/**
 Function name marker used by the TS compiler while this fixture is loaded as a
 test helper; the file runs as a program.
 */
export const fakePodmanFixture = true;

/**
 Reads the stand-in state, making an empty one when no file stands yet.

 @returns the state
 */
async function readState(): Promise<FakeState> {
  if (stateDir === '')
    return {
      builds: [],
      containers: [],
      images: [],
    };
  try {
    /**
     JSON text the state file holds.
     */
    const text = await readFile(
      join(
        stateDir,
        'state.json',
      ),
      'utf8',
    );
    /**
     Parsed state.
     */
    const parsed: unknown = JSON.parse(text,);
    if (isState(parsed,))
      return parsed;
  }
  catch (error) {
    // The first command of a test makes the state file.
    if (!(Error.isError(error,)))
      throw error;
  }
  return {
    builds: [],
    containers: [],
    images: [],
  };
}

/**
 Whether a parsed value has the stand-in state's shape.

 @param value - parsed JSON

 @returns whether it is a state
 */
function isState(value: unknown,): value is FakeState {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return Array.isArray((value as { builds?: unknown; }).builds,)
    && Array.isArray((value as { containers?: unknown; }).containers,)
    && Array.isArray((value as { images?: unknown; }).images,);
}

/**
 Writes the stand-in state back to its file.

 @param state - state to save
 */
async function writeState(state: FakeState,): Promise<void> {
  if (stateDir === '')
    return;
  /**
   Path of the stand-in state file.
   */
  const path = join(
    stateDir,
    'state.json',
  );
  /**
   Temporary path beside the state file, renamed over it once whole.
   */
  const temporaryPath = `${path}.${randomUUID()}.tmp`;
  await writeFile(
    temporaryPath,
    JSON.stringify(state,),
  );
  await rename(
    temporaryPath,
    path,
  );
}

/**
 Appends one invocation to the calls log.

 @param args - arguments after the executable
 */
async function record(args: readonly string[],): Promise<void> {
  if (stateDir === '')
    return;
  await appendFile(
    join(
      stateDir,
      'calls.jsonl',
    ),
    `${JSON.stringify(args,)}\n`,
  );
}

//endregion State

//region Commands

/**
 Prints text on standard output.

 @param text - text to print
 */
function print(text: string,): void {
  process.stdout
    .write(`${text}\n`,);
}

/**
 Runs one stand-in invocation and answers its status.

 @param args - arguments after the executable

 @returns exit status
 */
async function run(args: readonly string[],): Promise<number> {
  await record(args,);
  /**
   Subcommand word.
   */
  const [command = '',] = args;
  /**
   Current state.
   */
  const state = await readState();
  if ((command === 'images') && args.includes('--format',))
    return imagesOf(state,);
  if ((command === 'image') && (args[1] === 'inspect')) {
    /**
     Reference inspected.
     */
    const reference = args[2] ?? '';
    if (imageIndex({
      reference,
      state,
    },) >= 0) {
      print('[{}]',);
      return 0;
    }
    process.stderr
      .write(`Error: image ${reference} not known\n`,);
    return 1;
  }
  if ((command === 'image') && (args[1] === 'rm')) {
    /**
     Reference removed.
     */
    const reference = args[2] ?? '';
    /**
     Index of the image in the state.
     */
    const index = imageIndex({
      reference,
      state,
    },);
    if (index < 0) {
      process.stderr
        .write(`Error: image ${reference} not known\n`,);
      return 1;
    }
    state.images
      .splice(
      index,
      1,
      );
    await writeState(state,);
    return 0;
  }
  if (command === 'build')
    return buildOf({
      args,
      state,
    },);
  if ((command === 'ps') && args.includes('--format',))
    return psOf({
      args,
      state,
    },);
  if (command === 'create')
    return createOf({
      args,
      state,
    },);
  if ((command === 'start') || ((command === 'rm') && ((args[1] ?? '') !== '--force')))
    return 0;
  if ((command === 'rm') && (args[1] === '--force')) {
    /**
     Container name removed.
     */
    const name = args.at(-1) ?? '';
    if ((state.refusedRemovalsOf ?? []).includes(name,)) {
      // Stand-in words and status, not captured from Podman: a test only needs a removal that fails.
      process.stderr
        .write(`Error: the stand-in refuses to remove ${name}\n`,);
      return 1;
    }
    state.containers = state.containers
      .filter(function kept(container: ReadonlyDeep<FakeContainer>,) {
        return !container.Names
          .includes(name,);
      },);
    await writeState(state,);
    return 0;
  }
  return 0;
}

/**
 Answers `podman images --format json`.

 @param state - current state

 @returns exit status
 */
function imagesOf(state: FakeState,): number {
  print(JSON.stringify(state.images,),);
  return 0;
}

/**
 Finds one image row by reference.

 @param state - current state

 @param reference - repository:tag reference

 @returns its index, or -1
 */
function imageIndex({
  reference,
  state,
}: {
  readonly reference: string;
  readonly state: ReadonlyDeep<FakeState>;
},): number {
  return state.images
    .findIndex(function named(image: ReadonlyDeep<FakeImage>,) {
      return image.RepoTags
        .includes(reference,);
    },);
}

/**
 Answers `podman build`.

 @param args - invocation arguments

 @param state - current state

 @returns exit status
 */
async function buildOf({
  args,
  state,
}: {
  readonly args: readonly string[];
  readonly state: FakeState;
},): Promise<number> {
  /**
   Index of `--tag` in the arguments.
   */
  const tagAt = args.indexOf('--tag',);
  /**
   Reference built, or empty when no tag was given.
   */
  const reference = (tagAt !== (-1)) ? (args[tagAt + 1] ?? '') : '';
  state.builds
    .push(args.join(' ',),);
  /**
   Machine-traces removal script standing in the build folder, the last argument.
   */
  const traces = await readFile(
    join(
      args.at(-1) ?? '',
      'mvm-machine-traces-removal.sh',
    ),
    'utf8',
  );
  state.builtTraces = [
    ...(state.builtTraces ?? []),
    traces,
  ];
  /**
   Recipe script standing in the build folder.
   */
  const recipe = await readFile(
    join(
      args.at(-1) ?? '',
      'mvm-dev-tools-recipe.sh',
    ),
    'utf8',
  );
  state.builtRecipes = [
    ...(state.builtRecipes ?? []),
    recipe,
  ];
  /**
   Words that name a compiler or build tool when a line asks for one.
   */
  const compilerWords = [
    'make',
    'gcc',
    'cc',
    'clang',
    'rustc',
    'cargo',
    'cmake',
    'ninja',
  ];
  /**
   Recipe lines that invoke a compiler or build tool.
   */
  const compilerLines = recipe.split('\n',)
    .filter(function compiles(line,) {
      /**
       Line without its leading indentation.
       */
      const trimmed = line.trim();
      // A line that compares the installed packages with what the image says it holds names compilers and starts none.
      if (trimmed.startsWith('for package ',)
        || trimmed.startsWith('if ! { dev_tools_has ',)
        || trimmed.startsWith('printf ',)
        || trimmed.startsWith('echo ',))
        return false;
      /**
       Line with parentheses as spaces so a word boundary is a plain space.
       */
      const withoutOpen = line.replaceAll(
        '(',
        ' ',
      );
      /**
       Line with closing parentheses as spaces too.
       */
      const withoutClose = withoutOpen.replaceAll(
        ')',
        ' ',
      );
      /**
       Line with spaces on both ends for plain word boundary checks.
       */
      const padded = ` ${withoutClose} `;
      return compilerWords.some(function namesWord(word,) {
        return padded.includes(` ${word} `,);
      },) || line.includes('./configure',);
    },);
  state.compilerInvocations = [
    ...(state.compilerInvocations ?? []),
    compilerLines.length,
  ];
  if ((state.refusedBuildsOf ?? []).some(function refuses(name,) {
    return reference.startsWith(`${name}:`,);
  },)) {
    // Stand-in words and status, not captured from Podman: a test only needs a build that fails.
    process.stderr
      .write(`${state.buildRefusalText ?? `Error: the stand-in refuses to build ${reference}`}\n`,);
    return 125;
  }
  if (reference !== '') {
    /**
     Seconds since the epoch a built image reports, as Podman reports it.
     */
    const created = Math.floor(Date.now() / 1_000,);
    /**
     Index of the image row this build replaces, or -1 when new.
     */
    const index = imageIndex({
      reference,
      state,
    },);
    if (index < 0) {
      state.images
        .push({
          Created: created,
          RepoTags: [reference,],
        },);
    }
    else {
      /**
       Row of the image this build replaces.
       */
      const held = state.images[index];
      if (held !== undefined)
        held.Created = created;
    }
  }
  await writeState(state,);
  print(`built ${reference}`,);
  return 0;
}

/**
 Answers `podman ps --all --format json`, honoring `--filter label=` and
 `--filter ancestor=`.

 @param args - invocation arguments

 @param state - current state

 @returns exit status
 */
function psOf({
  args,
  state,
}: {
  readonly args: readonly string[];
  readonly state: FakeState;
},): number {
  /**
   Filter values given as `--filter <value>`.
   */
  const filters: string[] = [];
  for (let index = 0; index < args.length; index += 1) {
    if (args[index] === '--filter')
      filters.push(args[index + 1] ?? '',);
  }
  /**
   Rows matching every filter.
   */
  const rows = state.containers
    .filter(function matches(container: ReadonlyDeep<FakeContainer>,) {
      return filters.every(function one(filter,) {
        if (filter === 'label=mvm=true')
          return container.Labels
            .mvm
            === 'true';
        if (filter.startsWith('ancestor=',))
          return container.Image === filter.slice('ancestor='.length,);
        return true;
      },);
    },);
  print(JSON.stringify(rows,),);
  return 0;
}

/**
 Answers `podman create`, adding a stopped container row.

 @param args - invocation arguments

 @param state - current state

 @returns exit status
 */
async function createOf({
  args,
  state,
}: {
  readonly args: readonly string[];
  readonly state: FakeState;
},): Promise<number> {
  /**
   Container name from `--name`.
   */
  const nameAt = args.indexOf('--name',);
  /**
   Name given, or an empty one.
   */
  const name = (nameAt !== (-1)) ? (args[nameAt + 1] ?? '') : '';
  /**
   Labels collected from `--label k=v`.
   */
  const labels: Record<string, string> = {};
  for (let index = 0; index < args.length; index += 1) {
    if (args[index] === '--label') {
      /**
       One label word.
       */
      const word = args[index + 1] ?? '';
      /**
       Index of the equals sign.
       */
      const eq = word.indexOf('=',);
      if (eq > 0)
        labels[word.slice(
          0,
          eq,
        )] = word.slice(eq + 1,);
    }
  }
  /**
   Last argument is the idle command; the image sits before it.
   */
  const image = (args.length >= 2) ? (args.at(-2) ?? '') : '';
  state.containers
    .push({
      Image: image,
      Labels: labels,
      Names: (name === '') ? [] : [name,],
      State: 'created',
    },);
  await writeState(state,);
  return 0;
}

//endregion Commands

await pauseStandIn();
process.exitCode = await run(process.argv
  .slice(2,),);
