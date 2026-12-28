#!/usr/bin/env node
/**
 Measures on a phone what the player's measuring of songs costs while it writes levels: songs a minute, the processor
 time of the player and of Android's media service, and how often a write made Android scan the folder.

 It plays nothing. It sets the media volume to 0, reads it back twice and stops when it does not read 0; it never raises
 the volume again, also not at its end.

 @example
 ```sh
 node music-player-what-writing-levels-costs-on-the-owners-phone-2026-12-25.ts <serial> [seconds a state]
 ```

 @packageDocumentation
 */

import { execFileSync, } from 'node:child_process';
import { setTimeout as wait, } from 'node:timers/promises';

/**
 The player's application ID.
 */
const PLAYER = 'dev.monochromatic.musicplayer';

/**
 Android's process that scans files into its media library.
 */
const MEDIA_SERVICE = 'com.android.providers.media.module';

/**
 Seconds one state is watched when the command line names none, as in the measurement of 2026-12-25.
 */
const DEFAULT_SECONDS = 240;

/**
 Milliseconds Android gets to settle after the state of the phone was changed.
 */
const SETTLE_MILLISECONDS = 5000;

/**
 Milliseconds in a second.
 */
const MILLISECONDS = 1000;

/**
 Seconds in a minute.
 */
const MINUTE = 60;

/**
 The serial number of the phone, and the seconds each state is watched.
 */
const [serial, secondsGiven,] = process.argv.slice(2,);
if (serial === undefined)
  throw new Error('usage: <this file> <serial of the phone> [seconds a state]',);

/**
 How long each state is watched, in seconds.
 */
const seconds = Number(secondsGiven ?? DEFAULT_SECONDS,);

/**
 Runs one line in the phone's shell.

 @param line - shell line for the phone

 @returns what the line printed, empty when it failed
 */
function phone(line: string,): string {
  try {
    return execFileSync(
      process.env['ADB'] ?? 'adb',
      ['-s', serial as string, 'shell', line,],
      {
        encoding: 'utf8',
        maxBuffer: 256 * 1024 * 1024,
        stdio: ['ignore', 'pipe', 'ignore',],
      },
    );
  }
  catch (error) {
    console.error(`the phone refused "${line}": ${String(error,)}`,);
    return '';
  }
}

/**
 Turns the media volume to 0 and reads it back.

 @throws Error when the volume cannot be read or is not 0
 */
function silence(): void {
  phone('cmd audio set-volume 3 0',);
  /**
   The media volume Android reports, or undefined when it reports none.
   */
  const volume = /STREAM_MUSIC:[\s\S]*?streamVolume:(\d+)/.exec(phone('dumpsys audio',),)?.[1];
  if (volume !== '0')
    throw new Error(`the media volume reads ${volume ?? 'nothing'} and not 0, so nothing is started`,);
}

/**
 Finds a process of the phone.

 @param name - process name

 @returns its number, empty when it does not run
 */
function processOf(name: string,): string {
  return /\d+/.exec(phone(`pidof ${name}`,),)?.[0] ?? '';
}

/**
 Reads the processor time a process has used.

 @param process - process number, empty for none

 @returns hundredths of a second in user and system time
 */
function processorTime(process: string,): number {
  if (process === '')
    return 0;
  /**
   The fields behind the process name, which may hold spaces itself.
   */
  const fields = phone(`cat /proc/${process}/stat`,).split(') ',).at(-1,)?.split(' ',) ?? [];
  return Number(fields[11] ?? 0,) + Number(fields[12] ?? 0,);
}

/**
 Reads how many songs the player's notification calls measured.

 @returns the count, 0 when there is no such notification
 */
function measuredSongs(): number {
  /**
   The notifications from the player's first one on.
   */
  const shown = phone('dumpsys notification --noredact',).split(`pkg=${PLAYER}`,)[1] ?? '';
  return Number(/(\d[\d,.]*) of \d/.exec(shown,)?.[1]?.replaceAll(/[,.]/g, '',) ?? 0,);
}

/**
 Watches one state of the phone and prints what it cost.

 @param name - state in words
 */
async function watch(name: string,): Promise<void> {
  /**
   The two processes and their readings when the watch begins.
   */
  const player = processOf(PLAYER,);
  const service = processOf(MEDIA_SERVICE,);
  const since = phone('date +"%m-%d %H:%M:%S.000"',).trim();
  const before = {
    songs: measuredSongs(),
    player: processorTime(player,),
    service: processorTime(service,),
    at: Date.now(),
  };
  await wait(seconds * MILLISECONDS,);
  /**
   Seconds that really passed, with the time the readings took.
   */
  const passed = (Date.now() - before.at) / MILLISECONDS;
  const songs = measuredSongs() - before.songs;
  const scans = phone(`logcat -d -v time -T '${since}' --pid=${service} | grep -c MEDIA_SCANNER_SCAN_FILE`,).trim();
  console.log(
    [
      `${name}: ${passed.toFixed(0,)} s`,
      `songs a minute ${(songs * MINUTE / passed).toFixed(1,)}`,
      `player ${((processorTime(player,) - before.player) / passed).toFixed(0,)}% of a core`,
      `media service ${((processorTime(service,) - before.service) / passed).toFixed(0,)}% of a core`,
      `scans asked ${scans === '' ? 0 : scans}`,
    ].join('; ',),
  );
}

silence();
phone('input keyevent KEYCODE_HOME',);
await wait(SETTLE_MILLISECONDS,);
await watch('another app in front',);
silence();
phone(`am start -n ${PLAYER}/.MainActivity`,);
await wait(SETTLE_MILLISECONDS,);
await watch('player in front',);
phone('input keyevent KEYCODE_SLEEP',);
await wait(SETTLE_MILLISECONDS,);
await watch('screen off',);
silence();
console.log('ended; the media volume stays at 0',);
