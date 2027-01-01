import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

/**
 Built CLI artifact exercised at process privilege boundary.
 */
const CLI_BUNDLE_PATH = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).pathname;

/**
 Starts that run at the same time to catch a race.
 */
const PARALLEL_STARTS = 8;

await describe({
  name: 'privilege launch',
  children: [
    it({
      name: 'relaunches exact runtime and script through sudo before reading config',
      skip: process.geteuid?.() === 0 ? 'a root process does not relaunch through sudo' : false,
      fn: async () => {
        /**
         Disposable directory containing fake sudo command and invocation record.
         */
        const directory = await mkdtemp(join(
          scratchRoot(),
          'wg-quicker-privilege-',
        ),);
        await using cleanup = {
          /**
           Removes disposable fake command and record.
           */
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(
              directory,
              {
                force: true,
                recursive: true,
              },
            );
          },
        };
        /**
         Path at which fake sudo records exact argument vector.
         */
        const recordPath = join(
          directory,
          'invocation.json',
        );
        /**
         Executable fake sudo found before system command in child PATH.
         */
        const sudoPath = join(
          directory,
          'sudo',
        );
        await writeFile(
          sudoPath,
          `#!${process.execPath}\nconst { readFileSync, writeFileSync } = require('node:fs');\nconst args = process.argv.slice(2);\nconst context = JSON.parse(readFileSync(args[4], 'utf8'));\nwriteFileSync(process.env.WG_QUICKER_TEST_SUDO_RECORD, JSON.stringify({ args, context }));\n`,
        );
        await chmod(
          sudoPath,
          0o700,
        );
        /**
         Non-root CLI process expected to delegate before opening absent config.
         */
        const child = spawn(
          process.execPath,
          [
            CLI_BUNDLE_PATH,
            'up',
            '/does-not-exist/restricted.conf',
          ],
          {
            env: {
              ...process.env,
              HOME: '/caller/home',
              IPINFO_TOKEN: 'secret-token',
              PATH: `${directory}:${process.env.PATH ?? ''}`,
              WG_ALLOWEDIPS_CACHE_DIRECTORY: '/caller/cache/allowedips',
              WG_QUICKER_EXEMPT_COMMAND: '/caller/bin/wg-quicker-exempt',
              WG_QUICKER_EXEMPT_UID: '2000',
              WG_QUICKER_OPENSNITCH_DAEMON_CONFIG: '/caller/opensnitch/default-config.json',
              WG_QUICKER_OPENSNITCH_SYSTEM_FIREWALL_CONFIG: '/caller/opensnitch/system-fw.json',
              // Set by the caller on purpose: it must not appear in the context that crosses sudo.
              WG_QUICKER_RUNTIME_DIRECTORY: '/caller/run/wg-quicker',
              WG_QUICKER_TEST_SUDO_RECORD: recordPath,
              XDG_CACHE_HOME: '/caller/cache',
            },
            stdio: 'ignore',
          },
        );
        await once(
          child,
          'close',
        );
        expect(child.exitCode,).toBe(0,);
        /**
         Parsed exact sudo invocation recorded by fake command.
         */
        const invocation = JSON.parse(await readFile(
          recordPath,
          'utf8',
        ),) as {
          readonly args: readonly string[];
          readonly context: unknown;
        };
        expect([
          ...invocation.args.slice(0, 4,),
          '<private-context-path>',
          ...invocation.args.slice(5,),
        ],).toEqual([
          '--',
          process.execPath,
          CLI_BUNDLE_PATH,
          '--wg-quicker-privilege-context',
          '<private-context-path>',
          'up',
          '/does-not-exist/restricted.conf',
        ],);
        expect(invocation.context,).toEqual({
          environment: {
            HOME: '/caller/home',
            IPINFO_TOKEN: 'secret-token',
            WG_ALLOWEDIPS_CACHE_DIRECTORY: '/caller/cache/allowedips',
            WG_QUICKER_OPENSNITCH_DAEMON_CONFIG: '/caller/opensnitch/default-config.json',
            WG_QUICKER_OPENSNITCH_SYSTEM_FIREWALL_CONFIG: '/caller/opensnitch/system-fw.json',
            XDG_CACHE_HOME: '/caller/cache',
          },
          uid: process.getuid?.(),
          version: 1,
        },);
      },
    },),
    it({
      name: 'makes its own log folder before sudo starts, so that root does not make it first',
      skip: process.geteuid?.() === 0 ? 'a root process does not relaunch through sudo' : false,
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'wg-quicker-log-folder-',
        ),);
        await writeFile(
          join(directory.path, 'sudo',),
          // A shell starts faster than Node, as the real sudo does, so the log has no time to catch up.
          '#!/bin/sh\nls "$XDG_STATE_HOME/monochromatic/log" > "$HOME/log-folders.txt" 2> /dev/null\nexit 0\n',
          { mode: 0o700, },
        );
        // Without the wait about half of the starts lost the race, so several of them show it.
        const homes = Array.from({ length: PARALLEL_STARTS, }, (_, index,) => join(directory.path, `home-${String(index,)}`,),);
        const logFolders = await Promise.all(homes.map(async (home,) => {
          await mkdir(home,);
          const child = spawn(
            process.execPath,
            [CLI_BUNDLE_PATH, 'up', '/does-not-exist/restricted.conf',],
            {
              // Below a folder with node_modules the log would go there, and not into the person's state folder.
              cwd: home,
              // Nothing else of this process: the test harness names a log folder of its own.
              env: {
                HOME: home,
                PATH: `${directory.path}:${process.env.PATH ?? ''}`,
                XDG_STATE_HOME: join(home, 'state',),
              },
              stdio: 'ignore',
            },
          );
          await once(child, 'close',);
          expect(child.exitCode,).toBe(0,);
          return await readFile(join(home, 'log-folders.txt',), 'utf8',);
        },),);
        expect(logFolders,).not.toContain('',);
      },
    },),
  ],
},);
