/**
 A stand-in for `/proc` with the files this package reads.

 @module
 */

import {
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

/**
 One process of the stand-in.
 */
export type StandInProcess = {
  readonly process: number;
  readonly parent: number;
  readonly name: string;
  readonly words?: readonly string[];
  readonly folder?: string;
  readonly children?: readonly number[];
  readonly startTime?: string;
  readonly state?: string;
};

/**
 Fields of `/proc/<pid>/stat` between the state and the start time.
 */
const FIELDS_BETWEEN = 18;

/**
 Writes processes into a folder that stands for `/proc`, over what an earlier call wrote about them.

 @param procFolder - the folder

 @param processes - what to write

 @example
 ```ts
 await writeProcesses({ procFolder, processes: [{ process: 1, parent: 0, name: 'systemd', },], },);
 ```
 */
export async function writeProcesses({
  procFolder,
  processes,
}: {
  readonly procFolder: string;
  readonly processes: readonly StandInProcess[];
},): Promise<void> {
  await Promise.all(processes.map(async function writeProcess({
    process,
    parent,
    name,
    words = [name,],
    folder,
    children = [],
    startTime = '100',
    state = 'S',
  },): Promise<void> {
    /**
     Folder of this process.
     */
    const own = join(
      procFolder,
      String(process,),
    );
    /**
     Fields this package does not read.
     */
    const zeros = Array.from(
      { length: FIELDS_BETWEEN, },
      function zero(): string {
        return '0';
      },
    );
    /**
     Files by name, with their text.
     */
    const files = {
      comm: `${name}\n`,
      cmdline: words
        .map(function endWithZero(word,): string {
          return `${word}\0`;
        },)
        .join('',),
      status: `Name:\t${name}\nPid:\t${String(process,)}\nPPid:\t${String(parent,)}\nTracerPid:\t0\n`,
      stat: [
        String(process,),
        `(${name})`,
        state,
        ...zeros,
        startTime,
        '0',
      ].join(' ',),
      [join(
        'task',
        String(process,),
        'children',
      )]: children
        .map(function followWithSpace(child,): string {
          return `${String(child,)} `;
        },)
        .join('',),
    };
    /**
     Each file with its text.
     */
    const entries: readonly (readonly [
      string,
      string
    ])[] = Object.entries(files,);
    await Promise.all(entries.map(async function writeOne([
      file,
      text,
    ]: readonly [
      string,
      string
    ],): Promise<void> {
      /**
       Where it goes.
       */
      const path = join(
        own,
        file,
      );
      await mkdir(
        dirname(path,),
        { recursive: true, },
      );
      await writeFile(
        path,
        text,
      );
    },),);
    if (folder !== undefined) {
      await symlink(
        folder,
        join(
          own,
          'cwd',
        ),
      );
    }
  },),);
}
