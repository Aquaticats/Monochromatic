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
 The Settings rows the keyboard passes to reach the Licenses row: the two template rows, the Auto-play switch row, the
 four Text size stepper rows, the Reset text sizes row, and the Licenses row itself.

 Producer: `package/music-player/desktop-app/ui/settings.slint`, where `licenses-index` is `rows.length + 6` and the two
 templates make `rows.length` 2.
 */
export const SETTINGS_ROWS_BEFORE_LICENSES = 8;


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
 The steps of the Settings view: open the page, wait for its field list, shoot, and close the page.

 @returns the steps, in order

 @example
 ```ts
 settingsSteps();
 ```
 */
export function settingsSteps(): readonly CaptureStep[] {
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
      key: 'escape',
    },
  ];
}


/**
 The steps of the Settings view and then the Licenses page: open Settings, shoot it, walk the list to its Licenses row,
 open the page, shoot it, and close both.

 @returns the steps, in order

 @example
 ```ts
 settingsAndLicensesSteps();
 ```
 */
export function settingsAndLicensesSteps(): readonly CaptureStep[] {
  /**
   One press of Down per row between the first template and the Licenses row.
   */
  const walks: readonly CaptureStep[] = Array.from(
    { length: SETTINGS_ROWS_BEFORE_LICENSES, },
    function down(): CaptureStep {
      return {
        does: 'tap',
        key: 'down',
      };
    },
  );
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
    ...walks,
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
