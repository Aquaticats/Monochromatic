/**
 The record a maker's script writes on the host as its first act, into the
 attempt's folder: its own process number and start time. The maker's process
 exists only after the note is written, so the note cannot carry them; clean-up
 reads them there and ends that process or waits until it is gone before looking
 for what the attempt left.

 @module
 */

import type { HostOs, } from './config.ts';
import { readHostText, } from './host-files.ts';

//region Path

/**
 Name of the file the maker's script writes inside the attempt folder.
 */
const MAKER_PROCESS_FILE = 'maker-process';

/**
 Path of the maker's process record inside an attempt folder.

 @param folder - attempt folder mvm chose on the host

 @returns the record's path

 @example
 ```ts
 makerProcessPath('/Volumes/MacData/mvm/mac-1-attempt'); // '/Volumes/MacData/mvm/mac-1-attempt/maker-process'
 ```
 */
export function makerProcessPath(folder: string,): string {
  return `${folder}/${MAKER_PROCESS_FILE}`;
}

//endregion Path

//region Parsing

/**
 One maker's process on a host, as the maker's script recorded it.
 */
export type MakerProcess = {
  readonly pid: number;
  readonly startedAt: string;
};

/**
 Unique sentinel a parse answers when the text holds no maker process.
 */
export const NOT_MAKER_PROCESS: unique symbol = Symbol('the text holds no positive whole process number and start time separated by a tab',);

/**
 Parses the maker's process record: its process number and start time on one
 line, apart by a tab, as `ps -o lstart=` prints the time.

 @param text - record content

 @returns the process, or {@link NOT_MAKER_PROCESS} when the text is not one

 @throws Error when the text holds a process number but no start time

 @example
 ```ts
 parseMakerProcess('42\tThu Dec 25 21:00:00 2026\n'); // { pid: 42, startedAt: 'Thu Dec 25 21:00:00 2026' }
 ```
 */
export function parseMakerProcess(text: string,): MakerProcess | typeof NOT_MAKER_PROCESS {
  /**
   Trimmed record text.
   */
  const trimmed = text.trim();
  if (trimmed === '')
    return NOT_MAKER_PROCESS;
  /**
   Tab position between the two fields.
   */
  const tab = trimmed.indexOf('\t',);
  if (tab === (-1))
    throw new Error('the maker process record holds no start time beside the process number',);
  /**
   Process number the record names.
   */
  const pid = Number(trimmed.slice(
    0,
    tab,
  ),);
  if ((!Number.isInteger(pid,)) || (pid <= 0)) {
    /**
     Process number text the record held before the tab.
     */
    const numberText = trimmed.slice(
      0,
      tab,
    );
    throw new Error(`the maker process record names an invalid process number "${numberText}"`,);
  }
  /**
   Start time the record names.
   */
  const startedAt = trimmed.slice(tab + 1,)
    .trim();
  if (startedAt === '')
    throw new Error(`the maker process record names no start time for process ${String(pid,)}`,);
  return {
    pid,
    startedAt,
  };
}

//endregion Parsing

//region Reading

/**
 Reads the maker's process record from an attempt folder on the host, or answers
 undefined when the maker never wrote one.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param folder - attempt folder mvm chose on the host

 @returns the recorded process, or {@link NOT_MAKER_PROCESS}

 @throws Error when the record is damaged or the host did not answer

 @example
 ```ts
 const maker = await readMakerProcess({ alias: 'a-host', folder: '/Volumes/MacData/mvm/x', os: 'macos' });
 ```
 */
export async function readMakerProcess({
  alias,
  folder,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly folder: string;
},): Promise<MakerProcess | typeof NOT_MAKER_PROCESS> {
  /**
   Record content, empty when the file stands not there.
   */
  const text = await readHostText({
    alias,
    os,
    path: makerProcessPath(folder,),
  },);
  return parseMakerProcess(text,);
}

//endregion Reading
