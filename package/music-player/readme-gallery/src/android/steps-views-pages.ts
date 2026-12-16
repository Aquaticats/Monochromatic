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
  type AndroidStep,
} from './steps.ts';

/**
 The steps of the Settings page: open it from the header, wait for its first row, shoot it, and close it.

 @returns the steps, in order

 @example
 ```ts
 settingsSteps();
 ```
 */
export function settingsSteps(): readonly AndroidStep[] {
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
 The steps of the Licenses page: open Settings, open the Licenses row, wait for the page's own Back control, shoot it,
 and leave both pages.

 The Settings page's Back control is waited for first, so the tap that opens the Licenses row lands on the page it
 belongs to rather than on the player underneath it.

 @returns the steps, in order

 @example
 ```ts
 licensesSteps();
 ```
 */
export function licensesSteps(): readonly AndroidStep[] {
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
      does: 'tap',
      label: text('Licenses',),
    },
    {
      does: 'waitFor',
      label: description(LICENSES_BACK,),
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
