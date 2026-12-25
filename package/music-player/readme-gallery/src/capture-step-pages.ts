/**
 The steps of the app's pages: Search with results and with none, and the Settings page up to the Licenses page it opens.

 @example
 ```ts
 import { settingsAndLicensesSteps, } from './capture-step-pages.ts';

 settingsAndLicensesSteps().length;
 ```

 @packageDocumentation
 */

import {
  SEARCH_CHORD,
  SEARCH_QUERY,
  SETTINGS_CHORD,
  SETTINGS_SETTLE_MS,
  TYPE_SETTLE_MS,
  type CaptureStep,
} from './capture-steps.ts';

/**
 The Search query that matches nothing in the invented library, for the page's own no-results state.

 It is made up: three letters no invented folder or title holds together, and the capture reads the page's status text
 rather than assuming which words it uses.
 */
export const SEARCH_NONE_QUERY = 'qqq';


/**
 The steps of a Search view: open the page, type the query, wait for the results, shoot, and close the page.

 @returns the steps, in order

 @example
 ```ts
 searchSteps();
 ```
 */
export function searchSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...SEARCH_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'search-open',
    },
    {
      does: 'type',
      text: SEARCH_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'search',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}


/**
 The steps of the Search page with no results: open it, type a query the library cannot match, wait for the page's
 status text, and shoot it.

 @returns the steps, in order

 @example
 ```ts
 searchNoneSteps();
 ```
 */
export function searchNoneSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...SEARCH_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'search-open',
    },
    {
      does: 'type',
      text: SEARCH_NONE_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'search-none',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}


/**
 Text size and Memory sit between the Appearance switches and Licenses in the list, and each opens its own page in the two-pane window.
 End reaches Licenses; from there one Up reaches the Memory row and two Ups reach the Text size row.
 Each page is closed with Escape before Settings opens again.

 @returns steps for the default list, the Text size page, the Memory page with a chosen limit, and the notices

 @example
 ```ts
 settingsAndLicensesSteps();
 ```
 */
export function settingsAndLicensesSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'settings',
    },
    {
      does: 'tap',
      key: 'end',
    },
    // Licenses is last, then Permissions, then Memory, then Text size: three Ups reach the Text size row.
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'text-size-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'text-size',
    },
    {
      does: 'tap',
      key: 'escape',
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'end',
    },
    // Licenses is last and Memory is two rows above it, below Permissions.
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'memory-number-focused',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    // Right steps the shown Automatic size to the next larger power of two in MB, which is a chosen size and makes Reset to Automatic active.
    {
      does: 'tap',
      key: 'right',
    },
    {
      does: 'waitForState',
      condition: 'memory-chosen',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'memory',
    },
    {
      does: 'tap',
      key: 'escape',
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    // Permissions is the row above Licenses in the About group.
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'end',
    },
    {
      does: 'tap',
      key: 'up',
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'permissions-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'permissions',
    },
    {
      does: 'tap',
      key: 'escape',
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'end',
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'licenses-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'licenses',
    },
    {
      does: 'tap',
      key: 'escape',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}
