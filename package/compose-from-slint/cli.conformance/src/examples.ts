/**
 Finds example folders, reads their case files and resolves the Slint and Compose files they draw.
 */

import {
  readFile,
  readdir,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  parse,
  relative,
  resolve,
} from 'node:path';


import type {
  CaseFile,
} from './measurement.ts';

/**
 Default window width when a case file names none.
 */
const DEFAULT_WINDOW_WIDTH = 320;

/**
 Default window height when a case file names none.
 */
const DEFAULT_WINDOW_HEIGHT = 160;

/**
 One discovered example: its case file, resolved paths and source text.
 */
export type Example = {
  /**
   Folder name under an examples root.
   */
  readonly name: string;
  /**
   Folder holding the example files.
   */
  readonly directory: string;
  /**
   Absolute path to the Slint source.
   */
  readonly slintPath: string;
  /**
   Absolute path to the Slint source the Compose window is generated from.
   */
  readonly generatorSlintPath: string;
  /**
   Absolute path to the Compose Kotlin source.
   */
  readonly kotlinPath: string;
  /**
   Parsed case file.
   */
  readonly caseFile: CaseFile;
  /**
   Slint source path as shown in failure lines.
   */
  readonly slintDisplayPath: string;
};

/**
 Case file fields as JSON may hold them; `entry` is checked after parsing.
 */
type CaseFileFields = {
  /**
   Exported Slint component to draw.
   */
  readonly component?: string;
  /**
   Width of the window in logical pixels.
   */
  readonly width?: number;
  /**
   Height of the window in logical pixels.
   */
  readonly height?: number;
  /**
   Whether the example asks for right-to-left as an extra set of variants.
   */
  readonly rtl?: boolean;
  /**
   Slint source, relative to the case file.
   */
  readonly slint?: string;
  /**
   Slint source the Compose window is generated from, when it differs from the drawn Slint wrapper.
   */
  readonly generateSlint?: string;
  /**
   Exported Slint component the Compose window is generated for.
   */
  readonly generateComponent?: string;
  /**
   Whether the Compose window Kotlin is generated from the Slint file by compose-from-slint.
   */
  readonly generated?: boolean;
  /**
   Variant names this case file asks for, or undefined for every variant.
   */
  readonly variants?: readonly string[];
  /**
   Slint language edition the viewer uses, or undefined for its default.
   */
  readonly edition?: string;
  /**
   Experimental Slint features this case enables, or undefined for none.
   */
  readonly experimentalFeatures?: readonly string[];
  /**
   Compose file, relative to the case file.
   */
  readonly kotlin?: string;
  /**
   Name in the Compose example registry.
   */
  readonly entry?: string;
  /**
   Optional state the example asks the bench to put the screen into before drawing.
   */
  readonly state?: {
    /**
     The asked state.
     */
    readonly kind: 'pressed' | 'hovered' | 'focused';
    /**
     Named element the state is applied to.
     */
    readonly element: string;
  };
};

/**
 Tells whether a path exists without throwing on absence.

 @param path - path to check

 @returns whether the path exists

 @example
 ```ts
 await pathExists('/repo/package.json');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  return await stat(
    path,
    { throwIfNoEntry: false, },
  ) !== undefined;
}

/**
 Finds the exported component name in a Slint file, when no case file names it.

 @param source - the Slint source

 @returns the first exported component name

 @throws Error when the source exports no component

 @example
 ```ts
 firstExportedComponent('export component Hello inherits Window {}'); // 'Hello'
 ```
 */
function firstExportedComponent(source: string,): string {
  /**
   Opening words of a component export.
   */
  const marker = 'export component ';
  /**
   Offset of the first component export.
   */
  const start = source.indexOf(marker,);
  if (start === (-1)) throw new Error('Slint source names no exported component',);
  /**
   Offset where the component name starts.
   */
  const nameStart = start + marker.length;
  /**
   Remaining source after the export keywords.
   */
  const rest = source.slice(nameStart,);
  /* oxlint-disable no-restricted-syntax/no-regex -- fixed Slint identifier grammar over one short source; anchored linear match */
  /**
   Matched component identifier at the start of the rest.
   */
  const name = /^[A-Za-z_][A-Za-z0-9_]*/u.exec(rest,);
  /* oxlint-enable no-restricted-syntax/no-regex */
  if (name === null) throw new Error('Slint source names no exported component',);
  return name[0];
}

/**
 Reads one example folder's case file and resolves its files.

 @param directory - the folder holding the example

 @param name - the example name

 @returns the example, ready to draw

 @throws Error when the case or a named file is missing

 @example
 ```ts
 await readExample({ directory: '/repo/package/compose-from-slint/cli.conformance/examples/right', name: 'right' });
 ```
 */
export async function readExample({
  directory,
  name,
}: {
  readonly directory: string;
  readonly name: string;
},): Promise<Example> {
  /**
   Path to the example's case file.
   */
  const casePath = join(
    directory,
    'case.json',
  );
  /**
   Path to the example's default Slint file.
   */
  const defaultSlint = join(
    directory,
    `${name}.slint`,
  );
  if ((!(await pathExists(casePath,))) && (!(await pathExists(defaultSlint,)))) {
    throw new Error(`example ${directory} has neither case.json nor ${name}.slint`,);
  }
  /* oxlint-disable typescript/no-unsafe-type-assertion -- JSON.parse returns any; every field is checked as it is used below. */
  /**
   Parsed case fields, or none when the folder has no case file.
   */
  const caseFields: CaseFileFields = await pathExists(casePath,)
    ? JSON.parse(await readFile(
      casePath,
      'utf8',
    ),) as CaseFileFields
    : {};
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  /**
   Absolute path to the Slint source.
   */
  const slintPath = resolve(
    directory,
    caseFields.slint ?? `${name}.slint`,
  );
  if (!(await pathExists(slintPath,))) {
    throw new Error(`example ${name} names a Slint file that is not there: ${slintPath}`,);
  }
  /**
   Absolute path to the Slint source the Compose window is generated from.
   */
  const generatorSlintPath = caseFields.generateSlint === undefined
    ? slintPath
    : resolve(
      directory,
      caseFields.generateSlint,
    );
  if (!(await pathExists(generatorSlintPath,))) {
    throw new Error(`example ${name} names a generator Slint file that is not there: ${generatorSlintPath}`,);
  }
  /**
   Absolute path to the Compose Kotlin source.
   */
  const kotlinPath = resolve(
    directory,
    caseFields.kotlin ?? `${name}.kt`,
  );
  if (!(await pathExists(kotlinPath,))) {
    throw new Error(`example ${name} has no Compose Kotlin beside it: ${kotlinPath}`,);
  }
  /**
   Slint source text.
   */
  const slintSource = await readFile(
    slintPath,
    'utf8',
  );
  /**
   Component name to draw.
   */
  const component = caseFields.component ?? firstExportedComponent(slintSource,);
  if (caseFields.entry === undefined) {
    throw new Error(`example ${name} needs an entry in its case file, naming the Compose screen that draws it`,);
  }
  /**
   Slint path relative to the caller's folder, or absolute when outside it.
   */
  const display = relative(
    process.cwd(),
    slintPath,
  );
  return {
    name,
    directory,
    slintPath,
    generatorSlintPath,
    kotlinPath,
    caseFile: {
      component,
      width: caseFields.width ?? DEFAULT_WINDOW_WIDTH,
      height: caseFields.height ?? DEFAULT_WINDOW_HEIGHT,
      rtl: caseFields.rtl ?? false,
      entry: caseFields.entry,
      ...(caseFields.state === undefined ? {} : { state: caseFields.state, }),
      ...(caseFields.generated === true ? { generated: true, } : {}),
      ...(caseFields.variants === undefined ? {} : { variants: caseFields.variants, }),
      ...(caseFields.edition === undefined ? {} : { edition: caseFields.edition, }),
      ...(caseFields.experimentalFeatures === undefined ? {} : { experimentalFeatures: caseFields.experimentalFeatures, }),
      ...(caseFields.generateSlint === undefined ? {} : { generateSlint: caseFields.generateSlint, }),
      ...(caseFields.generateComponent === undefined ? {} : { generateComponent: caseFields.generateComponent, }),
    },
    slintDisplayPath: display.startsWith('..',) ? slintPath : display,
  };
}

/**
 Lists examples under one root folder: every child folder holding a case, or the root itself when it is one.

 @param roots - example and fixture directories

 @returns examples sorted by name

 @throws Error when two roots give one example the same name, or a root holds no example

 @example
 ```ts
 await discoverExamples(['/repo/package/compose-from-slint/cli.conformance/examples']);
 ```
 */
export async function discoverExamples(roots: readonly string[],): Promise<Example[]> {
  /**
   Examples found in all roots.
   */
  const examples: Example[] = [];
  /**
   Names already taken, so a collision is told rather than overwritten.
   */
  const names = new Set<string>();
  /* oxlint-disable eslint/no-await-in-loop -- roots are walked in argument order so duplicate names fail at the first root that repeats. */
  for (const root of roots) {
    /**
     Folder names to inspect below this root.
     */
    const folders: {
      readonly directory: string;
      readonly name: string
    }[] = [];
    if (root.endsWith('.slint',)) {
      folders.push({
        directory: dirname(root,),
        name: parse(root,)
          .name,
      },);
    } else if (await pathExists(join(
      root,
      'case.json',
    ),) || await pathExists(join(
      root,
      `${parse(root,)
        .name}.slint`,
    ),)) {
      folders.push({
        directory: root,
        name: parse(root,)
          .name,
      },);
    } else {
      /**
       Directory entries under this root.
       */
      const entries = await readdir(
        root,
        { withFileTypes: true, },
      );
      for (const entry of entries) {
        if (entry.isDirectory()) {
          folders.push({
            directory: join(
              root,
              entry.name,
            ),
            name: entry.name,
          },);
        }
      }
    }
    folders.sort(function byName(
      a,
      b,
    ) {
      return a.name
        .localeCompare(b.name,);
    },);
    for (const folder of folders) {
      /**
       Whether this folder holds a case file or a default Slint file.
       */
      const hasCase = await pathExists(join(
        folder.directory,
        'case.json',
      ),)
        || await pathExists(join(
          folder.directory,
          `${folder.name}.slint`,
        ),);
      if (!hasCase) continue;
      if (names.has(folder.name,)) {
        throw new Error(`two examples are named ${folder.name}; give one folder another name`,);
      }
      names.add(folder.name,);
      examples.push(await readExample({
        directory: folder.directory,
        name: folder.name,
      },),);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return examples;
}
