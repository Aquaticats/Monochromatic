/**
 Writes the text of a made-up pnpm lockfile, with the tables and the layout pnpm writes, for tests of the sandbox setup.

 @module
 */

/**
 One package of the made-up lockfile.
 */
export type LockedPackage = {
  /**
   Snapshot key, as `name@version`.
   */
  readonly key: string;

  /**
   Dependencies of the snapshot: name to version, key of an alias, or `link:` path.
   */
  readonly dependencies?: Readonly<Record<string, string>>;

  /**
   Integrity recorded for the package, to make two lockfiles differ there.
   */
  readonly integrity?: string;
};

/**
 Quotes a key as pnpm does.

 @param key - name or snapshot key

 @returns the key as written

 @example
 ```ts
 written('@types/node');
 ```
 */
function written(key: string,): string {
  return key.startsWith('@',) ? `'${key}'` : key;
}

/**
 Text of a lockfile with the tables pnpm writes.

 @param importers - each importer's dependencies, name to version

 @param locked - packages of the lockfile

 @returns lockfile text

 @example
 ```ts
 lockfileText({ importers: { '.': { pkg: '1.0.0', }, }, locked: [{ key: 'pkg@1.0.0', },], });
 ```
 */
export function lockfileText({
  importers,
  locked,
}: {
  readonly importers: Readonly<Record<string, Readonly<Record<string, string>>>>;
  readonly locked: readonly LockedPackage[];
},): string {
  return [
    "lockfileVersion: '9.0'",
    '',
    'importers:',
    '',
    ...Object.entries(importers,)
      .flatMap(function importerLines([importer, dependencies,]: readonly [
        string,
        Readonly<Record<string, string>>,
      ],): readonly string[] {
        return [
          `  ${importer}:`,
          '    dependencies:',
          ...Object.entries(dependencies,)
            .flatMap(function dependencyLines([name, version,]: readonly [
              string,
              string,
            ],): readonly string[] {
              return [
                `      ${written(name,)}:`,
                `        specifier: ${version}`,
                `        version: ${version}`,
              ];
            },),
        ];
      },),
    '',
    'packages:',
    '',
    ...locked.flatMap(function packageLines({
      key,
      integrity = 'sha512-made-up',
    },): readonly string[] {
      return [
        `  ${written(key,)}:`,
        `    resolution: {integrity: ${integrity}}`,
        '',
      ];
    },),
    'snapshots:',
    '',
    ...locked.flatMap(function snapshotLines({
      key,
      dependencies,
    },): readonly string[] {
      if (dependencies === undefined) {
        return [
          `  ${written(key,)}: {}`,
          '',
        ];
      }
      return [
        `  ${written(key,)}:`,
        '    dependencies:',
        ...Object.entries(dependencies,)
          .map(function dependencyLine([name, version,]: readonly [
            string,
            string,
          ],): string {
            return `      ${written(name,)}: ${version}`;
          },),
        '',
      ];
    },),
  ].join('\n',);
}
