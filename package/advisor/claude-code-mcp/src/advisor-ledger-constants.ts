/**
 Constants, sentinels and module logger for the advisor call ledger.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';

//region Constants

/**
 Byte value of the newline ending every complete ledger line.
 */
export const NEWLINE_BYTE = 10;

/**
 Zero lower bound used by every non-negative ledger number.
 */
export const NON_NEGATIVE_MINIMUM = 0;

/**
 Sentinel returned when the call ledger file is absent.
 */
export const LEDGER_FILE_ABSENT: unique symbol = Symbol('advisor/ledger-file-absent',);

/**
 Sentinel returned when one ledger line cannot be parsed or validated.
 */
export const INVALID_LEDGER_LINE: unique symbol = Symbol('advisor/invalid-ledger-line',);

/**
 Module logger root for ledger reads and writes.
 */
export const ledgerLogger: Logger = tagged({ tag: 'advisor-claude-code-mcp/advisor-call-ledger', },);

//endregion Constants
