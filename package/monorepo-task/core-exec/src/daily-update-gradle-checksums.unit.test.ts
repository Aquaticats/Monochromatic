/**
 Controls for the writing of the Gradle checksum files on a rented machine: what is asked for, what comes back, and that
 nothing is built on this computer. Every program is a scripted stand-in, so no test rents a machine.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CHECKSUM_WRITER,
  dueBuildsIn,
  guestLineOf,
  type ProgramRequest,
  RENTING_PLACES,
  writeDueGradleChecksums,
} from '../dist/final/node/testing.mjs';

/**
 The commit the stand-in repository is at.
 */
const HEAD = 'abc';

/**
 The two builds, as the writing program lists them.
 */
const KOTLIN = 'kotlinLinter\tpackage/linter/kotlin';

/**
 The second build of the listing.
 */
const ANDROID = 'androidApp\tpackage/music-player/android-app';

/**
 What each checksum file holds before the night.
 */
const OLD_TEXT = 'old';

/**
 The waits a test makes: a few looks with no pause.
 */
const NO_PAUSE = {
  looks: 3,
  pauseMs: 0,
};

/**
 Where one build's checksum file is.

 @param repository - the repository

 @param folder - the build's folder

 @returns the path
 */
function checksumFileOf(
  repository: string,
  folder: string,
): string {
  return join(repository, folder, 'gradle', 'verification-metadata.xml',);
}

/**
 Runs one night over a repository that holds both builds' checksum files.

 @param due - the lines the writing program lists

 @param broughtBack - the builds whose files the machine brings back

 @param failingPlaces - providers at which the machine's run ends with a failure

 @param tips - what each look at the remote's `main` answers, the last one for every later look

 @returns the programs asked for, the outcome and the texts of the checksum files afterwards
 */
async function night({
  due,
  broughtBack = [],
  failingPlaces = [],
  tips = [HEAD,],
}: {
  readonly due: readonly string[];
  readonly broughtBack?: readonly string[];
  readonly failingPlaces?: readonly string[];
  readonly tips?: readonly string[];
},) {
  await using repository = await usingTempDirectory({ prefix: 'gradle-checksums-', },);
  /**
   The folders of both builds.
   */
  const folders = dueBuildsIn([KOTLIN, ANDROID,].join('\n',),).map(build => build.folder);
  await Promise.all(folders.map(async function lay(folder,): Promise<void> {
    await mkdir(join(repository.path, folder, 'gradle',), { recursive: true, },);
    await writeFile(checksumFileOf(repository.path, folder,), OLD_TEXT,);
  },),);
  /**
   Every program asked for, in order.
   */
  const asked: ProgramRequest[] = [];
  /**
   How often the remote was looked at.
   */
  const looks = { count: 0, };
  /**
   The stand-in for every program.

   @param request - the program

   @returns what it prints
   */
  async function run(request: ProgramRequest,): Promise<string> {
    asked.push(request,);
    const [first, second,] = request.args;
    if (second === '--list-moved')
      return due.map(line => `${line}\n`).join('',);
    if (first === 'rev-parse')
      return `${HEAD}\n`;
    if ((first === 'remote') && (second === 'get-url'))
      return 'https://example.invalid/repository.git\n';
    if (first === 'ls-remote') {
      looks.count += 1;
      return `${tips[looks.count - 1] ?? tips.at(-1,) ?? ''}\trefs/heads/main\n`;
    }
    if (first === 'clone')
      await mkdir(request.args.at(-1,) ?? '', { recursive: true, },);
    if (request.program === 'mvm') {
      if (failingPlaces.some(place => request.args.includes(place,))) throw new Error('the build failed on the machine',);
      await Promise.all(broughtBack.map(async function bringBack(name,): Promise<void> {
        await writeFile(join(request.cwd, `${name}.xml`,), `written for ${name}`,);
      },),);
    }
    return '';
  }
  /**
   What the journal was told.
   */
  const told: string[] = [];
  const [outcome,] = await Promise.allSettled([
    writeDueGradleChecksums({
      repository: repository.path,
      run,
      log: message => {
        told.push(message,);
      },
      wait: NO_PAUSE,
    },),
  ],);
  /**
   The checksum files afterwards, in the order of the folders.
   */
  const texts = await Promise.all(folders.map(folder => readFile(checksumFileOf(repository.path, folder,), 'utf8',)),);
  /**
   What is left of the second checkout.
   */
  const left = asked.some(request => request.args[0] === 'clone')
    ? await readdir(join(repository.path, '.cache',),)
    : [];
  return {
    asked,
    left,
    looks: looks.count,
    outcome,
    repository: repository.path,
    texts,
    told,
  };
}

await describe({
  name: writeDueGradleChecksums.name,
  children: [
    it({
      name: 'rents nothing when no build declares other libraries than its file was written from',
      fn: async () => {
        const result = await night({ due: [], },);
        expect(result.outcome.status,).toBe('fulfilled',);
        expect(result.asked.map(request => request.args,),).toEqual([[CHECKSUM_WRITER, '--list-moved',],],);
        expect(result.texts,).toEqual([OLD_TEXT, OLD_TEXT,],);
        expect(result.told.join(' ',),).toContain('No Gradle build',);
      },
    },),
    it({
      name: 'writes a due file on a rented machine, from a checkout of its own, and brings it back',
      fn: async () => {
        const result = await night({ due: [KOTLIN,], broughtBack: ['kotlinLinter',], },);
        expect(result.outcome.status,).toBe('fulfilled',);
        expect(result.texts,).toEqual(['written for kotlinLinter', OLD_TEXT,],);
        /**
         The call that rents the machine.
         */
        const rented = result.asked.filter(request => request.program === 'mvm');
        expect(rented.length,).toBe(1,);
        expect(rented[0]?.args,).toContain('run-commit',);
        expect(rented[0]?.args,).toContain('/root/gradle-checksums/kotlinLinter.xml',);
        expect(rented[0]?.args.at(-1,),).toBe(
          guestLineOf(dueBuildsIn(KOTLIN,),),
        );
        expect(rented[0]?.cwd,).not.toBe(result.repository,);
        // Only the listing runs the writing program here, and no Gradle and no compiler is started.
        expect(result.asked.filter(request => request.args.includes(CHECKSUM_WRITER,)).length,).toBe(1,);
        /**
         The programs asked for.
         */
        const programs = result.asked.map(request => request.program);
        expect(new Set(programs,),).toEqual(new Set(['git', 'mvm', process.execPath,],),);
        expect(result.left,).toEqual([],);
      },
    },),
    it({
      name: 'changes no file when the run on the machine fails',
      fn: async () => {
        const result = await night({ due: [KOTLIN,], failingPlaces: RENTING_PLACES, },);
        expect(result.outcome.status,).toBe('rejected',);
        expect(result.texts,).toEqual([OLD_TEXT, OLD_TEXT,],);
        expect(result.asked.filter(request => request.program === 'mvm').length,).toBe(RENTING_PLACES.length,);
      },
    },),
    it({
      name: 'goes on at the next provider when the first one does not do it, and says so',
      fn: async () => {
        const [first = '', second = '',] = RENTING_PLACES;
        const result = await night({ due: [KOTLIN,], broughtBack: ['kotlinLinter',], failingPlaces: [first,], },);
        expect(result.outcome.status,).toBe('fulfilled',);
        expect(result.texts,).toEqual(['written for kotlinLinter', OLD_TEXT,],);
        /**
         The provider each call named, in order.
         */
        const places = result.asked.filter(request => request.program === 'mvm')
          .map(request => request.args[request.args.indexOf('--backend',) + 1]);
        expect(places,).toEqual([first, second,],);
        expect(result.told.join('\n',),).toContain(`Not done at ${first}: the build failed on the machine`,);
      },
    },),
    it({
      name: 'changes no file when one of two files does not come back',
      fn: async () => {
        const result = await night({ due: [KOTLIN, ANDROID,], broughtBack: ['kotlinLinter',], },);
        expect(result.outcome.status,).toBe('rejected',);
        expect(result.texts,).toEqual([OLD_TEXT, OLD_TEXT,],);
      },
    },),
    it({
      name: 'waits for the commit to be pushed before it rents',
      fn: async () => {
        const result = await night({ due: [KOTLIN,], broughtBack: ['kotlinLinter',], tips: ['other', HEAD,], },);
        expect(result.outcome.status,).toBe('fulfilled',);
        expect(result.looks,).toBe(2,);
      },
    },),
    it({
      name: 'rents nothing for a commit that is never pushed',
      fn: async () => {
        const result = await night({ due: [KOTLIN,], tips: ['other',], },);
        expect(result.outcome.status,).toBe('rejected',);
        expect(result.looks,).toBe(NO_PAUSE.looks,);
        expect(result.asked.filter(request => request.program === 'mvm'),).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: dueBuildsIn.name,
  children: [
    it({
      name: 'refuses a line that names no folder',
      fn: async () => {
        expect(() => dueBuildsIn('kotlinLinter\n',),).toThrow('names no build and folder',);
      },
    },),
  ],
},);

await describe({
  name: guestLineOf.name,
  children: [
    it({
      name: 'writes the due builds once and copies each file under its build\'s name',
      fn: async () => {
        /**
         The line for both builds.
         */
        const line = guestLineOf(
          dueBuildsIn([KOTLIN, ANDROID,].join('\n',),),
        );
        expect(line.split(`node ${CHECKSUM_WRITER} --moved`,).length,).toBe(2,);
        for (const text of [
          'cp package/linter/kotlin/gradle/verification-metadata.xml /root/gradle-checksums/kotlinLinter.xml',
          'cp package/music-player/android-app/gradle/verification-metadata.xml /root/gradle-checksums/androidApp.xml',
          'test -x package/linter/kotlin/gradlew',
          'cargo --version',
        ])
          expect(line,).toContain(text,);
      },
    },),
  ],
},);
