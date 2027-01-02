/**
 The releases a baked Windows dev-tools template holds, recorded beside the
 template so a create that takes a template of another digest can say in one
 line which releases differ from the caller's `chromapm.lock.json`.

 The record is public release metadata only: no credentials, account names or
 host paths.

 @module
 */

import {
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { WindowsDevToolsPins, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-pins.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Ending added to a template path to name its release record.
 */
const RELEASE_RECORD_SUFFIX = '.releases.json';

/**
 Returned when no readable release record stands beside a template.
 */
export const NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD: unique symbol = Symbol('no readable Windows dev tools release record beside the template',);

/**
 Record format version written into each record.
 */
const RELEASE_RECORD_VERSION = 1;

//endregion Constants

//region Shapes

/**
 Every release a template holds, with the marker keys used in the difference
 line.

 @example
 ```ts
 const releases: WindowsDevToolsReleases = { cargoNextest: '0.9.154', git: '2.56.1.windows.2', mingwW64: 'gcc-16.2.0', node: '26.15.1', pnpm: '12.30.1', powershell: '7.7.1', rust: 'nightly-2026-12-22', rustComponents: ['clippy'], rustup: '1.29.3', vcRedist: '14.44.35211' };
 ```
 */
export type WindowsDevToolsReleases = {
  readonly cargoNextest: string;
  readonly git: string;
  readonly mingwW64: string;
  readonly node: string;
  readonly pnpm: string;
  readonly powershell: string;
  readonly rust: string;
  readonly rustComponents: readonly string[];
  readonly rustup: string;
  readonly vcRedist: string;
};

/**
 Release record written beside one template.

 @example
 ```ts
 const record: WindowsDevToolsReleaseRecord = { digest, releases, version: 1 };
 ```
 */
export type WindowsDevToolsReleaseRecord = {
  readonly digest: string;
  readonly releases: WindowsDevToolsReleases;
  readonly version: typeof RELEASE_RECORD_VERSION;
};

/**
 One entry of the release difference comparison: marker key and both texts.

 @example
 ```ts
 const entry: WindowsDevToolsReleaseEntry = { key: 'node', template: '26.15.1', lock: '26.16.0' };
 ```
 */
type WindowsDevToolsReleaseEntry = {
  readonly key: string;
  readonly lock: string;
  readonly template: string;
};

//endregion Shapes

//region Reading and writing

/**
 Path of the release record kept beside one baked template.

 @param templatePath - template whose releases the record names

 @returns path of the record file

 @example
 ```ts
 const recordPath = windowsDevToolsReleaseRecordPathOf('/cache/template-windows-dev-tools-abc.qcow2');
 ```
 */
export function windowsDevToolsReleaseRecordPathOf(templatePath: string,): string {
  return `${templatePath}${RELEASE_RECORD_SUFFIX}`;
}

/**
 Reads the releases of one template from its record.

 @param templatePath - template whose record to read

 @returns the record, or {@link NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD} when absent or unreadable

 @example
 ```ts
 const record = await readWindowsDevToolsReleaseRecord('/cache/template-windows-dev-tools-abc.qcow2');
 ```
 */
export async function readWindowsDevToolsReleaseRecord(
  templatePath: string,
): Promise<WindowsDevToolsReleaseRecord | typeof NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD> {
  try {
    /**
     Parsed contents of the record file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      windowsDevToolsReleaseRecordPathOf(templatePath,),
      'utf8',
    ),);
    if (!isRecord(parsed,))
      return NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD;
    return parsed;
  }
  catch (error: unknown) {
    tagged({
      tag: readWindowsDevToolsReleaseRecord.name,
      l,
    },)
      .debug(`the release record beside ${templatePath} could not be read: ${String(error)}`,);
    return NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD;
  }
}

/**
 Writes the release record beside a template whose bytes are already whole.

 @param digest - recipe digest the template's name carries

 @param pins - releases the bake installed

 @param templatePath - template the record belongs to

 @throws Error when the record cannot be written

 @example
 ```ts
 await writeWindowsDevToolsReleaseRecord({ digest, pins, templatePath });
 ```
 */
export async function writeWindowsDevToolsReleaseRecord({
  digest,
  pins,
  templatePath,
}: {
  readonly digest: string;
  readonly pins: WindowsDevToolsPins;
  readonly templatePath: string;
},): Promise<void> {
  /**
   Record written beside the template.
   */
  const record: WindowsDevToolsReleaseRecord = {
    digest,
    releases: windowsDevToolsReleasesOf(pins,),
    version: RELEASE_RECORD_VERSION,
  };
  await writeFile(
    windowsDevToolsReleaseRecordPathOf(templatePath,),
    `${JSON.stringify(record,)}\n`,
  );
}

/**
 Removes a template's release record when its template is gone.

 @param templatePath - template whose record to remove

 @example
 ```ts
 await removeWindowsDevToolsReleaseRecord('/cache/template-windows-dev-tools-abc.qcow2');
 ```
 */
export async function removeWindowsDevToolsReleaseRecord(templatePath: string,): Promise<void> {
  await rm(
    windowsDevToolsReleaseRecordPathOf(templatePath,),
    { force: true, },
  );
}

/**
 The releases of a set of pins.

 @param pins - releases, addresses and digests of a recipe

 @returns only the releases recorded beside a template

 @example
 ```ts
 const releases = windowsDevToolsReleasesOf(pins);
 ```
 */
export function windowsDevToolsReleasesOf(pins: WindowsDevToolsPins,): WindowsDevToolsReleases {
  return {
    cargoNextest: pins.nextest
      .release,
    git: pins.git
      .release,
    mingwW64: pins.mingw
      .release,
    node: pins.node
      .release,
    pnpm: pins.pnpm
      .release,
    powershell: pins.powershell
      .release,
    rust: pins.rust
      .release,
    rustComponents: [...pins.rust
      .components,],
    rustup: pins.rustup
      .release,
    vcRedist: pins.vcRedist
      .release,
  };
}

//endregion Reading and writing

//region Difference line

/**
 One record's Rust components joined as its marker lists them.

 @param components - Rust components in marker order

 @returns space-separated components
 */
function joinReleases(components: readonly string[],): string {
  return components.join(' ',);
}

/**
 Every release entry of both records, laid out in marker order.

 @param lock - releases the caller's lock pins

 @param template - releases the template's record names

 @returns keyed pairs in marker order
 */
function windowsDevToolsReleasePairs({
  lock,
  template,
}: {
  readonly lock: WindowsDevToolsReleases;
  readonly template: WindowsDevToolsReleases;
},): readonly WindowsDevToolsReleaseEntry[] {
  /**
   Template's Rust components joined as its marker lists them.
   */
  const templateRustComponents = joinReleases(template.rustComponents,);
  /**
   Lock's Rust components joined as its marker lists them.
   */
  const lockRustComponents = joinReleases(lock.rustComponents,);
  return [
    {
      key: 'rust',
      lock: lock.rust,
      template: template.rust,
    },
    {
      key: 'rust-components',
      lock: lockRustComponents,
      template: templateRustComponents,
    },
    {
      key: 'rustup',
      lock: lock.rustup,
      template: template.rustup,
    },
    {
      key: 'cargo-nextest',
      lock: lock.cargoNextest,
      template: template.cargoNextest,
    },
    {
      key: 'node',
      lock: lock.node,
      template: template.node,
    },
    {
      key: 'pnpm',
      lock: lock.pnpm,
      template: template.pnpm,
    },
    {
      key: 'git',
      lock: lock.git,
      template: template.git,
    },
    {
      key: 'powershell',
      lock: lock.powershell,
      template: template.powershell,
    },
    {
      key: 'mingw-w64',
      lock: lock.mingwW64,
      template: template.mingwW64,
    },
    {
      key: 'vc-redist',
      lock: lock.vcRedist,
      template: template.vcRedist,
    },
  ];
}

/**
 Names of release entries whose template text differs from the lock text,
 formatted for one line.

 @param lock - releases the caller's lock pins

 @param template - releases the template's record names

 @returns formatted difference entries, empty when every release matches

 @example
 ```ts
 const differences = windowsDevToolsReleaseDifferences({ lock, template });
 ```
 */
export function windowsDevToolsReleaseDifferences({
  lock,
  template,
}: {
  readonly lock: WindowsDevToolsReleases;
  readonly template: WindowsDevToolsReleases;
},): readonly string[] {
  return windowsDevToolsReleasePairs({
    lock,
    template,
  },)
    .filter(function differs(entry,) {
      return entry.lock !== entry.template;
    },)
    .map(function describeDifference(entry,) {
      return `${entry.key}: template ${entry.template}, chromapm.lock.json ${entry.lock}`;
    },);
}

/**
 The one line a create logs when it takes the newest dev-tools template that
 stands, naming every release that differs from the caller's lock.

 @param templatePath - template path the create takes

 @param record - release record beside that template, or the absent sentinel when unreadable

 @param lock - releases the caller's lock pins

 @returns one informational line

 @example
 ```ts
 const line = windowsDevToolsTemplateUseLine({ lock, record, templatePath });
 ```
 */
export function windowsDevToolsTemplateUseLine({
  lock,
  record,
  templatePath,
}: {
  readonly lock: WindowsDevToolsReleases;
  readonly record: WindowsDevToolsReleaseRecord | typeof NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD;
  readonly templatePath: string;
},): string {
  if (record === NO_WINDOWS_DEV_TOOLS_RELEASE_RECORD) {
    return `using cached template ${templatePath}; its release record is missing, so its releases could not be compared with chromapm.lock.json`;
  }
  /**
   Release entries where the template and the caller's lock differ.
   */
  const differences = windowsDevToolsReleaseDifferences({
    lock,
    template: record.releases,
  },);
  if (differences.length === 0)
    return `using cached template ${templatePath}; its releases match chromapm.lock.json`;
  return `using cached template ${templatePath}; its releases differ from chromapm.lock.json: ${differences.join('; ',)}`;
}

//endregion Difference line

//region Validation

/**
 Whether a parsed value is a string.

 @param value - candidate value

 @returns whether it is a string
 */
function isText(value: unknown,): value is string {
  return (typeof value) === 'string';
}

/**
 Whether a parsed value is a string list.

 @param value - candidate value

 @returns whether it is a string list
 */
function isTextList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,) && value.every(isText,);
}

/**
 Whether a parsed value is a release object.

 @param value - candidate value

 @returns whether it carries every release field
 */
function isReleases(value: unknown,): value is WindowsDevToolsReleases {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!(('rust' in value) && isText(value.rust)))
    return false;
  if (!(('rustComponents' in value) && isTextList(value.rustComponents)))
    return false;
  if (!(('rustup' in value) && isText(value.rustup)))
    return false;
  if (!(('cargoNextest' in value) && isText(value.cargoNextest)))
    return false;
  if (!(('node' in value) && isText(value.node)))
    return false;
  if (!(('pnpm' in value) && isText(value.pnpm)))
    return false;
  if (!(('git' in value) && isText(value.git)))
    return false;
  if (!(('powershell' in value) && isText(value.powershell)))
    return false;
  if (!(('mingwW64' in value) && isText(value.mingwW64)))
    return false;
  return ('vcRedist' in value) && isText(value.vcRedist);
}

/**
 Whether a parsed value is a release record of this version.

 @param value - candidate value

 @returns whether it can be used as a record
 */
function isRecord(value: unknown,): value is WindowsDevToolsReleaseRecord {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!('version' in value))
    return false;
  if (value.version !== RELEASE_RECORD_VERSION)
    return false;
  if (!('digest' in value))
    return false;
  if (!isText(value.digest))
    return false;
  return ('releases' in value) && isReleases(value.releases);
}

//endregion Validation
