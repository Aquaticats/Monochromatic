#!/usr/bin/env node
/**
 The command: makes a throwaway guest, puts the release app into it, tries it on each imitated storage, writes what
 was seen, and destroys the guest.

 Run as `node src/imitated-storage/cli.ts [storage …]`; with no names it runs every storage.

 It needs Linux with KVM, `mvm` with its libvirt backend, `rclone`, a release build of the desktop app and of the
 nested compositor, and network in the guest to install packages.

 @packageDocumentation
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  mvm,
  pathExists,
  STORAGES,
} from '@monochromatic-dev/imitated-storage-core/ts';

import { requireCurrentBuild, } from './current-build.ts';
import { GUEST_SETUP, } from './guest-setup.ts';
import { describeResult, } from './report.ts';
import { stageGuestFiles, } from './stage-guest-files.ts';
import {
  failureReport,
  guestRunLine,
  KERNEL_LINES,
} from './storage-failure.ts';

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
 Tells whether a parsed value is an object with named fields.

 @param value - what the guest's line held

 @returns whether it is one
 */
function isFieldsObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads the guest's result line.

 @param line - the line, holding one JSON object

 @returns its fields

 @throws Error when the line holds something else than a JSON object
 */
function resultFrom(line: string,): Readonly<Record<string, unknown>> {
  /**
   What the line holds.
   */
  const value: unknown = JSON.parse(line,);
  if (!isFieldsObject(value,))
    throw new Error(`the guest's result is not an object: ${line}`,);
  return value;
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
      present: name.replace(
        '-read-only',
        '',
      ) in STORAGES,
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
  await requireCurrentBuild(app,);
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

  await stageGuestFiles({
    stage,
    app,
    compositor,
    sources: SOURCES,
  },);

  /**
   Name of this run's guest.
   */
  const guest = `mp-imitated-storage-${String(process.pid,)}`;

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
        // The kernel log of a storage that fails is then about that storage.
        // oxlint-disable-next-line eslint/no-await-in-loop -- one storage at a time in the one guest
        await mvm([
          'exec',
          guest,
          'dmesg --clear',
        ],);
        /**
         The guest's answer: its last line is the result.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- one storage at a time in the one guest
        const answer = await mvm([
          'exec',
          guest,
          `export XDG_RUNTIME_DIR=/run/mp HOME=/root DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus; ${
            guestRunLine({
              program: '/opt/mp/node /opt/mp/src/guest-main.ts',
              name,
            },)
          }`,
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
          .write(describeResult(resultFrom(line,),),);
      }
      catch (error: unknown) {
        rl.error(`${name} could not be tried: ${String(error,)}`,);
        // oxlint-disable-next-line eslint/no-await-in-loop -- kept before the next storage is tried
        await writeFile(
          join(
            out,
            `${name}.failure.txt`,
          ),
          // oxlint-disable-next-line eslint/no-await-in-loop -- the kernel log is read before the next storage
          await failureReport({
            error,
            readKernel: async function readKernel(): Promise<string> {
              return await mvm([
                'exec',
                guest,
                KERNEL_LINES,
              ],);
            },
          },),
        );
        process.exitCode = 1;
      }
    }
  }
  rl.info(`results in ${out}`,);
}

await main();
