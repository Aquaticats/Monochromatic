/**
 The tagged logger both halves of the failure decision write through, naming members, decisions and a
 policy stop's own text; it never logs credentials, quota bodies or any other raw provider message.
 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

//region Logging

/**
 Logger for failure decisions. It names members, decisions and a policy stop's own text; it never logs
 credentials, quota bodies or any other raw provider message.
 */
export const failureDecisionLogger: Logger = tagged({ tag: 'rate-limit-fallback', },);


//endregion Logging
