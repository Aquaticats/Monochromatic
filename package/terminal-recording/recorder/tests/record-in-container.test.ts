/**
 Container integration test: records the committed sample scenario in the
 throwaway Podman container, compares two replays, reports a planted change
 and checks the failure paths for a missing prompt, an early exit and a
 private-data leak.
 */

import {
  spawn,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
  hostname,
} from 'node:os';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  DEFAULT_ROWS,
  RECORDING_IMAGE_REPOSITORY,
  recordingContainerName,
} from '../dist/final/node/index.mjs';

/**
 Package directory: this test file sits in `tests/`.
 */
const packageDirectory = join(import.meta.dirname, '..',);

/**
 Built CLI entry.
 */
const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);

/**
 Fixture scenario directory.
 */
const fixturesDirectory = join(packageDirectory, 'tests', 'fixtures',);

/**
 One CLI invocation result.
 */
type CliResult = {
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs one CLI command and captures its output.

 @param options - scratch cache folder and command arguments

 @returns exit status and both streams
 */
async function runCli({
  cacheRoot,
  args,
}: {
  readonly cacheRoot: string;
  readonly args: readonly string[];
},): Promise<CliResult> {
  const child = spawn(
    process.execPath,
    [cliPath, ...args,],
    {
      cwd: packageDirectory,
      env: {
        ...process.env,
        XDG_CACHE_HOME: cacheRoot,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  const stdout: string[] = [];
  const stderr: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on('data', function onStdout(chunk: string,): void {
    stdout.push(chunk,);
  },);
  child.stderr.on('data', function onStderr(chunk: string,): void {
    stderr.push(chunk,);
  },);
  const code = await new Promise<number>(function waitForClose(resolve, reject,) {
    child.once('error', reject,);
    child.once('close', function onClose(status,): void {
      resolve(status ?? 1,);
    },);
  },);
  return {
    code,
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
}

/**
 Runs one Podman command and captures its result.

 @param args - arguments after the `podman` program name

 @returns exit status and both streams
 */
async function runPodmanCommand(args: readonly string[],): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  const child = spawn(
    'podman',
    [...args,],
    { stdio: ['ignore', 'pipe', 'pipe',], },
  );
  const stdout: string[] = [];
  const stderr: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on(
    'data',
    function onStdout(chunk: string,): void {
      stdout.push(chunk,);
    },
  );
  child.stderr.on(
    'data',
    function onStderr(chunk: string,): void {
      stderr.push(chunk,);
    },
  );
  const code = await new Promise<number>(function waitForClose(resolve, reject,) {
    child.once('error', reject,);
    child.once(
      'close',
      function onClose(status,): void {
        resolve(status ?? 1,);
      },
    );
  },);
  return {
    code,
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
}

/**
 How a spawned CLI child ended, as a settled value rather than a rejection.
 */
type ChildExit = {
  readonly timedOut: boolean;
  readonly code: number;
  readonly endedOnSignal: boolean;
};

/**
 Watches a spawned CLI child and bounds how long it may take to exit.

 @param child - child process this test started

 @param timeoutMs - deadline in milliseconds

 @returns settled exit outcome, never a rejection
 */
async function waitForChildExit(
  child: ReturnType<typeof spawn>,
  timeoutMs: number,
): Promise<ChildExit> {
  const outcome = Promise.withResolvers<ChildExit>();
  const timer = setTimeout(
    function onDeadline(): void {
      outcome.resolve({
        timedOut: true,
        code: 0,
        endedOnSignal: false,
      },);
    },
    timeoutMs,
  );
  timer.unref();
  child.once(
    'close',
    function onClose(code, signalName,): void {
      clearTimeout(timer,);
      outcome.resolve({
        timedOut: false,
        code: code ?? 1,
        endedOnSignal: signalName !== null,
      },);
    },
  );
  return outcome.promise;
}

/**
 Checks whether a path exists.

 @param path - file to check
 @returns whether the file can be read
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error) {
    if ((Error.isError(error,)) && ('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

const scratch = await mkdtempDisposable(join(scratchRoot(), 'terminal-recording-container-',),);
const cacheRoot = join(scratch.path, 'cache',);
const readmeDirectory = join(scratch.path, 'pkg', 'asset', 'readme',);
const recorded: {
  sampleA?: string;
  sampleB?: string;
} = {};

await describe({
  name: 'terminal recording in a throwaway container',
  concurrency: 1,
  children: [
    it({
      name: 'records the sample scenario twice, matches the replays and scans them clean',
      timeout: 180_000,
      fn: async () => {
        const sampleA = join(readmeDirectory, 'sample-a.cast',);
        const sampleB = join(readmeDirectory, 'sample-b.cast',);
        const first = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'sample.scenario.ts',),
            '--shell',
            'bash',
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            sampleA,
          ],
        },);
        expect(first.code,).toBe(0,);
        expect(first.stdout,).toContain('recorded:',);
        expect(first.stdout,).toContain(
          `image: ${RECORDING_IMAGE_REPOSITORY}:`,
        );
        expect(first.stdout,).toContain('@sha256:',);
        const second = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'sample.scenario.ts',),
            '--shell',
            'bash',
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            sampleB,
          ],
        },);
        expect(second.code,).toBe(0,);
        recorded.sampleA = sampleA;
        recorded.sampleB = sampleB;
        const castText = await readFile(sampleA, 'utf8',);
        const header: unknown = JSON.parse(castText.split('\n',)[0] ?? '',);
        expect(header,).toMatchObject({
          version: 3,
          term: {
            cols: 100,
            // The recorder adds the second row of the one prompt the scenario waits for.
            rows: DEFAULT_ROWS + 1,
            type: 'xterm-256color',
          },
          title: 'Record a terminal scenario',
        },);
        const headerRecord = header as {
          readonly env?: Readonly<Record<string, string>>;
        };
        expect(headerRecord.env?.USER,).toBe('recorder',);
        expect(headerRecord.env?.SHELL,).toBe('/bin/bash',);
        expect(headerRecord.env?.TERM,).toBe('xterm-256color',);
        const imageReference = headerRecord.env?.RECORDING_IMAGE ?? '';
        expect(imageReference,).toContain(
          `${RECORDING_IMAGE_REPOSITORY}:`,
        );
        expect(imageReference,).toContain('@sha256:',);
        expect(castText,).toContain('❯',);
        expect(castText,).toContain('Record a terminal scenario',);
        expect(castText,).not.toContain(homedir(),);
        expect(castText,).not.toContain(hostname(),);
        const compare = await runCli({
          cacheRoot,
          args: ['compare', sampleA, sampleB,],
        },);
        expect(compare.code,).toBe(0,);
        expect(compare.stdout,).toContain('match:',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', sampleA, sampleB,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${sampleA}`,);
      },
    },),
    it({
      name: 'places sample files and records an outside file change with its caption',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'sample-files.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'sample-files.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        expect(castText,).toContain('inline sample file',);
        expect(castText,).toContain('initial note beside the scenario',);
        expect(castText,).toContain('[outside the terminal] edit notes/demo-note.txt',);
        expect(castText,).toContain('changed from outside the terminal',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', out,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${out}`,);
      },
    },),
    it({
      name: 'grants a scenario only the named container rights, package and kernel module it asks for',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'container-rights.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'container-rights.scenario.ts',),
            '--cli',
            join(fixturesDirectory, 'container-rights-probe.ts',),
            '--name',
            'rights-probe',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        expect(castText,).toContain('rights probe ok',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', out,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${out}`,);
      },
    },),
    it({
      name: 'sources a scenario home bashrc and prepares the invented runtime folder',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'bashrc.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'bashrc.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        expect(castText,).toContain('loaded from home bashrc',);
        expect(castText,).toContain('runtime folder ready',);
      },
    },),
    it({
      name: 'records a fish scenario with its prompt, home config, sample files and an outside change',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'fish.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'fish.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        const headerText = castText.split('\n',)[0] ?? '';
        const header = JSON.parse(headerText,) as {
          readonly command?: string;
          readonly env?: Readonly<Record<string, string>>;
        };
        expect(header.command,).toContain('recording-setup.bash /usr/bin/fish ',);
        expect(header.command,).toContain('recording-fish',);
        expect(header.env?.SHELL,).toBe('/usr/bin/fish',);
        expect(castText,).toContain('❯',);
        expect(castText,).toContain('loaded from fish config',);
        expect(castText,).toContain('inline fish sample file',);
        expect(castText,).toContain('[outside the terminal] edit inline.txt',);
        expect(castText,).toContain('changed in fish',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', out,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${out}`,);
      },
    },),
    it({
      name: 'records a zsh scenario with its prompt, home config, sample files and an outside change',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'zsh.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'zsh.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        const headerText = castText.split('\n',)[0] ?? '';
        const header = JSON.parse(headerText,) as {
          readonly command?: string;
          readonly env?: Readonly<Record<string, string>>;
        };
        expect(header.command,).toContain('ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh ',);
        expect(header.command,).toContain('--no-globalrcs',);
        expect(header.env?.SHELL,).toBe('/usr/bin/zsh',);
        expect(castText,).toContain('❯',);
        expect(castText,).toContain('loaded from zsh config',);
        expect(castText,).toContain('inline zsh sample file',);
        expect(castText,).toContain('[outside the terminal] edit inline.txt',);
        expect(castText,).toContain('changed in zsh',);
        expect(castText,).not.toContain('zsh-newuser-install',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', out,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${out}`,);
      },
    },),
    it({
      name: 'records a pwsh scenario with its prompt, home profile, sample files and an outside change',
      timeout: 180_000,
      fn: async () => {
        const out = join(readmeDirectory, 'pwsh.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'pwsh.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(0,);
        const castText = await readFile(out, 'utf8',);
        const headerText = castText.split('\n',)[0] ?? '';
        const header = JSON.parse(headerText,) as {
          readonly command?: string;
          readonly env?: Readonly<Record<string, string>>;
        };
        expect(header.command,).toContain('XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh ',);
        expect(header.command,).toContain('-NoLogo',);
        expect(header.command,).toContain('-Interactive',);
        expect(header.env?.SHELL,).toBe('/usr/local/bin/pwsh',);
        expect(castText,).toContain('❯',);
        expect(castText,).toContain('loaded from pwsh config',);
        expect(castText,).toContain('runtime folder ready',);
        expect(castText,).toContain('inline pwsh sample file',);
        expect(castText,).toContain('[outside the terminal] edit inline.txt',);
        expect(castText,).toContain('changed in pwsh',);
        const scan = await runCli({
          cacheRoot,
          args: ['scan', out,],
        },);
        expect(scan.code,).toBe(0,);
        expect(scan.stdout,).toContain(`clean: ${out}`,);
      },
    },),
    it({
      name: 'reports a planted change in a cast',
      timeout: 60_000,
      fn: async () => {
        const {sampleA} = recorded;
        const {sampleB} = recorded;
        if ((sampleA === undefined) || (sampleB === undefined))
          throw new Error('the sample recordings did not run',);
        await writeFile(
          join(readmeDirectory, 'planted.cast',),
          (await readFile(sampleB, 'utf8',)).replace(
            'Compare prints a match',
            'Compare prints a MATCH',
          ),
          'utf8',
        );
        const compare = await runCli({
          cacheRoot,
          args: [
            'compare',
            sampleA,
            join(readmeDirectory, 'planted.cast',),
          ],
        },);
        expect(compare.code,).toBe(1,);
        expect(compare.stderr,).toContain('changed:',);
        expect(compare.stderr,).toContain('session line',);
        expect(compare.stderr,).toContain('Compare prints a MATCH',);
      },
    },),
    it({
      name: 'fails with an error naming step 1 when a prompt never appears',
      timeout: 120_000,
      fn: async () => {
        const out = join(readmeDirectory, 'missing-prompt.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'missing-prompt.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(1,);
        expect(result.stderr,).toContain('step 1 (waitFor "THIS-OUTPUT-NEVER-APPEARS"',);
        expect(result.stderr,).toContain('timed out after 1000 ms',);
        expect(await fileExists(out,),).toBe(false,);
      },
    },),
    it({
      name: 'fails naming step 3 when the program exits before expected output',
      timeout: 120_000,
      fn: async () => {
        const out = join(readmeDirectory, 'early-exit.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'early-exit.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(1,);
        expect(result.stderr,).toContain('step 3 (waitFor "AFTER-EXIT-NEVER-APPEARS"',);
        expect(result.stderr,).toContain('exited with code 0',);
        expect(result.stderr,).toContain('before the expected output appeared',);
        expect(await fileExists(out,),).toBe(false,);
      },
    },),
    it({
      name: 'removes the recording container and staging folder when replay is interrupted',
      timeout: 180_000,
      fn: async () => {
        /**
         Fixture repository holding one slow replay recording.
         */
        const fixtureRoot = join(scratch.path, 'interrupt-fixture',);
        /**
         Readme folder of the fixture package.
         */
        const fixtureReadme = join(
          fixtureRoot,
          'package',
          'demo',
          'cli',
          'asset',
          'readme',
        );
        await mkdir(
          join(fixtureRoot, 'package', 'demo', 'cli', 'dist',),
          { recursive: true, },
        );
        await mkdir(
          fixtureReadme,
          { recursive: true, },
        );
        await writeFile(
          join(fixtureRoot, 'package', 'demo', 'cli', 'package.json',),
          JSON.stringify({
            name: '@monochromatic-dev/interrupt-fixture',
            version: '0.0.0',
            type: 'module',
          }, null, 2,),
          'utf8',
        );
        await writeFile(
          join(fixtureRoot, 'package', 'demo', 'cli', 'dist', 'cli.mjs',),
          "console.log('demo');\n",
          'utf8',
        );
        await writeFile(
          join(fixtureReadme, 'recordings.json',),
          `${JSON.stringify({
            command: 'demo',
            entry: 'dist/cli.mjs',
            build: [{ program: 'node', arguments: ['-e', 'process.exit(0)',], },],
          }, null, 2,)}\n`,
          'utf8',
        );
        await writeFile(
          join(fixtureReadme, 'slow.scenario.ts',),
          "export default {\n  name: 'slow',\n  title: 'Slow',\n  shell: 'bash',\n  steps: [\n    { kind: 'waitForPrompt' },\n    { kind: 'type', text: 'sleep 30', characterIntervalMs: 0, enterPauseMs: 0 },\n    { kind: 'waitFor', text: 'NEVER-PRINTED-TEXT' },\n    { kind: 'waitForExit' },\n  ],\n};\n",
          'utf8',
        );
        await writeFile(
          join(fixtureReadme, 'slow.cast',),
          '{"version":3,"term":{"cols":100,"rows":30,"type":"xterm-256color"},"timestamp":100,"title":"Slow","env":{"USER":"recorder","SHELL":"/bin/bash","TERM":"xterm-256color","RECORDING_IMAGE":"fake-image"}}\n',
          'utf8',
        );
        /**
         Unique cache root holding this test's staging folders.
         */
        const interruptCache = join(scratch.path, 'interrupt-cache',);
        /**
         Recorder staging folder base inside this test's cache.
         */
        const stagingBase = join(
          interruptCache,
          'monochromatic-dev',
          'terminal-recording',
        );
        /**
         Replay CLI child started from the fixture repository.
         */
        const child = spawn(
          process.execPath,
          [
            cliPath,
            'replay',
            'package/demo/cli',
            '--concurrency',
            '1',
          ],
          {
            cwd: fixtureRoot,
            env: {
              ...process.env,
              XDG_CACHE_HOME: interruptCache,
            },
            stdio: ['ignore', 'pipe', 'pipe',],
          },
        );
        const stdout: string[] = [];
        const stderr: string[] = [];
        child.stdout?.setEncoding('utf8',);
        child.stderr?.setEncoding('utf8',);
        child.stdout?.on(
          'data',
          function onStdout(chunk: string,): void {
            stdout.push(chunk,);
          },
        );
        child.stderr?.on(
          'data',
          function onStderr(chunk: string,): void {
            stderr.push(chunk,);
          },
        );
        const exited = waitForChildExit(child, 60_000,);
        /**
         Container name derived from this replay's staging folder, once known.
         */
        const known = { containerName: '', };
        await using cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (child.exitCode === null)
              child.kill('SIGKILL',);
            if (known.containerName !== '') {
              await runPodmanCommand([
                'rm',
                '--force',
                '--ignore',
                '--time',
                '0',
                known.containerName,
              ],);
            }
          },
        };
        const deadline = Date.now() + 90_000;
        /**
         Staging folder created by the running replay.
         */
        const found = { stagingDirectory: '', };
        while ((Date.now() < deadline) && (found.stagingDirectory === '')) {
          if (child.exitCode !== null) {
            throw new Error(
              `the replay CLI exited before staging its inputs: ${stderr.join('',)}${stdout.join('',)}`,
            );
          }
          try {
            // oxlint-disable-next-line eslint/no-await-in-loop -- the staging folder is polled until it appears.
            const entries = await readdir(stagingBase,);
            const folder = entries.find(function isStaging(name,): boolean {
              return name.startsWith('staging-',);
            },);
            if (folder !== undefined)
              found.stagingDirectory = join(stagingBase, folder,);
          }
          catch (error) {
            if (!((Error.isError(error,)) && ('code' in error) && (error.code === 'ENOENT')))
              throw error;
          }
          if (found.stagingDirectory === '') {
            // oxlint-disable-next-line eslint/no-await-in-loop -- the staging folder is polled until it appears.
            await delay(100,);
          }
        }
        if (found.stagingDirectory === '')
          throw new Error('the replay never created its staging folder',);
        known.containerName = recordingContainerName(found.stagingDirectory,);
        const running = { listed: false, };
        while ((Date.now() < deadline) && (!running.listed)) {
          if (child.exitCode !== null) {
            throw new Error(
              `the replay CLI exited before its container appeared: ${stderr.join('',)}${stdout.join('',)}`,
            );
          }
          // oxlint-disable-next-line eslint/no-await-in-loop -- the container is polled until it appears.
          const listing = await runPodmanCommand(['ps', '--format', '{{.Names}}',],);
          running.listed = listing.stdout
            .split('\n',)
            .includes(known.containerName,);
          if (!running.listed) {
            // oxlint-disable-next-line eslint/no-await-in-loop -- the container is polled until it appears.
            await delay(100,);
          }
        }
        if (!running.listed)
          throw new Error(`the replay container ${known.containerName} never started`,);
        child.kill('SIGINT',);
        /**
         Exit of the interrupted replay CLI.
         */
        const exitStatus = await exited;
        expect(exitStatus.timedOut,).toBe(false,);
        expect(exitStatus.code,).not.toBe(0,);
        expect(exitStatus.endedOnSignal,).toBe(false,);
        const remainingStaging = await readdir(stagingBase,);
        expect(remainingStaging.filter(function isStaging(name,): boolean {
          return name.startsWith('staging-',);
        },),).toEqual([],);
        const allContainers = await runPodmanCommand([
          'ps',
          '--all',
          '--format',
          '{{.Names}}',
        ],);
        expect(allContainers.stdout.split('\n',),).not.toContain(known.containerName,);
      },
    },),
    it({
      name: 'refuses to write a cast whose session prints a planted home path',
      timeout: 120_000,
      fn: async () => {
        const out = join(readmeDirectory, 'leak.cast',);
        const result = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'leak.scenario.ts',),
            '--cli',
            cliPath,
            '--name',
            'terminal-recorder',
            '--out',
            out,
          ],
        },);
        expect(result.code,).toBe(1,);
        expect(result.stderr,).toContain('private data found in leak.cast:',);
        expect(result.stderr,).toContain('home-path',);
        expect(result.stderr,).not.toContain('/home/example-person',);
        expect(await fileExists(out,),).toBe(false,);
      },
    },),
  ],
},);

await scratch[Symbol.asyncDispose]();
