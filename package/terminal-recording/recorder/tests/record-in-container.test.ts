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
  mkdtempDisposable,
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
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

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
          'image: localhost/monochromatic/terminal-recording:latest@sha256:',
        );
        const second = await runCli({
          cacheRoot,
          args: [
            'record',
            join(fixturesDirectory, 'sample.scenario.ts',),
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
            rows: 30,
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
          'localhost/monochromatic/terminal-recording:latest@sha256:',
        );
        expect(castText,).toContain('recorder@recording:~$ ',);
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
