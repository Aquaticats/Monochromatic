/**
 What the installed Pi says for the route, read through the module the plugin
 serving it carries.

 Node resolves a package's exports map against the importing file's URL, so a
 package that declares no Pi dependency cannot resolve Pi's subpaths from its
 own tree. The plugin that serves this route is where the workspace installs Pi,
 so its `src/installed-pi-facts.ts` makes both reads and this module narrows the
 answer. One plain line stands for every way that read can fail
 (`InstalledPiUnreadableError`), because a failed build is read by a person
 looking for the next command. @module
 */

import { fileURLToPath, } from 'node:url';

import { isRecord, } from '../is-record.ts';

//region Public API

/**
 Directory of the plugin whose install carries the Pi this build reads.

 The path is the whole coupling: this package declares no Pi dependency of its
 own (`README.md`, "Pi dependency trust"), so the build reads the Pi installed
 for the plugin that serves the same route.
 */
export const PI_PLUGIN_DIRECTORY: URL = new URL(
  '../../../../pi-plugin/qwen-token-plan-individual/',
  import.meta.url,
);

/**
 The module in that plugin that reads Pi, imported by absolute path so its own
 bare imports resolve from the plugin's install.
 */
export const PI_FACTS_READER_FILE: URL = new URL(
  'src/installed-pi-facts.ts',
  PI_PLUGIN_DIRECTORY,
);

/**
 The installed Pi could not answer: it is not installed where the build looks,
 the export or the module it is read from has moved, or what came back is not
 the shape this read needs.

 Its message is one line, because it is what a failed build prints.
 */
export class InstalledPiUnreadableError extends Error {
  /**
   Build one unreadable-install failure, keeping the thrown value as its cause
   so a reader who needs the failure's own words still finds them on the error.

   The message itself is the one line a failed build prints, which is why it
   never carries the cause's text (`QwenTokenPlanListingError` in
   `src/fetch-listing.ts` states the same choice for the listing transport).

   @param message - one line naming what was read and what to run

   @param options - the thrown value preserved as `cause`
   */
  constructor(
    message: string,
    options?: { readonly cause?: unknown; },
  ) {
    super(
      message,
      options,
    );
    this.name = 'InstalledPiUnreadableError';
  }
}

/**
 Window and output cap Pi gives a model that declares neither limit.
 */
export type PiDefaultModelLimits = {
  readonly contextWindow: number;
  readonly maxTokens: number;
};

/**
 Everything the build takes from the installed Pi, narrowed to plain data so no
 Pi type reaches this package's declarations.

 @example
 ```ts
 const { installedPiVersion, catalogRows, defaultLimits } = await readInstalledPiFacts({
   scratchDirectory: '/path/to/an/ignored/folder',
 });
 ```
 */
export type InstalledPiFacts = {
  readonly installedPiVersion: string;
  readonly catalogSpecifier: string;
  readonly catalogRows: Readonly<Record<string, unknown>>;
  readonly defaultLimits: PiDefaultModelLimits;
};

//endregion Public API

//region Narrowing the answer

/**
 The plugin's read as this package calls it: one input carrying the folder the
 read may work in, and whatever the read answered.
 */
type QwenPiFactsReader = (options: {
  readonly scratchDirectory: string;
},) => unknown;

/**
 The plugin's read, or the failure that names the module which lacks it.

 @param reader - the plugin's reader module namespace

 @returns the read, callable without a cast

 @throws InstalledPiUnreadableError when the module exports no read
 */
function readableRead({
  reader,
  readerFile,
}: {
  readonly reader: Readonly<Record<string, unknown>>;
  readonly readerFile: URL;
}): QwenPiFactsReader {
  /**
   The export this package calls.
   */
  const readFacts = reader.readInstalledPiFacts;
  if (!isQwenPiFactsReader(readFacts,)) {
    throw new InstalledPiUnreadableError(
      `${fileURLToPath(readerFile,)} exports no readInstalledPiFacts; the build reads Pi's Qwen catalog and default limits there`,
    );
  }
  return readFacts;
}

/**
 Whether one export is the callable this package calls: the module's namespace
 holds untyped values, and only a function can be called.

 @param value - the export read out of the reader module

 @returns `true` when the value can be called

 @example
 ```ts
 if (isQwenPiFactsReader(readFacts)) { await readFacts({ scratchDirectory: '/x' }); }
 ```
 */
function isQwenPiFactsReader(value: unknown,): value is QwenPiFactsReader {
  return (typeof value) === 'function';
}

/**
 One positive whole number Pi answered with.

 @param value - value the reader returned

 @param field - what the number is, for the failure line

 @returns the number

 @throws InstalledPiUnreadableError when it is not a positive integer
 */
function positiveIntegerOf({
  value,
  field,
}: {
  readonly value: unknown;
  readonly field: string;
}): number {
  if (
    ((typeof value) !== 'number') || (!Number.isInteger(value))
      || (value <= 0)
  ) {
    throw new InstalledPiUnreadableError(
      `the installed Pi gave no whole positive ${field} (got ${String(value,)}), so the build read no default limit`,
    );
  }
  return value;
}

//endregion Narrowing the answer

//region Calling the plugin's read

/**
 Call the plugin's read and turn whatever it threw into this package's one
 failure shape, so a failed build always prints one line naming a command to
 run, with the thrown value kept as the error's cause.

 @param readFacts - the plugin's read, narrowed to a callable by `readableRead` before the call

 @param scratchDirectory - the folder the read may work in

 @returns whatever the read answered

 @throws InstalledPiUnreadableError when the read threw

 @example
 ```ts
 const answer = await readThrough({ readFacts, scratchDirectory: '/an/ignored/folder' });
 ```
 */
async function readThrough(
  {
    readFacts,
    scratchDirectory,
  }: {
    readonly readFacts: QwenPiFactsReader;
    readonly scratchDirectory: string;
  },
): Promise<unknown> {
  try {
    return await readFacts({ scratchDirectory, },);
  }
  catch (error) {
    throw new InstalledPiUnreadableError(
      'the build could not read the installed Pi; run `pnpm install` at the repository root, then build again',
      { cause: error, },
    );
  }
}

//endregion Calling the plugin's read

//region Public API

/**
 Read what the installed Pi says for the route, through the plugin that serves
 it.

 @param scratchDirectory - folder the reader may create and remove inside

 @param readerFile - the module to read through, the plugin's own by default; a test hands a stand-in here

 @returns the catalog rows, the Pi version, and Pi's default window and cap

 @throws InstalledPiUnreadableError when the reader cannot be loaded or its
 answer is not the shape this build needs

 @example
 ```ts
 const { catalogRows, defaultLimits } = await readInstalledPiFacts({
   scratchDirectory: new URL('./.cache/generate-pi-owned-facts/', import.meta.url),
 });
 ```
 */
export async function readInstalledPiFacts({
  scratchDirectory,
  readerFile = PI_FACTS_READER_FILE,
}: {
  readonly scratchDirectory: URL;
  readonly readerFile?: URL;
}): Promise<InstalledPiFacts> {
  /**
   The reader module's namespace.
   */
  const reader = await importModule(readerFile,);
  /**
   What the plugin's own read of Pi answered.
   */
  const answer: unknown = await readThrough({
    readFacts: readableRead({
      reader,
      readerFile,
    },),
    scratchDirectory: fileURLToPath(scratchDirectory,),
  },);
  if (!isRecord(answer,)) {
    throw new InstalledPiUnreadableError(
      `${fileURLToPath(readerFile,)} returned no facts about the installed Pi`,
    );
  }
  /**
   The catalog rows Pi carries, keyed by id and unvalidated here.
   */
  const {catalogRows} = answer;
  if (!isRecord(catalogRows,)) {
    throw new InstalledPiUnreadableError(
      `the installed Pi's Qwen catalog answered with ${String(catalogRows,)}, not a row table`,
    );
  }
  /**
   The catalog module the read went through, which the generated file names.
   */
  const {catalogSpecifier} = answer;
  if (
    ((typeof catalogSpecifier) !== 'string') || (catalogSpecifier.length === 0)
  ) {
    throw new InstalledPiUnreadableError(
      `the installed Pi answered with no catalog module name (got ${String(catalogSpecifier,)}), so the build cannot record where the facts came from`,
    );
  }
  /**
   The version of Pi that answered.
   */
  const {installedPiVersion} = answer;
  if (
    ((typeof installedPiVersion) !== 'string') || (installedPiVersion.length === 0)
  ) {
    throw new InstalledPiUnreadableError(
      `the installed Pi answered with no version (got ${String(installedPiVersion,)}), so the build cannot record which Pi the facts came from`,
    );
  }
  /**
   The window and output cap Pi composes for a model that declares neither.
   */
  const limits = answer.defaultLimits;
  if (!isRecord(limits,)) {
    throw new InstalledPiUnreadableError(
      `the installed Pi answered with no default limits (got ${String(limits,)}), so the build read no default window and cap`,
    );
  }
  return {
    installedPiVersion,
    catalogSpecifier,
    catalogRows,
    defaultLimits: {
      contextWindow: positiveIntegerOf({
        value: limits.contextWindow,
        field: 'default context window',
      },),
      maxTokens: positiveIntegerOf({
        value: limits.maxTokens,
        field: 'default output cap',
      },),
    },
  };
}

//endregion Public API

//region Importing the plugin's reader

/**
 Import one module by absolute file URL, so a package that cannot resolve
 another's bare imports still loads a file whose own imports resolve where it
 lives.

 @param moduleUrl - absolute file URL of the module

 @returns the module's namespace

 @throws InstalledPiUnreadableError when the module does not load
 */
async function importModule(moduleUrl: URL,): Promise<Readonly<Record<string, unknown>>> {
  try {
    /**
     The module's namespace.
     */
    const module: unknown = await import(moduleUrl.href,);
    if (!isRecord(module,)) {
      throw new InstalledPiUnreadableError(
        `${fileURLToPath(moduleUrl,)} loaded no module namespace of named exports`,
      );
    }
    return module;
  }
  catch (error) {
    if (error instanceof InstalledPiUnreadableError) {
      throw error;
    }
    throw new InstalledPiUnreadableError(
      `${fileURLToPath(moduleUrl,)} did not load; run \`pnpm install\` at the repository root, then build again`,
      { cause: error, },
    );
  }
}

/**
 One export of a module namespace, read without asserting a type over it.

 @param module - the module's namespace

 @param name - the export's name

 @returns the export's value, `undefined` when the module has no such export

 @example
 ```ts
 const readFacts = fieldOf({ module: reader, name: 'readInstalledPiFacts' });
 ```
 */
function fieldOf({
  module,
  name,
}: {
  readonly module: object;
  readonly name: string;
}): unknown {
  return Reflect.get(
    module,
    name,
  );
}

//endregion Importing the plugin's reader
