/**
 Module logger for the Jev sender.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

/**
 Logger every Jev judgment line is tagged with.
 */
export const logger: Logger = tagged({ tag: 'stop-reminder-judge', },);
