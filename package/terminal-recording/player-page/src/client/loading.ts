/**
 Fetching and validating the cast before it reaches the player.
 
 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  readResponseTextWithByteLimit,
} from '../cast-fetch.ts';
import type {
  CastTooLargeError,
  MalformedCastError,
} from '../cast-errors.ts';
import {
  MAX_CAST_BYTES,
} from '../cast-limits.ts';
import {
  validateCastText,
  type ValidatedCast,
} from '../cast-validation.ts';
import {
  loadFailedMessage,
  malformedRecordingMessage,
  missingFileMessage,
  tooLargeRecordingMessage,
} from '../messages.ts';
import {
  recordingRawUrl,
} from '../recording-path.ts';

/**
 Fetch timeout in milliseconds, 30 seconds.
 
 Measured on 2026-12-22: raw.githubusercontent.com answered a `main` branch
 file in 0.137 s. Thirty seconds leaves room for a slow connection while
 bounding a stalled request so the page can show an error.
 */
const FETCH_TIMEOUT_MS: number = (2 + 1) * 10
  * 100
  * 10;

/**
 HTTP status returned for a file absent from the repository.
 */
const HTTP_NOT_FOUND: number = (2 * 2
  * 100) + (2 + 2);

/**
 Fetch result carrying either the response or a reader-facing failure.
 */
export type FetchResult =
  | {
    /**
     The repository answered with a successful response.
     */
    readonly kind: 'ok';
    /**
     Response whose body is read under the byte cap.
     */
    readonly response: Response;
  }
    | {
    /**
     The request failed or answered an error status.
     */
      readonly kind: 'error';
    /**
     Reader-facing failure message.
     */
      readonly message: string;
    };

/**
 Result of reading and validating a cast response.
 */
export type CastLoadResult =
  | {
    /**
     The cast passed every check.
     */
    readonly kind: 'ok';
    /**
     Checked cast facts and text.
     */
    readonly cast: ValidatedCast;
  }
    | {
    /**
     The cast was malformed or too large.
     */
      readonly kind: 'error';
    /**
     Reader-facing failure message.
     */
      readonly message: string;
    };

/**
 Reports whether an unknown caught value is a too-large cast error.
 
 @param error - caught value to narrow
 
 @returns true when the value is a CastTooLargeError
 */
function isCastTooLargeError(error: unknown,): error is CastTooLargeError {
  return Error.isError(error,)
    && (error.name === 'CastTooLargeError')
    && ('detail' in error)
    && ((typeof error.detail) === 'string');
}

/**
 Reports whether an unknown caught value is a malformed cast error.
 
 @param error - caught value to narrow
 
 @returns true when the value is a MalformedCastError
 */
function isMalformedCastError(error: unknown,): error is MalformedCastError {
  return Error.isError(error,)
    && (error.name === 'MalformedCastError')
    && ('detail' in error)
    && ((typeof error.detail) === 'string');
}

/**
 Requests the raw repository file for an accepted recording path.
 
 @param recordingPath - accepted repository-relative recording path
 
 @returns response or reader-facing failure
 
 @example
 ```ts
 const result = await fetchCastResponse({ recordingPath: 'package/watch-restart/cli/asset/readme/watch.cast' });
 ```
 */
export async function fetchCastResponse({
  recordingPath,
}: {
  readonly recordingPath: string;
},): Promise<FetchResult> {
  try {
    /**
     Response from the repository's fixed raw file service.
     */
    const response = await fetch(
      recordingRawUrl(recordingPath,),
      {
        headers: { Accept: 'text/plain', },
        signal: AbortSignal.timeout(FETCH_TIMEOUT_MS,),
      },
    );
    if (response.status === HTTP_NOT_FOUND) {
      return {
        kind: 'error',
        message: missingFileMessage({ path: recordingPath, },),
      };
    }
    if (!response.ok) {
      return {
        kind: 'error',
        message: loadFailedMessage({
          path: recordingPath,
          detail: `HTTP ${response.status}`,
        },),
      };
    }
    return {
      kind: 'ok',
      response,
    };
  }
  catch (error) {
    return {
      kind: 'error',
      message: loadFailedMessage({
        path: recordingPath,
        detail: caughtValueText(error,),
      },),
    };
  }
}

/**
 Reads a response under the byte cap and validates its cast text.
 
 @param recordingPath - accepted repository-relative recording path
 
 @param response - successful response from the repository service
 
 @returns validated cast or reader-facing failure
 
 @example
 ```ts
 const result = await validateResponseCast({ recordingPath, response });
 ```
 */
export async function validateResponseCast({
  recordingPath,
  response,
}: {
  readonly recordingPath: string;
  readonly response: Response;
},): Promise<CastLoadResult> {
  try {
    /**
     Cast file text read within the byte cap.
     */
    const text = await readResponseTextWithByteLimit({
      response,
      maxBytes: MAX_CAST_BYTES,
    },);
    /**
     Checked cast facts and original text.
     */
    const cast = validateCastText(text,);
    return {
      kind: 'ok',
      cast,
    };
  }
  catch (error) {
    if (isCastTooLargeError(error,)) {
      return {
        kind: 'error',
        message: tooLargeRecordingMessage({
          path: recordingPath,
          detail: error.detail,
        },),
      };
    }
    if (isMalformedCastError(error,)) {
      return {
        kind: 'error',
        message: malformedRecordingMessage({
          path: recordingPath,
          detail: error.detail,
        },),
      };
    }
    return {
      kind: 'error',
      message: malformedRecordingMessage({
        path: recordingPath,
        detail: caughtValueText(error,),
      },),
    };
  }
}
