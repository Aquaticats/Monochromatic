/**
 The service's logger, tagged once so every line names the service and goes to standard error.
 
 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

/**
 Module logger, routed to standard error before its first line.
 */
export const serviceLogger: Logger = tagged({ tag: 'hooks-answered-by-one-service', },);
