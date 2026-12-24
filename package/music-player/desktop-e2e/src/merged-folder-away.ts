/**
 The merged session's checks of a folder renamed away while the player runs and renamed back: the message that comes up
 in the window is drawn whole, and the list follows the folder's content after its return. A session has a private bus
 with no notification server, so what the player would tell the system comes up in the window.

 @example
 ```ts
 import { checkFolderAwayAndBack, } from './merged-folder-away.ts';

 await checkFolderAwayAndBack(context,);
 ```

 @packageDocumentation
 */

import {
  copyFile,
  rename,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { runCommand, } from './command.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import {
  type Box,
  diffBoxWithin,
  loadImage,
} from './image.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { launchMerged, } from './merged-launch.ts';
import {
  buildSmallLibrary,
  SMALL_LIBRARY_FOLDER,
} from './music-folder-cache-library.ts';
import { visibleTrackTitles, } from './music-folder-cache-probes-log.ts';
import { waitForMeasuringToEnd, } from './music-folder-cache-waits-on-the-app-log.ts';
import { numbersBelow, } from './numbers-below.ts';
import { pollUntilDeadline, } from './poll.ts';
import type { Session, } from './session.ts';

/**
 How long a change on screen is given to be drawn whole, the fade of a message included.
 */
const DRAW_SETTLE_MS = 1_000;

/**
 How long the measuring sweep of a five-track library is given to end.
 */
const SWEEP_MS = 30_000;

/**
 How long the player is given to notice that its folder went or came back: it looks again every three seconds while it
 waits.
 */
const FOLDER_NOTICED_MS = 30_000;

/**
 Pause between two looks at the screen or the log.
 */
const LOOK_PAUSE_MS = 500;

/**
 Height of a message card of one line, which a message that wraps exceeds.
 */
const ONE_LINE_CARD_PX = 48;

/**
 Height of the header of a Settings page, below which the Permissions page draws nothing.
 */
const HEADER_HEIGHT_PX = 64;

/**
 Left edge of the right pane of the wide window.
 */
const RIGHT_PANE_X = 364;

/**
 Name of the folder that goes away, long enough that the message naming it wraps.
 */
const LONG_FOLDER = 'Recordings from the long evening concerts of the winter season';

/**
 What the added file is called, in the folder while it is away.
 */
const ADDED_FILE = '06 Added.wav';

/**
 Title the added file shows as.
 */
const ADDED_TITLE = '06 Added';

/**
 Reads the text drawn in a rectangle of a screenshot.

 @param shot - path of the screenshot

 @param box - rectangle to read

 @returns the words read, as letters and digits only, lowercase

 @throws CheckFailureError when ImageMagick or Tesseract fails
 */
async function wordsDrawnIn(
  {
    shot,
    box,
  }: {
    readonly box: Box;
    readonly shot: string;
  },
): Promise<string> {
  /**
   The rectangle cut out and enlarged, which small text needs to be read.
   */
  const cut = `${shot}.cut.png`;
  /**
   What ImageMagick answered.
   */
  const cropped = await runCommand({
    command: 'magick',
    args: [
      shot,
      '-crop',
      `${box.width}x${box.height}+${box.x}+${box.y}`,
      '+repage',
      '-resize',
      '300%',
      cut,
    ],
  },);
  expect({
    condition: cropped.status === 0,
    message: `magick could not cut the message out: ${cropped.stderr}`,
  },);
  /**
   What Tesseract read.
   */
  const read = await runCommand({
    command: 'tesseract',
    args: [
      cut,
      'stdout',
    ],
  },);
  expect({
    condition: read.status === 0,
    message: `tesseract could not read the message: ${read.stderr}`,
  },);
  return lettersOf(read.stdout,);
}

/**
 Keeps the letters and digits of a text, lowercase, so wrapping and punctuation do not matter to a comparison.

 @param text - any text

 @returns the letters and digits
 */
function lettersOf(text: string,): string {
  /**
   The characters of the text, lowercase.
   */
  const characters = Array.from(text.toLowerCase(),);
  return characters
    .filter(function isLetterOrDigit(character,): boolean {
      return ((character >= 'a') && (character <= 'z')) || ((character >= '0') && (character <= '9'));
    },)
    .join('',);
}

/**
 Reads the track list until it shows the added file or the time for the folder's return is over.

 @param session - the running launch

 @returns the titles read last
 */
async function titlesOnceListed(session: Session,): Promise<readonly string[]> {
  for (const _look of numbersBelow(FOLDER_NOTICED_MS / LOOK_PAUSE_MS,)) {
    /**
     Titles of this look.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the pause before it
    const titles = await visibleTrackTitles(session,);
    if (titles.includes(ADDED_TITLE,))
      return titles;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the pause separates two looks
    await wait(LOOK_PAUSE_MS,);
  }
  return await visibleTrackTitles(session,);
}

/**
 Records the checks of a folder that is renamed away while the player runs and renamed back: the message in the window is
 drawn whole, and the list follows the folder's content after its return.

 @param context - the run's context

 @example
 ```ts
 await checkFolderAwayAndBack(context,);
 ```
 */
export async function checkFolderAwayAndBack(context: RunContext,): Promise<void> {
  /**
   The library of this check, whose own name the message says.
   */
  const library = join(
    context.base,
    LONG_FOLDER,
  );
  /**
   Where the folder is while it is away.
   */
  const away = join(
    context.base,
    'merged-folder-away',
  );
  await buildSmallLibrary(library,);
  /**
   The launch; leaving the function stops it.
   */
  await using session = await launchMerged({
    context,
    label: 'merged-folder-away',
    library,
    narrow: false,
  },);
  await context.recorder
    .check({
      id: 'merged/message-shown-whole',
      title: 'with the open folder renamed away, the message no notification could carry is drawn whole in the window',
      body: async function messageWhole(): Promise<string> {
        expect({
          condition: await waitForMeasuringToEnd({
            session,
            timeoutMs: SWEEP_MS,
          },),
          message: 'the measuring never ended',
        },);
        await wait(DRAW_SETTLE_MS,);
        /**
         The page before anything went.
         */
        const before = await loadImage(await session.shot('folder-there',),);
        await rename(
          library,
          away,
        );
        expect({
          condition: await pollUntilDeadline({
            timeoutMs: FOLDER_NOTICED_MS,
            intervalMs: LOOK_PAUSE_MS,
            check: async function told(): Promise<boolean> {
              return (await session.lines()).some(function saysNotPosted(line,): boolean {
                return line.includes('about a state of the player could not be posted',);
              },);
            },
          },),
          message: 'the player never tried to tell that its folder is gone',
        },);
        await wait(DRAW_SETTLE_MS,);
        /**
         Path of the page with the message.
         */
        const shot = await session.shot('folder-gone-message',);
        /**
         Where the right pane changed: the message card.
         */
        const delta = diffBoxWithin({
          a: before,
          b: await loadImage(shot,),
          area: {
            x: RIGHT_PANE_X,
            y: 0,
            width: WIDE_WINDOW.width - RIGHT_PANE_X,
            height: WIDE_WINDOW.height,
          },
        },);
        expect({
          condition: delta.box !== undefined,
          message: 'no message was drawn',
        },);
        /**
         The card's box; the fallback is never reached after the expectation above.
         */
        const card = delta.box ?? {
          x: 0,
          y: 0,
          width: 0,
          height: 0,
        };
        expect({
          condition: (card.x > RIGHT_PANE_X) && (card.y > HEADER_HEIGHT_PX)
            && ((card.x + card.width) < WIDE_WINDOW.width)
            && ((card.y + card.height) < WIDE_WINDOW.height)
            && (card.height > ONE_LINE_CARD_PX),
          message: `the message is not a wrapped card inside the right pane: ${JSON.stringify(card,)}`,
        },);
        /**
         The words as drawn.
         */
        const words = await wordsDrawnIn({
          shot,
          box: card,
        },);
        for (const part of [
          `The folder ${LONG_FOLDER.slice(
            0,
            LONG_FOLDER.indexOf(' ',),
          )}`,
          'is not there right now',
          'It opens by itself when its drive is back',
        ])
          expect({
            condition: words.includes(lettersOf(part,),),
            message: `the message drawn does not read "${part}": ${words}`,
          },);
        return `a card of ${card.width}x${card.height} at ${card.x},${card.y} reads to its last word`;
      },
    },);
  await context.recorder
    .check({
      id: 'merged/folder-away-and-back',
      title: 'a file added while the folder was renamed away is listed once the folder has its name again',
      body: async function comesBack(): Promise<string> {
        await copyFile(
          join(
            away,
            SMALL_LIBRARY_FOLDER,
            '05 Five.wav',
          ),
          join(
            away,
            SMALL_LIBRARY_FOLDER,
            ADDED_FILE,
          ),
        );
        await rename(
          away,
          library,
        );
        /**
         Titles the list shows once the added one is among them, or those read last.
         */
        const titles = await titlesOnceListed(session,);
        expect({
          condition: titles.includes(ADDED_TITLE,),
          message: `the added file never showed after the folder came back: ${JSON.stringify(titles,)}`,
        },);
        return `the list shows ${JSON.stringify(titles,)}`;
      },
    },);
}
