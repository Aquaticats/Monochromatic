/**
 What a package's manifests say, as far as the package test kinds check reads them: `package.json`, `Cargo.toml` and the
 package's own statement in `package-kind.json`.

 @module
 */

import { posix, } from 'node:path';

//region Shapes

/**
 The file in which a package states what its manifests cannot.
 */
export const STATEMENT_FILE = 'package-kind.json';

/**
 What a package may state it also is.
 */
export const STATED_KINDS = [
  'command',
  'plugin-or-server',
  'web-page',
  'reads-text',
] as const;

/**
 A kind a package states.
 */
export type StatedKind = typeof STATED_KINDS[number];

/**
 A package's own statement.
 */
export type PackageStatement = {
  /**
   The kinds its manifests do not show.
   */
  readonly alsoIs: readonly string[];
  /**
   Its test files that give it large or hostile input, from the package folder.
   */
  readonly largeOrHostileInputTests: readonly string[];
};

/**
 What the check reads from one `Cargo.toml`.
 */
export type CargoManifest = {
  /**
   The package name, empty for a workspace without one.
   */
  readonly name: string;
  /**
   The library's root when the manifest names one, empty otherwise.
   */
  readonly libraryPath: string;
  /**
   The binaries it declares.
   */
  readonly binaries: readonly {
    readonly name: string;
    readonly path: string;
  }[];
  /**
   The integration tests it declares.
   */
  readonly tests: readonly {
    readonly name: string;
    readonly path: string;
  }[];
  /**
   Whether cargo finds binaries by itself.
   */
  readonly findsBinaries: boolean;
  /**
   Whether cargo finds integration tests by itself.
   */
  readonly findsTests: boolean;
  /**
   The crates it depends on to build, not to test.
   */
  readonly dependencies: readonly string[];
};

/**
 What the check reads from one `package.json`.
 */
export type NodeManifest = {
  /**
   The package name.
   */
  readonly name: string;
  /**
   Each command with its path.
   */
  readonly bins: Readonly<Record<string, string>>;
  /**
   Each command with the path the published package names.
   */
  readonly publishedBins: Readonly<Record<string, string>>;
  /**
   Each export subpath with every path it names.
   */
  readonly exports: Readonly<Record<string, readonly string[]>>;
  /**
   The Pi extension entries it ships.
   */
  readonly piExtensions: readonly string[];
  /**
   The packages it depends on to run.
   */
  readonly dependencies: readonly string[];
};

//endregion Shapes

//region package.json

/**
 Whether a parsed value is an object with named fields.

 @param value - the parsed value

 @returns true for a plain object

 @example
 ```ts
 isRecord({}); // true
 ```
 */
export function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Every string inside a parsed value, however deeply its conditions nest.

 @param value - an export target

 @returns the strings

 @example
 ```ts
 stringsInside({ import: './a.mjs' }); // ['./a.mjs']
 ```
 */
function stringsInside(value: unknown,): readonly string[] {
  /**
   The values still to read, and the strings found.
   */
  const state = {
    queue: [value,] as unknown[],
    found: [] as string[],
  };
  while (state.queue
    .length
    > 0) {
    /**
     The next value.
     */
    const next = state.queue
      .pop();
    if ((typeof next) === 'string') state.found
      .push(next,);
    else if (isRecord(next,)) state.queue
      .push(...Object.values(next,),);
    else if (Array.isArray(next,)) {
      /**
       The array's items.
       */
      const items: readonly unknown[] = next;
      state.queue
        .push(...items,);
    }
  }
  return state.found;
}

/**
 A path of a manifest as a path from the package folder.

 @param path - a path that may begin with `./`

 @returns the normalized path

 @example
 ```ts
 fromPackageFolder('./src/a.ts'); // 'src/a.ts'
 ```
 */
export function fromPackageFolder(path: string,): string {
  return posix.normalize(path,);
}

/**
 What one `package.json` says.

 @param text - the file's text

 @returns the fields the check reads

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 nodeManifestOf({ text: '{"name":"a"}' });
 ```
 */
export function nodeManifestOf({ text, }: { readonly text: string; },): NodeManifest {
  /**
   The parsed manifest.
   */
  const parsed: unknown = JSON.parse(text,);
  /**
   Its fields.
   */
  const fields = isRecord(parsed,) ? parsed : {};
  /**
   The package name.
   */
  const name = (typeof fields.name) === 'string' ? fields.name : '';
  /**
   A `bin` field as a path by command: one path stands for the package's own name.

   @param value - the field

   @returns each command's path

   @example
   ```ts
   binsOf('./a.ts');
   ```
   */
  function binsOf(value: unknown,): Readonly<Record<string, string>> {
    /**
     The field as a name for each path.
     */
    const bin = (typeof value) === 'string'
      ? { [name.slice(name.lastIndexOf('/',) + 1,)]: value, }
      : (isRecord(value,) ? value : {});
    return Object.fromEntries(Object.entries(bin,)
      .map(function asPath([command, path,],): [
        string,
        string,
      ] {
        return [
          command,
          fromPackageFolder(String(path,),),
        ];
      },),);
  }
  /**
   The `publishConfig` field.
   */
  const publishConfig = isRecord(fields.publishConfig,) ? fields.publishConfig : {};
  /**
   The `exports` field, a string or conditions standing for the package's own entry.
   */
  const exported = (isRecord(fields.exports,)
    && Object.keys(fields.exports,)
      .some(function isSubpath(key,): boolean {
        return key.startsWith('.',);
      },))
    ? fields.exports
    : { '.': fields.exports ?? fields.main, };
  /**
   The `pi` field.
   */
  const pi = isRecord(fields.pi,) ? fields.pi : {};
  return {
    name,
    bins: binsOf(fields.bin,),
    publishedBins: binsOf(publishConfig.bin,),
    exports: Object.fromEntries(Object.entries(exported,)
      .map(function asPaths([subpath, target,],): [
        string,
        readonly string[],
      ] {
        return [
          subpath,
          stringsInside(target,)
            .map(fromPackageFolder,),
        ];
      },),),
    piExtensions: stringsInside(pi.extensions,)
      .map(fromPackageFolder,),
    dependencies: Object.keys(isRecord(fields.dependencies,) ? fields.dependencies : {},),
  };
}

//endregion package.json

//region Cargo.toml

/**
 The text between the quotes of a TOML value, or the value itself without quotes.

 @param value - the text after `=`

 @returns the value

 @example
 ```ts
 tomlValueOf(' "a" '); // 'a'
 ```
 */
function tomlValueOf(value: string,): string {
  /**
   The value without surrounding space.
   */
  const trimmed = value.trim();
  if (!trimmed.startsWith('"',)) return trimmed;
  return trimmed.slice(
    1,
    trimmed.indexOf(
      '"',
      1,
    ),
  );
}

/**
 What one `Cargo.toml` says, read line by line: its section headers and the keys that name targets and dependencies.

 @param text - the file's text

 @returns the fields the check reads

 @example
 ```ts
 cargoManifestOf({ text: '[package]\nname = "a"\n' });
 ```
 */
export function cargoManifestOf({ text, }: { readonly text: string; },): CargoManifest {
  /**
   The section being read and what has been found.
   */
  const state = {
    section: '',
    name: '',
    libraryPath: '',
    binaries: [] as {
      name: string;
      path: string
    }[],
    tests: [] as {
      name: string;
      path: string
    }[],
    findsBinaries: true,
    findsTests: true,
    dependencies: [] as string[],
  };
  for (const line of text.split('\n',)) {
    /**
     The line without surrounding space.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      state.section = trimmed.slice(
        0,
        trimmed.lastIndexOf(']',) + 1,
      );
      if (state.section === '[[bin]]') state.binaries
        .push({
          name: '',
          path: '',
        },);
      if (state.section === '[[test]]') state.tests
        .push({
          name: '',
          path: '',
        },);
      /**
       A dependency written as its own table.
       */
      const tableAt = state.section
        .indexOf('dependencies.',);
      if ((tableAt !== (-1)) && (!state.section
        .includes('dev-dependencies',))) state.dependencies
          .push(state.section
            .slice(
            tableAt + 'dependencies.'.length,
            -1,
            ),);
      continue;
    }
    /**
     Where the key ends.
     */
    const equalsAt = trimmed.indexOf('=',);
    if ((equalsAt === (-1)) || trimmed.startsWith('#',)) continue;
    /**
     The key before any dotted part.
     */
    const [key,] = trimmed.slice(
      0,
      equalsAt,
    )
      .trim()
      .split('.',);
    /**
     The value as text.
     */
    const value = tomlValueOf(trimmed.slice(equalsAt + 1,),);
    if (state.section === '[package]') {
      if (key === 'name') state.name = value;
      if (key === 'autobins') state.findsBinaries = value !== 'false';
      if (key === 'autotests') state.findsTests = value !== 'false';
    }
    else if ((state.section === '[lib]') && (key === 'path')) state.libraryPath = value;
    else if ((state.section === '[[bin]]') || (state.section === '[[test]]')) {
      /**
       The target being declared.
       */
      const target = (state.section === '[[bin]]' ? state.binaries : state.tests).at(-1,);
      if ((target !== undefined) && (key === 'name')) target.name = value;
      if ((target !== undefined) && (key === 'path')) target.path = value;
    }
    else if (state.section
      .endsWith('dependencies]',)
      && (!state.section
        .includes('dev-dependencies',))
      && (!state.section
        .startsWith('[workspace',))) state.dependencies
          .push(key ?? '',);
  }
  return {
    name: state.name,
    libraryPath: state.libraryPath,
    binaries: state.binaries,
    tests: state.tests,
    findsBinaries: state.findsBinaries,
    findsTests: state.findsTests,
    dependencies: state.dependencies,
  };
}

//endregion Cargo.toml

//region The package's statement

/**
 A package's statement file, refused when it says anything the check does not know, so a misspelling is never silent.

 @param text - the file's text

 @returns the statement

 @throws Error naming what the file says that the check does not know

 @example
 ```ts
 packageStatementOf({ text: '{"alsoIs":["reads-text"]}' });
 ```
 */
export function packageStatementOf({ text, }: { readonly text: string; },): PackageStatement {
  /**
   The parsed statement.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) throw new Error('it holds no object',);
  /**
   The two lists the file may hold.
   */
  const lists = Object.fromEntries([
    'alsoIs',
    'largeOrHostileInputTests',
  ].map(function listUnder(field,): [
    string,
    readonly string[],
  ] {
    /**
     The field's value, an empty list when absent.
     */
    const value = parsed[field] ?? [];
    /**
     The field's items.
     */
    const items: readonly unknown[] = Array.isArray(value,) ? value : [value,];
    /**
     Those that are texts.
     */
    const texts = items.filter(function isText(entry: unknown,): entry is string {
      return (typeof entry) === 'string';
    },);
    if (texts.length !== items.length) throw new Error(`${field} is not a list of texts`,);
    return [
      field,
      texts,
    ];
  },),);
  /**
   Fields and kinds the check does not know.
   */
  const unknown = [
    ...Object.keys(parsed,)
      .filter(function isUnknownField(field,): boolean {
        return !(field in lists);
      },),
    ...(lists.alsoIs ?? []).filter(function isUnknownKind(kind,): boolean {
      return !(STATED_KINDS as readonly string[]).includes(kind,);
    },),
  ];
  if (unknown.length > 0) throw new Error(`it says ${unknown.join(', ',)}, which the check does not know`,);
  return {
    alsoIs: lists.alsoIs ?? [],
    largeOrHostileInputTests: lists.largeOrHostileInputTests ?? [],
  };
}

//endregion The package's statement
