/**
 The command in the notice reads in each shell as the words sudo was asked to run.

 @module
 */

import { spawn, } from 'node:child_process';
import { constants, } from 'node:fs';
import {
  access,
  mkdir,
} from 'node:fs/promises';
import { once, } from 'node:events';
import { join, } from 'node:path';
import type { Readable, } from 'node:stream';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  noticeText,
  readSudoRequest,
} from '../dist/final/node/index.mjs';
import {
  type StandInProcess,
  writeProcesses,
} from './proc-fixture.ts';

/**
 Why these tests are passed over off Linux.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the notice reads /proc, which is Linux';

/**
 The first process, which every chain ends at.
 */
const FIRST: StandInProcess = {
  process: 1,
  parent: 0,
  name: 'systemd',
};

/**
 Number of the sudo process of every test.
 */
const SUDO = 30;

/**
 Words that need quoting, and some that a shell would split or expand if quoted wrongly.
 */
const WORDS: readonly string[] = [
  'echo',
  "it's",
  'a space',
  'a"b',
  'a$b',
  'a`b',
  'a\\b',
  'a\\',
  'a;b',
  'a|b',
  'a&b',
  '(a)',
  '{a}',
  '#hash',
  '',
  'Zażółć 漢字 😀',
];

/**
 One shell that runs the notice command as the person would have typed it.
 */
type ShellCase = {
  /**
   Name of the shell as it appears in `/proc/<pid>/comm`.
   */
  readonly name: string;

  /**
   Name of its executable on `PATH`.
   */
  readonly executable: string;
};

/**
 The four shells the owner asked every tool to work in.
 */
const SHELLS: readonly ShellCase[] = [
  {
    name: 'bash',
    executable: 'bash',
  },
  {
    name: 'zsh',
    executable: 'zsh',
  },
  {
    name: 'fish',
    executable: 'fish',
  },
  {
    name: 'pwsh',
    executable: 'pwsh',
  },
];

/**
 Finds one executable on this process's `PATH`.

 @param name - executable name to find

 @returns absolute path of the first executable match

 @throws when the executable is absent from `PATH`
 */
async function executableOnPath(name: string,): Promise<string> {
  /**
   Folder entries of this process's `PATH`.
   */
  const folders = (process.env.PATH ?? '').split(':',);
  for (const folder of folders) {
    /**
     Candidate in this folder.
     */
    const candidate = join(
      folder,
      name,
    );
    try {
      // oxlint-disable-next-line no-await-in-loop -- folders of PATH are tried in order
      await access(
        candidate,
        constants.X_OK,
      );
      return candidate;
    }
    catch {
      // A missing candidate is the next folder of PATH, not a failure.
      continue;
    }
  }
  throw new Error(`${name} is not on PATH`,);
}

/**
 Makes a disposable home and the folders a shell writes into, and the environment that points at them.

 @param folder - temporary folder of the test

 @returns the variables for the shell process
 */
async function disposableEnvironment(folder: string,): Promise<Record<string, string>> {
  /**
   Home of the shell, which is also its working folder.
   */
  const home = join(
    folder,
    'home',
  );
  /**
   Folders below the home that the XDG variables name.
   */
  const xdgFolders = [
    'config',
    'data',
    'cache',
    'state',
    'tmp',
  ] as const;
  await Promise.all([
    mkdir(
      home,
      { recursive: true, },
    ),
    ...xdgFolders.map(function makeFolder(name,): Promise<undefined> {
      return mkdir(
        join(
          home,
          name,
        ),
        { recursive: true, },
      );
    },),
  ],);
  return {
    HOME: home,
    XDG_CONFIG_HOME: join(
      home,
      'config',
    ),
    XDG_DATA_HOME: join(
      home,
      'data',
    ),
    XDG_CACHE_HOME: join(
      home,
      'cache',
    ),
    XDG_STATE_HOME: join(
      home,
      'state',
    ),
    TMPDIR: join(
      home,
      'tmp',
    ),
    PATH: process.env.PATH ?? '',
    LANG: 'C.UTF-8',
    LC_ALL: 'C.UTF-8',
    TERM: 'dumb',
    POWERSHELL_TELEMETRY_OPTOUT: '1',
  };
}

/**
 The words and options that start a shell and define a stand-in `sudo` that prints its arguments.

 @param shell - shell whose syntax the script uses

 @param command - command line from the notice

 @returns the executable and its arguments
 */
function shellInvocation({
  shell,
  command,
}: {
  readonly shell: string;
  readonly command: string;
},): {
  readonly executable: string;
  readonly args: readonly string[];
} {
  switch (shell) {
    case 'bash':
      return {
        executable: 'bash',
        args: [
          '--norc',
          '--noprofile',
          '-c',
          `sudo() { printf '<%s>\\n' "$@"; }\n${command}`,
        ],
      };
    case 'zsh':
      return {
        executable: 'zsh',
        args: [
          '-f',
          '-c',
          `sudo() { printf '<%s>\\n' "$@"; }\n${command}`,
        ],
      };
    case 'fish':
      return {
        executable: 'fish',
        args: [
          '--no-config',
          '-c',
          `function sudo\n  for a in $argv\n    printf '<%s>\\n' "$a"\n  end\nend\n${command}`,
        ],
      };
    case 'pwsh':
      return {
        executable: 'pwsh',
        args: [
          '-NoLogo',
          '-NoProfile',
          '-NonInteractive',
          '-Command',
          `function sudo { foreach ($a in $args) { "<$a>" } }\n${command}`,
        ],
      };
    default:
      throw new Error(`there is no stand-in sudo for shell ${shell}`,);
  }
}

/**
 Reads a stream to its end.

 @param stream - output stream of the shell

 @returns everything it wrote
 */
async function readAll(stream: Readable,): Promise<string> {
  /**
   Text written up to now.
   */
  let text = '';
  stream.setEncoding('utf8',);
  stream.on(
    'data',
    function append(chunk: string,): void {
      text += chunk;
    },
  );
  await once(
    stream,
    'end',
  );
  return text;
}

/**
 Runs one shell on a script and returns what it printed.

 @param invocation - the shell and its arguments

 @param env - disposable environment of the shell

 @returns standard output of the shell

 @throws when the shell ends with an error
 */
async function runShell({
  invocation,
  env,
}: {
  readonly invocation: ReturnType<typeof shellInvocation>;
  readonly env: Record<string, string>;
},): Promise<string> {
  /**
   The running shell.
   */
  const child = spawn(
    invocation.executable,
    invocation.args,
    {
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Its output streams.
   */
  const {
    stdout,
    stderr,
  } = child;
  if ((stdout === null) || (stderr === null))
    throw new Error('the shell started without pipes for its output',);
  /**
   Its end, output and errors.
   */
  const [
    ending,
    output,
    errors,
  ] = await Promise.all([
    once(
      child,
      'exit',
    ),
    readAll(stdout,),
    readAll(stderr,),
  ],);
  /**
   The exit code alone.
   */
  const [status,] = ending as readonly unknown[];
  if (status !== 0)
    throw new Error(`the shell ended with ${String(status,)}: ${errors}`,);
  return output;
}

/**
 Splits the stand-in's angle-bracketed lines back into the arguments the shell gave it.

 @param output - what the stand-in `sudo` printed

 @returns one string for each argument
 */
function argumentsOf(output: string,): readonly string[] {
  /**
   Lines of output, with the last line break's empty piece removed.
   */
  const lines = output.split('\n',);
  if (lines.at(-1,) === '')
    lines.pop();
  return lines.map(function betweenAngles(line,): string {
    if ((!line.startsWith('<',)) || (!line.endsWith('>',)))
      throw new Error(`the shell printed a line without angle brackets: ${line}`,);
    return line.slice(
      1,
      -1,
    );
  },);
}

await describe({
  name: 'the notice command in a real shell',
  children: [
    ...SHELLS.map(function shellCase({
      name,
      executable,
    }: ShellCase,) {
      return it({
        name: `reads the words sudo was given in ${name}`,
        skip: LINUX_ONLY,
        fn: async () => {
          await using folder = await usingTempDirectory({ prefix: `sudo-notice-${name}-`, },);
          /**
           Folder that stands for `/proc`.
           */
          const procFolder = join(
            folder.path,
            'proc',
          );
          await writeProcesses({
            procFolder,
            processes: [
              FIRST,
              {
                process: 10,
                parent: 1,
                name: 'claude',
              },
              {
                process: 20,
                parent: 10,
                name,
                folder: '/home/me/project',
              },
              {
                process: SUDO,
                parent: 20,
                name: 'sudo',
                words: [
                  'sudo',
                  ...WORDS,
                ],
              },
            ],
          },);
          /**
           What the notice reads.
           */
          const request = await readSudoRequest({
            procFolder,
            process: SUDO,
          },);
          if (!request.found)
            throw new Error('no request was read',);
          expect(request.value,).toMatchObject({
            program: 'claude',
            shell: name,
          },);
          /**
           The command line from the notice.
           */
          const command = noticeText(request.value,).body.split('\n',)[0] ?? '';
          /**
           Where the shell's executable is.
           */
          const shellPath = await executableOnPath(executable,);
          /**
           The shell and its options.
           */
          const invocation = shellInvocation({
            shell: name,
            command,
          },);
          /**
           What the shell printed when the notice command ran.
           */
          const output = await runShell({
            invocation: {
              ...invocation,
              executable: shellPath,
            },
            env: await disposableEnvironment(folder.path,),
          },);
          expect(argumentsOf(output,),).toEqual(WORDS,);
        },
      },);
    },),
  ],
},);
