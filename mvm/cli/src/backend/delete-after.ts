/**
 Refusing the `--delete-after` create option on a backend whose provider has no
 setting that deletes a machine by itself after a time.

 Google Cloud's Compute Engine offers such a setting (`--max-run-duration`
 with `--instance-termination-action=DELETE`), and the AWS backend sets one up
 itself (`aws/machine-end.ts`). Dropping the option quietly on
 another backend would hand a person a machine that stands until somebody
 destroys it, which is the failure the option exists to prevent.

 @module
 */

import type {
  Backend,
  BackendKind,
} from './types.ts';

//region Refusal

/**
 Refuses one create asking a provider to delete its machine after a time on a
 backend whose provider has no such setting.

 @param kind - the backend's name, as a person names it

 @param deleteAfter - the time the caller asked for, or omitted when it named none

 @throws Error when the caller named a time on a backend that cannot honour it

 @example
 ```ts
 refuseDeleteAfterOnBackend({ deleteAfter: '5m', kind: 'hetzner' });
 ```
 */
export function refuseDeleteAfterOnBackend({
  deleteAfter,
  kind,
}: {
  readonly deleteAfter?: string;
  readonly kind: BackendKind;
},): void {
  if (deleteAfter === undefined) {
    return;
  }
  throw new Error(
    `--delete-after asks the provider to delete the machine after ${deleteAfter} whatever happens here, and the ${kind} backend's provider has no such setting, so nothing was created: drop --delete-after, or use --backend gcloud, whose Google Cloud Compute Engine machines carry --max-run-duration with --instance-termination-action=DELETE`,
  );
}

/**
 Wraps a backend so a create that names `--delete-after` is refused before the
 provider is contacted.

 @param backend - backend whose create is wrapped

 @param kind - the backend's name, as a person names it

 @returns the same backend with the refusal in front of create

 @example
 ```ts
 const hetzner = refusingDeleteAfter({ backend: hetznerBackend, kind: 'hetzner' });
 ```
 */
export function refusingDeleteAfter({
  backend,
  kind,
}: {
  readonly backend: Backend;
  readonly kind: BackendKind;
},): Backend {
  return {
    ...backend,
    create: async function createUnlessDeleteAfter(args,): ReturnType<Backend['create']> {
      refuseDeleteAfterOnBackend({
        ...((args.deleteAfter === undefined) ? {} : { deleteAfter: args.deleteAfter, }),
        kind,
      },);
      return await backend.create(args,);
    },
  };
}

//endregion Refusal
