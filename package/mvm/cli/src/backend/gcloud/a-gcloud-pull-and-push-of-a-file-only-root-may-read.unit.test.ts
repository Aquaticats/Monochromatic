/**
 Files `mvm --backend gcloud pull` and `push` move into and out of a path below
 the guest's `/root`, through the built `mvm`, against the stand-in `gcloud`
 and a pretend guest (`./fixture.gcloud-guest-files.ts`). The stand-ins model
 Google Cloud and its guest; nothing here is a claim about what the real ones
 do.
 */

import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import { prepareStandInGuest, } from './fixture.gcloud-guest-files.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

/**
 Zone every case offers.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Project id of the stand-in, which no failure may hold whole.
 */
const PROJECT = 'blue-example-project';

/**
 Guest folder the pretend guest's files stand in.
 */
const REPOSITORY = '/root/work';

/**
 Public key line of the stand-in host keypair.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 Every byte value, so a copy that reads bytes as text shows.
 */
const EVERY_BYTE: Buffer = Buffer.from(Array.from(
  { length: 256, },
  function byteAt(_unused, index,) {
    return index;
  },
),);

/**
 Writes a disposable host keypair under the sandbox's state directory so no
 `ssh-keygen` runs, and answers its environment.

 @param sandbox - sandbox whose state directory holds the keypair

 @returns the `MVM_GCLOUD_DATA_DIR` environment variable
 */
async function hostKeyEnv({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<Readonly<Record<string, string>>> {
  /**
   Directory the backend keeps its host keypair in.
   */
  const dir = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(dir, 'id_ed25519',),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(dir, 'id_ed25519.pub',),
    `${STAND_IN_PUBLIC_KEY}\n`,
  );
  return { MVM_GCLOUD_DATA_DIR: dir, };
}

/**
 Runs one command of the built `mvm` against the stand-in.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams
 */
async function runGcloudCli({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: [
      '--backend',
      'gcloud',
    ],
    env,
    sandbox,
  },);
}

/**
 One prepared world with one machine and a pretend guest.

 @param files - contents of guest files below the repository

 @param programs - shell lines of guest programs in place of the host's own

 @param world - what else the stand-in does

 @returns the sandbox, state, environment and guest
 */
async function prepared({
  files = {},
  programs = {},
  world = {},
}: {
  readonly files?: Readonly<Record<string, Uint8Array>>;
  readonly programs?: Readonly<Record<string, string>>;
  readonly world?: GcloudWorld;
},) {
  /**
   Folders of this case.
   */
  const sandbox = await createSandbox({},);
  /**
   Guest holding the files.
   */
  const guest = await prepareStandInGuest({
    files,
    folder: join(
      sandbox.state,
      'guest',
    ),
    programs,
    repository: REPOSITORY,
  },);
  /**
   State directory of the stand-in.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      guestFolder: guest.folder,
      instances: [
        {
          labels: { mvm: 'true', },
          machineType: 'n4-highcpu-4',
          name: 'mvm-dev',
          status: 'RUNNING',
          zone: ZONE,
        },
      ],
      project: PROJECT,
      zones: [{
        name: ZONE,
        region: 'northamerica-northeast1',
      },],
      ...world,
    },
  },);
  return {
    env: {
      ...gcloudEnv({ state, }),
      ...await hostKeyEnv({ sandbox, }),
    },
    guest,
    sandbox,
    state,
    async [Symbol.asyncDispose](): Promise<void> {
      await guest[Symbol.asyncDispose]();
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Whether any recorded `gcloud` call carries a text.

 @param calls - recorded calls

 @param text - text searched for

 @returns whether one call holds it
 */
function anyCallHolds({
  calls,
  text,
}: {
  readonly calls: readonly (readonly string[])[];
  readonly text: string;
},): boolean {
  return calls.some(function holds(call,) {
    return call.join(' ',)
      .includes(text,);
  },);
}

/**
 Lines of standard error that warn a temporary folder on the guest was not
 removed.

 @param stderr - the command's standard error

 @returns the warning lines
 */
function cleanupWarningsOf(stderr: string,): readonly string[] {
  return stderr.split('\n',)
    .filter(function warns(line,) {
      return line.includes('was not removed',);
    },);
}

await describe({
  name: 'gcloud pull and push of a path only root may enter',
  children: [
    it({
      name: 'pulls a file below /root by root copying it for scp, then removes the copy',
      fn: async () => {
        await using preparedCase = await prepared({ files: { 'source.bin': EVERY_BYTE, }, },);
        /**
         Host destination for the pulled file.
         */
        const destination = join(
          preparedCase.sandbox.state,
          'pulled.bin',
        );
        /**
         What the pull printed.
         */
        const result = await runGcloudCli({
          args: [
            'pull',
            'dev',
            `${REPOSITORY}/source.bin`,
            destination,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readFile(destination,)).equals(EVERY_BYTE,),).toBe(true,);
        const calls = await gcloudCalls({ state: preparedCase.state, },);
        const copies = calls.filter(function isScp(call,) {
          return (call[0] === 'compute') && (call[1] === 'scp');
        },);
        expect(copies,).toHaveLength(1,);
        expect(copies[0]?.at(-2,)?.endsWith('/pulled',),).toBe(true,);
        expect(anyCallHolds({
          calls,
          text: '\'base64\'',
        },),).toBe(false,);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'pulls a file the login account may read with one scp call and no root command',
      fn: async () => {
        await using preparedCase = await prepared({},);
        /**
         File the login account may read, in its own home on the guest.
         */
        const readable = '/home/ubuntu/readable.bin';
        await writeFile(
          join(
            preparedCase.guest.folder,
            'home',
            'ubuntu',
            'readable.bin',
          ),
          EVERY_BYTE,
        );
        /**
         Host destination for the pulled file.
         */
        const destination = join(
          preparedCase.sandbox.state,
          'readable.bin',
        );
        /**
         What the pull printed.
         */
        const result = await runGcloudCli({
          args: [
            'pull',
            'dev',
            readable,
            destination,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readFile(destination,)).equals(EVERY_BYTE,),).toBe(true,);
        const calls = await gcloudCalls({ state: preparedCase.state, },);
        const copies = calls.filter(function isScp(call,) {
          return (call[0] === 'compute') && (call[1] === 'scp');
        },);
        expect(copies,).toHaveLength(1,);
        expect(anyCallHolds({
          calls,
          text: 'mktemp',
        },),).toBe(false,);
        expect(anyCallHolds({
          calls,
          text: '\'base64\'',
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reads a file below /root as root over SSH when scp cannot fetch the copy, and says the size limit',
      fn: async () => {
        await using preparedCase = await prepared({
          files: { 'source.bin': EVERY_BYTE, },
          world: { scpFails: 'scp: Connection closed', },
        },);
        /**
         Host destination for the pulled file.
         */
        const destination = join(
          preparedCase.sandbox.state,
          'pulled.bin',
        );
        /**
         What the pull printed.
         */
        const result = await runGcloudCli({
          args: [
            'pull',
            'dev',
            `${REPOSITORY}/source.bin`,
            destination,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readFile(destination,)).equals(EVERY_BYTE,),).toBe(true,);
        expect(result.stderr,).toContain('root reads it over SSH',);
        expect(result.stderr,).toContain('scp: Connection closed',);
        expect(result.stderr,).toContain('400 MB',);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'says what stands at the path after both ways fail, in the same words as run-commit --pull',
      fn: async () => {
        // Words of a program that failed and named the project, as a `gcloud` troubleshooting line does.
        const fails = `printf '%s\\n' "$0 failed for --project=${PROJECT}" >&2; exit 1`;
        await using preparedCase = await prepared({
          programs: {
            base64: fails,
            install: fails,
          },
        },);
        /**
         Host destination for the pulled file.
         */
        const destination = join(
          preparedCase.sandbox.state,
          'missing.bin',
        );
        /**
         What the pull printed.
         */
        const result = await runGcloudCli({
          args: [
            'pull',
            'dev',
            `${REPOSITORY}/missing.bin`,
            destination,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('failed in both ways',);
        expect(result.stderr,).toContain('Copied by root and fetched with scp:',);
        expect(result.stderr,).toContain('Read by root over SSH',);
        expect(result.stderr,).toContain('What stands at that path on the machine:',);
        expect(result.stderr,).toContain('missing.bin - No such file or directory',);
        expect(result.stderr,).toContain(`${PROJECT.slice(0, 2)}...`,);
        expect(result.stderr,).not.toContain(PROJECT,);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'pushes a file below /root by staging it for root to install, then removes the stage',
      fn: async () => {
        await using preparedCase = await prepared({},);
        /**
         Host file to push.
         */
        const hostFile = join(
          preparedCase.sandbox.state,
          'source.bin',
        );
        await writeFile(
          hostFile,
          EVERY_BYTE,
          { mode: 0o644, },
        );
        /**
         Guest destination below /root.
         */
        const guestPath = `${REPOSITORY}/arrived.bin`;
        /**
         What the push printed.
         */
        const result = await runGcloudCli({
          args: [
            'push',
            'dev',
            hostFile,
            guestPath,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The guest's own copy on this host.
         */
        const onHost = join(
          preparedCase.guest.folder,
          guestPath,
        );
        expect((await readFile(onHost,)).equals(EVERY_BYTE,),).toBe(true,);
        const calls = await gcloudCalls({ state: preparedCase.state, },);
        const copies = calls.filter(function isScp(call,) {
          return (call[0] === 'compute') && (call[1] === 'scp');
        },);
        expect(copies,).toHaveLength(1,);
        expect(copies[0]?.at(-1,)?.endsWith('/pushed',),).toBe(true,);
        expect(anyCallHolds({
          calls,
          text: 'install',
        },),).toBe(true,);
        expect(anyCallHolds({
          calls,
          text: '\'base64\'',
        },),).toBe(false,);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'pushes a file the login account may write with one scp call and no root command',
      fn: async () => {
        await using preparedCase = await prepared({},);
        /**
         Host file to push.
         */
        const hostFile = join(
          preparedCase.sandbox.state,
          'public.bin',
        );
        await writeFile(
          hostFile,
          EVERY_BYTE,
        );
        /**
         Guest destination the login account may write, in its own home.
         */
        const guestPath = '/home/ubuntu/public-target.bin';
        /**
         That destination on this host.
         */
        const onHost = join(
          preparedCase.guest.folder,
          'home',
          'ubuntu',
          'public-target.bin',
        );
        /**
         What the push printed.
         */
        const result = await runGcloudCli({
          args: [
            'push',
            'dev',
            hostFile,
            guestPath,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readFile(onHost,)).equals(EVERY_BYTE,),).toBe(true,);
        const calls = await gcloudCalls({ state: preparedCase.state, },);
        const copies = calls.filter(function isScp(call,) {
          return (call[0] === 'compute') && (call[1] === 'scp');
        },);
        expect(copies,).toHaveLength(1,);
        expect(anyCallHolds({
          calls,
          text: 'mktemp',
        },),).toBe(false,);
        expect(anyCallHolds({
          calls,
          text: 'install',
        },),).toBe(false,);
      },
    },),
    it({
      name: 'writes a file below /root by root over SSH when the staged install fails, and says the size limit',
      fn: async () => {
        await using preparedCase = await prepared({
          programs: { install: 'exit 1', },
        },);
        /**
         Host file to push.
         */
        const hostFile = join(
          preparedCase.sandbox.state,
          'source.bin',
        );
        await writeFile(
          hostFile,
          EVERY_BYTE,
          { mode: 0o644, },
        );
        /**
         Guest destination below /root.
         */
        const guestPath = `${REPOSITORY}/written.bin`;
        /**
         What the push printed.
         */
        const result = await runGcloudCli({
          args: [
            'push',
            'dev',
            hostFile,
            guestPath,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The guest's own copy on this host.
         */
        const onHost = join(
          preparedCase.guest.folder,
          guestPath,
        );
        expect((await readFile(onHost,)).equals(EVERY_BYTE,),).toBe(true,);
        expect(result.stderr,).toContain('root writes it over SSH',);
        expect(result.stderr,).toContain('400 MB',);
        /**
         Lines saying the staging folder could not be removed, which a
         failure here prints.
         */
        const removalWarnings = result.stderr.split('\n',)
          .filter(function warns(line,) {
            return line.includes('was not removed',);
          },);
        expect(removalWarnings,).toEqual([],);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'says what stands at the destination after both push ways fail',
      fn: async () => {
        // Words of a program that failed and named the project, as a `gcloud` troubleshooting line does.
        const fails = `printf '%s\\n' "$0 failed for --project=${PROJECT}" >&2; exit 1`;
        await using preparedCase = await prepared({
          programs: {
            base64: fails,
            install: fails,
          },
        },);
        /**
         Host file to push.
         */
        const hostFile = join(
          preparedCase.sandbox.state,
          'source.bin',
        );
        await writeFile(
          hostFile,
          EVERY_BYTE,
        );
        /**
         Guest destination below /root.
         */
        const guestPath = `${REPOSITORY}/never.bin`;
        /**
         What the push printed.
         */
        const result = await runGcloudCli({
          args: [
            'push',
            'dev',
            hostFile,
            guestPath,
          ],
          env: preparedCase.env,
          sandbox: preparedCase.sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('failed in both ways',);
        expect(result.stderr,).toContain('Copied through the login account and installed by root:',);
        expect(result.stderr,).toContain('Written by root over SSH',);
        expect(result.stderr,).toContain('What stands at that path on the machine:',);
        expect(result.stderr,).toContain(`${PROJECT.slice(0, 2)}...`,);
        expect(result.stderr,).not.toContain(PROJECT,);
        expect(cleanupWarningsOf(result.stderr,),).toEqual([],);
        expect(await readdir(preparedCase.guest.temporary,),).toEqual([],);
      },
    },),
  ],
},);
