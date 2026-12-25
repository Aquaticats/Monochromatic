/**
 Asking Compute Engine's HTTPS API for the reads mvm needs, with the same
 JSON answer shapes the `gcloud` command prints so every caller and parser
 stays as it was.

 Compute Engine lists return `items` and `nextPageToken` and page at most 500
 results (Compute Engine API discovery document, revision 20261210, parameters
 of `instances.list`, `disks.list`, `zones.list`, `machineTypes.list` and
 `images.list`). Every page is read here. A 401 renews the token once through
 `gcloud auth print-access-token`; a 5xx or a broken connection answers as a
 call that got no answer so the existing retry asks again; any other refusal
 becomes the answer `gcloud` would have given, with the provider's own words.

 A read this module does not handle, or a token it cannot obtain, is reported
 as a fallback so the `gcloud` command still runs it.

 @module
 */

import {
  createGcloudAccessTokenProvider,
  GcloudTokenUnavailableError,
} from './gcloud-access-token.ts';
import {
  COMPUTE_API_URL,
  flagValue,
  GCLOUD_COMPUTE_API_URL_ENV,
  requestedFields,
  type GcloudHttpsReadOutcome,
} from './gcloud-https-requests.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { readComputeOperation, } from './gcloud-https-operations.ts';

/**
 Whether a gcloud argument list asks a read this module answers over HTTPS.

 @param args - gcloud words after the executable

 @returns whether it is such a read

 @example
 ```ts
 isGcloudHttpsRead(['compute', 'zones', 'list']); // true
 ```
 */
export function isGcloudHttpsRead(args: readonly string[],): boolean {
  /**
   Command, resource and verb words.
   */
  const [command, resource, verb,] = args;
  if (command !== 'compute')
    return false;
  if ((resource === 'zones') && (verb === 'list'))
    return true;
  if ((resource === 'instances') && ((verb === 'list') || (verb === 'describe')
    || (verb === 'get')))
    return true;
  if ((resource === 'disks') && ((verb === 'list') || (verb === 'describe')
    || (verb === 'get')))
    return true;
  if ((resource === 'machine-types') && (verb === 'list'))
    return true;
  if ((resource === 'images') && ((verb === 'list') || (verb === 'describe-from-family')))
    return true;
  if ((resource === 'regions') && (verb === 'describe'))
    return true;
  return false;
}

/**
 Answers a read over the Compute Engine HTTPS API, or says why `gcloud` must.

 @param args - gcloud words after the executable

 @param deadlineMs - milliseconds the read may take, or omitted

 @param projectIdOf - resolves the configured project id

 @param signal - abort signal that ends the read

 @returns the answer, a fallback reason, or that this is not such a read

 @example
 ```ts
 const outcome = await readGcloudOverHttps({ args, projectIdOf });
 ```
 */
export async function readGcloudOverHttps({
  args,
  deadlineMs,
  projectIdOf,
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs?: number;
  readonly projectIdOf: () => Promise<string>;
  readonly signal?: AbortSignal;
},): Promise<GcloudHttpsReadOutcome> {
  if (!isGcloudHttpsRead(args,))
    return { kind: 'not-read', };
  /**
   Resource word.
   */
  /**
   Resource and verb words.
   */
  const [, resource = '', verb = '',] = args;
  /**
   Explicit `--project`, possibly the image project.
   */
  const explicitProject = flagValue({
    args,
    name: 'project',
  });
  /**
   Whether the project is the image project rather than the configured one.
   */
  const imageProject = ((resource === 'images') && (verb === 'describe-from-family')) || (explicitProject !== '');
  try {
    /**
     Project the request path names.
     */
    const project = imageProject ? explicitProject : await projectIdOf();
    if (project === '')
      return {
        kind: 'fallback',
        reason: 'no project id was given for the compute API read',
      };
    /**
     Context every request of this read shares.
     */
    const context: ReadContext = {
      baseUrl: (process.env[GCLOUD_COMPUTE_API_URL_ENV] ?? '').trim() || COMPUTE_API_URL,
      ...((deadlineMs === undefined) ? {} : {
        deadlineAt: Date.now() + deadlineMs,
        deadlineMs,
      }),
      provider: createGcloudAccessTokenProvider(),
      ...((signal === undefined) ? {} : { callerSignal: signal, }),
    };
    /**
     Operation label gcloud and our diagnostics use.
     */
    const label = `compute.${resource}.${verb}`;
    /**
     Fields a `--format=json(...)` word asks for.
     */
    const fields = requestedFields(args,);
    /**
     Name filter a machine-types listing carries, when any.
     */
    const nameFilter: readonly string[] = (function namesOfFilter(): readonly string[] {
      /**
       Raw filter word.
       */
      const filter = flagValue({
        args,
        name: 'filter',
      });
      if (filter === '')
        return [];
      /**
       Prefix of the only name filter mvm writes.
       */
      const prefix = 'name=(';
      if ((!filter.startsWith(prefix,)) || (!filter.endsWith(')',)))
        return [];
      /**
       Names collected from the filter.
       */
      const names: string[] = [];
      /**
       Name collected so far.
       */
      let name = '';
      for (const c of filter.slice(
        prefix.length,
        -1,
      )) {
        /**
         Whether this character separates two names.
         */
        const isSeparator = (c === ' ')
          || (c === '\t')
          || (c === '\n')
          || (c === '\r');
        if (isSeparator) {
          if (name !== '') {
            names.push(name,);
            name = '';
          }
        }
        else {
          name += c;
        }
      }
      if (name !== '')
        names.push(name,);
      return names;
    })();
    return await readComputeOperation({
      args,
      context,
      fields,
      label,
      ...((nameFilter.length === 0) ? {} : { nameFilter, }),
      project,
      resource,
      verb,
    },);
  }
  catch (error: unknown) {
    if (error instanceof GcloudTokenUnavailableError) {
      return {
        kind: 'fallback',
        reason: 'no access token could be read from gcloud\'s token database or from gcloud auth print-access-token',
      };
    }
    // An unexpected failure here leaves the read to gcloud, with its reason
    // kept free of tokens and provider identifiers.
    return {
      kind: 'fallback',
      reason: `the HTTPS read could not be made (${Error.isError(error,) ? error.name : 'unknown error'})`,
    };
  }
}

//endregion Operations
