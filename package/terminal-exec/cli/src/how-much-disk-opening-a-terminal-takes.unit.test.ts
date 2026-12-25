/**
 What one plain start of opening a terminal with `terminal-exec` does to the drive: the files it opens and reads,
 what it changes, and the programs it starts.

 A person presses a key and waits for the terminal, so every read this start makes sits in front of them.
 A fast drive hides disk work, so it is counted and never timed:
 the configuration file, the desktop entry, the modules of the built command, the package sources the built
 command's stale-copy guard reads and the stand-in terminal are each
 opened once and read no more than their own content,
 the launcher changes nothing,
 and the only program started is the terminal the fixture names.
 The fixture has no configuration file under `XDG_CONFIG_DIRS` or `XDG_DATA_DIRS` and no application folder under
 `XDG_DATA_DIRS`, so those lookups fail, each once, because the resolution order asks every path its specification
 names.
 The shared logger's file sink is off in the counted start,
 as the environment launcher's disk test turns it off:
 its probe, retention sweep and log record belong to logger-core, not to resolving and starting a terminal.

 Linux and `strace` only.

 @module
 */

import {
  chmod,
  mkdir,
  realpath,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  allowedToStartAScript,
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Permission bits of the stand-in terminal.
 */
const RUNNABLE = 0o700;

/**
 Config file entry ID naming the stand-in terminal.
 */
const ENTRY_ID = 'stand-in.desktop';

/**
 Command words the start passes to the terminal, after the entry's default `-e` flag.
 */
const CHILD_COMMAND = ['child-program', 'two words',] as const;

/**
 Stand-in terminal, a shell that reports the arguments the launcher hands it.
 */
const STAND_IN_SOURCE = [
  '#!/bin/sh',
  String.raw`printf '%s\n' "$@"`,
  '',
].join('\n',);

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 This package's folder, whose sources the built command's stale-copy guard reads once per start, and whose built
 modules Node loads.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Built command `package.json#bin` names for `terminal-exec` and `xdg-terminal-exec`.
 */
const BUILT_COMMAND = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

await describe({
  name: 'how much disk opening a terminal with terminal-exec takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each file once, changes nothing and starts only the terminal it resolved',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-opening-a-terminal-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Home of the fixture, where the launcher keeps nothing for this start.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Config folder the fixture sets as `XDG_CONFIG_HOME`.
         */
        const configHome = join(
          root,
          'config',
        );
        /**
         Data folder the fixture sets as `XDG_DATA_HOME`.
         */
        const dataHome = join(
          root,
          'data',
        );
        /**
         Application folder the fixture's desktop entry sits in.
         */
        const applications = join(
          dataHome,
          'applications',
        );
        /**
         Config folders the fixture sets as `XDG_CONFIG_DIRS`, holding no config file.
         */
        const systemConfig = join(
          root,
          'etc',
        );
        /**
         Data folders the fixture sets as `XDG_DATA_DIRS`, holding no application folder.
         */
        const systemData = join(
          root,
          'share',
        );
        await Promise.all([
          home,
          configHome,
          applications,
        ]
          .map(async function make(folder: string,): Promise<void> {
            await mkdir(
              folder,
              { recursive: true, },
            );
          },),
        );
        /**
         Stand-in terminal the fixture's desktop entry runs, which reports its arguments instead of opening a window.
         */
        const standIn = join(
          root,
          'bin',
          'stand-in-terminal',
        );
        await mkdir(dirname(standIn,), { recursive: true, },);
        await writeFile(standIn, STAND_IN_SOURCE,);
        await chmod(standIn, RUNNABLE,);
        /**
         Explicit terminal list the launcher reads first.
         */
        const configFile = join(
          configHome,
          'xdg-terminals.list',
        );
        await writeFile(configFile, `${ENTRY_ID}\n`,);
        /**
         Desktop entry the explicit list names.
         */
        const desktopEntry = join(
          applications,
          ENTRY_ID,
        );
        await writeFile(
          desktopEntry,
          [
            '[Desktop Entry]',
            'Type=Application',
            'Name=Stand-in terminal',
            'Categories=TerminalEmulator;',
            `Exec=${standIn}`,
            '',
          ].join('\n',),
        );
        /**
         Config file the launcher looks for under `XDG_CONFIG_DIRS`, which the fixture does not have.
         */
        const missingSystemConfig = join(
          systemConfig,
          'xdg-terminals.list',
        );
        /**
         Config file the launcher looks for under `XDG_DATA_DIRS`, which the fixture does not have.
         */
        const missingDataConfig = join(
          systemData,
          'xdg-terminal-exec',
          'xdg-terminals.list',
        );
        /**
         Application folder the launcher looks for under `XDG_DATA_DIRS`, which the fixture does not have.
         */
        const missingSystemApplications = join(
          systemData,
          'applications',
        );
        /**
         Environment of the start: the fixture's own home, config and data folders, one Node and the stand-in's shell.
         */
        const env = {
          HOME: home,
          TMPDIR: root,
          PATH: `${join(root, 'bin',)}:/usr/bin:/bin`,
          XDG_CONFIG_HOME: configHome,
          XDG_CONFIG_DIRS: systemConfig,
          XDG_DATA_HOME: dataHome,
          XDG_DATA_DIRS: systemData,
          MONOCHROMATIC_LOG_FILE: 'off',
        };
        /**
         Stand-in terminal under the name the kernel gives it.
         */
        const standInReal = await realpath(standIn,);
        /**
         What starting the stand-in by its first line takes of its own file, which differs between systems.
         */
        const toStartTheStandIn = await allowedToStartAScript({
          script: standInReal,
          folder: root,
          env,
        },);
        /**
         Bytes of the stand-in's whole body, which the shell its first line names reads again after starting it.
         */
        const standInSize = (await stat(standInReal,))
          .size;

        /**
         What a start may do to one path: read each input whole once, and look at it as often as Node's search does;
         the absent XDG paths are asked for once each, and the stand-in is read as starting a script reads it.

         @param path - path the start touched

         @returns the most allowed

         @example
         ```ts
         await allowed(desktopEntry,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          if (path === standInReal) {
            return {
              ...toStartTheStandIn,
              // The control `allowedToStartAScript` counts is one line long, while the shell reads this stand-in's
              // whole body once more to run it, so this file's own size is read twice.
              bytesRead: Math.max(
                toStartTheStandIn.bytesRead
                  ?? 0,
                standInSize
                  + standInSize,
              ),
            };
          }
          if ((path === missingSystemConfig) || (path === missingDataConfig)) {
            return {
              // The launcher looks for an explicit list at each config path in priority order, and this fixture has none here.
              failedOpens: 1,
            };
          }
          if (path === missingSystemApplications) {
            return {
              // The fallback scan lists each application folder in search-path order, and this fixture has none here.
              failedOpens: 1,
            };
          }
          return {
            ...await readingEachFileOnce(path,),
            stats: ANY_NUMBER,
          };
        }

        /**
         Built command under the name the kernel gives it.
         */
        const builtReal = await realpath(BUILT_COMMAND,);
        /**
         The counted start.
         */
        const run = await expectDiskWorkOfRunWithin({
          what: 'one plain start of opening a terminal with terminal-exec',
          command: process.execPath,
          args: [
            BUILT_COMMAND,
            '--',
            ...CHILD_COMMAND,
          ],
          env,
          cwd: root,
          folders: [
            root,
            PACKAGE_FOLDER,
          ],
          allowed,
          mustOpen: [
            configFile,
            desktopEntry,
            builtReal,
            standInReal,
          ],
          programs: [standInReal,],
        },);
        // A start that resolved no terminal would read little and prove nothing; the stand-in reports the default flag and the command.
        expect(run.outputText,).toBe(`${['-e', ...CHILD_COMMAND,].join('\n',)}\n`,);
      },
      timeout: 300_000,
    },),
  ],
},);
