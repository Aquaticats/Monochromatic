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

import {
  decodePng,
  type Picture,
} from './png.ts';

/**
 The package folder, which holds `examples/`, `test-fixtures/` and `src/cli.ts`.
 */
const PACKAGE_ROOT = dirname(
  import.meta.dirname,
);

/**
 Reads one picture's red, green and blue values at a pixel.

 @param picture - decoded picture

 @param x - pixel column

 @param y - pixel row

 @returns the pixel's red, green and blue values

 @example
 ```ts
 pixelColour({ picture, x: 0, y: 0 });
 ```
 */
function pixelColour({
  picture,
  x,
  y,
}: {
  readonly picture: Picture;
  readonly x: number;
  readonly y: number;
},): readonly [number, number, number] {
  /**
   Offset of the pixel in the RGBA buffer.
   */
  const offset = ((y * picture.width) + x) * 4;
  return [picture.rgba[offset] ?? 0, picture.rgba[offset + 1] ?? 0, picture.rgba[offset + 2] ?? 0,];
}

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
          expect(lines.includes('PASS animated text-100-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS variants text-100-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS variants text-200-light-ltr',),).toBe(true,);
          expect(lines.includes('PASS variants text-100-dark-ltr',),).toBe(true,);
          expect(lines.includes('PASS variants text-200-dark-ltr',),).toBe(true,);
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
              readonly slint: { readonly elements: readonly { readonly name: string; readonly role?: string; readonly label?: string; readonly x?: number; readonly y?: number; readonly width?: number; readonly height?: number; }[]; };
              readonly compose: { readonly elements: readonly { readonly name: string; readonly role?: string; readonly label?: string; readonly x: number; readonly y?: number; readonly width?: number; readonly height?: number; }[]; };
            }[];
          };
          /** The animated example at 100 percent light. */
          const animatedVariant = report.variants.find(function isAnimated(v,) {
            return (v.example === 'animated') && (v.variant === 'text-100-light-ltr');
          },);
          /** Compose's swatch box in the animated example. */
          const swatchCompose = animatedVariant?.compose.elements.find(function isSwatch(e,) {
            return e.name === 'swatch';
          },);
          /** Slint's swatch box in the animated example. */
          const swatchSlint = animatedVariant?.slint.elements.find(function isSwatch(e,) {
            return e.name === 'swatch';
          },);
          /** Compose's drawing of the 120 ms fade at 100 percent light. */
          const animatedCompose = await decodePng(
            await readFile(join(output, 'compose', 'animated', 'text-100-light-ltr', 'compose.png',),),
          );
          /** Slint's drawing of the same fade. */
          const animatedSlint = await decodePng(
            await readFile(join(output, 'slint', 'animated', 'text-100-light-ltr.png',),),
          );
          // The red swatch is fully shown on both sides, so neither picture came from the first frame of the fade.
          expect(pixelColour({
            picture: animatedCompose,
            x: Math.round((swatchCompose?.x ?? 0) + ((swatchCompose?.width ?? 0) / 2)),
            y: Math.round((swatchCompose?.y ?? 0) + ((swatchCompose?.height ?? 0) / 2)),
          },)[1],).toBeLessThan(90,);
          expect(pixelColour({
            picture: animatedSlint,
            x: Math.round((swatchSlint?.x ?? 0) + ((swatchSlint?.width ?? 0) / 2)),
            y: Math.round((swatchSlint?.y ?? 0) + ((swatchSlint?.height ?? 0) / 2)),
          },)[1],).toBeLessThan(90,);
          /** Compose's variants drawing at 100 percent light. */
          const variantsLightCompose = await decodePng(
            await readFile(join(output, 'compose', 'variants', 'text-100-light-ltr', 'compose.png',),),
          );
          /** Compose's variants drawing at 100 percent dark. */
          const variantsDarkCompose = await decodePng(
            await readFile(join(output, 'compose', 'variants', 'text-100-dark-ltr', 'compose.png',),),
          );
          /** Slint's variants drawing at 100 percent light. */
          const variantsLightSlint = await decodePng(
            await readFile(join(output, 'slint', 'variants', 'text-100-light-ltr.png',),),
          );
          /** Slint's variants drawing at 100 percent dark. */
          const variantsDarkSlint = await decodePng(
            await readFile(join(output, 'slint', 'variants', 'text-100-dark-ltr.png',),),
          );
          // The dark variant paints a different background corner than the light one on both sides.
          expect(pixelColour({ picture: variantsLightCompose, x: 0, y: 0, }),).not.toEqual(pixelColour({ picture: variantsDarkCompose, x: 0, y: 0, },),);
          expect(pixelColour({ picture: variantsLightSlint, x: 0, y: 0, }),).not.toEqual(pixelColour({ picture: variantsDarkSlint, x: 0, y: 0, },),);
          /** The variants example at 100 and 200 percent light. */
          const variantsBase = report.variants.find(function isVariantsBase(v,) {
            return (v.example === 'variants') && (v.variant === 'text-100-light-ltr');
          },);
          /** The variants example at 200 percent light. */
          const variantsScaled = report.variants.find(function isVariantsScaled(v,) {
            return (v.example === 'variants') && (v.variant === 'text-200-light-ltr');
          },);
          /** Compose's greeting box in the variants example. */
          const greetingBaseCompose = variantsBase?.compose.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          /** Compose's greeting box at 200 percent text. */
          const greetingScaledCompose = variantsScaled?.compose.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          /** Slint's greeting box in the variants example. */
          const greetingBaseSlint = variantsBase?.slint.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          /** Slint's greeting box at 200 percent text. */
          const greetingScaledSlint = variantsScaled?.slint.elements.find(function isGreeting(e,) {
            return e.name === 'greeting';
          },);
          // The greeting's measured size grows with the text scale on both sides.
          expect([greetingScaledCompose?.width, greetingScaledCompose?.height,],).not.toEqual([greetingBaseCompose?.width, greetingBaseCompose?.height,],);
          expect([greetingScaledSlint?.width, greetingScaledSlint?.height,],).not.toEqual([greetingBaseSlint?.width, greetingBaseSlint?.height,],);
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
    it({
      name: 'reports a missing picture as not drawn, with its reason, no differing lines and a failing status',
      timeout: 1_200_000,
      fn: async function runMissingPictureCheck() {
        /**
         Scratch folder holding the missing-picture bench output.
         */
        const work = await mkdtemp(join(scratchRoot(), 'compose-conformance-missing-',),);
        try {
          /**
           Output folder of this run's pictures and report.
           */
          const output = join(work, 'out',);
          /** What the bench command printed and how it ended. */
          const result = await runBench([
            '--examples', join(PACKAGE_ROOT, 'examples', 'right',),
            '--fixtures', join(PACKAGE_ROOT, 'test-fixtures', 'wrong',),
            '--fixtures', join(PACKAGE_ROOT, 'test-fixtures', 'missing',),
            '--output', output,
          ],);
          expect(result.stderr,).toBe('',);
          // A missing picture fails the command even though it adds no differing lines.
          expect(result.code,).not.toBe(0,);
          /** Output lines, one printed record each. */
          const lines = result.stdout.split('\n',);
          // A drawn screen beside the missing ones still passes.
          expect(lines.includes('PASS right text-100-light-ltr',),).toBe(true,);
          /** The line naming the Compose picture that was not drawn. */
          const composeMissing = lines.find(function isComposeMissing(line,) {
            return line.startsWith('NOT DRAWN ',) && line.includes('/compose_throws/',);
          },);
          if (composeMissing === undefined) throw new Error('no not-drawn line for compose_throws',);
          expect(composeMissing,).toContain('Compose picture not drawn',);
          expect(composeMissing,).toContain('this fixture refuses to draw on the Compose side',);
          /** The line naming the Slint picture that was not drawn. */
          const slintMissing = lines.find(function isSlintMissing(line,) {
            return line.startsWith('NOT DRAWN ',) && line.includes('/slint_throws/',);
          },);
          if (slintMissing === undefined) throw new Error('no not-drawn line for slint_throws',);
          expect(slintMissing,).toContain('Slint picture not drawn',);
          expect(slintMissing,).toContain('slint_throws.slint',);
          /** Machine-readable record the bench writes beside its pictures. */
          const report = JSON.parse(await readFile(join(output, 'report.json',), 'utf8',),) as {
            readonly variants: readonly {
              readonly example: string;
              readonly variant: string;
              readonly passed: boolean;
              readonly failures: readonly string[];
              readonly notDrawn?: string;
            }[];
          };
          /** The Compose-missing record of the slint-throws fixture's partner. */
          const composeRecord = report.variants.find(function isComposeThrows(record,) {
            return record.example === 'compose_throws';
          },);
          expect(composeRecord?.passed,).toBe(false,);
          expect(composeRecord?.failures,).toEqual([],);
          expect(composeRecord?.notDrawn,).toContain('not drawn',);
          expect(composeRecord?.notDrawn,).toContain('this fixture refuses to draw on the Compose side',);
          /** The Slint-missing record of the other fixture. */
          const slintRecord = report.variants.find(function isSlintThrows(record,) {
            return record.example === 'slint_throws';
          },);
          expect(slintRecord?.passed,).toBe(false,);
          expect(slintRecord?.failures,).toEqual([],);
          expect(slintRecord?.notDrawn,).toContain('not drawn',);
          expect(slintRecord?.notDrawn,).toContain('slint_throws.slint',);
          // The differing-line sum holds only the drawn wrong screen's lines and leaves both missing screens out.
          /** Total differing lines over every variant in the report. */
          const allLines = report.variants.reduce(function addFailures(total, record,) {
            return total + record.failures.length;
          }, 0,);
          /** Total differing lines of the drawn made-wrong screen. */
          const wrongLines = report.variants
            .filter(function isWrong(record,) {
              return record.example === 'wrong';
            },)
            .reduce(function addWrongFailures(total, record,) {
              return total + record.failures.length;
            }, 0,);
          expect(wrongLines,).toBeGreaterThan(0,);
          expect(allLines,).toBe(wrongLines,);
        } catch (error) {
          await rm(work, { recursive: true, force: true, },);
          throw error;
        }
        await rm(work, { recursive: true, force: true, },);
      },
    },),
    it({
      name: 'draws the example after one that never rests, so a never-idle screen blocks no later case',
      timeout: 1_200_000,
      fn: async function runBlockingCheck() {
        /**
         Scratch folder holding the never-resting example's bench output.
         */
        const work = await mkdtemp(join(scratchRoot(), 'compose-conformance-blocking-',),);
        try {
          /**
           Output folder of this run's pictures and report.
           */
          const output = join(work, 'out',);
          /** What the bench command printed and how it ended. */
          const result = await runBench([
            '--examples',
            join(PACKAGE_ROOT, 'examples-blocking',),
            '--output',
            output,
          ],);
          expect(result.stdout,).toContain('PASS never_rests text-100-light-ltr',);
          expect(result.stdout,).toContain('PASS after text-100-light-ltr',);
          expect(result.code,).toBe(0,);
        } catch (error) {
          await rm(work, { recursive: true, force: true, },);
          throw error;
        }
        await rm(work, { recursive: true, force: true, },);
      },
    },),
  ],
  concurrency: 1,
},);
