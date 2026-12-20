/**
 Tagged logger root shared by every advisor-dsh-plugin module. @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

//region Public API

/**
 Logger root for advisor-dsh-plugin modules.

 @example
 ```ts
 const innerL = tagged({ tag: myFn.name, l: dshAdvisorLogger, },);
 ```
 */
export const dshAdvisorLogger: Logger = tagged({
  tag: 'dsh-advisor',
},);

//endregion Public API
