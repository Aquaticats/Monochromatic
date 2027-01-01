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
const PACKAGE_ROOT = dirname(dirname(fileURLToPath(import.meta.url,),),);

/**
 What the command printed and how it ended.
 */
type CommandResult = {
  readonly code: number | null;
  readonly stdout: string;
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
  return await new Promise(function run(resolve, reject) {
    const child = spawn(
      process.execPath,
      [join(PACKAGE_ROOT, 'src', 'cli.ts',), ...args,],
      {
        cwd: PACKAGE_ROOT,
        env: process.env,
        stdio: ['ignore', 'pipe', 'pipe',],
      },
    );
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk: Buffer,) => {
      stdout += chunk.toString();
    },);
    child.stderr.on('data', (chunk: Buffer,) => {
      stderr += chunk.toString();
    },);
    child.on('error', reject,);
    child.on('close', (code,) => {
      resolve({ code, stdout, stderr, },);
    },);
  },);
}

await describe({
  name: 'slint and compose conformance bench',
  children: [
    it({
      name: 'draws every example, passes the right ones, and names the element, both places and both sizes of one made wrong',
      timeout: 1_200_000,
      fn: async () => {
        /**
         The scratch folder holding the composed corpus and the bench's own output.
         */
        const work = await mkdtemp(join(scratchRoot(), 'compose-conformance-',),);
        try {
          /**
           * Output folder of this run's pictures and report.
           */
          const output = join(work, 'out',);
          const result = await runBench(['--examples', join(PACKAGE_ROOT, 'examples',), '--fixtures', join(PACKAGE_ROOT, 'test-fixtures',), '--output', output,],);
          expect(result.stderr,).toBe('',);
          // The made-wrong example must make the command end red, while the right ones still pass.
          expect(result.code,).not.toBe(0,);
          expect(result.stdout,).toMatch(/^PASS right text-100-light-ltr$/m,);
          expect(result.stdout,).toMatch(/^PASS right text-130-dark-ltr$/m,);
          expect(result.stdout,).toMatch(/^PASS right text-200-light-ltr$/m,);
          expect(result.stdout,).toMatch(/^PASS status text-130-dark-rtl$/m,);
          /**
           * The failure line the listener reads: file, element, both places, both sizes, and the variant.
           */
          const failureLine = result.stdout.split('\n',).find(function isPanelFailure(line,) {
            return line.startsWith('FAIL ',) && line.includes('element=panel',);
          },);
          expect(failureLine,).toBeDefined();
          expect(failureLine,).toMatch(/wrong\.slint/,);
          expect(failureLine,).toMatch(/element=panel /,);
          expect(failureLine,).toMatch(/Slint place=\(16(?:\.0)?, 64(?:\.0)?\) size=\(160(?:\.0)?, 56(?:\.0)?\)/,);
          expect(failureLine,).toMatch(/Compose place=\(16(?:\.0)?, 74(?:\.0)?\) size=\(160(?:\.0)?, 56(?:\.0)?\)/,);
          // Both pictures and their difference stay beside the failure.
          const failureDir = join(output, 'failures', 'wrong', 'text-100-light-ltr',);
          for (const name of ['slint.png', 'compose.png', 'diff.png',]) {
            const bytes = await readFile(join(failureDir, name,),);
            expect(bytes.subarray(0, 8,).toString('latin1',),).toBe('\u0089PNG\r\n\u001a\n',);
            expect((await stat(join(failureDir, name,),)).size,).toBeGreaterThan(0,);
          }
          // Timings are printed for each example and for the one Gradle build.
          expect(result.stdout,).toMatch(/^TIME right slint=\d+ms compose=\d+ms compare=\d+ms$/m,);
          expect(result.stdout,).toMatch(/^TIME status slint=\d+ms compose=\d+ms compare=\d+ms$/m,);
          expect(result.stdout,).toMatch(/^TIME gradle \d+ms for \d+ examples$/m,);
          // The report carries the screen-reader facts of the right example and the right-to-left fill place.
          /**
           * Machine-readable record the bench writes beside its pictures.
           */
          const report = JSON.parse(await readFile(join(output, 'report.json',), 'utf8',),) as {
            readonly variants: readonly {
              readonly example: string;
              readonly variant: string;
              readonly passed: boolean;
              readonly slint: { readonly elements: readonly { readonly name: string; readonly role: string | null; readonly label: string | null; readonly x: number; readonly y: number; readonly width: number; readonly height: number; }[]; };
              readonly compose: { readonly elements: readonly { readonly name: string; readonly role: string | null; readonly label: string | null; readonly x: number; readonly y: number; readonly width: number; readonly height: number; }[]; };
            }[];
          };
          const rightVariant = report.variants.find(function isRightAt130(v,) {
            return v.example === 'right' && v.variant === 'text-130-dark-ltr';
          },);
          expect(rightVariant?.passed,).toBe(true,);
          const rightGreeting = rightVariant?.compose.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          expect(rightGreeting?.role?.toLowerCase(),).toBe('text',);
          expect(rightGreeting?.label,).toBe('Hello world',);
          const rightPlay = rightVariant?.slint.elements.find(function isPlay(e,) {
            return e.name === 'play';
          },);
          expect(rightPlay?.role?.toLowerCase(),).toBe('button',);
          expect(rightPlay?.label,).toBe('Play',);
          const rtlStatus = report.variants.find(function isStatusRtl(v,) {
            return v.example === 'status' && v.variant === 'text-100-light-rtl';
          },);
          const fill = rtlStatus?.compose.elements.find(function isFill(e,) {
            return e.name === 'fill';
          },);
          expect(fill?.x,).toBe(240,);
          // The generated OpenPill draws the same named elements in the same screen-reader order.
          const openPill = report.variants.find(function isOpenPill(v,) {
            return v.example === 'open_pill' && v.variant === 'text-100-light-ltr';
          },);
          expect(openPill?.slint.elements.map(function nameOf(e,) { return e.name; },),).toEqual(
            openPill?.compose.elements.map(function nameOf(e,) { return e.name; },),
          );
          const openStop = openPill?.compose.elements.find(function isStop(e,) {
            return e.name === 'open-stop';
          },);
          expect(openStop?.role?.toLowerCase(),).toBe('button',);
          expect(openStop?.label,).toBe('Open folder',);
          const openGlyph = openPill?.compose.elements.find(function isGlyph(e,) {
            return e.name === 'open-glyph';
          },);
          expect(openGlyph?.x,).toBe(16,);
          expect(openGlyph?.y,).toBe(15,);
          expect(openGlyph?.width,).toBe(18,);
          expect(openGlyph?.height,).toBe(18,);
          const iconOnly = report.variants.find(function isIconOnly(v,) {
            return v.example === 'open_pill_icon' && v.variant === 'text-100-light-rtl';
          },);
          const iconGlyph = iconOnly?.compose.elements.find(function isGlyph(e,) {
            return e.name === 'open-glyph';
          },);
          expect(iconGlyph?.x,).toBe(15,);
          expect(iconGlyph?.width,).toBe(18,);
        } finally {
          await rm(work, { recursive: true, force: true, },);
        }
      },
    },),
  ],
},);
