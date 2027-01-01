// Unit tests for the whole rebuild attempt: skipping, building and installing, and every plain failure path.

import {
  readFile,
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
  rebuild,
} from '../dist/final/node/index.mjs';
import {
  makeFixture,
} from './fixture.ts';

/**
 The timestamp every test log entry carries.

 @returns one fixed timestamp
 */
function fixedNow(): string {
  return '2026-12-15T12:00:00-05:00';
}

/**
 The hook target line for one release.

 @param release - the kernel release

 @returns the target path line pacman writes to the hook's standard input
 */
function targetFor(release: string,): string {
  return `usr/lib/modules/${release}/build/Makefile\n`;
}

/**
 Reads one installed object as text.

 @param objectDir - the folder holding the objects

 @param name - the object file name

 @returns its text
 */
async function objectText(objectDir: string, name: string,): Promise<string> {
  return await readFile(join(objectDir, name,), 'utf8',);
}

await describe({
  name: '',
  children: [
    describe({
      name: rebuild.name,
      children: [
        it({
          name: 'builds for the new release as the recipe owner and installs the verified objects',
          fn: async function buildsAndInstalls() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             What the rebuild answered.
             */
            const outcome = await rebuild({
              targets: targetFor(fixture.release,),
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(outcome.kind,).toBe('built',);
            expect(outcome.exitCode,).toBe(0,);
            expect(said,).toEqual([`OpenSnitch kernel program was rebuilt against the headers of kernel ${fixture.release} and installed.`,],);
            expect(await objectText(fixture.paths.objectDir, 'opensnitch-procs.o',),).toContain(fixture.release,);
            expect(fixture.commands.map(function programOf(command,) {
              return command.program;
            },),).toEqual(['/usr/bin/runuser', '/usr/bin/runuser', '/usr/bin/bsdtar',],);
            expect(fixture.commands[0]?.args,).toContain('--holdver',);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain(`rebuilt for kernel ${fixture.release}`,);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('makepkg build output',);
          },
        },),
        it({
          name: 'does nothing on a second run when the installed objects already name the new release',
          fn: async function skipsSecondRun() {
            await using fixture = await makeFixture({
              installedRelease: '7.3.9-1-cachyos',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             What the rebuild answered on the second run.
             */
            const outcome = await rebuild({
              targets: targetFor(fixture.release,),
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(outcome.kind,).toBe('already-built',);
            expect(fixture.commands,).toEqual([],);
            expect(said,).toEqual([`OpenSnitch kernel program is already built for kernel ${fixture.release}; nothing was built.`,],);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('already built for kernel',);
          },
        },),
        it({
          name: 'names the missing bc and keeps the old objects when the build refuses',
          fn: async function namesBc() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
              buildOk: false,
              buildOutput: '==> ERROR: Could not resolve all dependencies.\nMissing dependencies:\n  -> bc\n',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             What the rebuild answered.
             */
            const outcome = await rebuild({
              targets: targetFor(fixture.release,),
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(outcome.kind,).toBe('failed',);
            expect(outcome.exitCode,).toBe(0,);
            expect(said.join('\n',),).toContain('program bc is missing',);
            expect(said.join('\n',),).toContain('sudo pacman --sync --needed --asexplicit bc',);
            expect(said.join('\n',),).toContain('left as it was',);
            expect(await objectText(fixture.paths.objectDir, 'opensnitch-procs.o',),).toContain('old-release',);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('Missing dependencies:',);
          },
        },),
        it({
          name: 'reports a failed build in hook and manual modes and keeps the old objects',
          fn: async function reportsFailedBuild() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
              buildOk: false,
              buildOutput: 'compile failed\n',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             What the rebuild answered in manual mode.
             */
            const outcome = await rebuild({
              targets: targetFor(fixture.release,),
              paths: fixture.paths,
              run: fixture.run,
              manual: true,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(outcome.kind,).toBe('failed',);
            expect(outcome.exitCode,).toBe(1,);
            expect(said.join('\n',),).toContain('The build failed',);
            expect(said.join('\n',),).toContain('left as it was',);
            expect(said.join('\n',),).toContain(fixture.paths.logPath,);
            expect(await objectText(fixture.paths.objectDir, 'opensnitch-procs.o',),).toContain('old-release',);
          },
        },),
        it({
          name: 'refuses to install objects whose contents name another kernel',
          fn: async function refusesWrongKernel() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
              stageRelease: '9.9.9-1-cachyos',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             What the rebuild answered.
             */
            const outcome = await rebuild({
              targets: targetFor(fixture.release,),
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(outcome.kind,).toBe('failed',);
            expect(said.join('\n',),).toContain('do not name kernel',);
            expect(said.join('\n',),).toContain('left as it was',);
            expect(await objectText(fixture.paths.objectDir, 'opensnitch-procs.o',),).toContain('old-release',);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('missing kernel marker in:',);
          },
        },),
        it({
          name: 'keeps the old objects when the package cannot be extracted or found',
          fn: async function keepsOldOnPackageFailures() {
            await using extractFixture = await makeFixture({
              installedRelease: 'old-release',
              extractOk: false,
            },);
            /**
             The lines printed for the person.
             */
            const extractSaid: string[] = [];
            expect((await rebuild({
              targets: targetFor(extractFixture.release,),
              paths: extractFixture.paths,
              run: extractFixture.run,
              say: function says(line: string,): void {
                extractSaid.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(extractSaid.join('\n',),).toContain('could not be read',);
            expect(await objectText(extractFixture.paths.objectDir, 'opensnitch-procs.o',),).toContain('old-release',);
            await extractFixture[Symbol.asyncDispose]();
            await using listFixture = await makeFixture({
              installedRelease: 'old-release',
              packageListOk: false,
            },);
            /**
             The lines printed for the person.
             */
            const listSaid: string[] = [];
            expect((await rebuild({
              targets: targetFor(listFixture.release,),
              paths: listFixture.paths,
              run: listFixture.run,
              say: function says(line: string,): void {
                listSaid.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(listSaid.join('\n',),).toContain('could not find the package file',);
            expect(await objectText(listFixture.paths.objectDir, 'opensnitch-procs.o',),).toContain('old-release',);
          },
        },),
        it({
          name: 'reports a missing configuration and an unsafe release without building',
          fn: async function reportsInputFailures() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            expect((await rebuild({
              targets: targetFor(fixture.release,),
              paths: {
                ...fixture.paths,
                configPath: join(fixture.paths.temporaryRoot, 'absent.conf',),
              },
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(said.join('\n',),).toContain('configuration is not installed',);
            expect(fixture.commands,).toEqual([],);
            said.length = 0;
            expect((await rebuild({
              release: '../unsafe',
              paths: fixture.paths,
              run: fixture.run,
              manual: true,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },)).exitCode,).toBe(1,);
            expect(said.join('\n',),).toContain('cannot be used safely',);
          },
        },),
        it({
          name: 'refuses two default trees at once and does nothing when no target was named',
          fn: async function reportsTargets() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            /**
             The lines printed for the person.
             */
            const said: string[] = [];
            /**
             The result for two targets.
             */
            const two = await rebuild({
              targets: `${targetFor('7.3.9-1-cachyos',)}${targetFor('7.3.10-1-cachyos',)}`,
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(two.kind,).toBe('failed',);
            expect(said.join('\n',),).toContain('more than one default kernel headers tree',);
            expect(fixture.commands,).toEqual([],);
            /**
             The result for no target.
             */
            const none = await rebuild({
              targets: '',
              paths: fixture.paths,
              run: fixture.run,
              say: function says(line: string,): void {
                said.push(line,);
              },
              now: fixedNow,
            },);
            expect(none.kind,).toBe('nothing-targeted',);
            expect(fixture.commands,).toEqual([],);
          },
        },),
        it({
          name: 'refuses root, a mismatched recipe owner and a headers tree naming another kernel',
          fn: async function refusesBadRecipeAndTree() {
            await using rootFixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            await writeFile(
              rootFixture.paths.configPath,
              `recipe_dir=${rootFixture.recipeDir}\nbuild_user=root\n`,
              'utf8',
            );
            await writeFile(rootFixture.paths.passwdPath, 'root:x:0:0:Root:/root:/bin/sh\n', 'utf8',);
            /**
             The lines printed for the person.
             */
            const rootSaid: string[] = [];
            expect((await rebuild({
              targets: targetFor(rootFixture.release,),
              paths: rootFixture.paths,
              run: rootFixture.run,
              say: function says(line: string,): void {
                rootSaid.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(rootSaid.join('\n',),).toContain('names root as the build user',);
            await rootFixture[Symbol.asyncDispose]();
            await using ownerFixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            await writeFile(
              ownerFixture.paths.configPath,
              `recipe_dir=${ownerFixture.recipeDir}\nbuild_user=other\n`,
              'utf8',
            );
            await writeFile(ownerFixture.paths.passwdPath, 'other:x:54321:54321:Other:/var/tmp/other-home:/bin/sh\n', 'utf8',);
            /**
             The lines printed for the person about the owner.
             */
            const ownerSaid: string[] = [];
            expect((await rebuild({
              targets: targetFor(ownerFixture.release,),
              paths: ownerFixture.paths,
              run: ownerFixture.run,
              say: function says(line: string,): void {
                ownerSaid.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(ownerSaid.join('\n',),).toContain('not owned by the configured build user other',);
            await ownerFixture[Symbol.asyncDispose]();
            await using treeFixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            await writeFile(
              `${treeFixture.paths.modulesDir}/${treeFixture.release}/build/include/config/kernel.release`,
              'another-kernel\n',
              'utf8',
            );
            /**
             The lines printed for the person about the tree.
             */
            const treeSaid: string[] = [];
            expect((await rebuild({
              targets: targetFor(treeFixture.release,),
              paths: treeFixture.paths,
              run: treeFixture.run,
              say: function says(line: string,): void {
                treeSaid.push(line,);
              },
              now: fixedNow,
            },)).kind,).toBe('failed',);
            expect(treeSaid.join('\n',),).toContain('names another kernel',);
          },
        },),
      ],
    },),
  ],
},);
