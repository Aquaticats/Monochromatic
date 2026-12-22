import type {
  AsciinemaPlayerLibrary,
} from './player-types.ts';

declare global {
  /**
   Standalone player library loaded by `asciinema-player.min.js` before the
   page module script.
   */
  const AsciinemaPlayer: AsciinemaPlayerLibrary;
}

export {};
