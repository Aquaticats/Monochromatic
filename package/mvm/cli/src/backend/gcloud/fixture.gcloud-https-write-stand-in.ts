/**
 The stateful Compute Engine write stand-in, extended from the same HTTP server
 fixture the read tests use. It answers inserts, deletes and label patches with
 operations, waits operations by name, deduplicates request ids and can lose an
 answer after applying a change.

 Every project, account and token here is made up for the test.

 @module
 */

import type {
  IncomingMessage,
  ServerResponse,
} from 'node:http';

import type { ReadonlyDeep, } from 'type-fest';

import type { GcloudHttpsHandler, } from './fixture.gcloud-https-server.ts';

//region Constants

/**
 API root prefix of the local test server's path.
 */
const COMPUTE_API_PATH = '/compute/v1';

/**
 Separator of the path segments the stand-in reads.
 */
const PATH_SEPARATOR = '/';

/**
 Status Google Cloud gives a create whose name is taken.
 */
const CONFLICT_STATUS = 409;

/**
 Status Google Cloud gives for a resource it does not hold.
 */
const NOT_FOUND_STATUS = 404;

/**
 Status Google Cloud gives for a request the stand-in cannot read.
 */
const BAD_REQUEST_STATUS = 400;

/**
 HTTP status of a successful answer.
 */
const OK_STATUS = 200;

/**
 Status of an operation still running.
 */
const RUNNING_STATUS = 'RUNNING';

/**
 Status of an operation finished.
 */
const DONE_STATUS = 'DONE';

/**
 Number of path segments in a resource collection path.
 */
const COLLECTION_SEGMENTS = 6;

/**
 Number of path segments in one resource path.
 */
const RESOURCE_SEGMENTS = 7;

/**
 Fields a disk insert body may carry.
 */
const DISK_INSERT_FIELDS: ReadonlySet<string> = new Set([
  'labels',
  'name',
  'sizeGb',
  'sourceImage',
  'type',
],);

/**
 Fields an instance insert body may carry.
 */
const INSTANCE_INSERT_FIELDS: ReadonlySet<string> = new Set([
  'disks',
  'labels',
  'machineType',
  'metadata',
  'name',
  'networkInterfaces',
  'scheduling',
  'serviceAccounts',
  'tags',
],);

/**
 Fields of one attached or initialized disk in an instance body.
 */
const DISK_FIELDS: ReadonlySet<string> = new Set([
  'autoDelete',
  'boot',
  'deviceName',
  'initializeParams',
  'source',
],);

/**
 Fields of disk initialize parameters in an instance body.
 */
const INITIALIZE_PARAMS_FIELDS: ReadonlySet<string> = new Set([
  'diskSizeGb',
  'diskType',
  'sourceImage',
  'sourceSnapshot',
],);

/**
 Fields of the metadata object in an instance body.
 */
const METADATA_FIELDS: ReadonlySet<string> = new Set(['items',],);

/**
 Fields of one network interface in an instance body.
 */
const NETWORK_INTERFACE_FIELDS: ReadonlySet<string> = new Set([
  'accessConfigs',
  'network',
  'subnetwork',
],);

/**
 Fields of one access configuration in an instance body.
 */
const ACCESS_CONFIG_FIELDS: ReadonlySet<string> = new Set([
  'name',
  'type',
],);

/**
 Fields of the scheduling object in an instance body.
 */
const SCHEDULING_FIELDS: ReadonlySet<string> = new Set([
  'automaticRestart',
  'instanceTerminationAction',
  'maxRunDuration',
  'onHostMaintenance',
  'provisioningModel',
],);

/**
 Fields of the tags object in an instance body.
 */
const TAGS_FIELDS: ReadonlySet<string> = new Set(['items',],);

/**
 Fields a disk label-setting body may carry.
 */
const SET_LABELS_FIELDS: ReadonlySet<string> = new Set([
  'labelFingerprint',
  'labels',
],);

/**
 Fields the body of one POST may carry, by what its path asks for.

 @param path - API path below the root

 @returns the allowed top-level fields

 @example
 ```ts
 allowedFieldsOf('/projects/p/zones/z/disks/d/setLabels'); // labelFingerprint, labels
 ```
 */
function allowedFieldsOf(path: string,): ReadonlySet<string> {
  if (path.endsWith('/setLabels',))
    return SET_LABELS_FIELDS;
  return path.includes('/disks',) ? DISK_INSERT_FIELDS : INSTANCE_INSERT_FIELDS;
}

/**
 UUID shape Compute Engine accepts for a request id: eight, four, four, four,
 twelve hexadecimal digits.
 */
const UUID_PATTERN = '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$';

/**
 The zero UUID Compute Engine refuses as a request id.
 */
const ZERO_UUID = '00000000-0000-0000-0000-000000000000';

/**
 Whether the text is a valid non-zero UUID.

 @param text - candidate request id

 @returns whether Compute Engine would accept it

 @example
 ```ts
 isValidRequestId('3f2a4b1c-1a2b-4c3d-9e8f-123456789abc');
 ```
 */
function isValidRequestId(text: string,): boolean {
  if (text === ZERO_UUID)
    return false;
  // Fixed length and character classes, matched once against one query value.
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- a UUID is a fixed-shape 36-character token matched once
  return new RegExp(
    UUID_PATTERN,
    'u',
  ).test(text,);
}

/**
 Checks the fields of an object against an allowed set.

 @param value - object to check

 @param allowed - fields the API accepts

 @returns the first unknown field, or empty text

 @example
 ```ts
 unknownFieldOf({ name: 'a' }, DISK_INSERT_FIELDS);
 ```
 */
function unknownFieldOf({
  allowed,
  value,
}: {
  readonly allowed: ReadonlySet<string>;
  readonly value: Readonly<Record<string, unknown>>;
},): string {
  for (const key of Object.keys(value,)) {
    if (!allowed.has(key,))
      return key;
  }
  return '';
}

/**
 Checks the nested fields of a write body the API refuses when unknown.

 @param body - request body

 @param kind - resource kind the body belongs to

 @returns the first unknown field, or empty text

 @example
 ```ts
 unknownNestedFieldOf({ body, kind: 'disks' });
 ```
 */
function unknownNestedFieldOf({
  body,
  kind,
}: {
  readonly body: Readonly<Record<string, unknown>>;
  readonly kind: string;
},): string {
  if (kind === 'disks') {
    if (!isRecordLike(body.labels,))
      return '';
    return '';
  }
  if (Array.isArray(body.disks,)) {
    for (const entry of body.disks) {
      if (!isRecordLike(entry,))
        continue;
      /**
       Unknown field found, or empty text.
       */
      const diskUnknown = unknownFieldOf({
        allowed: DISK_FIELDS,
        value: entry,
      },);
      if (diskUnknown !== '')
        return diskUnknown;
      if (isRecordLike(entry.initializeParams,)) {
        /**
         Unknown field found, or empty text.
         */
        const paramsUnknown = unknownFieldOf({
          allowed: INITIALIZE_PARAMS_FIELDS,
          value: entry.initializeParams,
        },);
        if (paramsUnknown !== '')
          return paramsUnknown;
      }
    }
  }
  if (isRecordLike(body.metadata,)) {
    /**
     Unknown field found, or empty text.
     */
    const metadataUnknown = unknownFieldOf({
      allowed: METADATA_FIELDS,
      value: body.metadata,
    },);
    if (metadataUnknown !== '')
      return metadataUnknown;
  }
  if (Array.isArray(body.networkInterfaces,)) {
    for (const entry of body.networkInterfaces) {
      if (!isRecordLike(entry,))
        continue;
      /**
       Unknown field found, or empty text.
       */
      const interfaceUnknown = unknownFieldOf({
        allowed: NETWORK_INTERFACE_FIELDS,
        value: entry,
      },);
      if (interfaceUnknown !== '')
        return interfaceUnknown;
      if (!Array.isArray(entry.accessConfigs,))
        continue;
      for (const access of entry.accessConfigs) {
        if (!isRecordLike(access,))
          continue;
        /**
         Unknown field found, or empty text.
         */
        const accessUnknown = unknownFieldOf({
          allowed: ACCESS_CONFIG_FIELDS,
          value: access,
        },);
        if (accessUnknown !== '')
          return accessUnknown;
      }
    }
  }
  if (isRecordLike(body.scheduling,)) {
    /**
     Unknown field found, or empty text.
     */
    const schedulingUnknown = unknownFieldOf({
      allowed: SCHEDULING_FIELDS,
      value: body.scheduling,
    },);
    if (schedulingUnknown !== '')
      return schedulingUnknown;
  }
  if (isRecordLike(body.tags,)) {
    /**
     Unknown field found, or empty text.
     */
    const tagsUnknown = unknownFieldOf({
      allowed: TAGS_FIELDS,
      value: body.tags,
    },);
    if (tagsUnknown !== '')
      return tagsUnknown;
  }
  return '';
}

//endregion Constants

//region Types

/**
 One Compute Engine resource the write stand-in holds.
 */
export type GcloudHttpsStandInResource = {
  /**
   Resource name.
   */
  readonly name: string;
  /**
   Zone the resource stands in.
   */
  readonly zone: string;
  /**
   Labels the resource carries.
   */
  labels: Record<string, string>;
  /**
   Fingerprint of the resource's labels.
   */
  labelFingerprint: string;
  /**
   Resource status.
   */
  readonly status: string;
  /**
   Every other create field the resource keeps.
   */
  readonly [field: string]: unknown;
};

/**
 One operation the write stand-in answers.
 */
export type GcloudHttpsStandInOperation = {
  /**
   Operation name the wait call names.
   */
  readonly name: string;
  /**
   Zone the operation belongs to.
   */
  readonly zone: string;
  /**
   Operation status.
   */
  status: string;
  /**
   Operation error, absent for success.
   */
  readonly error?: Record<string, unknown>;
  /**
   Wait polls still answered RUNNING.
   */
  waitPolls: number;
};

/**
 What a refusal injected by a case asks the server to answer.
 */
export type GcloudHttpsStandInFailure =
  | {
    /**
     Kind of injected answer.
     */
    readonly kind: 'http';
    /**
     HTTP status to answer.
     */
    readonly status: number;
    /**
     JSON body to answer.
     */
    readonly body: unknown
  }
    | {
    /**
     Kind of injected answer.
     */
      readonly kind: 'operation';
    /**
     Error object the operation carries.
     */
      readonly error: Record<string, unknown>
    };

/**
 Request facts the failure hook and the state read.
 */
export type GcloudHttpsStandInRequest = {
  /**
   Parsed request body, when it carried one.
   */
  readonly body?: unknown;
  /**
   HTTP method.
   */
  readonly method: string;
  /**
   Path below the API root.
   */
  readonly path: string;
  /**
   Query string.
   */
  readonly query: string;
};

/**
 State and handler of the Compute Engine write stand-in.
 */
export type GcloudHttpsWriteStandIn = {
  /**
   Handler passed to the shared HTTP server fixture.
   */
  readonly handler: GcloudHttpsHandler;
  /**
   State the cases inspect and configure.
   */
  readonly state: {
    /**
     Disks held.
     */
    readonly disks: Map<string, GcloudHttpsStandInResource>;
    /**
     Instances held.
     */
    readonly instances: Map<string, GcloudHttpsStandInResource>;
    /**
     Operations answered.
     */
    readonly operations: Map<string, GcloudHttpsStandInOperation>;
    /**
     Request ids already answered.
     */
    readonly requestIds: Map<string, { readonly operationName: string }>;
    /**
     Requests received, with their parsed bodies.
     */
    readonly requests: GcloudHttpsStandInRequest[];
    /**
     Injects a refusal before the stand-in acts, when set.
     */
    failFor?: (request: GcloudHttpsStandInRequest,) => GcloudHttpsStandInFailure;
    /**
     Mutating requests whose next success loses its answer; keyed `METHOD path`.
     */
    readonly dropAnswerOnce: Set<string>;
    /**
     Wait polls each operation answers RUNNING before it turns DONE.
     */
    waitPolls: number;
  };
};

/**
 Parts of one resource collection path.
 */
type GcloudHttpsStandInParts = {
  /**
   Resource kind, empty when the path is not a resource path.
   */
  readonly kind: string;
  /**
   Resource name, empty for the collection.
   */
  readonly name: string;
  /**
   Zone of the path.
   */
  readonly zone: string;
};

//endregion Types

//region Helpers

/**
 Answers one request with JSON.

 @param response - HTTP response

 @param status - HTTP status

 @param body - JSON body

 @example
 ```ts
 answerJson({ body: {}, response, status: 200 });
 ```
 */
function answerJson({
  body,
  response,
  status,
}: {
  readonly body: unknown;
  readonly response: ServerResponse;
  readonly status: number;
},): void {
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(body,),);
}

/**
 The operation body Google Cloud answers.

 @param operation - operation record

 @returns the API's operation JSON

 @example
 ```ts
 operationBody(operation);
 ```
 */
function operationBody(operation: ReadonlyDeep<{
  readonly name: string;
  readonly status: string;
  readonly zone: string;
  readonly error?: Record<string, unknown>;
}>,): Record<string, unknown> {
  return {
    ...((operation.error === undefined) ? {} : { error: operation.error, }),
    kind: 'compute#operation',
    name: operation.name,
    operationType: 'insert',
    status: operation.status,
    zone: `https://example.invalid/compute/v1/projects/stand-in/zones/${operation.zone}`,
  };
}

/**
 Resource record with zone and labels in the API's JSON shape.

 @param resource - resource to print

 @returns the API's resource JSON

 @example
 ```ts
 resourceRecord(resource);
 ```
 */
function resourceRecord(resource: GcloudHttpsStandInResource,): Record<string, unknown> {
  return {
    ...resource,
    labels: resource.labels,
    zone: `https://example.invalid/compute/v1/projects/stand-in/zones/${resource.zone}`,
  };
}

/**
 Resource not-found body.

 @param zone - zone of the path

 @param kind - resource kind

 @param name - resource name

 @returns the API's not-found error body

 @example
 ```ts
 notFoundBody({ zone: 'z', kind: 'disks', name: 'd' });
 ```
 */
function notFoundBody({
  kind,
  name,
  zone,
}: {
  readonly kind: string;
  readonly name: string;
  readonly zone: string;
},): Record<string, unknown> {
  /**
   Message naming the missing resource.
   */
  const message = `The resource 'projects/stand-in/zones/${zone}/${kind}/${name}' was not found`;
  return {
    error: {
      code: NOT_FOUND_STATUS,
      errors: [{
        code: 'notFound',
        message,
        reason: 'notFound',
      },],
      message,
    },
  };
}

/**
 Whether the value is a plain JSON object the stand-in can read fields from.

 @param value - value to inspect

 @returns whether it is a record

 @example
 ```ts
 isRecordLike({});
 ```
 */
function isRecordLike(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Strings of a label map read from a JSON object, keeping only text entries.

 @param value - value to inspect

 @returns label map

 @example
 ```ts
 labelsLike({ mvm: 'true' });
 ```
 */
function labelsLike(value: unknown,): Record<string, string> {
  if (!isRecordLike(value,))
    return {};
  /**
   Label entries kept.
   */
  const entries: [
    string,
    string
  ][] = [];
  for (const [key, entry,] of Object.entries(value,)) {
    if ((typeof entry) === 'string')
      entries.push([
        key,
        entry,
      ],);
  }
  return Object.fromEntries(entries,);
}

/**
 Reads the path below the compute v1 root.

 @param pathname - request URL path

 @returns path below the API root

 @example
 ```ts
 apiPathOf('/compute/v1/projects/p/zones');
 ```
 */
function apiPathOf(pathname: string,): string {
  if (pathname.startsWith(`${COMPUTE_API_PATH}${PATH_SEPARATOR}`,))
    return pathname.slice(COMPUTE_API_PATH.length,);
  return pathname;
}

/**
 Parses a resource collection path into its zone, kind and optional name.

 @param path - API path below the root

 @returns parts, with an empty kind when the path is not a resource path

 @example
 ```ts
 collectionPartsOf('/projects/p/zones/z/disks');
 ```
 */
function collectionPartsOf(path: string,): GcloudHttpsStandInParts {
  /**
   Path segments.
   */
  const parts = path.split(PATH_SEPARATOR,);
  if ((parts[1] !== 'projects') || (parts[3] !== 'zones'))
    return {
      kind: '',
      name: '',
      zone: '',
    };
  if ((parts[5] !== 'disks') && (parts[5] !== 'instances'))
    return {
      kind: '',
      name: '',
      zone: '',
    };
  if ((parts.length !== COLLECTION_SEGMENTS) && (parts.length !== RESOURCE_SEGMENTS))
    return {
      kind: '',
      name: '',
      zone: '',
    };
  return {
    kind: parts[5],
    name: decodeURIComponent(parts[6] ?? '',),
    zone: decodeURIComponent(parts[4] ?? '',),
  };
}

/**
 Key the lost-answer option uses for one mutating request.

 @param method - HTTP method

 @param path - API path below the root

 @returns key text

 @example
 ```ts
 mutationKeyFor({ method: 'POST', path: '/projects/p/zones/z/disks' });
 ```
 */
function mutationKeyFor({
  method,
  path,
}: {
  readonly method: string;
  readonly path: string;
},): string {
  return `${method} ${path}`;
}

//endregion Helpers

//region Fixture

/**
 Builds the stateful Compute Engine write stand-in over the same HTTP server
 fixture the reads use.

 @param waitPolls - polls each operation answers RUNNING before DONE

 @returns handler and state

 @example
 ```ts
 const standIn = createGcloudHttpsWriteStandIn();
 await using server = await startGcloudHttpsServer(standIn.handler);
 ```
 */
export function createGcloudHttpsWriteStandIn({
  waitPolls = 0,
}: {
  readonly waitPolls?: number;
} = {},): GcloudHttpsWriteStandIn {
  /**
   Operation counter.
   */
  const counter = { next: 0, };
  /**
   State of the write stand-in.
   */
  const state: GcloudHttpsWriteStandIn['state'] = {
    disks: new Map(),
    dropAnswerOnce: new Set(),
    instances: new Map(),
    operations: new Map(),
    requestIds: new Map(),
    requests: [],
    waitPolls,
  };
  /**
   Starts one operation answer for a resource change.

   @param zone - zone the operation names

   @param error - operation error, absent for success

   @returns the operation record
   */
  function operationFor({
    error,
    zone,
  }: {
    readonly error?: Record<string, unknown>;
    readonly zone: string;
  },): GcloudHttpsStandInOperation {
    counter.next += 1;
    /**
     Name of the new operation.
     */
    const name = `operation-${String(counter.next,)}`;
    /**
     Operation record the stand-in holds.
     */
    const operation: GcloudHttpsStandInOperation = {
      ...((error === undefined) ? {} : { error, }),
      name,
      status: (state.waitPolls === 0) ? DONE_STATUS : RUNNING_STATUS,
      waitPolls: state.waitPolls,
      zone,
    };
    state.operations
      .set(
      name,
      operation,
      );
    return operation;
  }
  /**
   Records one operation and its request id, then answers or loses the answer.

   @param operation - operation to record

   @param mutationKey - key the lost-answer option matches

   @param requestId - request id the answer belongs to

   @param response - HTTP response to answer on
   */
  function finishMutation({
    mutationKey,
    operation,
    requestId,
    response,
  }: {
    readonly mutationKey: string;
    readonly operation: GcloudHttpsStandInOperation;
    readonly requestId: string;
    readonly response: ServerResponse;
  },): void {
    if (requestId !== '')
      state.requestIds
        .set(
        requestId,
        { operationName: operation.name, },
        );
    if (state.dropAnswerOnce
      .delete(mutationKey,)) {
      response.socket
        ?.destroy();
      return;
    }
    answerJson({
      body: operationBody(operation,),
      response,
      status: OK_STATUS,
    },);
  }
  /**
   Answers one request, recording its body and state changes.

   @param request - HTTP request

   @param response - HTTP response

   @param url - parsed request URL
   */
  function handleRequest({
    request,
    response,
    url,
  }: {
    readonly request: IncomingMessage;
    readonly response: ServerResponse;
    readonly url: URL;
  },): void {
    /**
     HTTP method.
     */
    const method = request.method ?? 'GET';
    /**
     API path below the root.
     */
    const path = apiPathOf(url.pathname,);
    /**
     Parsed request body, when any.
     */
    const body = Reflect.get(
      request,
      'parsedJsonBody',
    ) as unknown;
    /**
     Facts of this request.
     */
    const facts: GcloudHttpsStandInRequest = {
      ...((body === undefined) ? {} : { body, }),
      method,
      path,
      query: url.search,
    };
    state.requests
      .push(facts,);
    if (state.failFor !== undefined) {
      /**
       Injected failure for this request.
       */
      const failure = state.failFor(facts,);
      if (failure.kind === 'http') {
        answerJson({
          body: failure.body,
          response,
          status: failure.status,
        },);
        return;
      }
      /**
       Zone the path names.
       */
      const zone = path.split('/zones/',)[1]
        ?.split(PATH_SEPARATOR,)[0]
        ?? 'us-central1-a';
      /**
       Failed operation to answer.
       */
      const failed = operationFor({
        error: failure.error,
        zone,
      },);
      failed.status = DONE_STATUS;
      answerJson({
        body: operationBody(failed,),
        response,
        status: OK_STATUS,
      },);
      return;
    }
    /**
     Query parameter names the request carried.
     */
    const queryNames = [...url.searchParams
      .keys()];
    /**
     Whether this request is the operations wait call.
     */
    const isWait = (method === 'POST') && path.endsWith('/wait',);
    /**
     Whether this request may carry a request id.
     */
    const takesRequestId = ((method === 'POST') || (method === 'DELETE')
      || (method === 'PATCH'))
      && (!isWait)
      && (!path.includes('/operations/',));
    /**
     Whether one query parameter is a read listing page control this stand-in
     answers whole.

     @param key - query parameter name

     @returns whether it names a page control of a read listing
     */
    function isReadPageQuery(key: string,): boolean {
      return (method === 'GET')
        && ((key === 'maxResults') || (key === 'pageToken'));
    }
    /**
     Unknown query parameter, or empty text.
     */
    const unknownQuery = queryNames.find(function notAllowed(key,) {
      if (isReadPageQuery(key,))
        return false;
      return (key !== 'requestId') || (!takesRequestId);
    },) ?? '';
    /**
     Request id query value.
     */
    const requestIdValue = url.searchParams
      .get('requestId',)
      ?? '';
    /**
     Why the request is malformed, or empty text.
     */
    const malformed = malformedReason();
    /**
     Why this request is malformed, or empty text.
     
     @returns the reason, or empty text
     */
    function malformedReason(): string {
      if (unknownQuery !== '')
        return `Unknown query parameter: ${unknownQuery}`;
      if ((requestIdValue !== '') && (!isValidRequestId(requestIdValue,)))
        return 'The requestId must be a valid non-zero UUID.';
      if ((body !== undefined) && ((method === 'GET') || (method === 'DELETE')
        || isWait))
        return 'The request carries a body where none may be.';
      if ((method === 'POST') && (!isWait)
        && isRecordLike(body,)) {
        /**
         Fields this collection accepts.
         */
        const allowed = allowedFieldsOf(path,);
        /**
         Unknown top-level field, or empty text.
         */
        const unknown = unknownFieldOf({
          allowed,
          value: body,
        },);
        /**
         Unknown nested field, or empty text.
         */
        const nestedUnknown = (unknown === '')
          ? unknownNestedFieldOf({
            body,
            kind: path.includes('/disks',) ? 'disks' : 'instances',
          },)
          : unknown;
        return (nestedUnknown === '') ? '' : `Unknown field of the request body: ${nestedUnknown}`;
      }
      return '';
    }
    if (malformed !== '') {
      answerJson({
        body: { error: {
          code: BAD_REQUEST_STATUS,
          errors: [{
            code: 'invalid',
            message: malformed,
            reason: 'invalid',
          },],
          message: malformed,
        }, },
        response,
        status: BAD_REQUEST_STATUS,
      },);
      return;
    }
    /**
     Request id query value.
     */
    const requestId = requestIdValue;
    /**
     Mutating request key for the lost-answer option.
     */
    const mutationKey = mutationKeyFor({
      method,
      path,
    },);
    /**
     Whether this is a mutating call a repeat may repeat.
     */
    const mutating = ((method === 'POST') || (method === 'DELETE')
      || (method === 'PATCH'))
      && (!path.includes('/operations/',));
    if (mutating && (requestId !== '')) {
      /**
       Earlier answer of the same request id.
       */
      const earlier = state.requestIds
        .get(requestId,);
      if (earlier !== undefined) {
        /**
         Operation the earlier answer named.
         */
        const operation = state.operations
          .get(earlier.operationName,);
        answerJson({
          body: (operation === undefined) ? {} : operationBody(operation,),
          response,
          status: OK_STATUS,
        },);
        return;
      }
    }
    if ((method === 'POST') && path.endsWith('/wait',)) {
      /**
       Path tail after the operations segment.
       */
      const tail = path.split('/operations/',)[1] ?? '';
      /**
       Operation name the wait call names.
       */
      const operationName = tail.endsWith('/wait')
        ? tail.slice(
          0,
          -'/wait'.length,
        )
        : tail;
      /**
       Operation waited for.
       */
      const operation = state.operations
        .get(operationName,);
      if (operation === undefined) {
        answerJson({
          body: notFoundBody({
            kind: 'operations',
            name: operationName,
            zone: '',
          },),
          response,
          status: NOT_FOUND_STATUS,
        },);
        return;
      }
      if ((operation.status !== DONE_STATUS) && (operation.waitPolls <= 0))
        operation.status = DONE_STATUS;
      else if (operation.status !== DONE_STATUS)
        operation.waitPolls -= 1;
      answerJson({
        body: operationBody(operation,),
        response,
        status: OK_STATUS,
      },);
      return;
    }
    if ((method === 'GET') && (path.endsWith('/zones') || path.endsWith('/machineTypes'))) {
      answerJson({
        body: { items: path.endsWith('/zones')
          ? [{
            name: 'us-central1-a',
            status: 'UP',
          },]
          : [], },
        response,
        status: OK_STATUS,
      },);
      return;
    }
    if ((method === 'POST') && path.endsWith('/setLabels',)) {
      /**
       Resource path without the setLabels suffix.
       */
      const resourcePath = path.slice(
        0,
        -'/setLabels'.length,
      );
      /**
       Parts of the disk path being labeled.
       */
      const labeledParts = collectionPartsOf(resourcePath,);
      /**
       Key of the disk in the store.
       */
      const labeledKey = `${labeledParts.zone}${PATH_SEPARATOR}${labeledParts.name}`;
      /**
       Disk being labeled.
       */
      const labeled = state.disks
        .get(labeledKey,);
      if (labeled === undefined) {
        answerJson({
          body: notFoundBody({
            kind: labeledParts.kind,
            name: labeledParts.name,
            zone: labeledParts.zone,
          },),
          response,
          status: NOT_FOUND_STATUS,
        },);
        return;
      }
      /**
       Body of the label-setting call.
       */
      const labelCall = isRecordLike(body,) ? body : {};
      /**
       Fingerprint the disk's labels currently carry.
       */
      const fingerprint = ((typeof labeled.labelFingerprint) === 'string')
        ? labeled.labelFingerprint
        : '';
      if (((typeof labelCall.labelFingerprint) === 'string')
        && (labelCall.labelFingerprint !== fingerprint)) {
        answerJson({
          body: { error: {
            code: 412,
            errors: [{
              code: 'conditionNotMet',
              message: 'label fingerprint mismatch',
              reason: 'conditionNotMet',
            },],
            message: 'label fingerprint mismatch',
          }, },
          response,
          status: 412,
        },);
        return;
      }
      labeled.labels = labelsLike(labelCall.labels,);
      labeled.labelFingerprint = `fp-${String(counter.next + 1,)}`;
      finishMutation({
        mutationKey: mutationKeyFor({
          method: 'POST',
          path,
        },),
        operation: operationFor({ zone: labeledParts.zone, },),
        requestId: requestIdValue,
        response,
      },);
      return;
    }
    /**
     Resource path parts, empty kind when not a resource path.
     */
    const parts = collectionPartsOf(path,);
    if (parts.kind === '') {
      answerJson({
        body: notFoundBody({
          kind: 'paths',
          name: path,
          zone: '',
        },),
        response,
        status: NOT_FOUND_STATUS,
      },);
      return;
    }
    /**
     Zone of the path.
     */
    const {zone} = parts;
    /**
     Kind of resource in the path.
     */
    const {kind} = parts;
    /**
     Name of the resource, empty for the collection.
     */
    const {name} = parts;
    /**
     Key of one resource in the store.
     */
    const key = `${zone}${PATH_SEPARATOR}${name}`;
    /**
     Store holding this kind.
     */
    const store = (kind === 'disks') ? state.disks : state.instances;
    if ((method === 'GET') && (name === '')) {
      answerJson({
        body: { items: [...store.values()]
          .filter(function inZone(resource,) {
            return resource.zone === zone;
          },)
          .map(resourceRecord,), },
        response,
        status: OK_STATUS,
      },);
      return;
    }
    if ((method === 'GET') && (name !== '')) {
      /**
       Resource read.
       */
      const resource = store.get(key,);
      if (resource === undefined) {
        answerJson({
          body: notFoundBody({
            kind,
            name,
            zone,
          },),
          response,
          status: NOT_FOUND_STATUS,
        },);
        return;
      }
      answerJson({
        body: resourceRecord(resource,),
        response,
        status: OK_STATUS,
      },);
      return;
    }
    if ((method === 'POST') && (name === '')) {
      /**
       Recorded body of the create.
       */
      const created = isRecordLike(body,) ? body : {};
      /**
       Name the create asks for.
       */
      const createdName = ((typeof created.name) === 'string') ? created.name : '';
      /**
       Key of the resource to create.
       */
      const createdKey = `${zone}${PATH_SEPARATOR}${createdName}`;
      if (store.has(createdKey,)) {
        /**
         Conflict message.
         */
        const message = `The resource 'projects/stand-in/zones/${zone}/${kind}/${createdName}' already exists`;
        answerJson({
          body: { error: {
            code: CONFLICT_STATUS,
            errors: [{
              code: 'alreadyExists',
              message,
              reason: 'alreadyExists',
            },],
            message,
          }, },
          response,
          status: CONFLICT_STATUS,
        },);
        return;
      }
      /**
       New resource the stand-in holds.
       */
      const resource: GcloudHttpsStandInResource = {
        ...created,
        labelFingerprint: `fp-${String(counter.next + 1,)}`,
        labels: labelsLike(created.labels,),
        name: createdName,
        status: (kind === 'disks') ? 'READY' : RUNNING_STATUS,
        zone,
      };
      store.set(
        createdKey,
        resource,
      );
      finishMutation({
        mutationKey,
        operation: operationFor({ zone, },),
        requestId,
        response,
      },);
      return;
    }
    if ((method === 'DELETE') && (name !== '')) {
      if (!store.has(key,)) {
        answerJson({
          body: notFoundBody({
            kind,
            name,
            zone,
          },),
          response,
          status: NOT_FOUND_STATUS,
        },);
        return;
      }
      store.delete(key,);
      finishMutation({
        mutationKey,
        operation: operationFor({ zone, },),
        requestId,
        response,
      },);
      return;
    }
    if ((method === 'PATCH') && (name !== '')
      && (kind === 'disks')) {
      /**
       Disk whose labels change.
       */
      const disk = state.disks
        .get(key,);
      if (disk === undefined) {
        answerJson({
          body: notFoundBody({
            kind,
            name,
            zone,
          },),
          response,
          status: NOT_FOUND_STATUS,
        },);
        return;
      }
      /**
       Patch body.
       */
      const patch = isRecordLike(body,) ? body : {};
      disk.labels = {
        ...disk.labels,
        ...labelsLike(patch.labels,),
      };
      finishMutation({
        mutationKey,
        operation: operationFor({ zone, },),
        requestId,
        response,
      },);
      return;
    }
    answerJson({
      body: { error: {
        code: BAD_REQUEST_STATUS,
        errors: [{
          code: 'invalid',
          message: 'stand-in did not understand this request',
          reason: 'invalid',
        },],
        message: 'stand-in did not understand this request',
      }, },
      response,
      status: BAD_REQUEST_STATUS,
    },);
  }
  return {
    handler: function handleWrite(
      request,
      response,
      url,
    ): void {
      handleRequest({
        request,
        response,
        url,
      },);
    },
    state,
  };
}

//endregion Fixture
