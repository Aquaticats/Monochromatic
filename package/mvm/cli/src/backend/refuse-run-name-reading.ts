/**
 The refusal a backend other than Google Cloud gives `destroy --by run-name`.

 @module
 */

/**
 Refuses the run name reading, naming the backend and the command that ends a
 machine by its own name there.

 @param kind - backend word the caller asked

 @throws Error always, with one sentence naming the backend

 @example
 ```ts
 refuseRunNameReading({ kind: 'beam' });
 ```
 */
export function refuseRunNameReading({ kind, }: { readonly kind: string; },): never {
  throw new Error(
    `the ${kind} backend does not end machines by the name a run-commit was given: only the Google Cloud backend keeps that name on its run-commit machines, so on ${kind} name the machine instead, as mvm --backend ${kind} destroy <name>`,
  );
}
