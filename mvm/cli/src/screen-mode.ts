/**
 Whether a local guest gets a screen: a video card whose picture
 `mvm screenshot` saves.

 The owner chose on 2026-12-18 that a create can switch it, and that it is on for
 Windows and ReactOS guests and off for Linux guests when the create names
 nothing (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).
 A Linux guest of this package has only its serial console, so its screen would
 show a text console and nothing `mvm shell` does not already show.

 @module
 */

import type { OsFamily, } from './registry.ts';

//region The modes

/**
 `on` gives the guest a video card, `off` gives it none.

 @example
 ```ts
 const mode: ScreenMode = 'on';
 ```
 */
export type ScreenMode = 'off' | 'on';

/**
 Every mode, in the order a usage message lists them.
 */
export const SCREEN_MODES: readonly ScreenMode[] = [
  'on',
  'off',
];

/**
 Checks that a value an MCP client sent is a screen mode.

 @param value - what the client sent

 @returns whether `value` is `on` or `off`

 @example
 ```ts
 isScreenMode('on'); // => true
 isScreenMode('yes'); // => false
 ```
 */
export function isScreenMode(value: unknown,): value is ScreenMode {
  return (value === 'on') || (value === 'off');
}

/**
 The mode a guest gets when its create names none, and the mode a guest recorded
 before mvm stored one is read as: Windows guests always had a video card, Linux
 guests never had one.

 @param osFamily - the guest's family

 @returns `on` for Windows and ReactOS, `off` for Linux

 @example
 ```ts
 defaultScreenOf('reactos'); // => 'on'
 ```
 */
export function defaultScreenOf(osFamily: OsFamily,): ScreenMode {
  return DEFAULT_SCREEN_OF_FAMILY[osFamily];
}

/**
 The screen each family gets when nothing is asked.
 */
const DEFAULT_SCREEN_OF_FAMILY: Readonly<Record<OsFamily, ScreenMode>> = {
  linux: 'off',
  reactos: 'on',
  windows: 'on',
};

//endregion The modes

//region The refusals

/**
 The sentence a call that asked for a screen beside a source machine to clone is
 refused with, shared by the CLI and the MCP tool so both say the same thing.

 @param source - the machine the call would clone

 @returns the refusal

 @example
 ```ts
 screenOnACloneMessage({ source: 'base-01' });
 ```
 */
export function screenOnACloneMessage({ source, }: { readonly source: string; },): string {
  return `a clone of ${source} keeps the screen setting ${source} was made with, so a screen setting cannot be honoured beside it: drop the source machine to choose the screen, or drop the screen setting and clone as the source is`;
}

/**
 Refuses a screen setting beside a source machine to clone, before anything is
 copied: a clone keeps its source's setting.

 @param screen - the mode the call asked for, or `undefined` when it named none

 @param source - the machine the call would clone

 @throws Error when a clone was asked for with a screen setting

 @example
 ```ts
 refuseScreenOnAClone({ screen: 'on', source: 'base-01' });
 ```
 */
export function refuseScreenOnAClone({
  screen,
  source,
}: {
  readonly screen?: ScreenMode;
  readonly source: string;
},): void {
  if (screen === undefined)
    return;
  throw new Error(screenOnACloneMessage({ source, },),);
}

/**
 Refuses a ReactOS guest without a screen. One made with `--screen off` never
 had its guest agent answer, with its devices in the same PCI slots as a guest
 that has a screen, measured on 2026-12-19
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`), so mvm does
 not make one that would only time out.

 @param osFamily - the family of the guest asked for

 @param screen - the screen setting asked for, or omitted for the family's own

 @throws Error when a ReactOS guest is asked to have no screen

 @example
 ```ts
 refuseReactosWithoutScreen({ osFamily: 'reactos', screen: 'off' }); // throws
 ```
 */
export function refuseReactosWithoutScreen({
  osFamily,
  screen,
}: {
  readonly osFamily: OsFamily;
  readonly screen?: ScreenMode;
},): void {
  if ((osFamily !== 'reactos') || (screen !== 'off'))
    return;
  throw new Error(
    'a ReactOS guest needs its screen: one made with --screen off never had its guest agent answer, so mvm makes none; drop --screen off',
  );
}

//endregion The refusals
