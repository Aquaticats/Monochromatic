/**
 Controls for `create --image cachyos-plain` on Google Cloud: the script that
 checks and writes CachyOS's published image, run here with `bash` against a
 release folder on disk, and the built `mvm` run against
 `fixture.gcloud-cli-stand-in.ts` for the image it makes, waits for and boots.

 No provider is asked anything and no cloud machine exists anywhere. The
 release folder, its image bytes and the stand-in's records are made up here.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { zstdCompressSync, } from 'node:zlib';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CACHYOS_BAKE_LOCK_NAME,
  CACHYOS_DISK_SIZE_GB,
  CACHYOS_DISK_WRITE_SCRIPT,
  CACHYOS_HELPER_MAX_RUN_SECONDS,
  CACHYOS_IMAGE_LABEL_VALUE,
  CACHYOS_IMAGE_NAME_PREFIX,
  cachyosImageLabels,
  GCLOUD_IMAGE_WAIT_POLL_ENV,
  storedImageLabels,
  STORED_IMAGE_LIFETIME_MS,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';

//region Fixtures

/**
 The stand-in host public key line; material made up for the stand-in, not a key.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 A digest made up for stored images.
 */
const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Zone every case creates in.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Name of the raw image in a release folder.
 */
const RAW_FILE_NAME = 'cachyos-server-x86-64.raw.zst';

/**
 Time between two looks at the stand-in's state.
 */
const POLL_MS = 20;

/**
 Longest a case waits for something another process does.
 */
const LAST_RESORT_MS = 60_000;

/**
 One hour in milliseconds.
 */
const HOUR_MS = 3_600_000;

/**
 World every create case starts from.

 @param extra - records and scenario of the case

 @returns the world
 */
function worldWith(extra: GcloudWorld,): GcloudWorld {
  return {
    machineTypes: [
      {
        guestCpus: 2,
        memoryMb: 4_096,
        name: 'e2-medium',
        zone: ZONE,
      },
      {
        guestCpus: 4,
        memoryMb: 8_192,
        name: 'n4-highcpu-4',
        zone: ZONE,
      },
    ],
    project: 'blue-example-project',
    zones: [
      {
        name: ZONE,
        region: 'northamerica-northeast1',
        status: 'UP',
      },
    ],
    ...extra,
  };
}

/**
 Label list of an image as the stand-in's record holds it.

 @param list - comma-separated `key=value` pairs

 @returns the labels
 */
function labelsOfList(list: string,): Record<string, string> {
  return Object.fromEntries(list.split(',',)
    .map(function pair(text,) {
      /**
       Where the key ends.
       */
      const at = text.indexOf('=',);
      return [
        text.slice(
          0,
          at,
        ),
        text.slice(at + 1,),
      ];
    },),);
}

/**
 A stored plain CachyOS image of one age.

 @param ageMs - milliseconds since the image was made

 @param name - image name

 @returns the record
 */
function cachyosImageOfAge({
  ageMs,
  name,
}: {
  readonly ageMs: number;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb: CACHYOS_DISK_SIZE_GB,
    labels: labelsOfList(cachyosImageLabels({
      digest: DIGEST,
      madeAtMs: Date.now() - ageMs,
    },),),
    name,
  };
}

/**
 A stored dev-tools image of one age.

 @param ageMs - milliseconds since the image was made

 @param name - image name

 @returns the record
 */
function devToolsImageOfAge({
  ageMs,
  name,
}: {
  readonly ageMs: number;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb: 50,
    labels: labelsOfList(storedImageLabels({
      digest: DIGEST,
      madeAtMs: Date.now() - ageMs,
    },),),
    name,
  };
}

/**
 Writes a world and a host keypair, and answers the variables a command needs.

 @param sandbox - sandbox of the case

 @param world - world of the case

 @returns the state directory, the backend's data folder and the variables
 */
async function prepared({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<{
  readonly state: string;
  readonly data: string;
  readonly env: Readonly<Record<string, string>>;
}> {
  /**
   State directory of the stand-in.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world,
  },);
  /**
   Folder holding the keypair and the bake lock.
   */
  const data = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    data,
    { recursive: true, },
  );
  await writeFile(
    join(
      data,
      'id_ed25519',
    ),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(
      data,
      'id_ed25519.pub',
    ),
    `${STAND_IN_PUBLIC_KEY}\n`,
  );
  return {
    data,
    env: {
      ...gcloudEnv({ state, }),
      MVM_GCLOUD_DATA_DIR: data,
      MVM_GCLOUD_NETWORK: 'external-ip',
      [GCLOUD_IMAGE_WAIT_POLL_ENV]: String(POLL_MS,),
    },
    state,
  };
}

/**
 Runs the built `mvm` on the gcloud backend.

 @param args - words after the backend words

 @param env - variables of the case

 @param sandbox - sandbox of the case

 @returns the exit status and both streams
 */
async function mvm({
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
 The words of a create of one CachyOS machine.
 */
const CREATE_CACHYOS: readonly string[] = [
  'create',
  'dev',
  '--image',
  'cachyos-plain',
  '--location',
  ZONE,
];

/**
 Calls of the stand-in that start with some words.

 @param calls - recorded calls

 @param words - leading words

 @returns the matching calls
 */
function callsOf({
  calls,
  words,
}: {
  readonly calls: readonly (readonly string[])[];
  readonly words: readonly string[];
},): readonly (readonly string[])[] {
  return calls.filter(function starts(call,) {
    return words.every(function same(
      word,
      index,
    ) {
      return call[index] === word;
    },);
  },);
}

/**
 Waits until the stand-in has recorded a call.

 @param state - state directory

 @param wordOfTheCall - text one of the call's words must hold

 @param words - leading words of the call

 @throws Error when no such call comes within the last resort
 */
async function waitForCall({
  state,
  wordOfTheCall = '',
  words,
}: {
  readonly state: string;
  readonly wordOfTheCall?: string;
  readonly words: readonly string[];
},): Promise<void> {
  /**
   Latest time the call may come.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const calls = await gcloudCalls({ state, },);
    if (callsOf({
      calls,
      words,
    },)
      .some(function holds(call,) {
        return call.some(function inWord(word,) {
          return word.includes(wordOfTheCall,);
        },);
      },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await wait(POLL_MS,);
  }
  throw new Error(`no gcloud call ${words.join(' ',)} came`,);
}

/**
 What stands for the disk's content when there is no file at all.
 */
const NO_DISK_FILE = 'there is no disk file';

/**
 What the file standing for the disk holds.

 @param disk - its path

 @returns the text, or {@link NO_DISK_FILE}
 */
async function diskText(disk: string,): Promise<string> {
  try {
    await access(disk,);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return NO_DISK_FILE;
  }
  return await readFile(
    disk,
    'utf8',
  );
}

/**
 Runs the guest's write script here against a release folder made for the case.

 @param sandbox - sandbox of the case

 @param sums - builds the `SHA256SUMS` text from the image's digest

 @param makeDisk - whether the file standing for the disk exists

 @returns the exit status, standard error, the bytes of the disk and of the image
 */
async function runWriteScript({
  makeDisk = true,
  sandbox,
  sums,
}: {
  readonly makeDisk?: boolean;
  readonly sandbox: Sandbox;
  readonly sums: (digest: string,) => string;
},): Promise<{
  readonly status: unknown;
  readonly stderr: string;
  readonly disk: string;
}> {
  /**
   Folder standing for the release's download address.
   */
  const release = join(
    sandbox.state,
    'release',
  );
  await mkdir(release,);
  /**
   Compressed bytes of the made-up image.
   */
  const compressed = zstdCompressSync('made-up image bytes',);
  await writeFile(
    join(
      release,
      RAW_FILE_NAME,
    ),
    compressed,
  );
  await writeFile(
    join(
      release,
      'SHA256SUMS',
    ),
    sums(createHash('sha256',)
      .update(compressed,)
      .digest('hex',),),
  );
  /**
   File standing for the second disk.
   */
  const disk = join(
    sandbox.state,
    'disk',
  );
  if (makeDisk)
    await writeFile(
      disk,
      '',
    );
  /**
   The script, run as the guest runs it.
   */
  const child = startProcess(
    'bash',
    [
      '-c',
      CACHYOS_DISK_WRITE_SCRIPT,
      'bash',
      pathToFileURL(release,).href,
      RAW_FILE_NAME,
      disk,
    ],
    {
      env: {
        HOME: sandbox.home,
        PATH: process.env.PATH ?? '',
        TMPDIR: sandbox.state,
      },
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   Pieces of standard error.
   */
  const pieces: string[] = [];
  child.stderr
    .setEncoding('utf8',)
    .on(
    'data',
    function keep(piece: string,): void {
      pieces.push(piece,);
    },
    );
  /**
   What the script ended with.
   */
  const ended: readonly unknown[] = await once(
    child,
    'close',
  );
  return {
    disk: await diskText(disk,),
    status: ended[0],
    stderr: pieces.join('',),
  };
}

//endregion Fixtures

await describe({
  name: 'CachyOS disk write script',
  children: [
    it({
      name: 'writes the decompressed image when its SHA-256 is the listed one',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         What the script did.
         */
        const result = await runWriteScript({
          sandbox,
          sums: function sums(digest,) {
            return `${'0'.repeat(digest.length,)}  other.qcow2\n${digest}  ${RAW_FILE_NAME}\n`;
          },
        },);
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        expect(result.disk,).toBe('made-up image bytes',);
      },
    },),
    it({
      name: 'writes nothing when the SHA-256 differs',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runWriteScript({
          sandbox,
          sums: function sums(digest,) {
            return `${'0'.repeat(digest.length,)}  ${RAW_FILE_NAME}\n`;
          },
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('sha256 digest mismatch',);
        expect(result.disk,).toBe('',);
      },
    },),
    it({
      name: 'writes nothing when no line names the image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runWriteScript({
          sandbox,
          sums: function sums(digest,) {
            return `${digest}  ${RAW_FILE_NAME}.sig\n`;
          },
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('expected one SHA-256',);
        expect(result.disk,).toBe('',);
      },
    },),
    it({
      name: 'writes nothing when two lines name the image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runWriteScript({
          sandbox,
          sums: function sums(digest,) {
            return `${digest}  ${RAW_FILE_NAME}\n${digest} *${RAW_FILE_NAME}\n`;
          },
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('expected one SHA-256',);
        expect(result.disk,).toBe('',);
      },
    },),
    it({
      name: 'makes no file where the disk is missing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runWriteScript({
          makeDisk: false,
          sandbox,
          sums: function sums(digest,) {
            return `${digest}  ${RAW_FILE_NAME}\n`;
          },
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('is not there',);
        expect(result.disk,).toBe(NO_DISK_FILE,);
      },
    },),
  ],
},);

await describe({
  name: 'Google Cloud create of a plain CachyOS machine',
  concurrency: 1,
  children: [
    it({
      name: 'boots the fresh stored CachyOS image with a key for the cachyos account and makes nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
          },),
        },);
        const result = await mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('booting the stored plain CachyOS image mvm-cachyos-plain-fresh (1 hour old)',);
        const creates = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--image=mvm-cachyos-plain-fresh',);
        expect(creates[0],).toContain('--image-project=blue-example-project',);
        expect(creates[0],).toContain('--labels=mvm=true,mvm-guest-account=cachyos',);
        expect((creates[0] ?? []).join(' ',),).toContain(`ssh-keys=cachyos:${STAND_IN_PUBLIC_KEY}`,);
        expect((creates[0] ?? []).join(' ',),).not.toContain('ubuntu',);
      },
    },),
    it({
      name: 'makes the image on a small machine first when none is stored, says how long, removes the machine and boots it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              devToolsImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-devtools-fresh',
              },),
            ],
          },),
        },);
        const result = await mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('this create makes one before it starts your machine: expect about 5 minutes for the whole create',);
        const calls = await gcloudCalls({ state, },);
        const [helper, machine, ...more] = callsOf({
          calls,
          words: ['compute', 'instances', 'create',],
        },);
        expect(more,).toHaveLength(0,);
        const helperName = helper?.[3] ?? '';
        expect(helperName.startsWith('mvm-cachyos-bake-',),).toBe(true,);
        expect(helper,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(helper,).toContain(
          `--create-disk=name=${helperName}-image,device-name=mvm-cachyos,size=${String(CACHYOS_DISK_SIZE_GB,)}GB,type=pd-balanced,auto-delete=yes`,
        );
        expect(helper,).toContain(`--max-run-duration=${String(CACHYOS_HELPER_MAX_RUN_SECONDS,)}s`,);
        expect(helper,).toContain('--instance-termination-action=DELETE',);
        const script = callsOf({
          calls,
          words: ['compute', 'ssh',],
        },)
          .map(function joined(call,) {
            return call.join(' ',);
          },)
          .find(function writes(call,) {
            return call.includes('sha256sum',);
          },) ?? '';
        expect(script,).toContain('https://github.com/CachyOS/Server-Edition/releases/latest/download',);
        expect(script,).toContain(RAW_FILE_NAME,);
        expect(script,).toContain('/dev/disk/by-id/google-mvm-cachyos',);
        const [image,] = callsOf({
          calls,
          words: ['compute', 'images', 'create',],
        },);
        const imageName = image?.[3] ?? '';
        expect(imageName.startsWith(CACHYOS_IMAGE_NAME_PREFIX,),).toBe(true,);
        expect(image,).toContain(`--source-disk=${helperName}-image`,);
        expect(image,).toContain('--guest-os-features=UEFI_COMPATIBLE,GVNIC',);
        expect(image,).toContain('--architecture=X86_64',);
        // A stopped machine loses its run limit, so the image is made while the machine runs.
        expect(image,).toContain('--force',);
        expect(callsOf({
          calls,
          words: ['compute', 'instances', 'stop',],
        },),).toHaveLength(0,);
        expect((image ?? []).join(' ',),).toContain(`--labels=mvm=${CACHYOS_IMAGE_LABEL_VALUE},`,);
        expect(machine,).toContain(`--image=${imageName}`,);
        const world = await readGcloudWorld({ state, },);
        expect((world.instances ?? []).map(function nameOf(instance,) {
          return instance.name;
        },),).toEqual(['mvm-dev',],);
        expect(callsOf({
          calls,
          words: ['compute', 'disks', 'delete', `${helperName}-image`,],
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'removes an image 24 hours old and makes another',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: STORED_IMAGE_LIFETIME_MS,
                name: 'mvm-cachyos-plain-old',
              },),
            ],
          },),
        },);
        const result = await mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const calls = await gcloudCalls({ state, },);
        expect(callsOf({
          calls,
          words: ['compute', 'images', 'delete', 'mvm-cachyos-plain-old',],
        },),).toHaveLength(1,);
        expect(callsOf({
          calls,
          words: ['compute', 'images', 'create',],
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'fails, starts no other system and leaves no small machine when the image cannot be written',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({ sshCommandFails: 'sha256sum', },),
        },);
        const result = await mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(`${result.stdout}${result.stderr}`,).toContain('writing CachyOS onto the disk failed',);
        const calls = await gcloudCalls({ state, },);
        expect(callsOf({
          calls,
          words: ['compute', 'instances', 'create', 'mvm-dev',],
        },),).toHaveLength(0,);
        expect(callsOf({
          calls,
          words: ['compute', 'images', 'create',],
        },),).toHaveLength(0,);
        expect((await readGcloudWorld({ state, },)).instances,).toEqual([],);
      },
    },),
    it({
      name: 'fails rather than start Ubuntu when Google Cloud refuses the stored image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-refused',
              },),
            ],
            refuseImages: ['mvm-cachyos-plain-refused',],
          },),
        },);
        const result = await mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        const creates = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(creates.length,).toBeGreaterThan(0,);
        expect(creates.every(function onlyThatImage(call,) {
          return call.includes('--image=mvm-cachyos-plain-refused',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'waits while another command makes the image, then boots it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { data, env, state, } = await prepared({
          sandbox,
          world: worldWith({},),
        },);
        await writeFile(
          join(
            data,
            `stored-image-bake-${CACHYOS_BAKE_LOCK_NAME}.lock`,
          ),
          JSON.stringify({
            backend: CACHYOS_BAKE_LOCK_NAME,
            ownerPid: process.pid,
            startedAtMs: Date.now(),
          },),
        );
        const running = mvm({
          args: CREATE_CACHYOS,
          env,
          sandbox,
        },);
        await waitForCall({
          state,
          words: ['compute', 'images', 'list',],
        },);
        const next = join(
          state,
          'world.next.json',
        );
        await writeFile(
          next,
          JSON.stringify(worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: 0,
                name: 'mvm-cachyos-plain-theirs',
              },),
            ],
          },),),
        );
        // The create is waiting; the other command's image appears in one step.
        await wait(POLL_MS * 10,);
        await rename(
          next,
          join(
            state,
            'world.json',
          ),
        );
        const result = await running;
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('another mvm command on this computer is making the CachyOS image; waiting',);
        expect(result.stdout,).toContain('booting the stored plain CachyOS image mvm-cachyos-plain-theirs',);
        const creates = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(creates,).toHaveLength(1,);
      },
      timeout: LAST_RESORT_MS,
    },),
    it({
      name: 'removes the small machine when interrupted while writing the image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            sshCommandDelayContains: 'sha256sum',
            sshCommandDelayMs: LAST_RESORT_MS,
          },),
        },);
        const child = startProcess(
          process.execPath,
          [
            join(
              import.meta.dirname,
              '../../../dist/final/node/cli.mjs',
            ),
            '--backend',
            'gcloud',
            ...CREATE_CACHYOS,
          ],
          {
            env: {
              ...env,
              HOME: sandbox.home,
              PATH: sandbox.bin,
            },
            stdio: 'ignore',
          },
        );
        const exited = once(
          child,
          'exit',
        );
        await waitForCall({
          state,
          wordOfTheCall: 'sha256sum',
          words: ['compute', 'ssh',],
        },);
        child.kill('SIGINT',);
        /**
         Exit status of the interrupted create.
         */
        const ended: readonly unknown[] = await exited;
        expect(ended[0],).not.toBe(0,);
        expect((await readGcloudWorld({ state, },)).instances,).toEqual([],);
      },
      timeout: LAST_RESORT_MS,
    },),
    it({
      name: 'refuses --image cachyos with what works today and asks Google Cloud nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({},),
        },);
        const result = await mvm({
          args: ['create', 'dev', '--image', 'cachyos',],
          env,
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(`${result.stdout}${result.stderr}`,).toContain('ask for the plain CachyOS Server Edition machine with --image cachyos-plain',);
        expect(await gcloudCalls({ state, },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'never boots a newer CachyOS image for a create that asked for Ubuntu',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              devToolsImageOfAge({
                ageMs: HOUR_MS + HOUR_MS,
                name: 'mvm-devtools-older',
              },),
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-newer',
              },),
            ],
          },),
        },);
        const result = await mvm({
          args: ['create', 'dev', '--location', ZONE,],
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const [create,] = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(create,).toContain('--image=mvm-devtools-older',);
        expect((create ?? []).join(' ',),).toContain('ssh-keys=ubuntu:',);
      },
    },),
    it({
      name: 'logs into a CachyOS machine as cachyos for exec, push, pull and a clone, and into another as ubuntu',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            instances: [
              {
                labels: {
                  mvm: 'true',
                  'mvm-guest-account': 'cachyos',
                },
                machineType: 'n4-highcpu-4',
                name: 'mvm-cachy',
                zone: ZONE,
              },
              {
                labels: { mvm: 'true', },
                machineType: 'n4-highcpu-4',
                name: 'mvm-buntu',
                zone: ZONE,
              },
            ],
          },),
        },);
        const hostFile = join(
          sandbox.state,
          'host-file',
        );
        await writeFile(
          hostFile,
          'bytes',
        );
        for (const args of [
          ['exec', 'cachy', '--', 'true',],
          ['push', 'cachy', hostFile, '/home/cachyos/a',],
          ['pull', 'cachy', '/home/cachyos/a', `${hostFile}.back`,],
          ['exec', 'buntu', '--', 'true',],
          ['create', 'copy', '--from', 'cachy',],
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- commands of one sandbox run one at a time
          const result = await mvm({
            args,
            env,
            sandbox,
          },);
          expect({ args, failure: (result.exitCode === 0) ? '' : `${result.stdout}${result.stderr}`, },).toEqual({ args, failure: '', },);
        }
        const calls = await gcloudCalls({ state, },);
        const logins = calls
          .filter(function remote(call,) {
            return (call[1] === 'ssh') || (call[1] === 'scp');
          },)
          .flatMap(function accounts(call,) {
            return call.filter(function names(word,) {
              return word.includes('@mvm-',);
            },)
              .map(function account(word,) {
                return word.split(':',)[0];
              },);
          },);
        expect(logins,).toEqual([
          'cachyos@mvm-cachy',
          'cachyos@mvm-cachy',
          'cachyos@mvm-cachy',
          'ubuntu@mvm-buntu',
        ],);
        const [clone,] = callsOf({
          calls,
          words: ['compute', 'instances', 'create', 'mvm-copy',],
        },);
        expect(clone,).toContain('--labels=mvm=true,mvm-guest-account=cachyos',);
        expect((clone ?? []).join(' ',),).toContain('ssh-keys=cachyos:',);
      },
    },),
    it({
      name: 'lists the CachyOS image in leftovers, asks for it in the listing, and removes it by name',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
          },),
        },);
        const listed = await mvm({
          args: ['leftovers',],
          env,
          sandbox,
        },);
        expect(listed.stdout,).toContain('stored plain CachyOS image mvm-cachyos-plain-fresh',);
        const [listing,] = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'images', 'list',],
        },);
        expect(listing,).toContain(`--filter=labels.mvm=true OR labels.mvm=${CACHYOS_IMAGE_LABEL_VALUE}`,);
        const removed = await mvm({
          args: ['remove-image', 'mvm-cachyos-plain-fresh',],
          env,
          sandbox,
        },);
        expect(removed.stdout,).toContain('removed the Google Cloud plain CachyOS image mvm-cachyos-plain-fresh',);
        expect((await readGcloudWorld({ state, },)).images,).toEqual([],);
      },
    },),
    it({
      name: 'removes an expired CachyOS image on update',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await prepared({
          sandbox,
          world: worldWith({
            images: [
              cachyosImageOfAge({
                ageMs: STORED_IMAGE_LIFETIME_MS,
                name: 'mvm-cachyos-plain-old',
              },),
            ],
          },),
        },);
        const result = await mvm({
          args: ['update',],
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readGcloudWorld({ state, },)).images,).toEqual([],);
      },
    },),
  ],
},);
