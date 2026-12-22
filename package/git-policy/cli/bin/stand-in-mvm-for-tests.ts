/**
 A stand-in `mvm` for the rented-machine driver's tests, and a stand-in `node` for the guest recipe's own step.

 The driver asks `mvm` which machines a backend lists, and pushes a worktree's snapshot with `mvm push`; both are answered
 here from a fixture's own file, so a test reads what the driver made of an answer without a provider, a machine or a
 network. It is a stand-in and nothing more: no claim about what the real `mvm` prints rests on it, and every line a case
 hands it is copied from the producer's own text, with the path it was copied from beside the line that hands it over.

 The stand-in `node` is the other half: the guest recipe's `create` step is started as `node <recipe> create ...`, and a
 test that never reaches that step must say so. The stand-in records the words it was given and ends zero, so a case
 reads whether a call tried to make a machine without any recipe of this package running.

 Both programs are Node programs with the running Node's own path on their first line, because a stand-in reached through
 a `PATH` whose first directory holds a program named `node` cannot find a `node` on `PATH` to run itself with, and the
 folder they are written in names its own module type: a stand-in written into a home a check names sits under this
 package's `"type": "module"` package file, and Node then reads the extensionless program as a module, where `require`
 is not defined (`package/test-harness/core/src/stand-in-node-program-files-for-tests.ts` says which machine measured it).
 */
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { environmentAFixtureChildMayInherit, } from './fixture-git-environment-for-tests.ts';
import { runGateCommand, } from './native-gate-run.ts';
import { isMissingPathError, } from './native-gate-paths.ts';
import {
  aStandInProgramThatEndsWithItsParent,
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Scratch parent of every fixture directory; never the system temporary directory, whose backing device is unknowable.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The verbs the stand-in reads a command's own verb from, in the order `mvm` takes them: the backend words come first, so
 the verb is the first word one of these names.
 */
const MVM_VERBS: readonly string[] = [
  'list',
  'push',
  'exec',
  'create',
  'destroy',
  'pull',
];

/**
 Environment variable naming the file the stand-in `mvm` reads its answers from.
 */
export const standInMvmAnswersVariable = 'MVM_STAND_IN_ANSWERS';

/**
 Environment variable naming the file the stand-in `mvm` records its calls in.
 */
export const standInMvmCallsVariable = 'MVM_STAND_IN_CALLS';

/**
 Environment variable naming the file the stand-in `node` records the recipe step's words in.
 */
export const standInRecipeCallsVariable = 'MVM_STAND_IN_RECIPE_CALLS';

/**
 Environment variable naming the file that says which recipe steps answer a failure instead of zero.

 The file holds one JSON object, whose keys are a step and a machine's name separated by a space (`"destroy zh-r2"`) and
 whose values are the status that step exits with. A step the file does not name ends zero, and a case whose file names
 none leaves the variable out: the stand-in then answers every step the way a recipe that worked does. It is how a case
 reaches a destroy whose second name's step failed without a recipe, a provider or a machine.
 */
export const standInRecipeFailuresVariable = 'MVM_STAND_IN_RECIPE_FAILURES';

/**
 Environment variable naming the folder that stands in for the machine's own files.

 A folder named here answers the two ways a call reads a file off the machine, by the file's own base name: `mvm pull`
 copies it to the host path the call named, and `mvm exec -- cat <path>` prints it. A read of a file the folder holds none
 of is the refusal the real `mvm` gives, so a case that forgets a file sees a read that failed rather than an empty one
 that passed.
 */
export const standInMachineFilesVariable = 'MVM_STAND_IN_MACHINE_FILES';

/**
 One answer the stand-in `mvm` gives to a verb: what it writes on each stream and the status it ends with.
 */
export type StandInAnswer = {
  /**
   The status the stand-in exits with.
   */
  readonly status: number;
  /**
   What it writes to standard output, nothing when it writes none.
   */
  readonly stdout?: string;
  /**
   What it writes to standard error, nothing when it writes none.
   */
  readonly stderr?: string;
};

/**
 The program written as `<programs>/mvm`.

 The verb's answers are read in order, one per call of that verb, and the last answer is repeated once its list is spent:
 a case hands the first answer of a verb that fails and the second that succeeds, which is the shape the record of issue
 6829 describes, where a later call's success erased the earlier call's reason.
 */
const standInMvmProgram = `
const fs = require('node:fs')
const verbs = ${JSON.stringify(MVM_VERBS,)}

const args = process.argv.slice(2)
const verb = args.find((word) => verbs.includes(word)) ?? ''
const answersPath = process.env.${standInMvmAnswersVariable}
const callsPath = process.env.${standInMvmCallsVariable}
const filesFolder = process.env.${standInMachineFilesVariable} ?? ''

const calls = fs.existsSync(callsPath)
  ? fs.readFileSync(callsPath, 'utf8').split(String.fromCharCode(10)).filter((line) => line !== '')
  : []
fs.appendFileSync(callsPath, JSON.stringify({ verb, args }) + String.fromCharCode(10))

// The machine's own files, when the fixture names a folder for them: a read is answered by the file's base name, and a
// file the folder holds none of is refused the way the real machine refuses it.
const path = require('node:path')
function machineFile(name) {
  const asked = path.join(filesFolder, path.basename(name))
  return filesFolder !== '' && fs.existsSync(asked) ? fs.readFileSync(asked, 'utf8') : undefined
}
// The page a follower asks for, which is the machine's own \`tail --lines=+<n> <log>\` and the marker mvm's drivers end a
// page with. A log the folder holds none of answers the line a script that ended zero writes, because the preparations
// before a call's own step are not what a case measures; a log it holds is read from the line asked for, as the machine
// reads it.
const pageOf = (word) => word.match(/^tail --lines=\\+(\\d+) '([^']*)'/)
const pageTextOf = (match) => {
  const content = machineFile(match[2])
  if (content === undefined) return 'DONE=0' + String.fromCharCode(10)
  const lines = content.split(String.fromCharCode(10))
  return lines.slice(Number(match[1]) - 1).join(String.fromCharCode(10))
}
if (verb === 'pull') {
  const content = machineFile(args[args.length - 2] ?? '')
  if (content === undefined) {
    process.stderr.write('cat: no such file' + String.fromCharCode(10))
    process.exitCode = 1
  } else {
    fs.writeFileSync(args[args.length - 1], content)
    process.exitCode = 0
  }
} else {
  const afterDash = args.slice(args.indexOf('--') + 1)
  const printed = verb === 'exec' && afterDash[0] === 'cat'
    ? machineFile(afterDash[1] ?? '')
    : undefined
  const page = verb === 'exec' && afterDash[0] !== undefined ? pageOf(afterDash[0]) : null
  if (printed !== undefined) {
    process.stdout.write(printed)
    process.exitCode = 0
  } else if (verb === 'exec' && afterDash[0] === 'cat') {
    process.stderr.write('cat: no such file' + String.fromCharCode(10))
    process.exitCode = 1
  } else if (page !== null) {
    process.stdout.write(pageTextOf(page))
    process.exitCode = 0
  } else {
    const answers = JSON.parse(fs.readFileSync(answersPath, 'utf8'))
    const queue = answers[verb] ?? []
    const earlier = calls.filter((line) => JSON.parse(line).verb === verb).length
    const answer = queue[Math.min(earlier, queue.length - 1)] ?? { status: 0 }
    if (typeof answer.stdout === 'string') process.stdout.write(answer.stdout)
    if (typeof answer.stderr === 'string') process.stderr.write(answer.stderr)
    process.exitCode = answer.status ?? 0
  }
}
`;

/**
 The program written as `<programs>/node`: it records the recipe step's own words, then ends with the status the fixture's
 failures file names for that step and machine, so a call that reached the recipe's `create` step is read from the record
 and no real recipe runs.
 */
const standInNodeProgram = `
const fs = require('node:fs')
const words = process.argv.slice(2)
fs.appendFileSync(process.env.${standInRecipeCallsVariable}, JSON.stringify(words) + String.fromCharCode(10))
const failuresPath = process.env.${standInRecipeFailuresVariable} ?? ''
if (failuresPath !== '' && fs.existsSync(failuresPath)) {
  const failures = JSON.parse(fs.readFileSync(failuresPath, 'utf8'))
  const step = words[1] ?? ''
  const at = words.indexOf('--name')
  const name = at === -1 ? '' : (words[at + 1] ?? '')
  const status = failures[step + ' ' + name]
  if (typeof status === 'number') process.exitCode = status
}
`;

/**
 One fixture's stand-in programs, the directory that goes first on a child's `PATH`, and the answers a case hands over.
 */
export type MvmStandIn = AsyncDisposable & {
  /**
   The fixture's own directory, which holds the answers file and the two records.
   */
  readonly directory: string;
  /**
   The directory holding the two stand-in programs, which a caller puts first on the `PATH` of a child it starts.
   */
  readonly programsDirectory: string;
  /**
   The file the stand-in `mvm` reads its answers from, which a case may rewrite between calls.
   */
  readonly answersPath: string;
  /**
   The file the stand-in `mvm` records its calls in, one JSON object per line.
   */
  readonly callsPath: string;
  /**
   The file the stand-in `node` records the recipe step's words in, one JSON array per line.
   */
  readonly recipeCallsPath: string;
  /**
   The file that says which recipe steps answer a failure instead of zero, which a case that wants none never rewrites.
   */
  readonly recipeFailuresPath: string;
  /**
   The folder that stands in for the machine's own files, which this fixture makes unless a case names its own.
   */
  readonly machineFiles: string;
  /**
   The environment a child driver runs with: no session place of this account, the stand-ins first on `PATH`, and
   `MVM_BACKEND` naming a backend so a driver that reads it instead of its words still names one.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 Create the stand-in programs of one fixture.

 @param answers - one list of answers per `mvm` verb, read in the order that verb is called; a verb given no list
   answers status zero and nothing

 @param machineFiles - a folder a case keeps the machine's own files in, whose base names are what the stand-in answers
   a read with; absent, this fixture makes an empty one

 @param recipeFailures - one status per recipe step and machine, keyed `<step> <name>` such as `destroy zh-r2`; absent,
   every recipe step the stand-in `node` answers ends zero

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using standIn = await createMvmStandIn({ answers: { list: [{ status: 0, stdout: 'zh-r1   active' }] } });
 ```
 */
export async function createMvmStandIn({
  answers = {},
  machineFiles,
  recipeFailures = {},
}: {
  readonly answers?: Readonly<Record<string, readonly StandInAnswer[]>>;
  readonly machineFiles?: string;
  readonly recipeFailures?: Readonly<Record<string, number>>;
} = {},): Promise<MvmStandIn> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The directory this fixture owns.
   */
  const directory = await mkdtemp(join(
    scratchParent,
    'git-policy-mvm-stand-in-',
  ));
  /**
   The directory that goes first on `PATH` and holds the two stand-in programs.
   */
  const programs = join(
    directory,
    'path',
  );
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      mvm: aStandInProgramThatEndsWithItsParent({ program: standInMvmProgram, }),
      node: standInNodeProgram,
    },
  },);
  /**
   The file the stand-in `mvm` reads its answers from.
   */
  const answersPath = join(
    directory,
    'mvm-answers.json',
  );
  await writeFile(
    answersPath,
    `${JSON.stringify(answers,)}\n`,
    { mode: ownerOnlyMode, },
  );
  /**
   The file the stand-in `mvm` records its calls in.
   */
  const callsPath = join(
    directory,
    'mvm-calls.jsonl',
  );
  /**
   The file the stand-in `node` records the recipe step's words in.
   */
  const recipeCallsPath = join(
    directory,
    'recipe-calls.jsonl',
  );
  /**
   The file that says which recipe steps answer a failure instead of zero.
   */
  const recipeFailuresPath = join(
    directory,
    'recipe-failures.json',
  );
  await writeFile(
    recipeFailuresPath,
    `${JSON.stringify(recipeFailures,)}\n`,
    { mode: ownerOnlyMode, },
  );
  /**
   The folder that stands in for the machine's own files, which a case that named its own keeps.
   */
  const machineFilesPath = machineFiles ?? join(
    directory,
    'machine-files',
  );
  await mkdir(
    machineFilesPath,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  return {
    directory,
    programsDirectory: programs,
    answersPath,
    callsPath,
    recipeCallsPath,
    recipeFailuresPath,
    machineFiles: machineFilesPath,
    environment: {
      ...environmentAFixtureChildMayInherit(),
      PATH: `${programs}:${searchPathOfThisProcess()}`,
      MVM_BACKEND: 'ovh',
      [standInMvmAnswersVariable]: answersPath,
      [standInMvmCallsVariable]: callsPath,
      [standInRecipeCallsVariable]: recipeCallsPath,
      [standInRecipeFailuresVariable]: recipeFailuresPath,
      [standInMachineFilesVariable]: machineFilesPath,
    } as Readonly<Record<string, string>>,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Read one record a stand-in wrote, answering with empty text when it never wrote the file.

 @param path - the record's path

 @returns the record's whole text, one entry per line, or empty text when nothing was recorded

 @throws Error when the file is there and cannot be read, which is no fixture this test made

 @example
 ```ts
 const calls = await standInRecord({ path: standIn.callsPath });
 ```
 */
export async function standInRecord({ path, }: { readonly path: string; },): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (isMissingPathError({ error, },))
      return '';
    throw error;
  }
}

/**
 Milliseconds one driver program of a case may run before the runner stops it.

 Every case of these stand-ins is a program that starts two or three short commands and answers, in less than two
 seconds on an idle disk. The bound judges no case: it only ends a driver that never would. One minute was too short for
 that on 2026-12-17, when the disk of a busy computer took more than five seconds for one write and the case that makes
 a repository took 62 seconds.
 */
const DRIVER_BOUND_MILLISECONDS = 600_000;

/**
 The name the driver program a case writes is given inside that case's own fixture folder, which is a folder no other
 case writes to.

 The name ends in `.mts` because the program is written with `import` and top-level `await`: Node reads a `.ts` file of a
 folder with no `package.json` as CommonJS, where neither is allowed, and reads `.mts` as the module it is.
 */
const DRIVER_PROGRAM_NAME = 'driver.mts';

/**
 What one driver of a case needs of the fixture it runs against: where its program is written and the environment it
 inherits.

 A fixture whose machine is a folder (`bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`) answers this and not the
 whole {@link MvmStandIn}, because it has no answers file and no guest recipe to record.
 */
export type StandInChildFixture = {
  /**
   The fixture's own directory, which the case's program is written into.
   */
  readonly directory: string;
  /**
   The environment the child runs with, which puts the fixture's programs first on `PATH`.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 This process's own search path, which the stand-ins' folder is put in front of.

 @returns the `PATH` this process was given, or the empty text where it names none

 @example
 ```ts
 searchPathOfThisProcess();
 ```
 */
function searchPathOfThisProcess(): string {
  /**
   The search path this process's own environment names, which no fixture's variable adds to.
   */
  const named = process.env
    .PATH;
  return named ?? '';
}

/**
 Run one program of a case's own as a child, with the stand-ins first on its `PATH` and no session place of this account.

 The subject of every case of this file is a process that starts `mvm` itself, so the case hands its program to a child
 rather than changing this process's `PATH` or its environment, which belong to the whole test run
 (`doc/how-to-write-this-packages-code-and-tests.md`, "Nothing a test changes may be process-wide"). The child is
 started by the gate commands' own bounded runner, so a driver that never ends is stopped at its bound.

 @param program - the program the child runs, which is written into the fixture's folder

 @param standIn - the fixture whose programs the child finds first, and whose records it writes

 @param variables - further variables the program reads, such as the module it imports

 @param programName - the name the program is written under, which two children of one fixture must differ in

 @param boundMilliseconds - how long the child may run before the runner stops it

 @returns its exit status and what it wrote on each stream

 @example
 ```ts
 const run = await runAStandInDriver({ program, standIn });
 expect(run.status,).toBe(0,);
 ```
 */
export async function runAStandInDriver({
  program,
  standIn,
  variables = {},
  programName = DRIVER_PROGRAM_NAME,
  boundMilliseconds = DRIVER_BOUND_MILLISECONDS,
}: {
  readonly program: string;
  readonly standIn: StandInChildFixture;
  readonly variables?: Readonly<Record<string, string>>;
  readonly programName?: string;
  readonly boundMilliseconds?: number;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The file the case's program is written to, inside the fixture's own folder.
   */
  const programPath = join(
    standIn.directory,
    programName,
  );
  await writeFile(
    programPath,
    program,
    { mode: ownerOnlyMode, },
  );
  /**
   How the driver ended, and what it wrote.
   */
  const outcome = await runGateCommand({
    program: process.execPath,
    args: [programPath,],
    deadlineMilliseconds: boundMilliseconds,
    environment: {
      ...standIn.environment,
      ...variables,
    } as NodeJS.ProcessEnv,
    workingDirectory: standIn.directory,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
    stderr: outcome.stderr,
  };
}

/**
 Every call one stand-in recorded, one entry per line that holds one.

 @param path - the record's path

 @returns each recorded entry as its own text, in the order the stand-in wrote them

 @throws Error when the record is there and cannot be read, which is no fixture this test made

 @example
 ```ts
 const calls = await standInCalls({ path: standIn.callsPath });
 ```
 */
export async function standInCalls({ path, }: { readonly path: string; },): Promise<readonly string[]> {
  return (await standInRecord({ path, },)).split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line !== '';
    },);
}
