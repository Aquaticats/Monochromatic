/**
 Validates and reads the Git LFS batch request body before objects are resolved.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { isOid, } from './oid.ts';

/**
 Batch operations the protocol defines.
 */
export type BatchOperation = 'download' | 'upload';

/**
 One object named in a batch request.
 */
export type BatchObject = {
  /**
   sha256 object id.
   */
  readonly oid: string;
  /**
   Byte length the client believes the object has.
   */
  readonly size: number;
};

/**
 Validated batch request body.
 */
export type BatchRequest = {
  /**
   Whether the client wants to download or upload the listed objects.
   */
  readonly operation: BatchOperation;
  /**
   Objects to resolve.
   */
  readonly objects: readonly BatchObject[];
};

/**
 Thrown when a batch request body fails validation; the message is returned
 to the client with status 400.
 */
export class BatchRequestError extends Error {
  /**
   @param message - reason the body was rejected

   @param options - optional cause, kept for the log line
   */
  constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'BatchRequestError';
  }
}

/**
 Whether `value` is a plain object rather than `null`, an array, or a primitive.

 @param value - parsed JSON value

 @returns `true` for object literals
 */
function isPlainObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Validate one entry of the `objects` array.

 @param value - array entry

 @returns the entry as a {@link BatchObject}

 @throws {@link BatchRequestError} when the entry lacks a well-formed oid or a non-negative integer size
 */
function parseBatchObject(value: unknown,): BatchObject {
  if (!isPlainObject(value,)) {
    throw new BatchRequestError('each object must be an object',);
  }
  /**
   Fields of the entry, still unvalidated.
   */
  const {
    oid,
    size,
  } = value;
  if (((typeof oid) !== 'string') || (!isOid(oid,))) {
    throw new BatchRequestError('each object needs a 64-character lowercase hex oid',);
  }
  if (((typeof size) !== 'number') || (!Number.isInteger(size,))
    || (size < 0)) {
    throw new BatchRequestError(`object ${oid} needs a non-negative integer size`,);
  }
  return {
    oid,
    size,
  };
}

/**
 Validate a parsed batch request body.

 @param payload - parsed JSON body

 @returns validated operation and objects

 @throws {@link BatchRequestError} when the body is not a batch request

 @example
 ```ts
 parseBatchRequest({ operation: 'download', objects: [{ oid: 'a'.repeat(64), size: 1 }] });
 ```
 */
export function parseBatchRequest(payload: unknown,): BatchRequest {
  if (!isPlainObject(payload,)) {
    throw new BatchRequestError('batch request body must be a JSON object',);
  }
  /**
   Fields of the body, still unvalidated.
   */
  const {
    operation,
    objects,
  } = payload;
  if ((operation !== 'download') && (operation !== 'upload')) {
    throw new BatchRequestError('operation must be "download" or "upload"',);
  }
  if (!Array.isArray(objects,)) {
    throw new BatchRequestError('objects must be an array',);
  }
  return {
    operation,
    objects: objects.map(parseBatchObject,),
  };
}

/**
 Parameters for {@link readBatchRequest}.
 */
type ReadBatchRequestParams = {
  /**
   Batch POST whose JSON body lists the requested objects.
   */
  readonly request: Request;
  /**
   Logger for the parse outcome.
   */
  readonly l: Logger;
};

/**
 Read and validate the batch request body.

 @param request - batch POST whose JSON body lists the requested objects

 @param l - logger for the parse outcome

 @returns validated batch request

 @throws {@link BatchRequestError} when the body is not valid JSON or not a batch request

 @example
 ```ts
 await readBatchRequest({ request, l });
 ```
 */
export async function readBatchRequest({
  request,
  l,
}: ReadBatchRequestParams,): Promise<BatchRequest> {
  /**
   Logger tagged with this function's name.
   */
  const rl = tagged({
    tag: readBatchRequest.name,
    l,
  },);
  try {
    return parseBatchRequest(await request.json(),);
  }
  catch (error) {
    if (error instanceof BatchRequestError) {
      rl.warn(`rejecting batch request: ${error.message}`,);
      throw error;
    }
    rl.warn(`rejecting batch request with unparseable JSON: ${String(error,)}`,);
    throw new BatchRequestError(
      'batch request body must be valid JSON',
      { cause: error, },
    );
  }
}
