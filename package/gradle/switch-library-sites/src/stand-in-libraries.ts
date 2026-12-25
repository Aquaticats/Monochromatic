/**
 The libraries the stand-in sites hold: two small plugins compiled on the spot, and the descriptors that name them.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  jdkProgram,
  run,
} from './gradle-of-a-build.ts';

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
    file: jdkProgram('javac',),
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
    file: jdkProgram('jar',),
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
},): ReadonlyMap<string, Buffer> {
  return new Map()
    .set(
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
    )
    .set(
    pathOf({
      group: 'test.standin',
      artifact,
      ending: 'jar',
    },),
    jar,
    );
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
},): readonly [
  string,
  Buffer
] {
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
