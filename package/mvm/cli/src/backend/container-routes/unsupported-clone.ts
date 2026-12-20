/**
 The refusal every container route returns for a clone, since a container has
 no disk of its own to copy.

 @module
 */

//region Refusal

/**
 Builds the clone function a container route hands to the {@link Backend}
 contract: one that always refuses.

 @param kind - backend word naming the route

 @param what - noun the route makes, such as `container` or `sandbox`

 @returns function returning a rejected promise

 @example
 ```ts
 const clone = refusingClone({ kind: 'podman', what: 'container' });
 ```
 */
export function refusingClone({
  kind,
  what,
}: {
  readonly kind: string;
  readonly what: string;
},): () => Promise<void> {
  return function unsupportedClone(): Promise<void> {
    return Promise.reject(new Error(`the ${kind} backend cannot clone a ${what}; run a new ${what} instead`,),);
  };
}

//endregion Refusal
