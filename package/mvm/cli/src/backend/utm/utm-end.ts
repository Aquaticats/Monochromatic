/**
 Ending a machine a note names: end the maker's process first, then stop and
 delete the machine UTM knows under the note's identifier, remove the attempt
 folder, and prove both the entry and the folder are gone.

 Nothing is chosen by name: the UUID in the note is the identity UTM knows, and
 the attempt folder is the folder the note carries.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  NO_MAKER_PROCESS,
  readMakerProcess,
  runOnHost,
  type HostEndOutcome,
  type HostNote,
  type MakerProcess,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { utmList, } from './utm-list.ts';
import { removeMachineKeyFolder, } from './utm-ssh-keys.ts';
import {
  runUtmctl,
} from './utmctl.ts';

//region Folder identity

/**
 Refuses an attempt folder that does not lie directly below mvm's own folder on
 the Mac or holds a parent step, so clean-up can remove only what mvm made.

 @param folder - folder the note carries

 @returns the folder when it fits

 @throws Error when it lies outside mvm's folder

 @example
 ```ts
 assertAttemptFolder('/Volumes/MacData/mvm/mac-1-attempt');
 ```
 */
export function assertAttemptFolder(folder: string,): string {
  /**
   Root mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  if ((!folder.startsWith(`${root}/`)) || (folder.includes('/../',))
    || folder.endsWith('/..',)) {
    throw new Error(`the attempt folder "${folder}" does not lie below mvm's folder ${root} on the Mac, so clean-up refuses to touch it`,);
  }
  return folder;
}

//endregion Folder identity

//region Host scripts

/**
 Runs one POSIX shell script on the Mac through the kept connection.

 @param alias - SSH alias of the Mac

 @param script - script text

 @returns what the script printed

 @throws Error when the script ended nonzero
 */
async function runMacScript({
  alias,
  script,
}: {
  readonly alias: string;
  readonly script: string;
},): Promise<string> {
  /**
   Answer of the call.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`script on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  return answer.stdout;
}

/**
 Whether the attempt folder still stands on the Mac.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder

 @returns whether it exists
 */
async function folderStands({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<boolean> {
  return (await runMacScript({
    alias,
    script: `if [ -e ${shellQuote(folder,)} ]; then printf YES; else printf NO; fi`,
  },)).trim()
    === 'YES';
}

/**
 Ends the maker's process the attempt folder records, or waits until it is gone.
 The process is matched by process number and start time, so a reused number is
 never signalled.

 @param alias - SSH alias of the Mac

 @param maker - maker process the attempt folder records, when one was written

 @returns whether a recorded process is gone
 */
async function endMakerProcess({
  alias,
  maker,
}: {
  readonly alias: string;
  readonly maker: MakerProcess | typeof NO_MAKER_PROCESS;
},): Promise<boolean> {
  if (maker === NO_MAKER_PROCESS)
    return true;
  /**
   Script that checks the start time, sends TERM, waits bounded, then KILL.
   */
  const script = `pid=${String(maker.pid,)};
started=${shellQuote(maker.startedAt,)};
current="$(ps -p "$pid" -o lstart= 2>/dev/null | sed 's/^ *//;s/ *$//')";
if [ "$current" != "$started" ]; then printf GONE; exit 0; fi;
kill -TERM "$pid" 2>/dev/null || true;
i=0;
while kill -0 "$pid" 2>/dev/null && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done;
if kill -0 "$pid" 2>/dev/null; then kill -KILL "$pid" 2>/dev/null || true; sleep 0.2; fi;
if kill -0 "$pid" 2>/dev/null; then printf LEFT; else printf GONE; fi`;
  return (await runMacScript({
    alias,
    script,
  },)).trim()
    === 'GONE';
}

//endregion Host scripts

//region Ending one machine

/**
 Ends what one note's identity names: the maker's process, the UTM machine by
 UUID, the attempt folder, and proves both entry and folder are gone; only then
 removes the machine's own key folder on this computer.

 @param alias - SSH alias of the Mac

 @param note - note whose identity is ended

 @returns proof nothing remains, or what is left

 @example
 ```ts
 const outcome = await endUtmMachine({ alias: 'm1', note, os: 'macos' });
 ```
 */
export async function endUtmMachine({
  alias,
  note,
  tidy = false,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly os: 'macos' | 'windows';
  readonly tidy?: boolean;
},): Promise<HostEndOutcome> {
  /**
   Attempt folder the note carries, checked to lie under mvm's folder.
   */
  const folder = assertAttemptFolder(note.folder,);
  /**
   Identifier the note carries, when it has one.
   */
  const uuid = note.machineId;
  /**
   Maker process the attempt folder records, when one was written.
   */
  const maker = await readMakerProcess({
    alias,
    folder,
    os: 'macos',
  },);
  if ((uuid !== undefined) && tidy) {
    /**
     Current UTM listing, asked before anything is touched.
     */
    const rows = await utmList({ alias, },);
    if (rows.some(function sameUuid(row,) {
      return row.uuid === uuid;
    },))
      return {
        gone: false,
        left: `UTM still lists machine ${uuid}`,
      };
  }
  if (!await endMakerProcess({
    alias,
    maker,
  },)) {
    return {
      gone: false,
      left: `the maker process recorded in ${folder} is still running`,
    };
  }
  if ((uuid !== undefined) && (!tidy)) {
    /**
     Current UTM listing.
     */
    const rows = await utmList({ alias, },);
    /**
     Entry UTM lists under this identifier.
     */
    const entry = rows.find(function sameUuid(row,) {
      return row.uuid === uuid;
    },);
    if (entry !== undefined) {
      if (entry.status !== 'stopped') {
        /**
         Stop answer.
         */
        const stopped = await runUtmctl({
          alias,
          args: [
            'stop',
            uuid,
          ],
        },);
        if (stopped.status !== 0) {
          return {
            gone: false,
            left: `utmctl stop ${uuid} failed: ${(stopped.stderr
              .trim()
              || stopped.stdout
                .trim()
              || 'no output')}`,
          };
        }
      }
      /**
       Delete answer, which removes the bundle and its registry entry.
       */
      const deleted = await runUtmctl({
        alias,
        args: [
          'delete',
          uuid,
        ],
      },);
      if (deleted.status !== 0) {
        return {
          gone: false,
          left: `utmctl delete ${uuid} failed: ${(deleted.stderr
            .trim()
            || deleted.stdout
              .trim()
            || 'no output')}`,
        };
      }
    }
  }
  if (await folderStands({
    alias,
    folder,
  },)) {
    await runMacScript({
      alias,
      script: `rm -rf -- ${shellQuote(folder,)}`,
    },);
  }
  if (uuid !== undefined) {
    // Remove the two launch agents of this machine, if any stand.
    /**
     Script booting out and removing the stop and delete agents of this UUID.
     */
    const script = `uid="$(id -u)"
for kind in stop delete; do
  label="com.mvm.utm.$kind.${uuid}"
  plist="$HOME/Library/LaunchAgents/$label.plist"
  launchctl bootout "gui/$uid/$label" 2>/dev/null || true
  rm -f -- "$plist"
done`;
    await runMacScript({
      alias,
      script,
    },);
  }
  /**
   Listing after the end, to prove the entry is gone.
   */
  const after = await utmList({ alias, },);
  /**
   Entry still listed under the identifier, when one is.
   */
  const stillListed = (uuid === undefined)
    ? undefined
    : after.find(function sameUuid(row,) {
      return row.uuid === uuid;
    },);
  /**
   Whether the attempt folder still stands.
   */
  const folderLeft = await folderStands({
    alias,
    folder,
  },);
  if ((stillListed !== undefined) || folderLeft) {
    /**
     Sentences naming what remains.
     */
    const left: string[] = [];
    if (stillListed !== undefined) {
      left.push(`UTM still lists machine ${stillListed.uuid} (${stillListed.status})`,);
    }
    if (folderLeft)
      left.push(`the attempt folder ${folder} still stands`,);
    return {
      gone: false,
      left: left.join('; ',),
    };
  }
  if (uuid !== undefined) {
    await removeMachineKeyFolder({ uuid, },);
  }
  return { gone: true, };
};

//endregion Ending one machine
