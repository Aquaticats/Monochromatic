/**
 Page state and colour-scheme selection for the recording player.
 
 @module
 */

import type {
  AsciinemaPlayerInstance,
} from '../player-types.ts';

/**
 Initial playback speed multiplier.
 */
export const INITIAL_SPEED: number = 1;

/**
 Player theme used with a light system colour scheme.
 */
const LIGHT_THEME: string = 'modus-operandi';

/**
 Player theme used with a dark system colour scheme.
 */
const DARK_THEME: string = 'modus-vivendi';

/**
 Media query that reports a dark system colour scheme.
 */
const DARK_SCHEME_QUERY: string = '(prefers-color-scheme: dark)';

/**
 Media query matching the viewer's colour scheme.
 */
export const colorSchemeQuery: MediaQueryList = globalThis.matchMedia(DARK_SCHEME_QUERY,);

/**
 Mutable page state stored on one object, keeping module state const.
 */
export type PageState = {
  /**
   Selected playback speed multiplier.
   */
  speed: number;
  /**
   Whether playback is currently running.
   */
  playing: boolean;
  /**
   Accepted recording path once the query has been checked.
   */
  path?: string;
  /**
   Validated cast text once it has been fetched and checked.
   */
  castText?: string;
  /**
   Current player instance while a recording is displayed.
   */
  player?: AsciinemaPlayerInstance;
};

/**
 Current page state.
 */
export const state: PageState = {
  speed: INITIAL_SPEED,
  playing: false,
};

/**
 Returns the player theme matching the viewer's current colour scheme.
 
 @returns `modus-vivendi` for dark scheme and `modus-operandi` otherwise
 
 @internal
 */
export function currentTheme(): string {
  return colorSchemeQuery.matches ? DARK_THEME : LIGHT_THEME;
}
