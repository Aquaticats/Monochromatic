/**
 What the base image resolver does when its pull or its ID read runs past the deadline it gives that call.

 Both commands the resolver runs are bounded by a value measured from a real pull and a real inspect
 (`native-fuzz-base-image.ts`), and a campaign that waits on a registry must still end: the pull's deadline releases it,
 and the resolver then answers the way it answers any pull it did not get, from the copy the host holds, or with the
 pull's failure when there is none.

 Each control hands its own `podman` stand-in to the resolver through the environment, first on that call's search path.
 The stand-in never answers the verb under test and starts a child of its own in the group the deadline's stop reaches, so
 a stop that took only the program the resolver started is caught by the control's look at the process table.
 */
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import { withTimeout, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { CACHYOS_IMAGE_BY_LEVEL, } from '@monochromatic-dev/test-harness-core-matrix/ts';

import { stoppedGraceMilliseconds, } from './command-deadline.ts';
import {
  baseImageInspectDeadlineMilliseconds,
  baseImagePullDeadlineMilliseconds,
  type FuzzBaseImage,
  fuzzBaseImage,
} from './native-fuzz-base-image.ts';
import { environmentAFixtureChildMayInherit, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import { NativeVerificationError, } from './native-verification-process.ts';

//region Fixtures

/**
 Private scratch parent outside the repository, whose backing device is known, as the other controls of this folder use
 (`native-verification-process.unit.test.ts`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Permission bits that give this account alone access to a fixture.
 */
const ownerOnlyMode = 0o700;

/**
 Milliseconds this file's own looks at the process table allow, which is a multiple of the grace a stopped command is
 given and never a bound the code under test keeps.
 */
const processLookPatienceMilliseconds = stoppedGraceMilliseconds * 6;

/**
 Milliseconds between two looks at the process table, which is short enough that a look finds a process soon after it
 started.
 */
const processLookPauseMilliseconds = Math.max(
  1,
  Math.round(stoppedGraceMilliseconds / 250),
);

/**
 What the stand-in `podman` answers one verb with.
 */
type StandInAnswer = {
  /**
   Text it writes to standard output, and nothing when it is empty.
   */
  readonly stdout: string;
  /**
   Text it writes to standard error, and nothing when it is empty.
   */
  readonly stderr: string;
  /**
   Status it exits with.
   */
  readonly status: number;
  /**
   Whether it never answers, holding the call until the deadline stops it.
   */
  readonly holds: boolean;
};

/**
 Image ID the stand-in answers `podman image inspect` with: what this host's `podman image inspect
 docker.io/cachyos/cachyos-v4:latest --format '{{.Id}}'` printed on 2026-11-29, as a real capture in the form the resolver
 reads.
 */
const imageId = 'sha256:f13681d171c4a484c9acb93c13eedb815ebaa6eefe3158d632d47bb668052e41';

/**
 The digits of {@link imageId}, which is what the resolver keeps as the copy's ID after it drops the client's prefix.
 */
const imageIdDigits = imageId.slice(
  'sha256:'.length,
);

/**
 What a real `podman image inspect` printed for an image the store does not hold, and the status it exited with: `podman
 image inspect docker.io/cachyos/cachyos-does-not-exist:latest --format '{{.Id}}'`, which exited 125 on 2026-11-29.
 */
const missingImageAnswer: StandInAnswer = {
  stdout: '',
  stderr: 'Error: docker.io/cachyos/cachyos-does-not-exist:latest: image not known',
  status: 125,
  holds: false,
};

/**
 What a real `podman pull --quiet` printed for a repository the registry has none of, and the status it exited with:
 `podman pull --quiet --policy=newer docker.io/cachyos/cachyos-does-not-exist:latest`, which exited 125 on 2026-11-29.
 */
const refusedPullAnswer: StandInAnswer = {
  stdout: '',
  stderr: 'Error: unable to copy from source docker://cachyos/cachyos-does-not-exist:latest: initializing source'
    + ' docker://cachyos/cachyos-does-not-exist:latest: reading manifest latest in'
    + ' docker.io/cachyos/cachyos-does-not-exist: requested access to the resource is denied',
  status: 125,
  holds: false,
};

/**
 What the stand-in answers a pull that worked with: `--quiet` prints the config digest alone, and the ID read that
 follows it reports the same digest with its prefix.
 */
const pulledAnswer: StandInAnswer = {
  stdout: imageIdDigits,
  stderr: '',
  status: 0,
  holds: false,
};

/**
 The answer of a verb the stand-in never answers.
 */
const heldAnswer: StandInAnswer = {
  stdout: '',
  stderr: '',
  status: 0,
  holds: true,
};

/**
 The stand-in `podman`: it records every call, answers the verb the control gives it an answer for, and holds the other
 one while starting a child that holds it too.

 The child is in the stand-in's own process group, which is the group a deadline's stop reaches, and its own argument is
 the fixture's directory, which no other control of this machine shares. So a stop that took the program the resolver
 started and left its child running is what the control's look at the process table finds.

 It is a stand-in and not a copy of the client: the two failure answers above are real captures with the statuses the real
 client exited with, and everything it does while holding a call is this file's own.
 */
const standInPodmanProgram = `const { spawn } = require('node:child_process');
const { appendFileSync } = require('node:fs');
const { join } = require('node:path');

const directory = __DIRECTORY__;
const answers = __ANSWERS__;
const args = process.argv.slice(2);
appendFileSync(join(directory, 'calls.jsonl'), JSON.stringify(args) + '\\n');
const verb = args[0] === 'image' ? 'inspect' : 'pull';
const answer = answers[verb];
if (answer.holds) {
  spawn(process.execPath, ['--eval', 'setTimeout(() => {}, 600000)', directory], { stdio: 'ignore' });
  setTimeout(() => {}, 600000);
} else {
  if (answer.stdout !== '') { process.stdout.write(answer.stdout + '\\n'); }
  if (answer.stderr !== '') { process.stderr.write(answer.stderr + '\\n'); }
  process.exit(answer.status);
}
`;

/**
 The two answers the stand-in answers with, as the JavaScript inside its own text spells them.

 @param pull - what it answers `podman pull` with

 @param inspect - what it answers `podman image inspect` with

 @returns the answers as one object literal's text

 @example
 ```ts
 const answers = standInAnswersText({ pull: heldAnswer, inspect: missingImageAnswer });
 ```
 */
function standInAnswersText({
  pull,
  inspect,
}: {
  readonly pull: StandInAnswer;
  readonly inspect: StandInAnswer;
},): string {
  return JSON.stringify({
    pull,
    inspect,
  },);
}

/**
 One stand-in `podman` fixture: the directory holding it, and the environment a resolver call needs to find it.
 */
type StandIn = AsyncDisposable & {
  /**
   Directory the stand-in writes its call log to and names in its child's arguments.
   */
  readonly directory: string;
  /**
   The environment that puts the stand-in first on the search path of the call the resolver makes, with no session place
   of this account among its variables.
   */
  readonly environment: NodeJS.ProcessEnv;
};

/**
 Create one stand-in `podman`, with an answer per verb.

 @param pull - what it answers `podman pull` with

 @param inspect - what it answers `podman image inspect` with

 @returns the fixture, removed when the caller's scope ends

 @example
 ```ts
 await using standIn = await createStandIn({ pull: heldAnswer, inspect: missingImageAnswer });
 ```
 */
async function createStandIn({
  pull,
  inspect,
}: {
  readonly pull: StandInAnswer;
  readonly inspect: StandInAnswer;
},): Promise<StandIn> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   This fixture's own directory, named so a stray one says which file made it, and removed by the disposal below once the
   control that made it has ended: it is not declared with `await using` here, which would remove it as this function
   returned and leave the resolver finding the real client on the search path instead.
   */
  const tree = await mkdtempDisposable(join(
    scratchParent,
    'git-policy-fuzz-base-image-deadline-',
  ),);
  /**
   The directory the stand-in program lives in, which goes first on the search path.
   */
  const programs = join(
    tree.path,
    'path',
  );
  await mkdir(
    programs,
    { recursive: true, },
  );
  /**
   The stand-in's text, with this fixture's own directory in it.
   */
  const withDirectory = standInPodmanProgram.replaceAll('__DIRECTORY__', JSON.stringify(tree.path,),);
  /**
   The stand-in's text, with the two answers it answers with.
   */
  const program = withDirectory.replaceAll('__ANSWERS__', standInAnswersText({
    pull,
    inspect,
  },),);
  await writeStandInNodePrograms({
    folder: programs,
    programs: { podman: program, },
  },);
  return {
    directory: tree.path,
    environment: {
      ...environmentAFixtureChildMayInherit(),
      PATH: `${programs}:${process.env.PATH ?? ''}`,
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await tree[Symbol.asyncDispose]();
    },
  };
}

/**
 Read one file of a fixture, answering empty text when it is not there.

 @param path - the file to read

 @returns its text, or empty text when no fixture wrote it

 @example
 ```ts
 const text = await readFileOrNothing({ path: join(directory, 'calls.jsonl') });
 ```
 */
async function readFileOrNothing({ path, }: { readonly path: string; },): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null) && ('code' in error) && (error.code === 'ENOENT'))
      return '';
    throw error;
  }
}

/**
 The calls the stand-in recorded, oldest first.

 @param directory - the stand-in's own directory

 @returns one argument array per call, and none when it was never called

 @example
 ```ts
 const calls = await recordedCalls({ directory: standIn.directory });
 ```
 */
async function recordedCalls({ directory, }: { readonly directory: string; },): Promise<readonly (readonly string[])[]> {
  /**
   The recorded call log, whose absence means the resolver never reached the stand-in.
   */
  const text = await readFileOrNothing({ path: join(
    directory,
    'calls.jsonl',
  ), },);
  return text.split('\n',)
    .filter(function hasText(line) {
      return line !== '';
    },)
    .map(function readLine(line) {
      return JSON.parse(line,) as string[];
    },);
}

/**
 Whether a failed read of the process table is one of the answers a look wants: a process that ended, or one this account
 may not read.

 @param error - the caught read failure

 @returns true for the failures a look steps over

 @example
 ```ts
 if (isMissingProcessError({ error })) continue;
 ```
 */
function isMissingProcessError({ error, }: { readonly error: unknown; },): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  if (error.code === 'ENOENT')
    return true;
  if (error.code === 'ESRCH')
    return true;
  if (error.code === 'EACCES')
    return true;
  return error.code === 'EPERM';
}

/**
 Every process of this machine whose arguments hold one text.

 Each process is read by its own command line, which is the arguments it was started with and never its environment:
 nothing here reads `/proc/<pid>/environ` (`AGENTS.md`, the rule against printing an environment).

 @param text - the text to look for, which is one fixture's own directory

 @returns the process numbers whose arguments hold that text

 @example
 ```ts
 const holding = await processesNaming({ text: standIn.directory });
 ```
 */
async function processesNaming({ text, }: { readonly text: string; },): Promise<readonly number[]> {
  /**
   Every process this machine runs, as the kernel lists them.
   */
  const entries = await readdir('/proc',);
  /**
   The process numbers whose arguments hold the text.
   */
  const holding: number[] = [];
  for (const entry of entries) {
    if (entry === '')
      continue;
    if (!Number.isInteger(Number(entry,)))
      continue;
    try {
      // oxlint-disable-next-line no-await-in-loop -- one entry's own arguments, which the kernel answers alone
      const commandLine = await readFile(
        `/proc/${entry}/cmdline`,
        'utf8',
      );
      if (commandLine.includes(text,))
        holding.push(Number(entry,),);
    }
    catch (error) {
      // A process that ended between the listing and the read leaves nothing to read, which is the answer this look wants
      // for it.
      if (isMissingProcessError({ error, },))
        continue;
      throw error;
    }
  }
  return holding;
}

/**
 Wait one pause between two looks.

 @param milliseconds - how long to pause

 @returns once the pause has passed

 @example
 ```ts
 await pause({ milliseconds: processLookPauseMilliseconds });
 ```
 */
async function pause({ milliseconds, }: { readonly milliseconds: number; },): Promise<void> {
  await new Promise(function afterThePause(resolve) {
    setTimeout(
      resolve,
      milliseconds,
    );
  },);
}

/**
 Wait until no process names one fixture's directory, and fail at the bound saying which still did.

 @param text - the fixture directory a stopped call's stand-in and its child carry

 @throws NativeVerificationError naming the processes that still named the directory after the bound
 */
async function waitsForNoProcessNaming({ text, }: { readonly text: string; },): Promise<void> {
  /**
   When this wait gives up, which is this file's own bound and never a bound the code under test keeps.
   */
  const deadline = performance.now() + processLookPatienceMilliseconds;
  for (;;) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the table, then one pause, is the wait itself
    const holding = await processesNaming({ text, },);
    if (holding.length === 0)
      return;
    if (performance.now() >= deadline) {
      throw new NativeVerificationError(
        `processes ${holding.join(', ')} still talked about ${text} ${String(processLookPatienceMilliseconds)} ms after the command that started them was stopped, so a process the stand-in started outlived the deadline.`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- one look each pause is what this wait is
    await pause({ milliseconds: processLookPauseMilliseconds, },);
  }
}

/**
 End the processes one fixture's stand-in started, so a control that failed its assertions leaves nothing running.

 The numbers come from this control's own look at the process table for the fixture directory its stand-in named, so they
 name processes this control's own stand-in started and never a process found by a pattern or this test's own process
 (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`, "Own every child, end it on every path").

 @param text - the fixture directory those processes carry

 @returns nothing
 */
async function endsProcessesNaming({ text, }: { readonly text: string; },): Promise<void> {
  /**
   The processes this control's stand-in started, as the table has them now.
   */
  const holding = await processesNaming({ text, },);
  for (const number of holding) {
    try {
      process.kill(
        number,
        'SIGKILL',
      );
    }
    catch (error) {
      if (((typeof error) === 'object') && (error !== null) && ('code' in error) && (error.code === 'ESRCH'))
        continue;
      throw error;
    }
  }
}

/**
 Run the resolver under this control's own window, which is the bound the code owes plus the patience this file's looks at
 the process table allow.

 The window is the control's and never the code's: it releases a body whose resolver never returns, so the fixture is
 disposed and the stand-in's processes are ended instead of outliving the control.

 @param resolve - the resolution under test

 @param codeOwesMilliseconds - the bound the code under test owes the call this control is about

 @param what - what the control waited for, said in its own words when the window runs out

 @returns what the resolution answered

 @throws Error naming the window and what it waited for

 @example
 ```ts
 const base = await withinTheControlsWindow({ resolve: async () => fuzzBaseImage({ imageName: 'x' }), codeOwesMilliseconds: baseImagePullDeadlineMilliseconds, what: 'the resolver answered' });
 ```
 */
async function withinTheControlsWindow<T>({
  resolve,
  codeOwesMilliseconds,
  what,
}: {
  readonly resolve: () => Promise<T>;
  readonly codeOwesMilliseconds: number;
  readonly what: string;
},): Promise<T> {
  return await withTimeout({
    promise: resolve(),
    ms: codeOwesMilliseconds + processLookPatienceMilliseconds,
    label: what,
  },);
}

/**
 The refusal of a resolution this control requires to fail.

 @param resolve - the resolution under test

 @returns the error it refused with

 @throws NativeVerificationError when the resolution answered where this control required a refusal

 @example
 ```ts
 const caught = await refusalOf(async () => fuzzBaseImage({ imageName: 'git-policy-cli-fuzz' }));
 ```
 */
async function refusalOf(resolve: () => Promise<unknown>,): Promise<unknown> {
  try {
    await resolve();
  }
  catch (error) {
    return error;
  }
  throw new NativeVerificationError('the resolver answered a base image where this control requires a refusal');
}

/**
 Whether one image reference is one the resolver may answer on this host's CPU level.

 @param reference - the reference a pull or an answer named

 @returns true for one of the resolver's own CachyOS `latest` references

 @example
 ```ts
 namesOneOfTheResolversImages('docker.io/cachyos/cachyos-v4:latest');
 ```
 */
function namesOneOfTheResolversImages(reference: string,): boolean {
  return Object.values(CACHYOS_IMAGE_BY_LEVEL,)
    .some(function isTheReference(allowed) {
      return allowed === reference;
    },);
}

/**
 The image reference the one recorded pull named.

 @param calls - what the stand-in recorded

 @returns the reference, or the empty string when no pull was recorded

 @example
 ```ts
 const image = pulledImageOf({ calls: await recordedCalls({ directory: standIn.directory }) });
 ```
 */
function pulledImageOf({ calls, }: { readonly calls: readonly (readonly string[])[]; },): string {
  /**
   The pull the resolver recorded, whose fourth argument is the reference it settled on.
   */
  const pull = calls.find(function isPull(args) {
    return args[0] === 'pull';
  },);
  return pull?.[3] ?? '';
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: fuzzBaseImage.name,
      children: [
        //region A pull the deadline ends

        it({
          name: 'returns from a pull its deadline ended, naming the image and the deadline, and continues from the copy the host holds',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: heldAnswer,
              inspect: {
                stdout: imageId,
                stderr: '',
                status: 0,
                holds: false,
              },
            },);
            await using ended = {
              async [Symbol.asyncDispose](): Promise<void> {
                await endsProcessesNaming({ text: standIn.directory, },);
              },
            };
            /**
             The warnings the resolver said, which a person reads before the campaign's containers start.
             */
            const warnings: string[] = [];
            ctx.sinon.stub(
              console,
              'warn',
            )
              .callsFake(function recordWarning(line: string) {
                warnings.push(line,);
              },);
            /**
             When the resolver was asked.
             */
            const askedAt = performance.now();
            /**
             What the resolver answered, which it must answer rather than throw because the host holds a copy.
             */
            const base: FuzzBaseImage = await withinTheControlsWindow({
              resolve: async function resolves() {
                return await fuzzBaseImage({
                  imageName: 'git-policy-cli-fuzz',
                  environment: standIn.environment,
                },);
              },
              codeOwesMilliseconds: baseImagePullDeadlineMilliseconds,
              what: 'the resolver answered after the pull its deadline ended',
            },);
            /**
             How long the whole resolution took, which holds the pull's own deadline and the ID read after it.
             */
            const elapsed = performance.now() - askedAt;
            expect(elapsed,).toBeGreaterThanOrEqual(baseImagePullDeadlineMilliseconds,);
            expect(elapsed,).toBeLessThan(baseImagePullDeadlineMilliseconds * 2,);
            expect(warnings.join('\n',),).toContain(`was ended at its ${String(baseImagePullDeadlineMilliseconds)} ms deadline`,);
            expect(warnings.join('\n',),).toContain(base.image,);
            expect(warnings.join('\n',),).toContain('continues from the copy the host holds',);
            expect(base.id,).toBe(imageIdDigits,);
            expect(namesOneOfTheResolversImages(base.image,),).toBe(true,);
            expect(base.buildArguments,).toEqual([
              '--build-arg',
              `CACHYOS_IMAGE=${base.image}`,
            ],);
            /**
             What the stand-in was asked, which proves the copy came from the ID read and not from nothing.
             */
            const calls = await recordedCalls({ directory: standIn.directory, },);
            expect(calls.map(function verbOf(args) {
              return args[0];
            },),).toEqual([
              'pull',
              'image',
            ],);
            expect(pulledImageOf({ calls, },),).toBe(base.image,);
            await waitsForNoProcessNaming({ text: standIn.directory, },);
          },
          timeout: baseImagePullDeadlineMilliseconds * 2,
        },),
        it({
          name: 'stops the campaign when the pull was ended at its deadline and the host holds no copy, naming the image and the deadline',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: heldAnswer,
              inspect: missingImageAnswer,
            },);
            await using ended = {
              async [Symbol.asyncDispose](): Promise<void> {
                await endsProcessesNaming({ text: standIn.directory, },);
              },
            };
            ctx.sinon.stub(
              console,
              'warn',
            );
            /**
             The refusal of a campaign whose pull its deadline ended and whose host holds no copy.
             */
            const caught = await refusalOf(async function resolves() {
              await withinTheControlsWindow({
                resolve: async function answers() {
                  return await fuzzBaseImage({
                    imageName: 'monochromatic-lint-fuzz',
                    environment: standIn.environment,
                  },);
                },
                codeOwesMilliseconds: baseImagePullDeadlineMilliseconds,
                what: 'the resolver refused a campaign whose host holds no copy',
              },);
            },);
            /**
             The image the stand-in's pull was asked for, which the refusal must name.
             */
            const image = pulledImageOf({ calls: await recordedCalls({ directory: standIn.directory, },), });
            expect(caught,).toBeInstanceOf(NativeVerificationError,);
            expect((caught as Error).message,).toContain(`Pulling ${image} was ended at its ${String(baseImagePullDeadlineMilliseconds)} ms deadline`,);
            expect((caught as Error).message,).toContain('the host holds no copy',);
            expect(namesOneOfTheResolversImages(image,),).toBe(true,);
            await waitsForNoProcessNaming({ text: standIn.directory, },);
          },
          timeout: baseImagePullDeadlineMilliseconds * 2,
        },),

        //endregion A pull the deadline ends

        //region An ID read the deadline ends

        it({
          name: 'stops the campaign when the ID read was ended at its deadline, naming the image and the deadline',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: pulledAnswer,
              inspect: heldAnswer,
            },);
            await using ended = {
              async [Symbol.asyncDispose](): Promise<void> {
                await endsProcessesNaming({ text: standIn.directory, },);
              },
            };
            ctx.sinon.stub(
              console,
              'warn',
            );
            /**
             The refusal of a campaign whose ID read its deadline ended.
             */
            const caught = await refusalOf(async function resolves() {
              await withinTheControlsWindow({
                resolve: async function answers() {
                  return await fuzzBaseImage({
                    imageName: 'git-policy-cli-fuzz',
                    environment: standIn.environment,
                  },);
                },
                codeOwesMilliseconds: baseImageInspectDeadlineMilliseconds,
                what: 'the resolver refused an ID read its deadline ended',
              },);
            },);
            /**
             The image the stand-in's pull was asked for, which the refusal must name.
             */
            const image = pulledImageOf({ calls: await recordedCalls({ directory: standIn.directory, },), });
            expect(caught,).toBeInstanceOf(NativeVerificationError,);
            expect((caught as Error).message,).toContain(`Reading the ID of ${image} was ended at its ${String(baseImageInspectDeadlineMilliseconds)} ms deadline`,);
            await waitsForNoProcessNaming({ text: standIn.directory, },);
          },
          timeout: baseImageInspectDeadlineMilliseconds * 2,
        },),

        //endregion An ID read the deadline ends

        //region Answers a pull that was not stopped already had

        it({
          name: 'answers the base image of a pull that worked, without a warning',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: pulledAnswer,
              inspect: {
                stdout: imageId,
                stderr: '',
                status: 0,
                holds: false,
              },
            },);
            /**
             Whether the resolver warned at all, which a pull that worked does not.
             */
            const warned = ctx.sinon.stub(
              console,
              'warn',
            );
            /**
             The answer of a campaign whose registry answered.
             */
            const base = await withinTheControlsWindow({
              resolve: async function resolves() {
                return await fuzzBaseImage({
                  imageName: 'git-policy-cli-fuzz',
                  environment: standIn.environment,
                },);
              },
              codeOwesMilliseconds: baseImageInspectDeadlineMilliseconds,
              what: 'the resolver answered a pull and an ID read that both worked',
            },);
            expect(base.id,).toBe(imageIdDigits,);
            expect(namesOneOfTheResolversImages(base.image,),).toBe(true,);
            expect(warned.called,).toBe(false,);
          },
          timeout: baseImageInspectDeadlineMilliseconds,
        },),
        it({
          name: 'continues from the copy the host holds when the registry refused the pull, and keeps what it said',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: refusedPullAnswer,
              inspect: {
                stdout: imageId,
                stderr: '',
                status: 0,
                holds: false,
              },
            },);
            /**
             The warnings the resolver said, which a refused pull earns one of.
             */
            const warnings: string[] = [];
            ctx.sinon.stub(
              console,
              'warn',
            )
              .callsFake(function recordWarning(line: string) {
                warnings.push(line,);
              },);
            /**
             The answer of a campaign whose registry refused the pull and whose host holds a copy.
             */
            const base = await withinTheControlsWindow({
              resolve: async function resolves() {
                return await fuzzBaseImage({
                  imageName: 'git-policy-cli-fuzz',
                  environment: standIn.environment,
                },);
              },
              codeOwesMilliseconds: baseImageInspectDeadlineMilliseconds,
              what: 'the resolver answered a refused pull from the copy the host holds',
            },);
            expect(warnings.join('\n',),).toContain(`Pulling ${base.image} failed (status ${String(refusedPullAnswer.status)})`,);
            expect(warnings.join('\n',),).toContain('continuing with the copy the host holds',);
            expect(warnings.join('\n',),).toContain(refusedPullAnswer.stderr,);
            expect(base.id,).toBe(imageIdDigits,);
          },
          timeout: baseImageInspectDeadlineMilliseconds,
        },),
        it({
          name: 'stops the campaign when the registry refused the pull and the host holds no copy, keeping what it said',
          fn: async ctx => {
            await using standIn = await createStandIn({
              pull: refusedPullAnswer,
              inspect: missingImageAnswer,
            },);
            ctx.sinon.stub(
              console,
              'warn',
            );
            /**
             The refusal of a campaign whose registry refused the pull and whose host holds no copy.
             */
            const caught = await refusalOf(async function resolves() {
              await withinTheControlsWindow({
                resolve: async function answers() {
                  return await fuzzBaseImage({
                    imageName: 'monochromatic-lint-fuzz',
                    environment: standIn.environment,
                  },);
                },
                codeOwesMilliseconds: baseImagePullDeadlineMilliseconds,
                what: 'the resolver refused a campaign whose host holds no copy',
              },);
            },);
            /**
             The image the stand-in's pull was asked for, which the refusal must name.
             */
            const image = pulledImageOf({ calls: await recordedCalls({ directory: standIn.directory, },), });
            expect(caught,).toBeInstanceOf(NativeVerificationError,);
            expect((caught as Error).message,).toContain(`Pulling ${image} failed (status ${String(refusedPullAnswer.status)}) and the host holds no copy.`,);
            expect((caught as Error).message,).toContain(refusedPullAnswer.stderr,);
          },
          timeout: baseImageInspectDeadlineMilliseconds,
        },),

        //endregion Answers a pull that was not stopped already had
      ],
    }),
  ],
});
