import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createScratch,
  type FixtureRule,
  writeDaemonRule,
} from './fixture.toolchain-rules.ts';

/**
 Built CLI artifact exercised as a user.
 */
const CLI_BUNDLE_PATH = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).pathname;

/**
 Outcome of one CLI child process.
 */
type CliResult = {
  /**
   Exit status of the child.
   */
  readonly exitCode: number;

  /**
   Standard output text.
   */
  readonly stdout: string;

  /**
   Standard error text.
   */
  readonly stderr: string;
};

/**
 Runs the built CLI in a child process and collects its streams.

 @param args - Arguments after the script path.

 @param env - Environment handed to the child.

 @returns Exit status and both streams.

 @example
 ```ts
 await runCli({ args: ['opensnitch-rules', 'answer', '/usr/bin/true'], env: process.env });
 ```
 */
async function runCli(
  {
    args,
    env,
  }: {
    readonly args: readonly string[];
    readonly env: NodeJS.ProcessEnv;
  },
): Promise<CliResult> {
  /**
   Child process running the built CLI.
   */
  const child = spawn(
    process.execPath,
    [
      CLI_BUNDLE_PATH,
      ...args,
    ],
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
   Standard output text received so far.
   */
  const stdout: string[] = [];
  /**
   Standard error text received so far.
   */
  const stderr: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on('data', function collectStdout(chunk: string,): void {
    stdout.push(chunk,);
  },);
  child.stderr.on('data', function collectStderr(chunk: string,): void {
    stderr.push(chunk,);
  },);
  await once(child, 'close',);
  return {
    exitCode: (child.exitCode ?? (-1)),
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
}

/**
 Builds a simple operator matching one process path.

 @param data - Process path the operator compares.

 @returns Operator object.

 @example
 ```ts
 pathOperator('/usr/bin/curl');
 ```
 */
function pathOperator({ data, }: { readonly data: string; },): FixtureRule {
  return {
    operand: 'process.path',
    data,
    type: 'simple',
    list: [],
    sensitive: true,
  };
}

/**
 Escapes text so it stands for itself inside a regular expression.

 @param text - Text to escape.

 @returns Escaped text.
 */
function regexpText({ text, }: { readonly text: string; },): string {
  const special = ['.', '*', '+', '?', '^', '$', '{', '}', '(', ')', '|', '[', ']', '\\',].join('',);
  return Array.from(text,)
    .map(function escape(character,): string {
      return special.includes(character,) ? `\\${character}` : character;
    },)
    .join('',);
}

await describe({
  name: 'wg-quicker opensnitch-rules answer',
  concurrency: 1,
  children: [
    it({
      name: 'answers an allowed program under home as a tilde without asking sudo',
      timeout: 15_000,
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-cli-allow-', },);
        /**
         Fixture home directory.
         */
        const home = join(root.path, 'home',);
        /**
         Directory holding the fixture executable and a fake sudo.
         */
        const bin = join(home, 'bin',);
        /**
         Rules directory read by the check.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(bin, { recursive: true, },);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Executable the rule allows.
         */
        const program = join(bin, 'tool',);
        await writeFile(program, 'binary\n', { mode: 0o700, },);
        /**
         Resolved program path the daemon compares.
         */
        const processPath = await realpath(program,);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: {
            name: 'allow-tool',
            action: 'allow',
            enabled: true,
            precedence: false,
            operator: pathOperator({ data: processPath, },),
          },
        },);
        /**
         File a fake sudo would write when called.
         */
        const sudoMarker = join(root.path, 'sudo-was-called',);
        /**
         Fake sudo placed first in the child PATH.
         */
        const sudoPath = join(bin, 'sudo',);
        await writeFile(
          sudoPath,
          `#!${process.execPath}\nrequire('node:fs').writeFileSync(${JSON.stringify(sudoMarker,)}, 'called\\n');\nprocess.exit(99);\n`,
          { mode: 0o700, },
        );
        /**
         Result of checking the allowed program.
         */
        const allowed = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            program,
          ],
          env: {
            ...process.env,
            HOME: home,
            PATH: `${bin}:${process.env.PATH ?? ''}`,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(allowed.stderr,).toBe('',);
        expect(allowed.exitCode,).toBe(0,);
        expect(allowed.stdout,).toBe(
          'question: tcp4 to 203.0.113.10:443 as uid 4242\n'
            + "allow\t~/bin/tool\tallow-tool\tsimple process.path '~/bin/tool'\n",
        );
        expect((await readdir(root.path,)).includes('sudo-was-called',),).toBe(false,);
      },
    },),
    it({
      name: 'exits non-zero for a program no rule matches and for a rejected program',
      timeout: 15_000,
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-cli-deny-', },);
        /**
         Fixture home directory.
         */
        const home = join(root.path, 'home',);
        /**
         Directory holding fixture executables.
         */
        const bin = join(home, 'bin',);
        /**
         Rules directory read by the check.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(bin, { recursive: true, },);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Program no rule names.
         */
        const unknownProgram = join(bin, 'unknown',);
        /**
         Program a reject rule names.
         */
        const rejectedProgram = join(bin, 'rejected',);
        await writeFile(unknownProgram, 'binary\n', { mode: 0o700, },);
        await writeFile(rejectedProgram, 'binary\n', { mode: 0o700, },);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: {
            name: 'reject-rejected',
            action: 'reject',
            enabled: true,
            precedence: false,
            operator: pathOperator({ data: await realpath(rejectedProgram,), },),
          },
        },);
        /**
         Result for the program no rule names.
         */
        const unmatched = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            unknownProgram,
          ],
          env: {
            ...process.env,
            HOME: home,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(unmatched.exitCode,).toBe(1,);
        expect(unmatched.stdout,).toBe(
          'question: tcp4 to 203.0.113.10:443 as uid 4242\n'
            + 'ask\t~/bin/unknown\t-\tno rule matches\n',
        );
        /**
         Result for the program the reject rule names.
         */
        const rejected = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            rejectedProgram,
          ],
          env: {
            ...process.env,
            HOME: home,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(rejected.exitCode,).toBe(1,);
        expect(rejected.stdout.startsWith('question: tcp4 to 203.0.113.10:443 as uid 4242\n',),).toBe(true,);
        expect(rejected.stdout,).toContain('reject\t~/bin/rejected\treject-rejected\t',);
      },
    },),
    it({
      name: 'answers a command line given with --command-line',
      timeout: 15_000,
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-cli-command-', },);
        /**
         Fixture home directory.
         */
        const home = join(root.path, 'home',);
        /**
         Directory holding the fixture script.
         */
        const bin = join(home, 'bin',);
        /**
         Rules directory read by the check.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(bin, { recursive: true, },);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Stand-in interpreter executable, so the test needs no shell of the computer.
         */
        const interpreterPath = join(root.path, 'interpreter',);
        await writeFile(interpreterPath, 'stand-in interpreter the test never runs\n', { mode: 0o700, },);
        /**
         Script the command line runs.
         */
        const script = join(bin, 'script.sh',);
        await writeFile(script, `#!${interpreterPath}\necho hello\n`, { mode: 0o700, },);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: {
            name: 'allow-script-command',
            action: 'allow',
            enabled: true,
            precedence: false,
            operator: {
              operand: 'list',
              data: '',
              type: 'list',
              sensitive: false,
              list: [
                pathOperator({ data: await realpath(interpreterPath,), },),
                {
                  operand: 'process.command',
                  data: `^${regexpText({ text: interpreterPath, },)} ${regexpText({ text: script, },)} arg$`,
                  type: 'regexp',
                  list: [],
                  sensitive: true,
                },
              ],
            },
          },
        },);
        /**
         Result of checking the command line.
         */
        const result = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            '--command-line',
            `${script} arg`,
          ],
          env: {
            ...process.env,
            HOME: home,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout.startsWith('question: tcp4 to 203.0.113.10:443 as uid 4242\n',),).toBe(true,);
        expect(result.stdout,).toContain('allow\t');
        expect(result.stdout,).toContain(`[${interpreterPath} ~/bin/script.sh arg]`,);
        expect(result.stdout,).not.toContain(home,);
      },
    },),
    it({
      name: 'answers the destination named by --address and says what connection it asked about',
      timeout: 15_000,
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-cli-destination-', },);
        /**
         Fixture home directory.
         */
        const home = join(root.path, 'home',);
        /**
         Directory holding the fixture executable.
         */
        const bin = join(home, 'bin',);
        /**
         Rules directory read by the check.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(bin, { recursive: true, },);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Program the localhost network rule allows.
         */
        const program = join(bin, 'tool',);
        await writeFile(program, 'binary\n', { mode: 0o700, },);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: {
            name: '000-allow-localhost',
            action: 'allow',
            enabled: true,
            precedence: true,
            operator: {
              operand: 'dest.network',
              data: '127.0.0.0/8',
              type: 'network',
              list: [],
              sensitive: false,
            },
          },
        },);
        /**
         Result at the default public address.
         */
        const publicResult = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            program,
          ],
          env: {
            ...process.env,
            HOME: home,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(publicResult.exitCode,).toBe(1,);
        expect(publicResult.stdout,).toBe(
          'question: tcp4 to 203.0.113.10:443 as uid 4242\n'
            + 'ask\t~/bin/tool\t-\tno rule matches\n',
        );
        /**
         Result at the loopback address.
         */
        const localResult = await runCli({
          args: [
            'opensnitch-rules',
            'answer',
            '--rules-directory',
            rulesDirectory,
            '--address',
            '127.0.0.1',
            '--port',
            '8080',
            program,
          ],
          env: {
            ...process.env,
            HOME: home,
            SUDO_UID: '4242',
            SUDO_USER: 'tester',
          },
        },);
        expect(localResult.exitCode,).toBe(0,);
        expect(localResult.stdout,).toContain('question: tcp4 to 127.0.0.1:8080 as uid 4242\n',);
        expect(localResult.stdout,).toContain('allow\t~/bin/tool\t000-allow-localhost\t',);
      },
    },),
  ],
},);
