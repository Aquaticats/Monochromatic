/**
 Finding the moment that shows the last screen of a recording.

 A scenario pauses before it leaves the shell, so that a viewer can read the
 last screen. The end of that pause is the moment for a still picture.
 
 @module
 */

import { ReadmeImagesError, } from './errors.ts';

/**
 Shortest pause, in seconds, that counts as time to read a screen.
 */
const READING_PAUSE_SECONDS = 1;

/**
 Time, in seconds, before the end of the pause at which the picture is taken.
 */
const BEFORE_THE_NEXT_KEY_SECONDS = 0.05;

/**
 Decimal places asg takes a time with.
 */
const TIME_DECIMALS = 3;

/**
 Returns the moment just before the last reading pause ends.
 
 @param castText - asciicast v3 text, whose events carry the time since the one before
 
 @returns seconds from the start of the recording
 
 @throws ReadmeImagesError when no pause is long enough
 
 @example
 ```ts
 const stillTime = lastScreenTime(castText);
 ```
 */
export function lastScreenTime(castText: string,): number {
  /**
   Time reached, and the end of the last pause long enough.
   */
  const time = {
    reached: 0,
    pauseEnd: 0,
  };
  for (const line of castText.split('\n',)
    .slice(1,)) {
    if (line === '')
      continue;
    /**
     Event of this line; its first item is the time since the event before it.
     */
    const event: unknown = JSON.parse(line,);
    /**
     Seconds since the event before it.
     */
    const pause: unknown = Array.isArray(event,) ? event[0] : undefined;
    if ((typeof pause) !== 'number')
      throw new ReadmeImagesError({ detail: `the cast line "${line}" has no time`, },);
    time.reached += pause;
    if (pause >= READING_PAUSE_SECONDS)
      time.pauseEnd = time.reached;
  }
  if (time.pauseEnd === 0) {
    throw new ReadmeImagesError({
      detail: `the recording has no pause of ${String(READING_PAUSE_SECONDS,)} second, so its last screen cannot be found; name the still time in seconds`,
    },);
  }
  return Number((time.pauseEnd - BEFORE_THE_NEXT_KEY_SECONDS).toFixed(TIME_DECIMALS,),);
}
