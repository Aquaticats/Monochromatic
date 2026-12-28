#!/usr/bin/env node
/**
 Sets the volume slider of the player itself on a phone and prints what its row says before and after.

 A trial that plays on a phone uses this and leaves the phone's own volume alone (D187, D194). It plays nothing, does
 nothing while something plays, and ends with an error when the row does not say "0%, silent" after 0 was asked for:
 then nothing may be played. No song's name leaves the phone.

 @example
 ```sh
 node set-the-players-own-volume-on-a-phone.ts <serial> 0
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
 What the row says when the player is silent.
 */
const SILENT = '0%, silent';

/**
 The slider's right end, in percent.
 */
const FULL = 100;

/**
 Milliseconds a page of the app gets to appear after a tap.
 */
const PAGE_MILLISECONDS = 1500;

/**
 Milliseconds the app gets to start.
 */
const START_MILLISECONDS = 3500;

/**
 Pixels between the end of the slider and a tap that means this end.
 */
const END_INSET = 12;

/**
 One element of the screen that speaks of the settings or of a percentage.
 */
type Seen = {
  readonly text: string;
  readonly name: string;
  readonly left: number;
  readonly right: number;
  readonly middle: number;
};

/**
 The serial number of the phone and the percentage asked for.
 */
const [serial, asked,] = process.argv.slice(2,);
if (serial === undefined || !/^\d+$/.test(asked ?? '',) || Number(asked,) > FULL)
  throw new Error('usage: <this file> <serial of the phone> <0 to 100>',);

/**
 The percentage the slider is set to.
 */
const percent = Number(asked,);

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
    // grep ends with 1 when nothing matches, which is an answer here.
    if (Error.isError(error,) && ('status' in error) && (error.status === 1))
      return '';
    throw error;
  }
}

/**
 Reads the screen. The phone itself picks out the lines about the settings, so no song's name reaches this computer.

 @returns the elements about the settings and percentages
 */
function look(): readonly Seen[] {
  return phone([
    'uiautomator dump /sdcard/player-volume.xml > /dev/null 2>&1',
    `tr '>' '\\n' < /sdcard/player-volume.xml | grep -E 'content-desc="(Settings|Volume)"|text="[0-9]+%(, silent)?"'`,
    'rm -f /sdcard/player-volume.xml',
  ].join('; ',),).split('\n',).filter(Boolean,).map(function toSeen(line,): Seen {
    /**
     Left, top, right and bottom of the element.
     */
    const [left = 0, top = 0, right = 0, bottom = 0,] = /bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/
      .exec(line,)?.slice(1,).map(Number,) ?? [];
    return {
      text: /text="([^"]*)"/.exec(line,)?.[1] ?? '',
      name: /content-desc="([^"]*)"/.exec(line,)?.[1] ?? '',
      left,
      right,
      middle: Math.round((top + bottom) / 2,),
    };
  },);
}

/**
 Finds an element by its name.

 @param name - content description of the element

 @returns the element

 @throws Error when the screen does not show it
 */
function find(name: string,): Seen {
  /**
   The element of that name.
   */
  const found = look().find(function isNamed(seen,): boolean {
    return seen.name === name;
  },);
  if (found === undefined)
    throw new Error(`the screen shows no "${name}", so nothing may be played`,);
  return found;
}

/**
 Reads the percentage the row shows.

 @returns the row's words, or "no reading"
 */
function says(): string {
  return look().map(function textOf(seen,): string {
    return seen.text;
  },).find(function isPercentage(text,): boolean {
    return text !== '';
  },) ?? 'no reading';
}

if (phone("dumpsys media_session | grep 'state=PLAYING'",) !== '')
  throw new Error('something plays on the phone, so nothing was done',);
phone(`am start -n ${PLAYER}/.MainActivity`,);
await wait(START_MILLISECONDS,);

/**
 The button that opens Settings.
 */
const settings = find('Settings',);
phone(`input tap ${Math.round((settings.left + settings.right) / 2,)} ${settings.middle}`,);
await wait(PAGE_MILLISECONDS,);

/**
 The slider, and what its row said at first.
 */
const slider = find('Volume',);
const before = says();

/**
 Where on the slider the percentage lies; its two ends are met a little inside.
 */
const place = Math.min(
  slider.right - END_INSET,
  Math.max(
    slider.left + END_INSET,
    Math.round(slider.left + (slider.right - slider.left) * percent / FULL,),
  ),
);
phone(`input tap ${place} ${slider.middle}`,);
await wait(PAGE_MILLISECONDS,);

/**
 What the row says now.
 */
const after = says();
phone('input keyevent KEYCODE_BACK',);
console.log(`before: ${before}; now: ${after}`,);
if ((percent === 0) && (after !== SILENT))
  throw new Error(`the player says "${after}" and not "${SILENT}", so nothing may be played`,);
