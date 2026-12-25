/**
 What one plain start of `repository-link-check` does to the drive: the files it opens and reads, what it changes, and
 the programs it starts.

 Every tool starts the check before its own work, so each file it opens is paid for at every tool start. A fast drive
 hides that work, so it is counted and never timed: the one identity file, the one marker and the source modules the
 built command's stale-copy guard reads are each read once, nothing is changed, and no program besides Node is started.

 The stand-in link and repository lie in a fixture the test makes. Their filesystem's UUID is the host's when it has
 one. When it has none (an overlay root, or a container, say), the fixture's repository lives on a stand-in drive in a
 private mount namespace, which the test enters with `nsenter` to start the Node that runs the check; that Node is the
 accounted program.

 Node's own looks at files and its search for a `package.json` are not bounded: how often Node reads one follows its
 loader and not this check's work. The check's reads of the system's mount table and udev links lie outside the counted
 folders, because they name the stand-in drive and no file of the fixture.

 Linux and `strace` only.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  sep,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import {
  scratchRoot,
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ROOT_COMMIT_MARKER,
  realProbe,
  resolveCommand,
  writeIdentity,
} from '../dist/final/node/index.mjs';

/**
 Built command the package manifest and README name, which a person runs.
 */
const COMMAND_PATH = fileURLToPath(
  new URL('../dist/final/node/check.mjs', import.meta.url,),
);

/**
 Folder of the package, whose built command and source modules one start reads.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Text of the marker the check compares with the recorded root commit; a stand-in value, not a commit hash.
 */
const ROOT_COMMIT = 'the first commit of the stand-in repository';

/**
 Invented filesystem UUID the stand-in drive answers with when the host's own filesystem has none; a name, not a hash.
 */
const INVENTED_DRIVE_UUID = 'stand-in-drive-uuid';

/**
 Variable a run sets to state that it knows this host offers neither a filesystem UUID nor a private mount namespace.
 */
const NO_FILESYSTEM_UUID_VARIABLE = 'MONOCHROMATIC_TEST_KNOWS_NO_FILESYSTEM_UUID';

/**
 For a kind of look or search this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 Search path of the fixture's own tools: the run's, then the standard folders.
 */
const TOOL_PATH = `${process.env.PATH ?? ''}:/usr/bin:/bin`;

/**
 What this run's scratch filesystem answers when the check asks for its UUID; empty when it has none.
 */
const SCRATCH_FILESYSTEM_UUID = await realProbe.uuidOf(scratchRoot(),);

/**
 A helper process holding the stand-in drive in a private mount namespace, ended when its scope leaves.
 */
type StandInDrive = AsyncDisposable & {
  readonly pid: number;
};

/**
 Asks whether this host lets a test make a private user and mount namespace.

 @returns the lack of that ability, or nothing when it is there

 @example
 ```ts
 const need = await probePrivateMountNamespace();
 ```
 */
async function probePrivateMountNamespace(): Promise<NeedProbe> {
  const child = spawn(
    'unshare',
    [
      '--user',
      '--map-root-user',
      '--mount',
      '--propagation',
      'private',
      process.execPath,
      '--eval',
      '',
    ],
    {
      env: { PATH: TOOL_PATH, },
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   Pieces of the helper's standard error, as it arrives.
   */
  const errorChunks: string[] = [];
  child.stderr.setEncoding('utf8',);
  child.stderr.on(
    'data',
    (chunk: string,) => {
      errorChunks.push(chunk,);
    },
  );
  const outcome = await new Promise<{
    readonly ok: boolean;
    readonly detail: string;
  }>((resolve) => {
    child.once(
      'error',
      (error: Error,) => {
        resolve({
          ok: false,
          detail: `unshare could not be started: ${error.message}`,
        },);
      },
    );
    child.once(
      'close',
      () => {
        /**
         Whether the helper left cleanly.
         */
        const ok = child.exitCode === 0;
        const stderrText = errorChunks.join('',)
          .trim();
        resolve({
          ok,
          detail: ok
            ? ''
            : `unshare could not make a private mount namespace (exit ${String(child.exitCode,)}): ${stderrText}`,
        },);
      },
    );
  },);
  if (outcome.ok) {
    return {};
  }
  return {
    lack: {
      reason: outcome.detail,
      variable: NO_FILESYSTEM_UUID_VARIABLE,
    },
  };
}

/**
 Starts a helper process in a private user and mount namespace, whose `/dev/disk/by-uuid` names an invented drive and
 whose repository path is a stand-in drive with the marker inside it.

 @param home - home folder the namespace starts with

 @param repository - existing folder the stand-in drive is mounted on

 @param holderFolder - folder the original `/dev/null` is kept in while `/dev` is replaced

 @param driveUuid - invented UUID name the stand-in drive answers with

 @returns process number of the helper, and disposal that ends it

 @throws {@link Error} when the helper ends before its stand-in drive is ready

 @example
 ```ts
 const standIn = await startStandInDrive({ home, repository, holderFolder, driveUuid, });
 ```
 */
async function startStandInDrive(
  {
    home,
    repository,
    holderFolder,
    driveUuid,
  }: {
    readonly home: string;
    readonly repository: string;
    readonly holderFolder: string;
    readonly driveUuid: string;
  },
): Promise<StandInDrive> {
  /**
   Setup the helper runs inside the private namespace; it is JavaScript for the Node that starts it.
   */
  const helperCode = `
import { execFileSync } from 'node:child_process';
import { mkdir, symlink, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
const repository = ${JSON.stringify(
    repository,
  )};
const holderFolder = ${JSON.stringify(
    holderFolder,
  )};
const driveUuid = ${JSON.stringify(
    driveUuid,
  )};
const markerText = ${JSON.stringify(
    `${ROOT_COMMIT}\n`,
  )};
await mkdir(holderFolder, { recursive: true });
const nullHolder = join(holderFolder, 'null');
await writeFile(nullHolder, '');
execFileSync('mount', ['--bind', '/dev/null', nullHolder]);
execFileSync('mount', ['--types', 'tmpfs', 'tmpfs', '/dev']);
await mkdir('/dev/disk/by-uuid', { recursive: true });
await mkdir('/dev/fakedrive-860', { recursive: true });
await symlink('/dev/fakedrive-860', '/dev/disk/by-uuid/' + driveUuid);
await writeFile('/dev/null', '');
execFileSync('mount', ['--bind', nullHolder, '/dev/null']);
execFileSync('mount', ['--types', 'tmpfs', '/dev/fakedrive-860', repository]);
await mkdir(join(repository, '.git'), { recursive: true });
await writeFile(join(repository, '.git', 'monochromatic-root-commit'), markerText);
process.stdout.write('READY\\n');
setInterval(() => {}, 1 << 30);
`;
  const child = spawn(
    'unshare',
    [
      '--user',
      '--map-root-user',
      '--mount',
      '--propagation',
      'private',
      process.execPath,
      '--input-type=module',
      '--eval',
      helperCode,
    ],
    {
      env: {
        HOME: home,
        PATH: TOOL_PATH,
        TMPDIR: home,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Pieces of the helper's standard error, as it arrives.
   */
  const errorChunks: string[] = [];
  child.stderr.setEncoding('utf8',);
  child.stderr.on(
    'data',
    (chunk: string,) => {
      errorChunks.push(chunk,);
    },
  );
  const ended = new Promise<void>((resolve) => {
    child.once(
      'exit',
      () => {
        resolve();
      },
    );
    child.once(
      'error',
      () => {
        resolve();
      },
    );
  },);
  const ready = await new Promise<{
    readonly ready: boolean;
    readonly detail: string;
  }>((resolve) => {
    let output = '';
    let settled = false;
    /**
     Answers once with whether the drive is ready.

     @param ok - whether the stand-in drive is ready

     @param detail - why it is not, when it is not
     */
    function settle(ok: boolean, detail: string,): void {
      if (settled) {
        return;
      }
      settled = true;
      resolve({
        ready: ok,
        detail,
      },);
    }
    child.stdout.setEncoding('utf8',);
    child.stdout.on(
      'data',
      (chunk: string,) => {
        output += chunk;
        if (output.includes('READY',)) {
          settle(
            true,
            '',
          );
        }
      },
    );
    child.once(
      'error',
      (error: Error,) => {
        settle(
          false,
          `unshare could not be started: ${error.message}`,
        );
      },
    );
    child.once(
      'close',
      () => {
        const stderrText = errorChunks.join('',)
          .trim();
        const ending = `exit ${String(child.exitCode,)}, signal ${String(child.signalCode,)}`;
        settle(
          false,
          `the helper in the private mount namespace ended before its stand-in drive was ready (${ending}): ${stderrText}`,
        );
      },
    );
  },);
  if (!ready.ready) {
    child.kill('SIGKILL',);
    await ended;
    throw new Error(ready.detail,);
  }
  const { pid, } = child;
  if (pid === undefined) {
    child.kill('SIGKILL',);
    await ended;
    throw new Error('the private mount namespace helper has no process number',);
  }
  return {
    pid,
    async [Symbol.asyncDispose](): Promise<void> {
      child.kill('SIGKILL',);
      await ended;
    },
  };
}

/**
 How a run goes on when this host offers neither a filesystem UUID nor a private mount namespace.
 */
const HOW_TO_GO_ON_WITHOUT_A_FILESYSTEM_UUID = (variable: string,): string =>
  `This host answered no filesystem UUID under /dev/disk/by-uuid and refused a private user and mount namespace; `
    + `set ${variable} to any non-empty text to pass this test over when the run knows this host can offer neither.`;

const standInDriveNeed = SCRATCH_FILESYSTEM_UUID === '' ? await probePrivateMountNamespace() : {};

await describe({
  name: 'how much disk a repository link check takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the identity, the link, the marker and the source modules once, changes nothing and starts only the Node that runs it',
      ...testWithItsNeeds({
        ...standInDriveNeed,
        howToGoOn: HOW_TO_GO_ON_WITHOUT_A_FILESYSTEM_UUID,
        fn: async () => {
          await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-link-check-', },);
          /**
           Folder of the run, under the one name the kernel gives it.
           */
          const root = await realpath(scratch.path,);
          /**
           Disposable home of the run, holding the recorded identity and the stand-in link.
           */
          const home = join(
            root,
            'home',
          );
          /**
           Stand-in repository folder the link points at.
           */
          const repository = join(
            root,
            'repository',
          );
          /**
           Stand-in link a person's tools start the check on.
           */
          const link = join(
            home,
            'Monochromatic',
          );
          /**
           Marker inside the stand-in repository that names its first commit.
           */
          const markerFile = join(
            repository,
            '.git',
            ROOT_COMMIT_MARKER,
          );
          await mkdir(
            join(
              home,
              '.config',
              'monochromatic-dev',
            ),
            { recursive: true, },
          );
          await mkdir(
            repository,
            { recursive: true, },
          );
          await symlink(
            repository,
            link,
          );
          /**
           Whether the fixture's repository sits on a stand-in drive of the test's own instead of the host's filesystem.
           */
          const usesStandInDrive = SCRATCH_FILESYSTEM_UUID === '';
          /**
           Filesystem UUID the recorded identity holds.
           */
          const driveUuid = usesStandInDrive ? INVENTED_DRIVE_UUID : SCRATCH_FILESYSTEM_UUID;
          await mkdir(
            join(
              repository,
              '.git',
            ),
            { recursive: true, },
          );
          await writeFile(
            markerFile,
            `${ROOT_COMMIT}\n`,
          );
          /**
           Identity file the check reads by default from the home folder.
           */
          const identityFile = join(
            home,
            '.config',
            'monochromatic-dev',
            'repository-link.json',
          );
          await writeIdentity({
            path: identityFile,
            identity: {
              linkPath: link,
              linkText: repository,
              canonicalRoot: repository,
              mountPoint: home,
              driveUuid,
              nvmeUuid: driveUuid,
              rootCommit: ROOT_COMMIT,
              phase: 'after',
            },
          },);
          /**
           Built command under the name the kernel gives it.
           */
          const command = await realpath(COMMAND_PATH,);
          /**
           Package folder under the name the kernel gives it.
           */
          const packageFolder = await realpath(PACKAGE_FOLDER,);
          /**
           Folder holding the built command and the chunks it imports, each of which Node reads once to start.
           */
          const builtFolder = join(
            packageFolder,
            'dist',
            'final',
            'node',
          );
          /**
           Folder holding the source modules the built command's stale-copy guard reads once.
           */
          const sourceFolder = join(
            packageFolder,
            'src',
          );

          /**
           What one start of the check may do to one path.

           @param path - path the start touched

           @returns the most allowed

           @example
           ```ts
           await allowed(markerFile,);
           ```
           */
          async function allowed(path: string,): Promise<WorkAllowed> {
            // The identity and the marker are read whole once, the built command and its chunks are read once to
            // start, and the stale-copy guard reads each source module once.
            if ((path === identityFile)
              || (path === markerFile)
              || (dirname(path,) === builtFolder)
              || path.startsWith(`${sourceFolder}${sep}`,)) {
              return {
                ...await readingEachFileOnce(path,),
                stats: ANY_NUMBER,
              };
            }
            // Every other path is only looked at, as the check follows the link and Node searches its own way.
            return { stats: ANY_NUMBER, };
          }

          /**
           Counts one start of the check and asserts that it followed the stand-in link to its repository.

           @param startedCommand - program the counted run starts

           @param startedArguments - arguments that program is given

           @param startedPrograms - programs that start is allowed to start

           @returns when the start is counted and answered as the stand-in repository requires
           */
          async function expectOneStart(
            {
              startedCommand,
              startedArguments,
              startedPrograms,
            }: {
              readonly startedCommand: string;
              readonly startedArguments: readonly string[];
              readonly startedPrograms: readonly string[];
            },
          ): Promise<void> {
            const run = await expectDiskWorkOfRunWithin({
              what: 'one start of the repository link check',
              command: startedCommand,
              args: startedArguments,
              env: {
                HOME: home,
                TMPDIR: home,
                PATH: '/usr/bin:/bin',
              },
              cwd: home,
              folders: [
                packageFolder,
                home,
                repository,
              ],
              allowed,
              mustOpen: [
                identityFile,
                markerFile,
                command,
              ],
              programs: startedPrograms,
            },);
            // A check that answered anything else would not have followed the stand-in link to its repository.
            expect(run.outputText,).toBe(`the repository at ${link} is ready (on the 860)\n`,);
          }

          if (usesStandInDrive) {
            await using standInDrive = await startStandInDrive({
              home,
              repository,
              holderFolder: join(
                root,
                'dev-null-holder',
              ),
              driveUuid,
            },);
            /**
             Program that enters the helper's user and mount namespace before starting Node.
             */
            const nsenter = await resolveCommand({
              command: 'nsenter',
              pathVariable: TOOL_PATH,
            },);
            await expectOneStart({
              startedCommand: nsenter,
              startedArguments: [
                '--user',
                '--mount',
                '--preserve-credentials',
                `--target=${String(standInDrive.pid,)}`,
                '--',
                process.execPath,
                command,
              ],
              startedPrograms: [process.execPath,],
            },);
          }
          else {
            await expectOneStart({
              startedCommand: process.execPath,
              startedArguments: [command,],
              startedPrograms: [],
            },);
          }
        },
      },),
      timeout: 300_000,
    },),
  ],
},);
