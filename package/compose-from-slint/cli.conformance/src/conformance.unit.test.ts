/**
 The bench's own check, through the command a person runs: it draws the right examples and a made-wrong one
 together, expects the right ones to pass, expects one failure line that names the file, the element and both
 places and sizes, and expects both pictures and their difference beside that failure.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
  stat,
} from 'node:fs/promises';
import { spawn, } from 'node:child_process';
import { dirname, join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The package folder, which holds `examples/`, `test-fixtures/` and `src/cli.ts`.
 */
const PACKAGE_ROOT = dirname(
  import.meta.dirname,
);

/**
 What the command printed and how it ended.
 */
type CommandResult = {
  /* oxlint-disable no-restricted-syntax/no-nullish-union -- Node's ChildProcess close event reports a null code when the process ended on a signal. */
  /** Exit status, or null when the child ended on a signal. */
  readonly code: number | null;
  /* oxlint-enable no-restricted-syntax/no-nullish-union */
  /** Everything the command wrote to standard output. */
  readonly stdout: string;
  /** Everything the command wrote to standard error. */
  readonly stderr: string;
};

/**
 Runs the bench command and collects its two output streams.

 @param args - arguments after the script name

 @returns the exit status and what it printed

 @example
 ```ts
 await runBench(['--examples', 'examples', '--output', scratch]);
 ```
 */
async function runBench(args: readonly string[],): Promise<CommandResult> {
  return await new Promise(function run(resolve, reject,) {
    /** Child bench command. */
    const child = spawn(
      process.execPath,
      [join(PACKAGE_ROOT, 'src', 'cli.ts',), ...args,],
      {
        cwd: PACKAGE_ROOT,
        env: process.env,
        stdio: ['ignore', 'pipe', 'pipe',],
      },
    );
    /** Collected output streams. */
    const streams = { stdout: '', stderr: '', };
    /** Collects one chunk the bench wrote to standard output. */
    function collectStdout(chunk: Buffer,): void {
      streams.stdout += chunk.toString();
    }
    /** Collects one chunk the bench wrote to standard error. */
    function collectStderr(chunk: Buffer,): void {
      streams.stderr += chunk.toString();
    }
    child.stdout.on('data', collectStdout,);
    child.stderr.on('data', collectStderr,);
    child.on('error', reject,);
    /* oxlint-disable no-restricted-syntax/no-nullish-union -- Node's ChildProcess close event reports a null code when the process ended on a signal. */
    child.on('close', function onClose(code: number | null,) {
      resolve({ code, stdout: streams.stdout, stderr: streams.stderr, },);
    },);
    /* oxlint-enable no-restricted-syntax/no-nullish-union */
  },);
}

await describe({
  name: 'slint and compose conformance bench',
  children: [
    it({
      name: 'draws every example, passes the right ones, and names the element, both places and both sizes of one made wrong',
      timeout: 1_200_000,
      fn: async function runCheck() {
        /**
         The scratch folder holding the composed corpus and the bench's own output.
         */
        const work = await mkdtemp(join(scratchRoot(), 'compose-conformance-',),);
        try {
          /**
           Output folder of this run's pictures and report.
           */
          const output = join(work, 'out',);
          /** What the bench command printed and how it ended. */
          const result = await runBench(['--examples', join(PACKAGE_ROOT, 'examples',), '--fixtures', join(PACKAGE_ROOT, 'test-fixtures',), '--output', output,],);
          expect(result.stderr,).toBe('',);
          // The made-wrong example must make the command end red, while the right ones still pass.
          expect(result.code,).not.toBe(0,);
          /** Output lines, one printed record each. */
          const lines = result.stdout.split('\n',);
          expect(lines.includes('PASS right text-100-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS right text-130-dark-ltr',),).toBe(true,);
          expect(lines.includes('PASS right text-200-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS status text-130-dark-rtl',),).toBe(true,);
          expect(lines.includes('PASS open_pill text-100-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS open_pill text-130-dark-rtl',),).toBe(true,);
          expect(lines.includes('PASS open_pill_icon text-200-light-rtl',),).toBe(true,);
          /**
           The failure line the listener reads: file, element, both places, both sizes, and the variant.
           */
          const failureLine = lines.find(function isPanelFailure(line,) {
            return line.startsWith('FAIL ',) && line.includes('element=panel',);
          },);
          if (failureLine === undefined) throw new Error('no failure line named element=panel',);
          expect(failureLine,).toContain('wrong.slint',);
          expect(failureLine,).toContain('element=panel ',);
          expect(failureLine,).toContain('Slint place=(16, 64) size=(160, 56)',);
          expect(failureLine,).toContain('Compose place=(16, 74) size=(160, 56)',);
          // Both pictures and their difference stay beside the failure.
          /** Folder holding both pictures and their difference for the made-wrong variant. */
          const failureDir = join(output, 'failures', 'wrong', 'text-100-light-ltr',);
          /* oxlint-disable eslint/no-await-in-loop -- the three failure pictures are read one after another so a missing one is named first. */
          for (const name of ['slint.png', 'compose.png', 'diff.png',]) {
            /** Bytes of one failure picture. */
            const bytes = await readFile(join(failureDir, name,),);
            expect(bytes.subarray(0, 8,).toString('latin1',),).toBe('\u0089PNG\r\n\u001A\n',);
            expect((await stat(join(failureDir, name,),)).size,).toBeGreaterThan(0,);
          }
          /* oxlint-enable eslint/no-await-in-loop */
          // Timings are printed for each example and for the one Gradle build.
          expect(lines.some(function isRightTime(line,) {
            return line.startsWith('TIME right slint=',)
              && line.includes('ms compose=',)
              && line.includes('ms compare=',)
              && line.endsWith('ms',);
          },),).toBe(true,);
          expect(lines.some(function isStatusTime(line,) {
            return line.startsWith('TIME status slint=',)
              && line.includes('ms compose=',)
              && line.includes('ms compare=',)
              && line.endsWith('ms',);
          },),).toBe(true,);
          expect(lines.some(function isGradleTime(line,) {
            return line.startsWith('TIME gradle ',)
              && line.includes('ms for ',)
              && line.endsWith(' examples',);
          },),).toBe(true,);
          // The report carries the screen-reader facts of the right example and the right-to-left fill place.
          /**
           Machine-readable record the bench writes beside its pictures.
           */
          const report = JSON.parse(await readFile(join(output, 'report.json',), 'utf8',),) as {
            readonly variants: readonly {
              readonly example: string;
              readonly variant: string;
              readonly passed: boolean;
              readonly slint: { readonly elements: readonly { readonly name: string; readonly role?: string; readonly label?: string; }[]; };
              readonly compose: { readonly elements: readonly { readonly name: string; readonly role?: string; readonly label?: string; readonly x: number; }[]; };
            }[];
          };
          /** Report record of the right example at 130 percent in dark. */
          const rightVariant = report.variants.find(function isRightAt130(v,) {
            return (v.example === 'right') && (v.variant === 'text-130-dark-ltr');
          },);
          expect(rightVariant?.passed,).toBe(true,);
          /** Compose's greeting element in the right example. */
          const rightGreeting = rightVariant?.compose.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          expect(rightGreeting?.role?.toLowerCase(),).toBe('text',);
          expect(rightGreeting?.label,).toBe('Hello world',);
          /** Slint's play element in the right example. */
          const rightPlay = rightVariant?.slint.elements.find(function isPlay(e,) {
            return e.name === 'play';
          },);
          expect(rightPlay?.role?.toLowerCase(),).toBe('button',);
          expect(rightPlay?.label,).toBe('Play',);
          /** Report record of the status example right to left at 100 percent in light. */
          const rtlStatus = report.variants.find(function isStatusRtl(v,) {
            return (v.example === 'status') && (v.variant === 'text-100-light-rtl');
          },);
          /** Compose's progress fill element in the right-to-left status example. */
          const fill = rtlStatus?.compose.elements.find(function isFill(e,) {
            return e.name === 'fill';
          },);
          expect(fill?.x,).toBe(240,);
          // Every generated OpenPill variant passes at 100, 130 and 200 percent text in light and dark.
          const openPillVariants = report.variants.filter(function isOpenPillVariant(v,) {
            return (v.example === 'open_pill') || (v.example === 'open_pill_icon');
          },);
          expect(openPillVariants.length,).toBe(24,);
          expect(openPillVariants.every(function passed(v,) {
            return v.passed;
          },),).toBe(true,);
          // The generated OpenPill draws the same named elements in the same screen-reader order.
          const openPill = report.variants.find(function isGeneratedOpenPill(v,) {
            return (v.example === 'open_pill') && (v.variant === 'text-100-light-ltr');
          },);
          expect(openPill?.passed,).toBe(true,);
          expect(openPill?.slint.elements.map(function nameOf(e,) {
            return e.name;
          },),).toEqual(openPill?.compose.elements.map(function nameOf(e,) {
            return e.name;
          },),);
          const openStop = openPill?.compose.elements.find(function isStop(e,) {
            return e.name === 'open-stop';
          },);
          expect(openStop?.role?.toLowerCase(),).toBe('button',);
          expect(openStop?.label,).toBe('Open folder',);
        } catch (error) {
          await rm(work, { recursive: true, force: true, },);
          throw error;
        }
        await rm(work, { recursive: true, force: true, },);
      },
    },),
  ],
},);
