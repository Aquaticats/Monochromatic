/**
 The two datasets a reading of the write-and-sync probe is taken on, and how each one is found at run time.

 The page that records the search names them (`doc/handover/agents-at-once-on-this-machine.md`, "Readings on the new drive"): the
 snapshotted home dataset, whose file sits in the search's own folder, and the snapshot-free `cargo-build` dataset, whose file sits
 in the `build` folder under this account's home folder. A run measures what it is given rather than trusting that text: each folder
 is asked what filesystem stands behind it with `findmnt`, the way
 `package/git-policy/cli/doc/slot-identity-store-write-cost/probe-reaches-storage.py` reads its own dataset at run time, so a
 reading says which dataset it was taken on even when a folder has been moved.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import type { RunCommand, } from './run-command.ts';
import { parsedJSON, } from './text-of-a-file.ts';

/**
 The stem of every file the probe makes, which the page names as the snapshot-free dataset's file.
 */
export const PROBE_FILE_STEM: string = 'disk-ceiling-probe-file';

/**
 The name the readings give the snapshotted dataset, which every run's scratch folder also lives on.
 */
export const HOME_DATASET_NAME: string = 'home';

/**
 The name the readings give the snapshot-free dataset, which holds the build folders every agent shares.
 */
export const SNAPSHOT_FREE_DATASET_NAME: string = 'cargo-build';

/**
 The folders under a home folder that hold the snapshot-free dataset's probe file.
 */
const SNAPSHOT_FREE_FOLDERS_IN_HOME: readonly string[] = [
  '.cargo',
  'build',
];

/**
 The properties asked of `findmnt` for one folder.
 */
const FINDMNT_PROPERTIES: string = 'TARGET,SOURCE,FSTYPE';

/**
 One dataset a reading is taken on.

 The folder is the whole of what the probe is told: the probe makes a file of its own inside it, named from
 {@link PROBE_FILE_STEM}, so two runs never share a file.
 */
export type ProbeDataset = {
  /**
   The name the readings print, which is the dataset's role and not its mount point.
   */
  readonly name: string;

  /**
   The folder the probe's file is made in.
   */
  readonly folder: string;
};

/**
 One dataset as the machine answered at run time.
 */
export type DatasetAsFound = ProbeDataset & {
  /**
   The dataset `findmnt` named behind the folder, which is what a reading is really taken on.
   */
  readonly source: string;

  /**
   The filesystem type `findmnt` named, which is `zfs` for both datasets of the search.
   */
  readonly fileSystemType: string;
};

/**
 A dataset whose mount point could not be read, so no reading can say what it was taken on.
 */
export class DatasetUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'DatasetUnreadableError';
}

/**
 The two datasets of the search, as folders the probe writes in.

 @param homeFolder - the folder on the snapshotted home dataset that holds the probe's file, which the caller names

 @param homeDirectory - the home folder the snapshot-free dataset hangs under, which a test replaces

 @returns the home dataset first, then the snapshot-free one

 @example
 ```ts
 const datasets = datasetsOfTheReading({ homeFolder: '/home/a/temp/agent/a-probe', },);
 ```
 */
export function datasetsOfTheReading({
  homeFolder,
  homeDirectory = homedir(),
}: {
  readonly homeFolder: string;
  readonly homeDirectory?: string;
},): readonly ProbeDataset[] {
  return [
    {
      name: HOME_DATASET_NAME,
      folder: homeFolder,
    },
    {
      name: SNAPSHOT_FREE_DATASET_NAME,
      folder: join(
        homeDirectory,
        ...SNAPSHOT_FREE_FOLDERS_IN_HOME,
      ),
    },
  ];
}

/**
 Reads one field of a value this cannot name.

 @param holder - the object the field belongs to

 @param key - the field's name

 @param what - what the answer was, for the message a missing field is named with

 @returns the field's value, whatever it holds

 @throws DatasetUnreadableError when the field holds nothing at all

 @example
 ```ts
 const first = fieldIn({ holder: printed, key: 'filesystems', what: "findmnt's answer", },);
 ```
 */
function fieldIn({
  holder,
  key,
  what,
}: {
  readonly holder: object;
  readonly key: string;
  readonly what: string;
},): unknown {
  /**
   The field's value.
   */
  const value: unknown = Reflect.get(
    holder,
    key,
  );
  if (value === undefined) {
    throw new DatasetUnreadableError(`${what} holds no ${key}`,);
  }
  return value;
}

/**
 Reads one folder's filesystem out of what `findmnt --json` printed.

 @param shown - what the command printed

 @param folder - the folder the answer is about, for the message a broken answer is named with

 @returns the dataset and filesystem type behind the folder

 @throws DatasetUnreadableError when the answer is no JSON, or names no filesystem behind the folder

 @example
 ```ts
 const found = findmntFilesystemOf({ shown, folder: '/home/a/.cargo/build', },);
 ```
 */
function findmntFilesystemOf({
  shown,
  folder,
}: {
  readonly shown: string;
  readonly folder: string;
},): {
  readonly source: string;
  readonly fileSystemType: string
} {
  /**
   What the command printed, as the JSON it promises.
   */
  const parsed = parsedJSON({ text: shown, },);
  if (!('value' in parsed)) {
    throw new DatasetUnreadableError(`findmnt's answer for ${folder} is no JSON: ${parsed.why}`,);
  }
  if (((typeof parsed.value) !== 'object') || (parsed.value === null)) {
    throw new DatasetUnreadableError(`findmnt's answer for ${folder} is not an object`,);
  }
  /**
   The list of filesystems the answer holds.
   */
  const fileSystems = fieldIn({
    holder: parsed.value,
    key: 'filesystems',
    what: `findmnt's answer for ${folder}`,
  },);
  if (!Array.isArray(fileSystems,)) {
    throw new DatasetUnreadableError(`findmnt's answer for ${folder} holds no filesystems list`,);
  }
  /**
   The one filesystem the answer names.
   */
  const first: unknown = fileSystems[0];
  if (((typeof first) !== 'object') || (first === null)) {
    throw new DatasetUnreadableError(`findmnt named no filesystem behind ${folder}`,);
  }
  /**
   The dataset behind the folder.
   */
  const source: unknown = Reflect.get(
    first,
    'source',
  );
  /**
   The filesystem type behind the folder.
   */
  const fileSystemType: unknown = Reflect.get(
    first,
    'fstype',
  );
  if (((typeof source) !== 'string') || ((typeof fileSystemType) !== 'string')) {
    throw new DatasetUnreadableError(`findmnt named no dataset and no filesystem type behind ${folder}`,);
  }
  return {
    source,
    fileSystemType,
  };
}

/**
 Asks the machine what each dataset's folder stands on, so a reading names what it was really taken on.

 @param datasets - the datasets the probe writes in

 @param run - how a command is run, which a test replaces

 @returns each dataset with the dataset and filesystem type `findmnt` named behind its folder

 @throws DatasetUnreadableError when `findmnt` could not be asked, refused, or named no filesystem

 @example
 ```ts
 const found = await datasetsAsFoundAtRunTime({ datasets, run: runCommandWithChildProcess, },);
 ```
 */
export async function datasetsAsFoundAtRunTime({
  datasets,
  run,
}: {
  readonly datasets: readonly ProbeDataset[];
  readonly run: RunCommand;
},): Promise<readonly DatasetAsFound[]> {
  /**
   The datasets found so far.
   */
  const found: DatasetAsFound[] = [];
  // The folders are asked one after another, never at once: `findmnt` answers from the mount table in one pass, and two calls at
  // the same moment would read the same table twice for no gain.
  /* oxlint-disable no-await-in-loop -- one question at a time is the whole of this loop */
  for (const dataset of datasets) {
    /**
     What `findmnt` printed for this folder.
     */
    const shown = await run({
      command: 'findmnt',
      words: [
        '--target',
        dataset.folder,
        '--output',
        FINDMNT_PROPERTIES,
        '--json',
      ],
    },);
    if (shown.status !== 0) {
      /**
       Why `findmnt` failed, in its own words.
       */
      const why = shown.problem ?? shown.stderr;
      throw new DatasetUnreadableError(`findmnt could not name the dataset behind ${dataset.folder}: ${why.trim()}`,);
    }
    found.push({
      ...dataset,
      ...findmntFilesystemOf({
        shown: shown.stdout,
        folder: dataset.folder,
      },),
    },);
  }
  /* oxlint-enable no-await-in-loop */
  return found;
}

/**
 The line a session reads to know what a hold will measure.

 @param datasets - the datasets found at run time

 @returns one line naming each dataset, its folder, and the dataset `findmnt` named behind it

 @example
 ```ts
 const line = datasetsLineOf(found,);
 ```
 */
export function datasetsLineOf(datasets: readonly DatasetAsFound[],): string {
  return `the reading is taken on ${
    datasets
      .map(function describe(dataset,) {
        return `${dataset.name} (${dataset.folder}, ${dataset.source}, ${dataset.fileSystemType})`;
      },)
      .join(' and ',)
  }`;
}
