/**
 Control for the rustup wrapper the recipe writes into `/usr/local/bin`: a link
 named as one of rustup's programs runs that program with the shared
 `RUSTUP_HOME`, and `rustup` itself still runs rustup.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { devToolsRecipeOf, } from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Guest systems whose recipe writes the wrapper under test.
 */
const SYSTEMS = ['ubuntu', 'cachyos',] as const;

/**
 Names the links under test answer to.
 */
const LINK_NAMES: readonly string[] = [
  'cargo',
  'rustc',
  'clippy-driver',
  'cargo-clippy',
  'rustup',
];

/**
 Runs the recipe lines that write the wrapper in one throwaway home.

 @param system - guest system whose recipe is asked

 @returns throwaway home holding the wrapper and stand-in rustup programs

 @example
 ```ts
 const home = await wrapperInThrowawayHome('ubuntu');
 ```
 */
async function wrapperInThrowawayHome(system: (typeof SYSTEMS)[number],): Promise<string> {
  /**
   Throwaway home the wrapper script is written into.
   */
  const home = await mkdtemp(join(scratchRoot(), 'mvm-rustup-wrapper-',),);
  /**
   Recipe script, whose lines writing the wrapper run here.
   */
  const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, system, },);
  /**
   Lines writing the wrapper and making it executable.
   */
  const lines = script.split('\n',)
    .filter(function isWrapperLine(line: string,): boolean {
      return (line.startsWith('printf ',) && line.endsWith(' > /opt/mvm-dev-tools/bin/rustup',))
        || (line.startsWith('chmod 0755 /opt/mvm-dev-tools/bin/rustup',));
    },)
    .map(function underHome(line: string,): string {
      return line.replaceAll('/opt/mvm-dev-tools', join(home, 'opt',),);
    },);
  expect(lines,).toHaveLength(2,);
  /**
   Folder holding the recipe's wrapper and the stand-in rustup programs.
   */
  const opt = join(home, 'opt',);
  await mkdir(join(opt, 'bin',), { recursive: true, },);
  /**
   Folder rustup's own programs stand in.
   */
  const proxyBin = join(opt, 'rustup-cargo', 'bin',);
  await mkdir(proxyBin, { recursive: true, },);
  await Promise.all(LINK_NAMES.map(function standIn(name: string,) {
    return writeFile(
      join(proxyBin, name,),
      [
        '#!/bin/sh',
        `printf '%s %s %s\\n' "\${0##*/}" "$RUSTUP_HOME" "$*"`,
        '',
      ].join('\n',),
      { mode: 0o755, },
    );
  },),);
  /**
   Process writing the wrapper script and making it executable.
   */
  const written = spawnSync('/bin/sh', ['-c', `${lines.join('\n',)}\n`,], {
    encoding: 'utf8',
  },);
  expect(written.stderr,).toBe('',);
  expect(written.status,).toBe(0,);
  return home;
}

await describe({
  name: '',
  children: SYSTEMS.map(function systemTests(system) {
    return it({
      name: `${system}: a link runs the program it is named after with the shared RUSTUP_HOME, and rustup itself`,
      fn: async () => {
        /**
         Throwaway home holding the wrapper and stand-in programs.
         */
        const home = await wrapperInThrowawayHome(system,);
        /**
         Folder holding one link per name under test.
         */
        const links = join(home, 'links',);
        await mkdir(links, { recursive: true, },);
        await Promise.all(LINK_NAMES.map(function link(name: string,) {
          return symlink(join(home, 'opt', 'bin', 'rustup',), join(links, name,),);
        },),);
        for (const name of LINK_NAMES) {
          /**
           Run of the link, with an argument the program must receive.
           */
          const run = spawnSync(join(links, name,), ['--all-targets',], {
            encoding: 'utf8',
          },);
          expect(run.stderr,).toBe('',);
          expect(run.status,).toBe(0,);
          expect(run.stdout,).toBe(`${name} ${join(home, 'opt', 'rustup',)} --all-targets\n`,);
        }
      },
    },);
  },),
},);
