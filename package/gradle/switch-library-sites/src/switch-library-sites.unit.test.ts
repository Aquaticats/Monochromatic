/**
 The script against two stand-in sites on this machine, under the Gradle of each build that applies it: whichever of the
 two sites misbehaves, and however, the build goes on with the other; what neither gives fails with a message naming both.

 Needs a JDK (`JAVA_HOME`, or `java`, `javac` and `jar` on `PATH`) and each build's Gradle, which its wrapper fetches
 when it is not there. Nothing here leaves this machine but that.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  gradleProgramOf,
  run,
} from './gradle-of-a-build.ts';
import {
  BUILDS,
  SCRIPT,
  siteArgumentsOf,
  writeStandInBuild,
} from './stand-in-gradle-build.ts';
import { standInLibraries, } from './stand-in-libraries.ts';
import {
  type SiteBehaviour,
  startRedirectingSite,
  startStandInSite,
} from './stand-in-library-sites.ts';

/**
 How long one build may take: a cold Gradle compiles its scripts first, and a site that hangs is waited for.
 */
const BUILD_TIMEOUT_MILLISECONDS = 300_000;

/**
 The ways a site can fail to answer at all, each of which must send the question to the other site.
 */
const FAILURES = [
  'refuses 429',
  'refuses 500',
  'closes',
  'hangs',
] as const;

/**
 A dependency only the second site has.
 */
const NEWER = 'test.standin:newer:1.0';

/**
 A dependency neither site has.
 */
const NOWHERE = 'test.standin:nothing:1.0';

/**
 The words the script prints when it starts asking the second site first.
 */
const TURNS = 'first for the rest of this build';

/**
 How a folder a Gradle daemon worked in is removed: the daemon may still be writing into it for a moment after its build
 or its stop, which the removal waits out.
 */
const REMOVAL = {
  recursive: true,
  force: true,
  maxRetries: 10,
  retryDelay: 500,
} as const;

/**
 Where scratch for these builds goes.
 */
const SCRATCH = join(
  homedir(),
  'temp',
  'agent',
);
await mkdir(
  SCRATCH,
  { recursive: true, },
);

/**
 What one case gets: the builds of one Gradle against two sites.

 @param build - folder of the build whose Gradle runs the cases

 @returns the sites, a build runner and the way to put everything away

 @example
 ```ts
 const stage = await stageFor(BUILDS.kotlinLinter,);
 ```
 */
async function stageFor(build: string,) {
  /**
   Everything this Gradle's cases write.
   */
  const folder = await mkdtemp(join(
    SCRATCH,
    'switch-library-sites-test-',
  ),);
  /**
   The `gradle` program of this build's wrapper.
   */
  const program = await gradleProgramOf(build,);
  /**
   A Gradle user home of its own, so that nothing is already downloaded and no other build's daemon is used.
   */
  const userHome = join(
    folder,
    'gradle-user-home',
  );
  await mkdir(userHome,);
  await writeFile(
    join(
      userHome,
      'gradle.properties',
    ),
    'org.gradle.jvmargs=-Xmx1g\n',
  );
  /**
   What the sites hold.
   */
  const libraries = await standInLibraries({
    folder,
    program,
  },);
  /**
   The site asked first.
   */
  const first = await startStandInSite({ files: libraries.first, },);
  /**
   The site asked second.
   */
  const second = await startStandInSite({ files: libraries.second, },);
  /**
   A repository that sends every request on to the site asked second, which stands for Maven Central.
   */
  const portal = await startRedirectingSite({ target: second.address, },);
  /**
   The build that downloads from them.
   */
  const project = join(
    folder,
    'build',
  );
  await writeStandInBuild({
    folder: project,
    address: first.address,
  },);
  return {
    first,
    second,
    portal,
    /**
     The line a passing build prints for its dependency.
     */
    resolved: `resolved=[lib-1.0.jar:${String(libraries.libraryBytes,)}]`,
    /**
     Runs the build with nothing downloaded yet.
     */
    async build({
      firstBehaves,
      secondBehaves,
      extra = [],
    }: {
      readonly firstBehaves: SiteBehaviour;
      readonly secondBehaves: SiteBehaviour;
      readonly extra?: readonly string[];
    },) {
      first.behave(firstBehaves,);
      second.behave(secondBehaves,);
      await Promise.all([
        join(
          userHome,
          'caches',
          'modules-2',
        ),
        join(
          project,
          '.gradle',
        ),
        join(
          project,
          'build',
        ),
      ].map(async function remove(path: string,): Promise<void> {
        await rm(
          path,
          REMOVAL,
        );
      },),);
      return await run({
        file: program,
        args: [
          'resolve',
          '--console=plain',
          ...siteArgumentsOf([
            first.address,
            second.address,
          ],),
          ...extra,
        ],
        cwd: project,
        environment: { GRADLE_USER_HOME: userHome, },
      },);
    },
    /**
     Stops the daemon and the sites and removes the folder.
     */
    async [Symbol.asyncDispose](): Promise<void> {
      await run({
        file: program,
        args: ['--stop',],
        cwd: project,
        environment: { GRADLE_USER_HOME: userHome, },
      },);
      await Promise.all([
        first.close(),
        second.close(),
        portal.close(),
      ],);
      await rm(
        folder,
        REMOVAL,
      );
    },
  };
}

/**
 The cases of one Gradle.

 @param name - what the Gradle's build is

 @param stage - its sites and runner

 @returns the suite

 @example
 ```ts
 casesOf({ name: 'kotlinLinter', stage, });
 ```
 */
function casesOf({
  name,
  stage,
}: {
  readonly name: string;
  readonly stage: Awaited<ReturnType<typeof stageFor>>;
},) {
  /**
   Both sites' addresses, which a failure must name.
   */
  const addresses = [
    stage.first
      .address,
    stage.second
      .address,
  ];
  return describe({
    name,
    concurrency: 1,
    children: [
      it({
        name: 'fails on a refusing first site without the script, which shows the stand-in can fail a build',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: ['-Dstandin.withoutScript=true',],
          },);
          expect(ended.passed,).toBe(false,);
          expect(stage.second
            .requests(),).toStrictEqual([],);
        },
      },),
      it({
        name: 'says nothing and passes when nothing refuses',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).not
            .toContain('library sites:',);
        },
      },),
      ...[
        ...FAILURES,
        'breaks off' as const,
      ].map(function firstFails(behaviour: SiteBehaviour,) {
        return it({
          name: `gets everything from the second site, and soon asks it first, when the first ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: behaviour,
              secondBehaves: 'serves',
            },);
            expect(ended.output,).toContain(stage.resolved,);
            expect(ended.output,).toContain(`asking ${stage.second
              .address} ${TURNS}`,);
            expect(new Set(stage.first
              .requests(),).size,).toBeLessThan(new Set(stage.second
                .requests(),).size,);
          },
        },);
      },),
      ...FAILURES.map(function secondFails(behaviour: SiteBehaviour,) {
        return it({
          name: `passes on the first site alone when the second ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: 'serves',
              secondBehaves: behaviour,
            },);
            expect(ended.output,).toContain(stage.resolved,);
          },
        },);
      },),
      ...FAILURES.map(function onlyOnTheFailingSecond(behaviour: SiteBehaviour,) {
        return it({
          name: `fails naming the library and both sites when only the second has it and ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: 'serves',
              secondBehaves: behaviour,
              extra: [`-Dstandin.alsoAsk=${NEWER}`,],
            },);
            expect(ended.passed,).toBe(false,);
            // Refused, and not "not found": the copy's "not there" about a release it may not have yet settles nothing.
            expect(ended.output,).not
              .toContain(`Could not find ${NEWER}`,);
            for (const named of [NEWER, 'test/standin/newer/1.0/newer-1.0.pom', ...addresses,])
              expect(ended.output,).toContain(named,);
          },
        },);
      },),
      it({
        name: 'gets from the second site what the first does not have',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
            extra: [`-Dstandin.alsoAsk=${NEWER}`,],
          },);
          expect(ended.passed,).toBe(true,);
          expect(ended.output,).toContain('newer-1.0.jar',);
        },
      },),
      it({
        name: 'fails naming the library and both sites when neither has it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
            extra: [`-Dstandin.alsoAsk=${NOWHERE}`,],
          },);
          expect(ended.passed,).toBe(false,);
          for (const named of [NOWHERE, 'neither site has test/standin/nothing/1.0/nothing-1.0.pom', ...addresses,])
            expect(ended.output,).toContain(named,);
        },
      },),
      it({
        name: 'fails naming both sites when both refuse',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'refuses 500',
          },);
          expect(ended.passed,).toBe(false,);
          for (const named of ['library sites: not served:', ...addresses,]) expect(ended.output,).toContain(named,);
        },
      },),
      it({
        name: 'names both sites in the error of a file both refuse',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses files',
            secondBehaves: 'refuses files',
          },);
          expect(ended.passed,).toBe(false,);
          expect(ended.output,).toContain('No library site served test/standin/',);
        },
      },),
      it({
        name: 'gets files from the second site when the first refuses files alone',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses files',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).toContain('served it',);
        },
      },),
      it({
        name: 'goes on with the second site when the first starts refusing in the middle of a build',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses after two',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
        },
      },),
      it({
        name: 'fails without the script on a plugin repository that leads to a refusing Maven Central',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'refuses 429',
            extra: [
              '-Dstandin.withoutScript=true',
              `-Dstandin.portal=${stage.portal
                .address}`,
            ],
          },);
          expect(ended.passed,).toBe(false,);
        },
      },),
      it({
        name: 'gets from the copy what a plugin repository led to a refusing Maven Central for',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'refuses 429',
            extra: [`-Dstandin.portal=${stage.portal
              .address}`,],
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).toContain('led to Maven Central',);
        },
      },),
      it({
        name: 'works from an init script alone, as a machine would hold it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: [
              '-Dstandin.withoutScript=true',
              '--init-script',
              SCRIPT,
            ],
          },);
          expect(ended.output,).toContain(stage.resolved,);
        },
      },),
      it({
        name: 'switches in one layer when an init script and the settings file both bring it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: [
              '--init-script',
              SCRIPT,
            ],
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output
            .split(TURNS,)
            .length - 1,).toBe(1,);
        },
      },),
    ],
  },);
}

/**
 Puts every stage away when the file is done, however its cases ended.
 */
await using stages = new AsyncDisposableStack();

/**
 One stage for each build's Gradle.
 */
const staged = await Promise.all(
  Object.entries(BUILDS,)
    .map(async function stageOne([name, build,]: readonly [
      string,
      string
    ],) {
      return {
        name,
        stage: stages.use(await stageFor(build,),),
      };
    },),
);

await describe({
  name: '',
  concurrency: 1,
  children: staged.map(casesOf,),
},);
