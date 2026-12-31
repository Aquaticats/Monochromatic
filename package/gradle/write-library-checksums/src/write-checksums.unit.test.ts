/**
 Writing a checksum file against a stand-in repository on this machine, and what Gradle then refuses, under the Gradle of
 each build that has such a file.

 Needs a JDK (`JAVA_HOME`, or `java` on `PATH`) and each build's Gradle, which its wrapper fetches when it is not there.
 Nothing here leaves this machine but that.

 @module
 */

import {
  describe,
  expect,
  it,
  realHomePath,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BUILDS,
  gradleProgramOf,
  pathOf,
  run,
  startStandInSite,
} from '@monochromatic-dev/gradle-switch-library-sites/testing';
import {
  glob,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  checksumsIn,
  CHECKSUM_FILE,
} from './checksum-file.ts';
import { declarationsMoved, } from './declarations-moved.ts';
import { writeChecksums, } from './write-checksums.ts';

// The wrapper of a build downloads its Gradle into the Gradle folder of the real home, which holds tools of the machine.
process.env.GRADLE_USER_HOME ??= realHomePath('.gradle',);

/**
 How long one case may take. A case starts Gradle cold several times: on a computer with a load average of 243 the first
 took more than 300 seconds on 2026-12-25, and with a load near 130 it took 132.
 */
const CASE_TIMEOUT_MILLISECONDS = 900_000;

/**
 What Gradle says when a file does not match what a build recorded.
 */
const REFUSAL = 'Dependency verification failed';

/**
 How a folder a Gradle daemon worked in is removed: the daemon may still be writing into it for a moment.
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
 The path of one file of a stand-in library.

 @param version - the library's version

 @param ending - the file's ending

 @returns the path a repository serves it at

 @example
 ```ts
 libraryPath({ version: '1.0', ending: 'jar', });
 ```
 */
function libraryPath({
  version,
  ending,
}: {
  readonly version: string;
  readonly ending: string;
},): string {
  return pathOf({
    group: 'test.standin',
    artifact: 'lib',
    ending,
  },)
    .replaceAll(
    '1.0',
    version,
    );
}

/**
 What the stand-in repository holds: the library in two versions, as first published.

 @returns the files by path

 @example
 ```ts
 publishedFiles();
 ```
 */
function publishedFiles(): Map<string, Buffer> {
  return new Map(['1.0', '2.0',].flatMap(function filesOf(version: string,): (readonly [
    string,
    Buffer
  ])[] {
    return [
      [
        libraryPath({
          version,
          ending: 'pom',
        },),
        Buffer.from(`<project xmlns="http://maven.apache.org/POM/4.0.0"><modelVersion>4.0.0</modelVersion><groupId>test.standin</groupId><artifactId>lib</artifactId><version>${version}</version></project>`,),
      ],
      [
        libraryPath({
          version,
          ending: 'jar',
        },),
        Buffer.from(`the classes of version ${version}`,),
      ],
    ];
  },),);
}

/**
 One Gradle against a stand-in repository, with a build that uses the library.

 @param build - folder of the build whose Gradle runs the cases

 @returns the repository's files, the build and the way to put everything away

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
    'write-library-checksums-test-',
  ),);
  /**
   A Gradle user home of its own, so that nothing is already downloaded.
   */
  const userHome = join(
    folder,
    'gradle-user-home',
  );
  /**
   The build.
   */
  const project = join(
    folder,
    'build',
  );
  await mkdir(
    join(
      project,
      'gradle',
    ),
    { recursive: true, },
  );
  /**
   What the repository serves, which a case may change.
   */
  const files = publishedFiles();
  /**
   The repository.
   */
  const site = await startStandInSite({ files, },);
  await writeFile(
    join(
      project,
      'settings.gradle.kts',
    ),
    'rootProject.name = "stand-in"\n',
  );
  await writeFile(
    join(
      project,
      'build.gradle.kts',
    ),
    `repositories {
    maven {
        url = uri("${site.address}")
        isAllowInsecureProtocol = true
    }
}
val standin by configurations.creating
dependencies {
    standin("test.standin:lib:" + (System.getProperty("standin.version") ?: "1.0"))
}
tasks.register("resolve") {
    val files = standin
    doLast { println("resolved=" + files.files.map { it.name }) }
}
`,
  );
  /**
   The `gradle` program of this build's wrapper.
   */
  const gradle = await gradleProgramOf(build,);
  /**
   What Gradle runs under.
   */
  const environment = { GRADLE_USER_HOME: userHome, };
  return {
    files,
    project,
    userHome,
    /**
     Puts the repository back as first published and forgets every download and the checksum file.
     */
    async reset(): Promise<void> {
      site.behave('serves',);
      for (const [path, content,] of publishedFiles())
        files.set(
          path,
          content,
        );
      await Promise.all([
        join(
          userHome,
          'caches',
          'modules-2',
        ),
        join(
          project,
          CHECKSUM_FILE,
        ),
      ].map(async function remove(path: string,): Promise<void> {
        await rm(
          path,
          REMOVAL,
        );
      },),);
    },
    /**
     Writes the checksum file, running what the words say.
     */
    async write(words: readonly string[] = ['resolve',],) {
      return await writeChecksums({
        build: project,
        gradle,
        words,
        declarations: ['settings.gradle.kts', 'build.gradle.kts',],
        environment,
      },);
    },
    /**
     The checksum file's content.
     */
    async recorded(): Promise<string> {
      return await readFile(
        join(
          project,
          CHECKSUM_FILE,
        ),
        'utf8',
      );
    },
    /**
     Runs the build with nothing downloaded yet, checking its downloads against the file.
     */
    async build(words: readonly string[] = [],) {
      await rm(
        join(
          userHome,
          'caches',
          'modules-2',
        ),
        REMOVAL,
      );
      return await run({
        file: gradle,
        args: [
          'resolve',
          '--console=plain',
          ...words,
        ],
        cwd: project,
        environment,
      },);
    },
    /**
     Runs the build on what is downloaded already.
     */
    async buildCached() {
      return await run({
        file: gradle,
        args: [
          'resolve',
          '--console=plain',
          '--offline',
        ],
        cwd: project,
        environment,
      },);
    },
    /**
     Stops the daemon and the repository and removes the folder.
     */
    async [Symbol.asyncDispose](): Promise<void> {
      await run({
        file: gradle,
        args: ['--stop',],
        cwd: project,
        environment,
      },);
      await site.close();
      await rm(
        folder,
        REMOVAL,
      );
    },
  };
}

/**
 The files the cache holds under a name.

 @param userHome - the Gradle user home

 @param name - the file's name

 @returns the cached files' paths

 @example
 ```ts
 await cachedFiles({ userHome, name: 'lib-1.0.jar', });
 ```
 */
async function cachedFiles({
  userHome,
  name,
}: {
  readonly userHome: string;
  readonly name: string;
},): Promise<readonly string[]> {
  /**
   Where the cache may keep it: under its group, artifact, version and checksum.
   */
  const places = join(
    userHome,
    'caches',
    'modules-2',
    'files-2.1',
    '*',
    '*',
    '*',
    '*',
    name,
  );
  return await Array.fromAsync(glob(places,),);
}

/**
 The cases of one Gradle. What depends on the Gradle version, the file it writes and what it then refuses, runs under
 each; what this program does around that runs under the Android app's alone, since every case starts Gradle two or
 three times.

 @param name - what the Gradle's build is

 @param stage - its repository and build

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
   What every Gradle is held to.
   */
  const ofEachVersion = [
    it({
      name: 'records the library file and its description, and the build passes with them',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        expect((await stage.write()).files,).toBe(2,);
        expect([...checksumsIn(await stage.recorded(),).keys(),].toSorted(),).toStrictEqual([
          'test.standin:lib:1.0/lib-1.0.jar',
          'test.standin:lib:1.0/lib-1.0.pom',
        ],);
        expect((await stage.build()).passed,).toBe(true,);
        // The file names what it was written from, and Gradle read it with that line in it.
        expect(await declarationsMoved({
          build: stage.project,
          declarations: ['settings.gradle.kts', 'build.gradle.kts',],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'stops the build when a repository serves other content under the same version',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        await stage.write();
        stage.files
          .set(
          libraryPath({
            version: '1.0',
            ending: 'jar',
          },),
          Buffer.from('other classes',),
          );
        /**
         The build against the replaced file.
         */
        const ended = await stage.build();
        expect(ended.passed,).toBe(false,);
        expect(ended.output,).toContain(REFUSAL,);
        expect(ended.output,).toContain('lib-1.0.jar',);
      },
    },),
  ];
  /**
   What the program does with what Gradle gives it.
   */
  const ofOneVersion = [
    it({
      name: 'stops the build when a downloaded file is damaged on the disk',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        await stage.write();
        expect((await stage.build()).passed,).toBe(true,);
        /**
         The library's file as Gradle keeps it.
         */
        const [kept,] = await cachedFiles({
          userHome: stage.userHome,
          name: 'lib-1.0.jar',
        },);
        expect(kept,).toBeDefined();
        await writeFile(
          kept ?? '',
          'the classes of vers',
        );
        /**
         The build on the damaged download.
         */
        const ended = await stage.buildCached();
        expect(ended.passed,).toBe(false,);
        expect(ended.output,).toContain(REFUSAL,);
      },
    },),
    it({
      name: 'stops the build on a library version the file does not name, until the file is written anew',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        await stage.write();
        /**
         The build asking for the other version.
         */
        const ended = await stage.build(['-Dstandin.version=2.0',],);
        expect(ended.passed,).toBe(false,);
        expect(ended.output,).toContain(REFUSAL,);
        await stage.write([
          'resolve',
          '-Dstandin.version=2.0',
        ],);
        expect((await stage.build(['-Dstandin.version=2.0',],)).passed,).toBe(true,);
        // Written from nothing, so the version no longer used is gone from it.
        expect(await stage.recorded(),).not
          .toContain('lib-1.0.jar',);
      },
    },),
    it({
      name: 'refuses to record other content under the same version, and leaves the file as it was',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        await stage.write();
        /**
         The file before the repository changed.
         */
        const before = await stage.recorded();
        stage.files
          .set(
          libraryPath({
            version: '1.0',
            ending: 'jar',
          },),
          Buffer.from('other classes',),
          );
        await rm(
          join(
            stage.userHome,
            'caches',
            'modules-2',
          ),
          REMOVAL,
        );
        /**
         What writing it again came to.
         */
        let refused: unknown;
        try {
          await stage.write();
        }
        catch (error) {
          refused = error;
        }
        expect(String(refused,),).toContain('test.standin:lib:1.0/lib-1.0.jar',);
        expect(await stage.recorded(),).toBe(before,);
      },
    },),
    it({
      name: 'leaves the file as it was when Gradle fails',
      timeout: CASE_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await stage.reset();
        await stage.write();
        /**
         The file before the failing run.
         */
        const before = await stage.recorded();
        /**
         What the failing run came to.
         */
        let failed: unknown;
        try {
          await stage.write(['noSuchTask',],);
        }
        catch (error) {
          failed = error;
        }
        expect(String(failed,),).toContain('noSuchTask',);
        expect(await stage.recorded(),).toBe(before,);
      },
    },),
  ];
  return describe({
    name,
    concurrency: 1,
    children: name === 'androidApp' ? [
      ...ofEachVersion,
      ...ofOneVersion,
    ] : ofEachVersion,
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
