/**
 A small Gradle build that downloads from the stand-in sites: one library on each road Gradle has to a download, which
 are a plugin of the settings file, a classpath of the build file's `buildscript` block, a plugin of the build file and
 a dependency of its own.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  glob,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  dirname,
  join,
} from 'node:path';

/**
 The script under test, which stands beside the folder of this file.
 */
export const SCRIPT = join(
  import.meta.dirname,
  '..',
  'switch-library-sites.gradle.kts',
);

/**
 The two builds of this repository that apply the script, each with the Gradle its wrapper names.
 */
export const BUILDS = {
  androidApp: join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'music-player',
    'android-app',
  ),
  kotlinLinter: join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'linter',
    'kotlin',
  ),
} as const;

/**
 How long the stand-in build waits for a site before giving the connection up, in milliseconds. Gradle's own is 30
 seconds, which would make every case with a hanging site take that long; this is long enough for a site on this machine.
 */
const SITE_TIMEOUT_MILLISECONDS = 3_000;

/**
 What a program did.
 */
export type ProgramRun = {
  /**
   Whether it exited with status zero.
   */
  readonly passed: boolean;
  /**
   Everything it printed, both streams.
   */
  readonly output: string;
};

/**
 Runs a program to its end.

 @param file - the program

 @param args - its arguments

 @param cwd - folder it runs in

 @param environment - variables added to this process's own

 @returns how it ended and what it printed

 @example
 ```ts
 await run({ file: 'javac', args: ['-version'], cwd: '.', environment: {}, });
 ```
 */
export async function run({
  file,
  args,
  cwd,
  environment,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<ProgramRun> {
  /**
   The running program.
   */
  const child = spawn(
    file,
    args,
    {
      cwd,
      env: {
        ...process.env,
        ...environment,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What it has printed so far.
   */
  const printed: string[] = [];
  /**
   Keeps one piece of what the program printed.

   @param piece - the piece
   */
  function keep(piece: Buffer,): void {
    printed.push(piece.toString('utf8',),);
  }
  child.stdout
    .on(
      'data',
      keep,
    );
  child.stderr
    .on(
      'data',
      keep,
    );
  /**
   The exit status, which is `null` for a program a signal ended.
   */
  const [status,] = await once(
    child,
    'close',
  );
  return {
    passed: status === 0,
    output: printed.join('',),
  };
}

/**
 Where Gradle keeps what it downloaded for this account.

 @returns the folder

 @example
 ```ts
 gradleUserHome();
 ```
 */
function gradleUserHome(): string {
  return process.env['GRADLE_USER_HOME'] ?? join(
    homedir(),
    '.gradle',
  );
}

/**
 The `gradle` program of the version a build's wrapper names, fetched by the wrapper when it is not yet there.

 @param build - folder of the build

 @returns the program's path

 @throws {@link Error} When the wrapper ran and left no such program

 @example
 ```ts
 await gradleProgramOf(BUILDS.kotlinLinter,);
 ```
 */
export async function gradleProgramOf(build: string,): Promise<string> {
  /**
   The wrapper's settings, whose address ends in the name of the distribution.
   */
  const properties = await readFile(
    join(
      build,
      'gradle',
      'wrapper',
      'gradle-wrapper.properties',
    ),
    'utf8',
  );
  /**
   The line naming the distribution.
   */
  const line = properties.split('\n',)
    .find(function namesTheDistribution(candidate: string,): boolean {
      return candidate.startsWith('distributionUrl=',);
    },) ?? '';
  /**
   The distribution's name, as `gradle-9.9.3-bin`.
   */
  const distribution = basename(
    line.trim(),
    '.zip',
  );
  /**
   Where the wrapper unpacks it, the folder of the address's digest left open.
   */
  const pattern = join(
    gradleUserHome(),
    'wrapper',
    'dists',
    distribution,
    '*',
    distribution.slice(
      0,
      distribution.lastIndexOf('-',),
    ),
    'bin',
    'gradle',
  );
  /**
   The programs found before and, when there is none, after the wrapper fetched one.
   */
  const found = await Array.fromAsync(glob(pattern,),);
  if (found.length === 0) {
    await run({
      file: join(
        build,
        'gradlew',
      ),
      args: ['--version',],
      cwd: build,
      environment: {},
    },);
    found.push(...await Array.fromAsync(glob(pattern,),),);
  }
  /**
   The first of them; two folders of one distribution hold the same program.
   */
  const [program,] = found;
  if (program === undefined) throw new Error(`no Gradle at ${pattern}: the wrapper of ${build} did not fetch it`,);
  return program;
}

/**
 The POM of a stand-in library.

 @param group - its group

 @param artifact - its name

 @param rest - further elements

 @returns the file's content

 @example
 ```ts
 pomOf({ group: 'a', artifact: 'b', rest: '', });
 ```
 */
function pomOf({
  group,
  artifact,
  rest,
}: {
  readonly group: string;
  readonly artifact: string;
  readonly rest: string;
},): Buffer {
  return Buffer.from(
    `<project xmlns="http://maven.apache.org/POM/4.0.0"><modelVersion>4.0.0</modelVersion><groupId>${group}</groupId><artifactId>${artifact}</artifactId><version>1.0</version>${rest}</project>`,
  );
}

/**
 Where a repository keeps one file of a library of version 1.0.

 @param group - the library's group

 @param artifact - its name

 @param ending - the file's ending, as `pom`

 @returns the path, the leading slash included

 @example
 ```ts
 pathOf({ group: 'test.standin', artifact: 'lib', ending: 'jar', }); // '/test/standin/lib/1.0/lib-1.0.jar'
 ```
 */
export function pathOf({
  group,
  artifact,
  ending,
}: {
  readonly group: string;
  readonly artifact: string;
  readonly ending: string;
},): string {
  return `/${group.replaceAll(
    '.',
    '/',
  )}/${artifact}/1.0/${artifact}-1.0.${ending}`;
}

/**
 Compiles one plugin that says it was applied, and packs it under its plugin id.

 @param folder - where to work

 @param program - the `gradle` program, whose libraries the plugin compiles against

 @param id - the plugin id

 @param className - name of its class

 @returns the packed library

 @throws {@link Error} When the compiler or the packer refuses

 @example
 ```ts
 await pluginJar({ folder, program, id: 'test.standin.plugin', className: 'StandinPlugin', });
 ```
 */
async function pluginJar({
  folder,
  program,
  id,
  className,
}: {
  readonly folder: string;
  readonly program: string;
  readonly id: string;
  readonly className: string;
},): Promise<Buffer> {
  /**
   The folder whose content becomes the library.
   */
  const classes = join(
    folder,
    className,
  );
  await mkdir(
    join(
      classes,
      'META-INF',
      'gradle-plugins',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      classes,
      'META-INF',
      'gradle-plugins',
      `${id}.properties`,
    ),
    `implementation-class=${className}\n`,
  );
  await writeFile(
    join(
      folder,
      `${className}.java`,
    ),
    `public class ${className} implements org.gradle.api.Plugin<Object> {
  public void apply(Object target) {
    System.out.println("applied ${id}");
  }
}
`,
  );
  /**
   The compile, against every library of the distribution.
   */
  const compiled = await run({
    file: 'javac',
    args: [
      '--release',
      '17',
      '-d',
      classes,
      '-classpath',
      join(
        dirname(dirname(program,),),
        'lib',
        '*',
      ),
      `${className}.java`,
    ],
    cwd: folder,
    environment: {},
  },);
  if (!compiled.passed) throw new Error(`javac refused the stand-in plugin: ${compiled.output}`,);
  /**
   The packing.
   */
  const packed = await run({
    file: 'jar',
    args: [
      '--create',
      '--file',
      `${className}.jar`,
      '-C',
      classes,
      '.',
    ],
    cwd: folder,
    environment: {},
  },);
  if (!packed.passed) throw new Error(`jar refused the stand-in plugin: ${packed.output}`,);
  return await readFile(join(
    folder,
    `${className}.jar`,
  ),);
}

/**
 What the two stand-in sites hold. The second also holds a library the first does not, `test.standin:newer`, as Maven
 Central holds a release its copy has not taken over yet.

 @param folder - where to work

 @param program - the `gradle` program

 @returns the files of each site by path, and how long the dependency's file is

 @example
 ```ts
 await standInLibraries({ folder, program, });
 ```
 */
export async function standInLibraries({
  folder,
  program,
}: {
  readonly folder: string;
  readonly program: string;
},): Promise<{
  readonly first: ReadonlyMap<string, Buffer>;
  readonly second: ReadonlyMap<string, Buffer>;
  readonly libraryBytes: number;
}> {
  /**
   The plugin the settings file applies.
   */
  const settingsPlugin = await pluginJar({
    folder,
    program,
    id: 'test.standin.settingsplugin',
    className: 'StandinSettingsPlugin',
  },);
  /**
   The plugin the build file applies, which also serves as the plain dependency.
   */
  const projectPlugin = await pluginJar({
    folder,
    program,
    id: 'test.standin.plugin',
    className: 'StandinPlugin',
  },);
  /**
   One entry for each file of one library.

   @param artifact - name of the library

   @param jar - its packed classes

   @returns the entries
   */
  function library({
    artifact,
    jar,
  }: {
    readonly artifact: string;
    readonly jar: Buffer;
  },): ReadonlyArray<readonly [string, Buffer]> {
    return [
      [
        pathOf({
          group: 'test.standin',
          artifact,
          ending: 'pom',
        },),
        pomOf({
          group: 'test.standin',
          artifact,
          rest: '',
        },),
      ],
      [
        pathOf({
          group: 'test.standin',
          artifact,
          ending: 'jar',
        },),
        jar,
      ],
    ];
  }
  /**
   The descriptor Gradle looks a plugin id up by, which points at the library holding the plugin.

   @param id - the plugin id

   @param artifact - the library that holds it

   @returns the entry
   */
  function marker({
    id,
    artifact,
  }: {
    readonly id: string;
    readonly artifact: string;
  },): readonly [string, Buffer] {
    return [
      pathOf({
        group: id,
        artifact: `${id}.gradle.plugin`,
        ending: 'pom',
      },),
      pomOf({
        group: id,
        artifact: `${id}.gradle.plugin`,
        rest: `<packaging>pom</packaging><dependencies><dependency><groupId>test.standin</groupId><artifactId>${artifact}</artifactId><version>1.0</version></dependency></dependencies>`,
      },),
    ];
  }
  /**
   What both sites hold.
   */
  const shared = [
    ...library({
      artifact: 'lib',
      jar: projectPlugin,
    },),
    ...library({
      artifact: 'plugin-impl',
      jar: projectPlugin,
    },),
    ...library({
      artifact: 'settings-impl',
      jar: settingsPlugin,
    },),
    marker({
      id: 'test.standin.plugin',
      artifact: 'plugin-impl',
    },),
    marker({
      id: 'test.standin.settingsplugin',
      artifact: 'settings-impl',
    },),
  ];
  return {
    first: new Map(shared,),
    second: new Map([
      ...shared,
      ...library({
        artifact: 'newer',
        jar: projectPlugin,
      },),
    ],),
    libraryBytes: projectPlugin.length,
  };
}

/**
 Writes the stand-in build. Every repository it declares is the first site; the script under test brings the second.

 @param folder - folder of the build

 @param address - the first site's address

 @example
 ```ts
 await writeStandInBuild({ folder, address: site.address, });
 ```
 */
export async function writeStandInBuild({
  folder,
  address,
}: {
  readonly folder: string;
  readonly address: string;
},): Promise<void> {
  /**
   The declaration of the one repository, as each block of the build writes it.
   */
  const repository = `maven {
            url = uri("${address}")
            isAllowInsecureProtocol = true
        }`;
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'settings.gradle.kts',
    ),
    `pluginManagement {
    if (System.getProperty("standin.withoutScript") == null) apply(from = "${SCRIPT}")
    repositories {
        ${repository}
    }
}
plugins { id("test.standin.settingsplugin") version "1.0" }
dependencyResolutionManagement {
    repositories {
        ${repository}
    }
}
rootProject.name = "stand-in"
`,
  );
  await writeFile(
    join(
      folder,
      'build.gradle.kts',
    ),
    `buildscript {
    repositories {
        ${repository}
    }
    dependencies { classpath("test.standin:lib:1.0") }
}
plugins { id("test.standin.plugin") version "1.0" }
val standin by configurations.creating
dependencies {
    standin("test.standin:lib:1.0")
    System.getProperty("standin.alsoAsk")?.let { standin(it) }
}
tasks.register("resolve") {
    val files = standin
    doLast { println("resolved=" + files.files.map { it.name + ":" + it.length() }.sorted()) }
}
`,
  );
}

/**
 The Java settings every stand-in build runs under: where the two sites are, and how long to wait for one.

 @param sites - the two sites' addresses, the one asked first first

 @returns the arguments

 @example
 ```ts
 siteArgumentsOf(['http://127.0.0.1:1/', 'http://127.0.0.1:2/']);
 ```
 */
export function siteArgumentsOf(sites: readonly string[],): readonly string[] {
  return [
    `-Dmonochromatic.librarySites=${sites.join(',',)}`,
    `-Dorg.gradle.internal.http.socketTimeout=${String(SITE_TIMEOUT_MILLISECONDS,)}`,
    `-Dorg.gradle.internal.http.connectionTimeout=${String(SITE_TIMEOUT_MILLISECONDS,)}`,
  ];
}
