/**
 Lays out a throwaway person folder and runs one alert entry in it on a private bus.

 Both the Garage sync alert tests and the Kopia backup alert tests start their entry
 through a shell with a home, data, config, state and runtime folder of their own and
 read both output streams to the entry's end. The journal stand-in and any other
 stand-in program are written into that person's `bin` folder.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

/**
 Why the bus tests are passed over elsewhere.
 */
export const LINUX_ONLY: boolean | string = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Mode of a stand-in program that the person may run.
 */
const EXECUTABLE_MODE = 0o700;

/**
 The repository's folder, which a unit reaches as `Monochromatic` in the home folder.
 */
const REPOSITORY_FOLDER = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Writes an executable stand-in program into a laid out person's `bin` folder.

 @param person - folder `layOutPerson` filled

 @param name - program name the entry runs

 @param body - its shell text

 @example
 ```ts
 await writeStandIn({ person: '/tmp/person', name: 'journalctl', body: '#!/bin/sh\n', },);
 ```
 */
export async function writeStandIn({
  person,
  name,
  body,
}: Readonly<{
  person: string;
  name: string;
  body: string;
}>): Promise<void> {
  /**
   Path of the program.
   */
  const path = join(
    person,
    'bin',
    name,
  );
  await writeFile(
    path,
    body,
  );
  await chmod(
    path,
    EXECUTABLE_MODE,
  );
}

/**
 Builds a `journalctl` stand-in that prints the given lines.

 @param lines - journal lines it prints, one per line

 @returns the shell text of the stand-in
 */
function journalScript(lines: readonly string[],): string {
  /**
   One shell command for each line.
   */
  const commands = lines.map(function printfLine(line,) {
    return `printf '%s\\n' ${JSON.stringify(line,)}`;
  },);
  return `#!/bin/sh\n${commands.join('\n',)}\n`;
}

/**
 Lays out the folders one test's entry runs see: a home that holds the repository,
 data, config, state, runtime and bin folders, and a stand-in `journalctl` that prints
 the given lines.

 @param person - empty folder to lay out

 @param journalLines - lines the `journalctl` stand-in prints

 @example
 ```ts
 await layOutPerson({ person: '/tmp/person', journalLines: ['ERROR : disk full',], },);
 ```
 */
export async function layOutPerson({
  person,
  journalLines,
}: Readonly<{
  person: string;
  journalLines: readonly string[];
}>): Promise<void> {
  await Promise.all([
    'home',
    'data',
    'config',
    'state',
    'runtime',
    'bin',
  ].map(async function makeFolder(name,) {
    await mkdir(join(
      person,
      name,
    ),);
  },),);
  await symlink(
    REPOSITORY_FOLDER,
    join(
      person,
      'home',
      'Monochromatic',
    ),
  );
  await writeStandIn({
    person,
    name: 'journalctl',
    body: journalScript(journalLines,),
  },);
}

/**
 Runs one command line of a unit or a hook as the person laid out, on the given bus.

 @param command - command line for a shell

 @param person - folder `layOutPerson` filled

 @param address - bus the entry posts on, never the session's

 @param environment - extra environment variables the run sees

 @returns how the command ended, as `exit 0` or the name of a signal, and what it
   wrote to standard error

 @example
 ```ts
 await runEntry({ command: './alert.ts', person: '/tmp/person', address: 'unix:path=/tmp/bus', },);
 ```
 */
export async function runEntry({
  command,
  person,
  address,
  environment = {},
}: Readonly<{
  command: string;
  person: string;
  address: string;
  environment?: Readonly<Record<string, string>>;
}>): Promise<{
  readonly ending: string;
  readonly errorOutput: string
}> {
  /**
   This process's environment.
   */
  const { env, } = process;
  /**
   The running command.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      command,
    ],
    {
      cwd: join(
        person,
        'home',
      ),
      env: {
        PATH: `${join(
          person,
          'bin',
        )}:${String(env.PATH,)}`,
        HOME: join(
          person,
          'home',
        ),
        XDG_DATA_HOME: join(
          person,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          person,
          'config',
        ),
        XDG_STATE_HOME: join(
          person,
          'state',
        ),
        XDG_RUNTIME_DIR: join(
          person,
          'runtime',
        ),
        DBUS_SESSION_BUS_ADDRESS: address,
        ...environment,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams read to their end, and the end of the command.
   */
  const [, errorOutput,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    ending: child.signalCode ?? `exit ${String(child.exitCode,)}`,
    errorOutput,
  };
}
