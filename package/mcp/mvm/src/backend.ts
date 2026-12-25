/**
 Shared backend resolution for MCP tool handlers.
 
 Routes through the same `resolveBackendKind` + `selectBackend` path the CLI
 uses, so `MVM_BACKEND`, unknown-kind handling, and the platform guard are
 identical and never bypassed.
 
 The difference from the CLI is where the word comes from: a tool call has no command line, so
 the `backend` argument is the only thing that may name a backend, and it must be given. The
 variable a server process inherits is not a decision by the caller, and a call that leaned on it
 would make a machine on a backend its transcript never named.
 
 @module
 */

import {
  type Backend,
  BACKENDS,
  resolveBackendKind,
  selectBackend,
} from '@monochromatic-dev/mvm-cli/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  type DescribedString,
  requiredString,
} from './tool-arguments.ts';

/**
 Every kind a call may name, alphabetical and joined as the refusal below lists them.
 */
export const BACKEND_KIND_LIST: string = Object.keys(BACKENDS,)
  .toSorted()
  .join(', ',);

/**
 Reusable `backend` argument shared by every mvm tool so the per-invocation contract
 reads identically to clients.
 
 Deliberately a free string rather than a picklist of the known kinds: an unrecognised
 value must reach {@link resolveBackendKind}, which reports what it could not resolve.
 Narrowing it here would turn that into a schema rejection naming no backend at all.
 
 Required, not optional: there is no default backend, so a call that leaves it out is refused
 by the advertised schema rather than resolved to a backend the caller never chose.
 
 @example
 ```ts
 strictArguments({ backend: BACKEND_ARGUMENT });
 ```
 */
export const BACKEND_ARGUMENT: DescribedString = requiredString(
  `Backend to target, which every call must name: ${BACKEND_KIND_LIST}. There is no default, and a call that names none is refused. Under local-beam-gcloud the provider record routes follow-ups to the local, Beam or Google Cloud machine that create landed on, and callers still name local-beam-gcloud on every call; a concrete backend such as aws, libvirt, beam, beam-container, gcloud, gcloud-run, hetzner, podman or ovh has no record to route by, so pass that same backend to every follow-up call. A job runs in a container unless it declares a need only a virtual machine meets.`,
);

/**
 Resolves the backend a tool call names in its `backend` argument.
 
 @param args - raw tool arguments; the required `backend` string is read
 
 @returns selected backend implementation
 
 @throws Error when the call names no backend, naming the argument and the kinds there are
 
 @throws Error when `backend` names an unknown kind or is unavailable on this platform
 
 @example
 ```ts
 const backend = await backendFromArgs(args);
 await backend.list();
 ```
 */
export function backendFromArgs(
  args: Readonly<Record<string, unknown>>,
): Promise<Backend> {
  /**
   The argument's own words; empty when the call gave none, which is the one thing this
   refusal reports rather than the variable a server process happens to hold.
   */
  const raw = ((typeof args.backend) === 'string') ? args.backend : '';
  if (raw === '') {
    throw new Error(
      `no backend named: every mvm tool call names one with its \`backend\` argument, one of ${BACKEND_KIND_LIST}`,
    );
  }
  return selectBackend(resolveBackendKind(raw,),);
}

/**
 Loads every backend this platform has, before the server answers its first call.

 In this checkout the server runs the source itself. A backend that was first loaded hours after the start came from
 whatever the source held by then, and its files no longer fitted the ones loaded at the start: `hetzner` then failed
 with "does not provide an export named 'PER_PAGE'" (issue 7214). Loading all of them took 2 to 4 ms on 2026-12-22,
 because the package's entry has loaded nearly every file already.

 A backend that cannot be loaded is reported and leaves the others usable; a call that names it says why.

 @example
 ```ts
 await loadEveryBackend();
 await serve({ server });
 ```
 */
export async function loadEveryBackend(): Promise<void> {
  await Promise.all(Object.entries(BACKENDS,)
    .map(async function loadOne([
      kind,
      backend,
    ],) {
      /**
       Platforms this backend runs on.
       */
      const { platforms, } = backend.meta;
      if ((platforms !== 'all') && (!platforms.includes(process.platform,)))
        return;
      try {
        await backend.load();
      }
      catch (error: unknown) {
        diagnosticLogger
          .warn(`the backend ${kind} could not be loaded: ${caughtValueText(error,)}`,);
      }
    },),);
}
