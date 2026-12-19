/**
 The module the build step writes, and the step that writes it: the bundle must carry what the step
 wrote, and the step must refuse with one line rather than leave a typed number behind.
 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';

//region What is under control

/**
 This package's folder, where the step writes its file and the controls write theirs.
 */
const PACKAGE_ROOT = fileURLToPath(new URL(
  '..',
  import.meta.url,
),);

/**
 Built entry whose exports carry the pair the build wrote, which is what Pi and a run meet.
 */
const BUILT_ENTRY = join(
  PACKAGE_ROOT,
  'dist',
  'final',
  'node',
  'index.mjs',
);

/**
 The step that writes the pair, run the way its task runs it.
 */
const GENERATOR = join(
  PACKAGE_ROOT,
  'src',
  'generate-pi-fallback-limits.ts',
);

/**
 The module the step writes beside this suite's sources, whose own text is the record of one answer.
 */
const GENERATED_MODULE = join(
  PACKAGE_ROOT,
  'src',
  'pi-fallback-limits.generated.ts',
);

/**
 Marker the generated module states each number after.
 */
const CONTEXT_WINDOW_MARKER = 'export const PI_FALLBACK_CONTEXT_WINDOW = ';

/**
 Marker the output cap is stated after.
 */
const MAX_TOKENS_MARKER = 'export const PI_FALLBACK_MAX_TOKENS = ';

/**
 One finished run of the step.
 */
type StepRun = Readonly<{
  exitCode: number;
  stdout: string;
  stderr: string
}>;

//endregion What is under control

//region Running the step

/**
 Run the step with the arguments a task or a control gives it.
 
 @param args - arguments after the script name
 
 @returns its exit status and both streams
 */
async function runStep(args: readonly string[],): Promise<StepRun> {
  /**
   Child running the step through the same Node that runs this suite.
   */
  const child = spawn(
    process.execPath,
    [
      GENERATOR,
      ...args,
    ],
    {
      cwd: PACKAGE_ROOT,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Exit status, standard output and standard error, drained together.
   */
  const [
    ,
    stdout,
    stderr,
  ] = await Promise.all([
    once(
      child,
      'close',
    ),
    text(child.stdout,),
    text(child.stderr,),
  ],);
  return {
    exitCode: child.exitCode ?? 1,
    stdout,
    stderr,
  };
}

/**
 The number one generated module states after a marker, read by scanning rather than by a pattern.
 
 @param options - the module's own text and the marker that number follows
 
 @returns the number that text states
 
 @throws Error when the marker is absent or states no digits
 */
function statedNumber({
  source,
  marker,
}: {
  readonly source: string;
  readonly marker: string;
},): number {
  if (!source.includes(marker,))
    throw new Error(`The generated module states no line opening ${marker}`,);
  /**
   Offset the marker's statement starts at.
   */
  const start = source.indexOf(marker,);
  /**
   The digits and separators that follow, up to the statement's own semicolon.
   */
  const digits: string[] = [];
  for (let at = start + marker.length; at < source.length; at += 1) {
    /**
     One character of the number.
     */
    const character = source.charAt(at,);
    if (character === ';')
      break;
    digits.push(character,);
  }
  /**
   The number as a value, with the separators this package's sources spell removed.
   */
  const joined = digits.join('',);
  const value = Number(joined.replaceAll('_', '',),);
  if (!Number.isInteger(value,))
    throw new Error(`The generated module states ${digits.join('',)} after ${marker}, which is no whole number`,);
  return value;
}

/**
 Write a stand-in package the step can be pointed at, in this package's ignored cache folder.
 
 The stand-ins stand for a release whose public interface moved or whose reader answers nothing: none
 is a copy of a real release, and no claim about a real one rests on it.

 @param name - file name the stand-in is written under
 
 @param source - complete module source of the stand-in
 
 @returns path of the stand-in module
 */
async function standInPackage({
  name,
  source,
}: {
  readonly name: string;
  readonly source: string;
},): Promise<string> {
  /**
   Folder the stand-in is written in, which the type check already writes beside.
   */
  const folder = join(
    PACKAGE_ROOT,
    '.cache',
  );
  await mkdir(folder, { recursive: true, },);
  /**
   The stand-in module itself.
   */
  const path = join(
    folder,
    name,
  );
  await writeFile(path, source,);
  return path;
}

/**
 Whether a path exists, for a case that checks what a refused run left behind.
 
 @param path - file or folder to look for
 
 @returns whether it is there
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

//endregion Running the step

//region The artifact

await describe({
  name: 'the generated pair',
  children: [
    it({
      name: 'is imported by the built entry, so the bundle carries what the step wrote',
      fn: async () => {
        /**
         The generated module's own text, which states the pair the step last wrote.
         */
        const source = await readFile(
          GENERATED_MODULE,
          'utf8',
        );
        /**
         The window that text states.
         */
        const writtenWindow = statedNumber({
          source,
          marker: CONTEXT_WINDOW_MARKER,
        },);
        /**
         The output cap that text states.
         */
        const writtenCap = statedNumber({
          source,
          marker: MAX_TOKENS_MARKER,
        },);
        expect(writtenWindow,).toBeGreaterThan(0,);
        expect(writtenCap,).toBeGreaterThan(0,);
        /**
         Extensions the built bundle exports.
         */
        const built: unknown = await import(BUILT_ENTRY,);
        // A typed copy of Pi's fallback would leave the bundle agreeing with itself; this holds the
        // bundle to the file the step wrote, so a dist built before the step last ran fails here.
        expect(built,).toHaveProperty('PI_FALLBACK_CONTEXT_WINDOW', writtenWindow,);
        expect(built,).toHaveProperty('PI_FALLBACK_MAX_TOKENS', writtenCap,);
      },
    },),
    it({
      name: 'is what the virtual models advertise before a session binds',
      fn: async () => {
        /**
         Extensions the built bundle exports.
         */
        const built: unknown = await import(BUILT_ENTRY,);
        /**
         Window the build wrote, which the catalog must carry before a member is read.
         */
        const window = (built as { PI_FALLBACK_CONTEXT_WINDOW: number }).PI_FALLBACK_CONTEXT_WINDOW;
        /**
         Output cap the build wrote beside it.
         */
        const cap = (built as { PI_FALLBACK_MAX_TOKENS: number }).PI_FALLBACK_MAX_TOKENS;
        expect(window,).toBeGreaterThan(0,);
        expect(cap,).toBeGreaterThan(0,);
        /**
         Definitions the built extension registers with no member limits reader.
         */
        const definitions = (built as {
          virtualModelDefinitions: () => readonly {
            id: string;
            contextWindow: number;
            maxTokens: number
          }[]
        }).virtualModelDefinitions();
        expect(definitions.length,).toBeGreaterThan(0,);
        for (const definition of definitions) {
          expect(definition.contextWindow,).toBe(window,);
          expect(definition.maxTokens,).toBe(cap,);
        }
      },
    },),
  ],
},);

//endregion The artifact

//region The controls on the step

await describe({
  name: 'the build step',
  children: [
    it({
      name: 'writes the pair it read, the same bytes for the same release',
      fn: async () => {
        /**
         Folder a control's own file goes in, so this package's module is only ever written by the
         task.
         */
        const folder = await mkdtemp(join(
          PACKAGE_ROOT,
          '.cache',
          'generated-pair-control-',
        ),);
        /**
         File the control asks the step to write.
         */
        const output = join(
          folder,
          'written-by-the-step.generated.ts',
        );
        const run = await runStep(['--output', output,],);
        expect(run.stderr,).toBe('',);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toContain('wrote',);
        /**
         What the step wrote, which is its answer and not a stand-in.
         */
        const written = await readFile(
          output,
          'utf8',
        );
        expect(written,).toContain(CONTEXT_WINDOW_MARKER,);
        expect(written,).toContain(MAX_TOKENS_MARKER,);
        // The same run again writes the same bytes, so the answer belongs to the release a build
        // reads and not to the moment it was read.
        const second = await runStep(['--output', output,],);
        expect(second.exitCode,).toBe(0,);
        expect(await readFile(
          output,
          'utf8',
        ),).toBe(written,);
        await rm(
          folder,
          { recursive: true, force: true, },
        );
      },
    },),
    it({
      name: 'refuses with one line when the installed Pi exports no ModelRuntime to ask',
      fn: async () => {
        /**
         Stand-in whose root export has no runtime, the shape of a release that moved its surface.
         */
        const standIn = await standInPackage({
          name: 'stand-in-pi-without-model-runtime.mjs',
          source: 'export const somethingElse = 1;\n',
        },);
        /**
         Folder a refused run would have written into.
         */
        const folder = await mkdtemp(join(
          PACKAGE_ROOT,
          '.cache',
          'refused-run-',
        ),);
        /**
         File the refused run must not leave behind.
         */
        const output = join(
          folder,
          'refused.generated.ts',
        );
        const run = await runStep([
          '--pi-package',
          standIn,
          '--output',
          output,
        ],);
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain('cannot ask the installed Pi',);
        expect(run.stderr,).toContain(
          'Run pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:generate.pi-fallback-limits',
        );
        expect(run.stdout,).toBe('',);
        // One line: the step's own refusal carries no stack, and a defect would still show one.
        expect(run.stderr.trim()
          .split('\n',),).toHaveLength(1,);
        expect(await exists(output,),).toBe(false,);
        await rm(
          standIn,
          { force: true, },
        );
        await rm(
          folder,
          { recursive: true, force: true, },
        );
      },
    },),
    it({
      name: 'refuses when the exported class has no static create to call',
      fn: async () => {
        /**
         Stand-in whose class is exported but states no factory, the shape of a moved static.
         */
        const standIn = await standInPackage({
          name: 'stand-in-pi-without-create.mjs',
          source: 'export const ModelRuntime = {};\n',
        },);
        const run = await runStep(['--pi-package', standIn,],);
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain('has no static create()',);
        expect(run.stderr.trim()
          .split('\n',),).toHaveLength(1,);
        await rm(
          standIn,
          { force: true, },
        );
      },
    },),
    it({
      name: 'refuses when the composed runtime has no getModel to read',
      fn: async () => {
        /**
         Stand-in runtime with the shape of an object and no lookup on it.
         */
        const standIn = await standInPackage({
          name: 'stand-in-pi-runtime-without-get-model.mjs',
          source: 'export const ModelRuntime = { create() { return Promise.resolve({}); } };\n',
        },);
        const run = await runStep(['--pi-package', standIn,],);
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain('has no getModel()',);
        expect(run.stderr.trim()
          .split('\n',),).toHaveLength(1,);
        await rm(
          standIn,
          { force: true, },
        );
      },
    },),
    it({
      name: 'refuses when the runtime composes a model with no usable pair',
      fn: async () => {
        /**
         Stand-in runtime that answers zeroes for every declaration.
         */
        const standIn = await standInPackage({
          name: 'stand-in-pi-composing-no-pair.mjs',
          source: 'export const ModelRuntime = { create() { return Promise.resolve({ getModel() { return { contextWindow: 0, maxTokens: 0 }; } }); } };\n',
        },);
        const run = await runStep(['--pi-package', standIn,],);
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain('composed no usable window and output cap',);
        expect(run.stderr.trim()
          .split('\n',),).toHaveLength(1,);
        await rm(
          standIn,
          { force: true, },
        );
      },
    },),
    it({
      name: 'refuses when one pair comes back whatever a model declares',
      fn: async () => {
        /**
         Stand-in runtime that ignores what each declaration states.
         The pair it answers is made up: it stands for no release's fallback, and any fixed pair
         would do, because the case is that a declaration does not come back.
         */
        const standIn = await standInPackage({
          name: 'stand-in-pi-one-pair-for-every-declaration.mjs',
          source: 'export const ModelRuntime = { create() { return Promise.resolve({ getModel() { return { contextWindow: 128000, maxTokens: 16384 }; } }); } };\n',
        },);
        const run = await runStep(['--pi-package', standIn,],);
        expect(run.exitCode,).toBe(1,);
        expect(run.stderr,).toContain('cannot report a difference',);
        expect(run.stderr.trim()
          .split('\n',),).toHaveLength(1,);
        await rm(
          standIn,
          { force: true, },
        );
      },
    },),
  ],
},);

//endregion The controls on the step
