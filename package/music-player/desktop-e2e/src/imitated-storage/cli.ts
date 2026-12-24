#!/usr/bin/env node
/**
 The command: makes a throwaway guest, puts the release app into it, tries it on each imitated storage, writes what
 was seen, and destroys the guest.

 Run as `node src/imitated-storage/cli.ts [storage …]`; with no names it runs every storage.

 It needs Linux with KVM, `mvm` with its libvirt backend, `rclone`, a release build of the desktop app and of the
 nested compositor, and network in the guest to install packages.

 @packageDocumentation
 */

import { execFile, } from 'node:child_process';
import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { GUEST_SETUP, } from './guest-setup.ts';
import { libraryPaths, } from './ldd-output.ts';
import { describeResult, } from './report.ts';
import { STORAGES, } from './storages.ts';
import { pathExists, } from './whether-path-exists.ts';

/**
 Folder of these sources.
 */
const SOURCES = fileURLToPath(new URL(
  '.',
  import.meta.url,
),);

/**
 Folder holding the music player's packages.
 */
const PACKAGES = resolve(
  SOURCES,
  '../../../..',
);

/**
 Longest one command in the guest may take.
 */
const GUEST_COMMAND_BOUND_MS = 1_200_000;

/**
 The C library's own files, which go into the guest beside the app.
 */
const C_LIBRARIES: readonly string[] = [
  'ld-linux-x86-64',
  'libc',
  'libm',
  'libgcc_s',
];

/**
 Runs a host command and returns what it printed. What it wrote to standard error is passed on.
 */
async function host(
  {
    command,
    args,
  }: {
    readonly command: string;
    readonly args: readonly string[]
  },
): Promise<string> {
  /**
   The command under way.
   */
  const running = promisify(execFile,)(
    command,
    [...args,],
    {
      encoding: 'utf8',
      maxBuffer: 1 << 28,
      timeout: GUEST_COMMAND_BOUND_MS,
    },
  );
  // Nothing is typed into it: a program that reads finds the end at once.
  running.child
    .stdin
    ?.end();
  /**
   What it printed.
   */
  const {
    stdout,
    stderr,
  } = await running;
  process.stderr
    .write(stderr,);
  return stdout;
}

/**
 Every shared library a program loads, the C library's loader included.
 */
async function librariesOf(program: string,): Promise<string[]> {
  return libraryPaths(await host({
    command: 'ldd',
    args: [program,],
  },),);
}

/**
 Fails with one sentence when something the run needs is missing.
 */
function need({
  present,
  sentence,
}: {
  readonly present: boolean;
  readonly sentence: string
},): void {
  if (!present)
    throw new Error(sentence,);
}

/**
 Runs the storages named on the command line.
 */
async function main(): Promise<void> {
  /**
   Tagged logger of the run.
   */
  const rl = tagged({
    tag: main.name,
    l: logger,
  },);
  /**
   Storages to run.
   */
  const names = process.argv
    .length
    > 2 ? process.argv
      .slice(2,) : Object.keys(STORAGES,);
  for (const name of names)
    need({
      present: name in STORAGES,
      sentence: `There is no storage named ${name}; the names are ${Object.keys(STORAGES,)
        .join(', ',)}.`,
    },);
  /**
   The release app.
   */
  const app = join(
    PACKAGES,
    'music-player/desktop-app/target/release/music-player',
  );
  /**
   The compositor the app draws into.
   */
  const compositor = process.env
    .E2E_COMPOSITOR
    ?? join(
      PACKAGES,
      'nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session',
    );
  need({
    present: await pathExists('/dev/kvm',),
    sentence: 'This machine has no /dev/kvm, so no guest can be made.',
  },);
  need({
    present: await pathExists(app,),
    sentence: `Build the desktop app first: there is no release binary at ${app}.`,
  },);
  need({
    present: await pathExists(compositor,),
    sentence: `Build the nested compositor first, or name it in E2E_COMPOSITOR: nothing at ${compositor}.`,
  },);
  need({
    present: await pathExists('/usr/bin/rclone',),
    sentence: 'Install rclone: the cloud folder is imitated with it.',
  },);

  /**
   Scratch of this run.
   */
  const parent = join(
    homedir(),
    'temp/agent',
  );
  await mkdir(
    parent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   Where the files for the guest are gathered.
   */
  const stage = await mkdtemp(join(
    parent,
    'music-player-imitated-storage-',
  ),);
  /**
   Folder of the reports.
   */
  const out = process.env
    .E2E_OUT
    ?? join(
      PACKAGES,
      'music-player/desktop-app/target/imitated-storage',
    );
  await mkdir(
    out,
    { recursive: true, },
  );

  // The C library goes beside the app; node's other libraries in a folder of their own.
  await mkdir(
    join(
      stage,
      'libraries/lib',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      stage,
      'libraries/nodelib',
    ),
    { recursive: true, },
  );
  for (const library of (await librariesOf(app,)).filter(function ofC(path,): boolean {
    return C_LIBRARIES.some(function named(name,): boolean {
      return path.includes(`/${name}.so`,);
    },);
  },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file after another
    await copyFile(
      library,
      join(
        stage,
        'libraries/lib',
        basename(library,),
      ),
    );
  }
  for (const library of await librariesOf(process.execPath,)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file after another
    await copyFile(
      library,
      join(
        stage,
        'libraries/nodelib',
        basename(library,),
      ),
    );
  }
  await host({
    command: 'tar',
    args: [
      '--create',
      '--file',
      join(
        stage,
        'libraries.tar',
      ),
      '--directory',
      join(
        stage,
        'libraries',
      ),
      'lib',
      'nodelib',
    ],
  },);
  await writeFile(
    join(
      stage,
      'package.json',
    ),
    '{"type":"module"}',
  );
  await host({
    command: 'tar',
    args: [
      '--create',
      '--file',
      join(
        stage,
        'sources.tar',
      ),
      '--directory',
      SOURCES,
      '.',
      '--directory',
      stage,
      'package.json',
    ],
  },);
  await copyFile(
    process.execPath,
    join(
      stage,
      'node',
    ),
  );
  await copyFile(
    app,
    join(
      stage,
      'music-player',
    ),
  );
  await copyFile(
    '/usr/bin/rclone',
    join(
      stage,
      'rclone',
    ),
  );
  await copyFile(
    compositor,
    join(
      stage,
      'monochromatic-nested-wayland-session',
    ),
  );

  /**
   Name of this run's guest.
   */
  const guest = `mp-imitated-storage-${String(process.pid,)}`;

  /**
   Runs `mvm` against the local backend.
   */
  async function mvm(args: readonly string[],): Promise<string> {
    return await host({
      command: 'mvm',
      args: [
        '--backend',
        'libvirt',
        ...args,
      ],
    },);
  }

  {
    /**
     Destroys the guest and the staged files however the run ends.
     */
    await using cleanup = new AsyncDisposableStack();
    cleanup.defer(async function destroyGuest(): Promise<void> {
      rl.info(await mvm([
        'destroy',
        guest,
      ],),);
      await rm(
        stage,
        {
          recursive: true,
          force: true,
        },
      );
    },);
    await mvm([
      'create',
      '--image',
      'ubuntu',
      '--vcpus',
      '4',
      '--memory',
      '6',
      guest,
    ],);
    for (const file of [
      'libraries.tar',
      'sources.tar',
      'node',
      'music-player',
      'rclone',
      'monochromatic-nested-wayland-session',
    ]) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one file after another
      await mvm([
        'push',
        guest,
        join(
          stage,
          file,
        ),
        `/mnt/shared/${file}`,
      ],);
    }
    await mvm([
      'exec',
      guest,
      GUEST_SETUP,
    ],);
    for (const name of names) {
      rl.info(`trying ${name}`,);
      try {
        /**
         The guest's answer: its last line is the result.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- one storage at a time in the one guest
        const answer = await mvm([
          'exec',
          guest,
          'export XDG_RUNTIME_DIR=/run/mp HOME=/root '
            + 'DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus; '
            + `timeout 900 /opt/mp/node /opt/mp/src/guest-main.ts ${name}`,
        ],);
        /**
         The result line.
         */
        const line = answer.split('\n',)
          .find(function result(candidate,): boolean {
            return candidate.startsWith('{"storage"',);
          },)
          ?? '';
        // oxlint-disable-next-line eslint/no-await-in-loop -- kept before the next storage is tried
        await writeFile(
          join(
            out,
            `${name}.json`,
          ),
          line,
        );
        process.stdout
          .write(describeResult(JSON.parse(line,) as Record<string, unknown>,),);
      }
      catch (error: unknown) {
        rl.error(`${name} could not be tried: ${String(error,)}`,);
        // oxlint-disable-next-line eslint/no-await-in-loop -- kept before the next storage is tried
        await writeFile(
          join(
            out,
            `${name}.failure.txt`,
          ),
          String(error,),
        );
        process.exitCode = 1;
      }
    }
  }
  rl.info(`results in ${out}`,);
}

await main();
