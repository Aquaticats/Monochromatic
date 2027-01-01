/**
 Guards that a build of any flavor never takes away a file of the last build that it makes again.

 A process that reads a package's built files while the package builds again (Pants reading a `files` list, a command
 starting, a second checkout step) meets a gap where the bundler empties its output folder first: every file is absent
 until the build writes it again.

 Each case runs the real Rolldown command in a throwaway package, with the flavor's built config and one added plugin that
 stops the build at each hook until this process, another process than the build's, has read every file of the last build.
 This process also reads between the stops, for as long as the build runs.
 So a gap needs no luck to be seen: it is there at a stop, whatever the machine's load.

 @module
 */

import {
  mkdtempDisposable,
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildOnce,
  filesOf,
  FLAVORS,
  startBuild,
  writeSources,
} from './a-package-built-again-fixture.ts';

//region Building while reading

/**
 What one file holds now, or that it is not there.

 @param path - file

 @returns its text, or a marker of its absence
 */
async function textNow(path: string,): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return ABSENT;
    throw error;
  }
}

/**
 Stands for a file that is not there.
 */
const ABSENT = '(absent)';

/**
 What a reader saw while a build ran.
 */
type Seen = {
  /**
   Hooks the build stopped at, in order.
   */
  readonly stops: readonly string[];
  /**
   One sentence for each time a file of the last build was not there or held something else than a whole build's text.
   */
  readonly gaps: readonly string[];
};

/**
 Run the fixture's build, reading the last build's files at each stop and between stops.

 @param root - fixture package

 @param output - folder the flavor writes

 @param last - files of the last build

 @param next - files the build will make

 @returns what was seen

 @throws Error when the build fails
 */
async function buildWhileReading({
  root,
  output,
  last,
  next,
}: {
  readonly root: string;
  readonly output: string;
  readonly last: ReadonlyMap<string, string>;
  readonly next: ReadonlyMap<string, string>;
},): Promise<Seen> {
  /**
   Hooks the build stopped at.
   */
  const stops: string[] = [];
  /**
   What was wrong, once for each file and moment.
   */
  const gaps = new Set<string>();
  /**
   Ends the reading when the build's process has ended.
   */
  const ended = new AbortController();
  /**
   Read one file of the last build and note what is wrong with it.

   @param name - file

   @param moment - when
   */
  async function readOne({
    name,
    moment,
  }: {
    readonly name: string;
    readonly moment: string;
  },): Promise<void> {
    /**
     What it holds now.
     */
    const text = await textNow(join(output, name,),);
    if ((text !== last.get(name,)) && (text !== next.get(name,))) {
      gaps.add(`${name} was ${text === ABSENT ? 'absent' : 'neither build\'s text'} ${moment}`,);
    }
  }
  /**
   The build, which reads every file of the last build at each hook it stops at.
   */
  const build = startBuild({
    root,
    atStop: async function readAllBeforeGoingOn(hook: string,): Promise<void> {
      stops.push(hook,);
      // Every file of the last build is still there at a stop: what this build no longer makes goes at its very end.
      await Promise.all([...last.keys(),].map(async function readAtStop(name,) {
        await readOne({ name, moment: `at ${hook}`, },);
      },),);
    },
  },);
  /**
   Read again and again the files both builds make, for as long as the build runs.
   */
  async function readBetweenStops(): Promise<void> {
    while (!ended.signal.aborted) {
      // oxlint-disable-next-line no-await-in-loop -- one pass at a time, with a pause, is what keeps this a reader and not a load
      await Promise.all([...last.keys(),].filter(function made(name,) {
        return next.has(name,);
      },)
        .map(async function readBetween(name,) {
          await readOne({ name, moment: 'between the stops', },);
        },),);
      // oxlint-disable-next-line no-await-in-loop -- the pause between two passes
      await pause(1,);
    }
  }
  /**
   Wait for the build's end and stop the reading.
   */
  async function awaitEnd(): Promise<void> {
    /**
     How the build ended.
     */
    const code = await build.ended;
    ended.abort();
    if (code !== 0) throw new Error(`the fixture's build ended with ${String(code,)}`,);
  }
  await Promise.all([awaitEnd(), readBetweenStops(),],);
  return {
    stops,
    gaps: [...gaps,],
  };
}

//endregion Building while reading

await describe({
  name: 'a build of a package that was built before',
  children: FLAVORS.map(function caseOf(flavor,) {
    return it({
      name: `keeps every file of the last ${flavor.name} build readable until it ends, then removes what it no longer makes`,
      fn: async function keepsTheLastBuildReadable(): Promise<void> {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'keeps-the-last-build-',),);
        /**
         The package that is built twice.
         */
        const root = join(directory.path, 'package',);
        /**
         The same second sources built in a folder of their own, which says what the second build makes.
         */
        const reference = join(directory.path, 'reference',);
        /**
         Folder the flavor writes, in the package built twice.
         */
        const output = join(root, flavor.outputFolder,);
        await writeSources({ root, flavor, build: 'first build', },);
        await buildOnce(root,);
        /**
         What the first build left.
         */
        const last = await filesOf(output,);
        await writeSources({ root: reference, flavor, build: 'second build', },);
        await buildOnce(reference,);
        /**
         What the second build makes.
         */
        const next = await filesOf(join(reference, flavor.outputFolder,),);
        /**
         Files the second build no longer makes: the lazy chunk, whose name holds a hash of its text.
         */
        const gone = [...last.keys(),].filter(function notMadeAgain(name,) {
          return !next.has(name,);
        },);
        expect(gone.length,).toBeGreaterThan(0,);
        expect([...last.keys(),].some(function madeAgain(name,) {
          return next.has(name,);
        },),).toBe(true,);

        await writeSources({ root, flavor, build: 'second build', },);
        /**
         What was seen while the second build ran.
         */
        const seen = await buildWhileReading({ root, output, last, next, },);

        expect(seen.stops,).toStrictEqual(['renderStart', 'generateBundle', 'writeBundle',],);
        expect(seen.gaps,).toStrictEqual([],);
        // The end state is the one an emptied folder had: this build's files and nothing else, staging folder included.
        expect(await filesOf(output,),).toStrictEqual(next,);
        expect((await readdir(dirname(output,),)).filter(function isStaging(name,) {
          return name.endsWith('.building',);
        },),).toStrictEqual([],);
      },
    },);
  },),
},);
