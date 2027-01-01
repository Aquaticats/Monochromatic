/**
 The merged session's checks of the page Permissions on Linux (D152), in the wide and the narrow window.

 @example
 ```ts
 import { checkPermissions, } from './merged-permissions.ts';

 await checkPermissions(context,);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  routeIs,
  tapKey,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import {
  type Box,
  colorAt,
  countColor,
  loadImage,
} from './image.ts';
import {
  NARROW_WINDOW,
  WIDE_WINDOW,
} from './layout.ts';
import { launchMerged, } from './merged-launch.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import { moveToSettingsRow, } from './settings-row.ts';
import type { UiState, } from './ui-state.ts';

/**
 How long a change on screen is given to be drawn whole, the fade of a message included.
 */
const DRAW_SETTLE_MS = 1_000;

/**
 Height of the header of a Settings page, below which the Permissions page draws nothing.
 */
const HEADER_HEIGHT_PX = 64;

/**
 Left edge of the right pane of the wide window.
 */
const RIGHT_PANE_X = 364;

/**
 Width kept clear of the right pane's edges when its empty part is looked at.
 */
const PANE_EDGE_PX = 4;

/**
 Opens the Permissions page from Settings by the row's name and checks that nothing is drawn below its header.

 @param session - the running launch, on the player page

 @param pane - the part of the window below the page's header, which must be of one color

 @returns what was seen

 @throws CheckFailureError when the page does not open or draws something below its header
 */
async function openPermissionsAndSeeItEmpty(
  {
    session,
    pane,
  }: {
    readonly pane: Box;
    readonly session: Session;
  },
): Promise<string> {
  await press({
    session,
    act: chordKeys({
      mods: [
        'ctrl',
        'alt',
      ],
      key: 's',
    },),
    until: routeIs('Settings',),
    what: 'Settings',
  },);
  await moveToSettingsRow({
    session,
    row: 'permissions',
  },);
  await press({
    session,
    act: tapKey('enter',),
    until: routeIs('Permissions',),
    what: 'the Permissions page',
  },);
  await wait(DRAW_SETTLE_MS,);
  /**
   The page as drawn.
   */
  const page = await loadImage(await session.shot('permissions',),);
  /**
   The color at the middle of the part below the header.
   */
  const background = colorAt({
    image: page,
    x: pane.x + Math.floor(pane.width / 2,),
    y: pane.y + Math.floor(pane.height / 2,),
  },);
  /**
   Pixels of another color there.
   */
  const drawn = (pane.width * pane.height) - countColor({
    image: page,
    box: pane,
    color: background,
  },);
  expect({
    condition: drawn === 0,
    message: `the Permissions page draws ${drawn} pixels below its header`,
  },);
  return 'the row opened the page, which holds nothing below its header';
}

/**
 Condition: Settings shows with its keyboard on the Permissions row.

 @param state - a state of the app

 @returns whether the list is back on that row
 */
function onTheRowAgain(state: UiState,): boolean {
  return (state.route === 'Settings') && (state.settings_row === 'permissions');
}

/**
 Records the Permissions check of the wide window.

 @param context - the run's context
 */
async function checkWidePermissions(context: RunContext,): Promise<void> {
  /**
   The wide launch; leaving the function stops it.
   */
  await using session = await launchMerged({
    context,
    label: 'merged-permissions-wide',
    library: context.library,
    narrow: false,
  },);
  await context.recorder
    .check({
      id: 'merged/permissions-page-wide',
      title: 'wide: the Permissions row of Settings opens its page beside the list, empty below its title (D152)',
      body: async function wide(): Promise<string> {
        /**
         Width of the right pane.
         */
        const paneWidth = WIDE_WINDOW.width - RIGHT_PANE_X;
        return await openPermissionsAndSeeItEmpty({
          session,
          pane: {
            x: RIGHT_PANE_X + PANE_EDGE_PX,
            y: HEADER_HEIGHT_PX,
            width: paneWidth - (2 * PANE_EDGE_PX),
            height: WIDE_WINDOW.height - HEADER_HEIGHT_PX,
          },
        },);
      },
    },);
}

/**
 Records the Permissions checks of the wide and the narrow window.

 @param context - the run's context

 @example
 ```ts
 await checkPermissions(context,);
 ```
 */
export async function checkPermissions(context: RunContext,): Promise<void> {
  await checkWidePermissions(context,);
  /**
   The narrow launch; leaving the function stops it.
   */
  await using session = await launchMerged({
    context,
    label: 'merged-permissions-narrow',
    library: context.library,
    narrow: true,
  },);
  await context.recorder
    .check({
      id: 'merged/permissions-page-narrow',
      title: 'narrow: the Permissions page is empty below its title, and Escape returns to its row (D152)',
      body: async function narrow(): Promise<string> {
        /**
         What opening the page showed.
         */
        const seen = await openPermissionsAndSeeItEmpty({
          session,
          pane: {
            x: 0,
            y: HEADER_HEIGHT_PX,
            width: NARROW_WINDOW.width,
            height: NARROW_WINDOW.height - HEADER_HEIGHT_PX,
          },
        },);
        /**
         The state back on the list.
         */
        const back = await press({
          session,
          act: tapKey('escape',),
          until: onTheRowAgain,
          what: 'Escape back to the Permissions row',
        },);
        return `${seen}; Escape returned to the row ${back.settings_row}`;
      },
    },);
}
