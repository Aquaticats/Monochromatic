/**
 The store of container-route records: the provider's own identifier and region
 for one container route's machine, keyed by the name mvm gave it.

 A local Podman container is named deterministically by mvm, so it has no store
 record; a Beam sandbox and a Google Cloud Run job carry an identifier or region
 no listing gives by mvm's name, so their identifier and region live in
 `~/.local/share/mvm/container-routes/<route>/<name>.json`.

 @module
 */

import {
  mkdir,
  readFile,
  readdir,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DATA_DIR, } from '../../config.ts';
import { validateGcloudName, } from '../machine-name-rules.ts';

//region Constants

/**
 Environment variable moving the container-route record folder, for tests and
 throwaway homes.
 */
export const CONTAINER_ROUTES_DIR_ENV: string = 'MVM_CONTAINER_ROUTES_DIR';

/**
 Format version written into each container-route record.
 */
export const CONTAINER_ROUTE_RECORD_VERSION: number = 1;

/**
 Folder name under the data folder that holds container-route records.
 */
export const CONTAINER_ROUTES_FOLDER_NAME: string = 'container-routes';

/**
 Suffix of a temporary file written before its rename into place.
 */
const TEMP_SUFFIX: string = '.tmp';

/**
 Prefix of a temporary file a crash may leave.
 */
const TEMP_PREFIX: string = '.';

/**
 Character of the JSON file extension.
 */
const JSON_EXTENSION: string = '.json';

/**
 Minutes in one hour, for the local offset.
 */
const MINUTES_PER_HOUR: number = 60;

/**
 Length of the `YYYY-MM-DDTHH:mm:ss` part of an ISO 8601 timestamp.
 */
const ISO_SECONDS_LENGTH: number = 19;

/**
 Sentinel returned when no container-route record stands for a name.
 */
export const NO_CONTAINER_ROUTE_RECORD: unique symbol = Symbol('returned when no container-route record stands for a name',);

//endregion Constants

//region Types

/**
 Which container route wrote a record.
 */
export type ContainerRouteName = 'beam-container' | 'gcloud-run';

/**
 One container route's record of a sandbox or job.
 */
export type ContainerRouteRecord = {
  /**
   Format version of this record.
   */
  readonly version: number;
  /**
   Machine name without mvm's prefix.
   */
  readonly name: string;
  /**
   Route that made it.
   */
  readonly route: ContainerRouteName;
  /**
   Provider's own identifier for the container or job.
   */
  readonly providerName: string;
  /**
   Region or other placement the provider needs on follow-up calls.
   */
  readonly region?: string;
  /**
   ISO 8601 timestamp with offset when this record was written.
   */
  readonly createdAt: string;
};

/**
 Whether a parsed value has a container-route record's shape.

 @param value - parsed JSON value

 @returns whether it is a readable record

 @example
 ```ts
 isContainerRouteRecord(record); // true
 ```
 */
export function isContainerRouteRecord(value: unknown,): value is ContainerRouteRecord {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (Array.isArray(value,))
    return false;
  if ((!('version' in value)) || (!('name' in value))
    || (!('route' in value))
    || (!('providerName' in value))
    || (!('createdAt' in value)))
    return false;
  if (value.version !== CONTAINER_ROUTE_RECORD_VERSION)
    return false;
  if ((typeof value.name) !== 'string')
    return false;
  if ((value.route !== 'beam-container') && (value.route !== 'gcloud-run'))
    return false;
  if ((typeof value.providerName) !== 'string')
    return false;
  /**
   Region field of the candidate record.
   */
  const region: unknown = Reflect.get(
    value,
    'region',
  );
  if ((region !== undefined) && ((typeof region) !== 'string'))
    return false;
  return (typeof value.createdAt) === 'string';
}

//endregion Types

//region Folder and paths

/**
 Folder holding all container-route records, from the override when set or
 `container-routes` under the account's data folder.

 @returns absolute folder path

 @example
 ```ts
 containerRoutesDir(); // '~/.local/share/mvm/container-routes'
 ```
 */
export function containerRoutesDir(): string {
  /**
   Override the environment names, or empty text.
   */
  const override = (process.env[CONTAINER_ROUTES_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    DATA_DIR,
    CONTAINER_ROUTES_FOLDER_NAME,
  );
}

/**
 Folder holding one route's records.

 @param route - container route name

 @param dir - root folder, or the configured one when omitted

 @returns absolute folder path

 @example
 ```ts
 routeFolder({ route: 'gcloud-run' });
 ```
 */
export function routeFolder({
  dir,
  route,
}: {
  readonly dir?: string;
  readonly route: ContainerRouteName;
},): string {
  return join(
    dir ?? containerRoutesDir(),
    route,
  );
}

/**
 Path of one container route's record, after validating the name.

 @param name - machine name without mvm's prefix

 @param route - route that wrote the record

 @param dir - root folder, or the configured one when omitted

 @returns absolute record path

 @throws Error when the name is not a valid machine name

 @example
 ```ts
 containerRouteRecordPath({ name: 'dev-01', route: 'gcloud-run' });
 ```
 */
export function containerRouteRecordPath({
  dir,
  name,
  route,
}: {
  readonly dir?: string;
  readonly name: string;
  readonly route: ContainerRouteName;
},): string {
  validateGcloudName(name,);
  return join(
    routeFolder({
      ...(dir === undefined ? {} : { dir, }),
      route,
    },),
    `${name}${JSON_EXTENSION}`,
  );
}

//endregion Folder and paths

//region Reading and writing

/**
 Writes one record atomically through a temporary file and rename.

 @param record - record to write

 @param dir - root folder, or the configured one when omitted

 @throws Error when the write fails

 @example
 ```ts
 await writeContainerRouteRecord({ record });
 ```
 */
export async function writeContainerRouteRecord({
  dir,
  record,
}: {
  readonly dir?: string;
  readonly record: ContainerRouteRecord;
},): Promise<void> {
  /**
   Folder the record belongs in.
   */
  const folder = routeFolder({
    ...(dir === undefined ? {} : { dir, }),
    route: record.route,
  },);
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Final path of the record.
   */
  const path = containerRouteRecordPath({
    ...(dir === undefined ? {} : { dir, }),
    name: record.name,
    route: record.route,
  },);
  /**
   Temporary path beside the final one.
   */
  const temp = join(
    folder,
    `${TEMP_PREFIX}${record.name}${TEMP_SUFFIX}`,
  );
  await writeFile(
    temp,
    `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
  );
  await rename(
    temp,
    path,
  );
}

/**
 Reads one container route's record for a name.

 @param name - machine name without mvm's prefix

 @param route - route that wrote the record

 @param dir - root folder, or the configured one when omitted

 @returns the record, or `undefined` when none stands

 @throws Error when the record exists but cannot be read or parsed

 @example
 ```ts
 const record = await readContainerRouteRecord({ name: 'dev-01', route: 'beam-container' });
 ```
 */
export async function readContainerRouteRecord({
  dir,
  name,
  route,
}: {
  readonly dir?: string;
  readonly name: string;
  readonly route: ContainerRouteName;
},): Promise<ContainerRouteRecord | typeof NO_CONTAINER_ROUTE_RECORD> {
  /**
   Path of the record to read.
   */
  const path = containerRouteRecordPath({
    ...(dir === undefined ? {} : { dir, }),
    name,
    route,
  },);
  try {
    /**
     Text of the record file.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    /**
     Parsed JSON value.
     */
    const parsed: unknown = JSON.parse(text,);
    return isContainerRouteRecord(parsed,) ? parsed : NO_CONTAINER_ROUTE_RECORD;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return NO_CONTAINER_ROUTE_RECORD;
    throw error;
  }
}

/**
 Lists every record one container route wrote.

 @param route - route whose records are listed

 @param dir - root folder, or the configured one when omitted

 @returns records the folder holds

 @throws Error when the folder or a record cannot be read

 @example
 ```ts
 const records = await listContainerRouteRecords({ route: 'gcloud-run' });
 ```
 */
export async function listContainerRouteRecords({
  dir,
  route,
}: {
  readonly dir?: string;
  readonly route: ContainerRouteName;
},): Promise<readonly ContainerRouteRecord[]> {
  /**
   Folder holding the route's records.
   */
  const folder = routeFolder({
    ...(dir === undefined ? {} : { dir, }),
    route,
  },);
  /**
   File names of that folder, or none when it does not exist yet.
   */
  const entries = await (async function entriesOrNone(): Promise<readonly string[]> {
    try {
      return await readdir(folder,);
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  })();
  /**
   Records read from the route's files.
   */
  const records: ContainerRouteRecord[] = [];
  for (const entry of entries) {
    if (entry.startsWith(TEMP_PREFIX,) || (!entry.endsWith(JSON_EXTENSION,)))
      continue;
    try {
      /**
       Text of one record file.
       */
      // oxlint-disable-next-line no-await-in-loop -- one record file at a time
      const text = await readFile(
        join(
          folder,
          entry,
        ),
        'utf8',
      );
      /**
       Parsed JSON value.
       */
      const parsed: unknown = JSON.parse(text,);
      if (isContainerRouteRecord(parsed,))
        records.push(parsed,);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  return records;
}

/**
 Removes one container route's record for a name, ignoring one that is absent.

 @param name - machine name without mvm's prefix

 @param route - route that wrote the record

 @param dir - root folder, or the configured one when omitted

 @example
 ```ts
 await removeContainerRouteRecord({ name: 'dev-01', route: 'gcloud-run' });
 ```
 */
export async function removeContainerRouteRecord({
  dir,
  name,
  route,
}: {
  readonly dir?: string;
  readonly name: string;
  readonly route: ContainerRouteName;
},): Promise<void> {
  /**
   Path of the record to remove.
   */
  const path = containerRouteRecordPath({
    ...(dir === undefined ? {} : { dir, }),
    name,
    route,
  },);
  try {
    await unlink(path,);
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
}

//endregion Reading and writing

//region Timestamps

/**
 Formats one moment as an ISO 8601 timestamp with the local offset.

 @param date - moment to format

 @returns timestamp text with offset

 @example
 ```ts
 timestampWithOffset(new Date('2026-12-20T03:00:00Z'));
 ```
 */
export function timestampWithOffset(date: Date,): string {
  /**
   Local offset from UTC in minutes.
   */
  const offsetMinutes = -date.getTimezoneOffset();
  /**
   Sign of the offset.
   */
  const sign = offsetMinutes >= 0 ? '+' : '-';
  /**
   Absolute offset hours, padded.
   */
  const hours = String(Math.floor(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,),)
    .padStart(
    2,
    '0',
    );
  /**
   Absolute offset minutes, padded.
   */
  const minutes = String(Math.abs(offsetMinutes) % MINUTES_PER_HOUR,)
    .padStart(
    2,
    '0',
    );
  return `${date.toISOString()
    .slice(
      0,
      ISO_SECONDS_LENGTH,
      )}${sign}${hours}:${minutes}`;
}

//endregion Timestamps
