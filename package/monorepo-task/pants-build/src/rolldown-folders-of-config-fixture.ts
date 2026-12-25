/**
 Reads the folders a committed Rolldown configuration writes, for the BUILD guards that compare those folders with the
 `files` lists and build steps of their tasks.

 @module
 */

//region Constants

/**
 Shared Rolldown configurations a package re-exports, and the folder each writes.
 */
const SHARED_ROLLDOWN_FOLDERS = [
  [
    'config-rolldown/.node.ts\'',
    'dist/final/node',
  ],
  [
    'config-rolldown/.client.ts\'',
    'dist/client',
  ],
  [
    'config-rolldown/.ts\'',
    'dist/final/neutral',
  ],
] as const;

//endregion Constants

//region Reading a configuration

/**
 Every value one configuration names after an opening, in source order.

 @param text - source text

 @param openings - what may stand before the opening quote

 @returns each value, or none
 */
function quotedAllAfter({
  text,
  openings,
}: {
  readonly text: string;
  readonly openings: readonly string[];
},): readonly string[] {
  /**
   Values found so far, in source order.
   */
  const values: string[] = [];
  for (const opening of openings) {
    /**
     Where the next opening is looked for.
     */
    let from = 0;
    while (from < text.length) {
      /**
       Position of the next opening.
       */
      const openedAt = text.indexOf(
        opening,
        from,
      );
      if (openedAt === (-1)) break;
      /**
       Text from the value's first character on.
       */
      const rest = text.slice(openedAt + opening.length,);
      values.push(rest.slice(
        0,
        rest.indexOf('\'',),
      ),);
      from = openedAt + opening.length;
    }
  }
  return values;
}

/**
 The folder a configuration joins to the one a whole build collects in, however the call is laid out.

 @param config - configuration's text

 @returns the folder's name, or nothing when it joins none
 */
function folderInTheCollectedOne(config: string,): string {
  /**
   The arguments of each `join` call that start with the collected folder.
   */
  const arguments_ = config.split('join(',)
    .map(function withoutLeadingSpace(part,) {
      return part.trimStart();
    },)
    .find(function joinsTheCollectedFolder(part,) {
      return part.startsWith('ELECTRON_BUILD_FOLDER,',);
    },);
  if (arguments_ === undefined) return '';
  /**
   The text between the next pair of quotes.
   */
  const [, folder = '',] = arguments_.split('\'',);
  return folder;
}

/**
 Folders a Rolldown configuration writes, from its own `outputDir` or `dir` values, else from the shared
 configuration it re-exports.

 @param config - configuration's text

 @param path - configuration's repository-relative path, for the message

 @returns folders relative to the package, with none repeated

 @throws Error when neither says where the build writes

 @example
 ```ts
 rolldownFoldersOf({ config: "outputDir: 'bundle/node'", path: 'package/a/b/rolldown.node.config.ts' });
 ```
 */
export function rolldownFoldersOf({
  config,
  path,
}: {
  readonly config: string;
  readonly path: string;
},): readonly string[] {
  /**
   Folders the configuration names itself.
   */
  const named = quotedAllAfter({
    text: config,
    openings: [
      'outputDir: \'',
      'dir: \'',
    ],
  },);
  if (named.length > 0) return [...new Set(named,),];
  /**
   Folder it names inside the folder a whole build collects in, which is `dist/` for a step run by itself.
   */
  const collected = folderInTheCollectedOne(config,);
  if (collected !== '') return [`dist/${collected}`,];
  /**
   The shared configuration it re-exports.
   */
  const shared = SHARED_ROLLDOWN_FOLDERS.find(function reExported([specifier,],) {
    return config.includes(specifier,);
  },);
  if (shared === undefined) throw new Error(`${path} does not say which folder its build writes`,);
  return [shared[1],];
}

//endregion Reading a configuration
