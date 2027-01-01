/**
 The steps of the Settings, template editor, Licenses and media card pages.

 @module
 */

import {
  description,
  descriptionPrefix,
  LABEL_WAIT_MS,
  LICENSES_BACK,
  PANEL_SETTLE_MS,
  playSteps,
  seekSteps,
  text,
  textContaining,
  type AndroidStep,
} from './steps.ts';

/**
 The steps of the Permissions page: open Settings, open Permissions, wait for the first entry's title, shoot it, and go
 back to the player.

 @returns the steps, in order

 @example
 ```ts
 permissionsSteps();
 ```
 */
export function permissionsSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Auto-play on select',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'swipeUp',
      fromYFraction: 0.8,
      toYFraction: 0.2,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'tap',
      label: text('Permissions',),
    },
    {
      does: 'waitFor',
      label: text('Music on this device',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'permissions',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the Settings page: wait for a measured track level in the list, open Settings from the header, wait for
 its first row, shoot it, and close it.

 The level wait sits before the Settings tap because the Settings page covers the track list on the cover layout, so
 the measured `dBTP` label is only visible on the page the tap leaves.

 @returns the steps, in order

 @example
 ```ts
 settingsSteps();
 ```
 */
export function settingsSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'waitFor',
      label: textContaining('dBTP',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Auto-play on select',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'settings',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the template editor over a library whose files sit in no folder: open Settings, open the `Track rows`
 template, wait for its fields, and shoot it.

 @returns the steps, in order

 @example
 ```ts
 templateNoneSteps();
 ```
 */
export function templateNoneSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Track rows',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: text('Track rows',),
    },
    {
      does: 'waitFor',
      label: text('Fields',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'template-none',
    },
  ];
}


/**
 Open Licenses from Settings and wait for the notices in the detail pane or Back on the cover display.

 @param wide - whether the list stays beside the notices

 @returns the steps, in order

 @example
 ```ts
 licensesSteps();
 ```
 */
export function licensesSteps(wide = false,): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Auto-play on select',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'swipeUp',
      fromYFraction: 0.8,
      toYFraction: 0.2,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'tap',
      label: text('Licenses',),
    },
    {
      does: 'waitFor',
      label: wide ? textContaining('for Android: license notices',) : description(LICENSES_BACK,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'licenses',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the platform's media card: play the track, then shoot the card the platform draws from the app's media
 session on the notification shade and on the lock screen.

 The track plays while both are shot, because the card carries the transport controls only for a session that is
 active, and the lock screen is woken over the app rather than over a cold start.

 @returns the steps, in order

 @example
 ```ts
 mediaCardSteps();
 ```
 */
export function mediaCardSteps(): readonly AndroidStep[] {
  return [
    ...playSteps(),
    ...seekSteps(),
    {
      does: 'ensurePlaying',
    },
    {
      does: 'shootCard',
      surface: 'notification',
      view: 'notification',
    },
    {
      does: 'shootCard',
      surface: 'lock-screen',
      view: 'lock-screen',
    },
  ];
}
