import * as v from 'valibot';

import { isDecimalIntegerText, } from './decimal-integer-text.ts';

/**
 Default port number for the RSS server when no environment variable is set.
 
 @see {@link PORT} for the actual port used by the server
 */
const DEFAULT_PORT = 4_112;

/**
 Lowest TCP port number a server may listen on.
 Zero asks the operating system to choose a free port.
 */
const LOWEST_PORT = 0;

/**
 Highest TCP port number a server may listen on.
 */
const HIGHEST_PORT = 65_535;

/**
 Validated port number schema: a non-empty decimal integer in the TCP port range, zero included.
 */
const PORT_SCHEMA = v.pipe(
  v.string(),
  v.check(
    isDecimalIntegerText,
    'Expected a decimal integer port number',
  ),
  v.transform(Number,),
  v.safeInteger(),
  v.minValue(LOWEST_PORT,),
  v.maxValue(HIGHEST_PORT,),
);

/**
 Port number on which the RSS server will listen for incoming requests.
 Can be overridden by setting the RSS_PORT environment variable.
 
 @see {@link DEFAULT_PORT} for the fallback port value
 */
export const PORT: number = v.parse(
  PORT_SCHEMA,
  String(
    process.env
      .RSS_PORT
      ?? DEFAULT_PORT,
  ),
);
