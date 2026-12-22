/**
 Options passed to asciinema-player by the host page.
 
 Every option object is built here, and no object carries an `autoPlay` or
 `autoplay` key. Playback therefore waits for the page's real start button in
 every colour scheme and with reduced motion either on or off.
 
 @module
 */

/**
 Option subset this page passes to asciinema-player.
 */
export type PlayerOptions = {
  /**
   Load the recording into the terminal before playback so its first frame and
   duration appear while paused.
   */
  readonly preload: boolean;
  /**
   Playback speed multiplier chosen on the page.
   */
  readonly speed: number;
  /**
   Position in seconds to seek to after loading; zero for a fresh player.
   */
  readonly startAt: number;
  /**
   Built-in player theme name matching the page colour scheme.
   */
  readonly theme: string;
  /**
   Control bar visibility mode; `auto` reveals controls on activity and the
   page CSS reveals them on focus within the player.
   */
  readonly controls: 'auto';
  /**
   Scale the terminal to the host element's width.
   */
  readonly fit: 'width';
};

/**
 Builds the page's player options with no autoplay key.
 
 @param theme - built-in player theme name matching the page colour scheme
 
 @param speed - playback speed multiplier chosen on the page
 
 @param startAt - position in seconds to seek to after loading
 
 @returns options for AsciinemaPlayer.create
 
 @example
 ```ts
 playerOptions({ theme: 'solarized-light', speed: 1, startAt: 0 });
 ```
 */
export function playerOptions({
  theme,
  speed,
  startAt,
}: {
  readonly theme: string;
  readonly speed: number;
  readonly startAt: number;
},): PlayerOptions {
  return {
    preload: true,
    speed,
    startAt,
    theme,
    controls: 'auto',
    fit: 'width',
  };
}
