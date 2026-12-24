#!/usr/bin/env node
/**
 The command: makes a throwaway guest, puts the release app into it, tries it on each imitated storage, writes what
 was seen, and destroys the guest.

 Run as `node src/imitated-storage/cli.ts [storage …]`; with no names it runs every storage.

 It needs Linux with KVM, `mvm` with its libvirt backend, `rclone`, a release build of the desktop app and of the
 nested compositor, and network in the guest to install packages.

 @packageDocumentation
 */

import { execFileSync, } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { homedir, } from 'node:os';
import {
  basename,
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { GUEST_SETUP, } from './guest-setup.ts';
import { describeResult, } from './report.ts';
import { STORAGES, } from './storages.ts';

/**
 Folder of these sources.
 */
const SOURCES = fileURLToPath(new URL('.', import.meta.url,),);

/**
 Folder holding the music player's packages.
 */
const PACKAGES = resolve(SOURCES, '../../../..',);

/**
 Longest one command in the guest may take.
 */
const GUEST_COMMAND_BOUND_MS = 1_200_000;

/**
 Runs a host command and returns what it printed.
 */
function host(command: string, args: readonly string[],): string {
  return execFileSync(command, [...args,], { encoding: 'utf8', maxBuffer: 1 << 28, timeout: GUEST_COMMAND_BOUND_MS, },);
}

/**
 Every shared library a program loads, the C library's loader included.
 */
function librariesOf(program: string,): string[] {
  return [...host('ldd', [program,],).matchAll(/(\/[^\s]+) \(0x/g,),].map(function path(match,): string {
    return match[1] ?? '';
  },);
}

/**
 Fails with one sentence when something the run needs is missing.
 */
function need(present: boolean, sentence: string,): void {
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
  const rl = tagged({ tag: main.name, l: logger, },);
  /**
   Storages to run.
   */
  const names = process.argv.length > 2 ? process.argv.slice(2,) : Object.keys(STORAGES,);
  for (const name of names)
    need(name in STORAGES, `There is no storage named ${name}; the names are ${Object.keys(STORAGES,).join(', ',)}.`,);
  /**
   The release app.
   */
  const app = join(PACKAGES, 'music-player/desktop-app/target/release/music-player',);
  /**
   The compositor the app draws into.
   */
  const compositor = process.env['E2E_COMPOSITOR']
    ?? join(PACKAGES, 'nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session',);
  need(existsSync('/dev/kvm',), 'This machine has no /dev/kvm, so no guest can be made.',);
  need(existsSync(app,), `Build the desktop app first: there is no release binary at ${app}.`,);
  need(existsSync(compositor,), `Build the nested compositor first, or name it in E2E_COMPOSITOR: nothing at ${compositor}.`,);
  need(existsSync('/usr/bin/rclone',), 'Install rclone: the cloud folder is imitated with it.',);

  /**
   Scratch of this run.
   */
  const parent = join(homedir(), 'temp/agent',);
  mkdirSync(parent, { recursive: true, mode: 0o700, },);
  /**
   Where the files for the guest are gathered.
   */
  const stage = mkdtempSync(join(parent, 'music-player-imitated-storage-',),);
  /**
   Folder of the reports.
   */
  const out = process.env['E2E_OUT'] ?? join(PACKAGES, 'music-player/desktop-app/target/imitated-storage',);
  mkdirSync(out, { recursive: true, },);

  // The C library goes beside the app; node's other libraries in a folder of their own.
  mkdirSync(join(stage, 'libraries/lib',), { recursive: true, },);
  mkdirSync(join(stage, 'libraries/nodelib',), { recursive: true, },);
  for (const library of librariesOf(app,).filter(function ofC(path,): boolean {
    return /\/(?:ld-linux-x86-64|libc|libm|libgcc_s)\.so/.test(path,);
  },))
    copyFileSync(library, join(stage, 'libraries/lib', basename(library,),),);
  for (const library of librariesOf(process.execPath,))
    copyFileSync(library, join(stage, 'libraries/nodelib', basename(library,),),);
  host('tar', ['--create', '--file', join(stage, 'libraries.tar',), '--directory', join(stage, 'libraries',), 'lib', 'nodelib',],);
  writeFileSync(join(stage, 'package.json',), '{"type":"module"}',);
  host('tar', ['--create', '--file', join(stage, 'sources.tar',), '--directory', SOURCES, '.', '--directory', stage, 'package.json',],);
  copyFileSync(process.execPath, join(stage, 'node',),);
  copyFileSync(app, join(stage, 'music-player',),);
  copyFileSync('/usr/bin/rclone', join(stage, 'rclone',),);
  copyFileSync(compositor, join(stage, 'monochromatic-nested-wayland-session',),);

  /**
   Name of this run's guest.
   */
  const guest = `mp-imitated-storage-${String(process.pid,)}`;

  /**
   Runs `mvm` against the local backend.
   */
  function mvm(...args: readonly string[]): string {
    return host('mvm', ['--backend', 'libvirt', ...args,],);
  }

  try {
    mvm('create', '--image', 'ubuntu', '--vcpus', '4', '--memory', '6', guest,);
    for (const file of ['libraries.tar', 'sources.tar', 'node', 'music-player', 'rclone',
      'monochromatic-nested-wayland-session',])
      mvm('push', guest, join(stage, file,), `/mnt/shared/${file}`,);
    mvm('exec', guest, GUEST_SETUP,);
    for (const name of names) {
      rl.info(`trying ${name}`,);
      try {
        /**
         The guest's answer: its last line is the result.
         */
        const answer = mvm('exec', guest, 'export XDG_RUNTIME_DIR=/run/mp HOME=/root '
          + 'DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus; '
          + `timeout 900 /opt/mp/node /opt/mp/src/guest-main.ts ${name}`,);
        /**
         The result line.
         */
        const line = answer.split('\n',).find(function result(candidate,): boolean {
          return candidate.startsWith('{"storage"',);
        },) ?? '';
        writeFileSync(join(out, `${name}.json`,), line,);
        process.stdout.write(describeResult(JSON.parse(line,) as Record<string, unknown>,),);
      }
      catch (error: unknown) {
        rl.error(`${name} could not be tried: ${String(error,)}`,);
        writeFileSync(join(out, `${name}.failure.txt`,), String(error,),);
        process.exitCode = 1;
      }
    }
  }
  finally {
    rl.info(mvm('destroy', guest,),);
    rmSync(stage, { recursive: true, force: true, },);
  }
  rl.info(`results in ${out}`,);
}

await main();
