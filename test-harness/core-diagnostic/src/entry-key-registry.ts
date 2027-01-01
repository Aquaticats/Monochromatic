/**
 Shared identity table and identity token minting for canonical entry keys.

 @module
 */


/**
 Shared identity table for reference kinds,
 so one function or symbol seen from both sides of a comparison receives one
 key and two distinct same-named functions never pair up.
 */
export type EntryKeyRegistry = {
  /**
   Tokens already assigned, by reference.
   */
  readonly identities: Map<object | symbol, string>;
  /**
   Token counter for references seen next.
   */
  next: number;
};

/**
 Creates a registry to pass through one difference computation.
 Keys are only comparable within one registry.

 @returns Fresh identity registry

 @example
 ```ts
 const registry = createEntryKeyRegistry();
 ```
 */
export function createEntryKeyRegistry(): EntryKeyRegistry {
  return {
    identities: new Map(),
    next: 0,
  };
}

/**
 The identity token of a reference-kind value,
 minted once per registry so the same reference keys alike on both sides.

 @param value - function, symbol, promise, or weak collection

 @param registry - shared identity table

 @returns Stable token for the reference

 @mutates registry - First sight of a value assigns its token.
 
 @example
 ```ts
 identityKey({ value: Symbol('a',), registry, });
 ```
 */
export function identityKey({
  value,
  registry,
}: {
  readonly value: object | symbol;
  readonly registry: EntryKeyRegistry;
},): string {
  /**
   Token already assigned to this reference, if any.
   */
  const existing = registry.identities
    .get(value,);
  if (existing !== undefined)
    return existing;
  /**
   Fresh token for a reference seen for the first time.
   */
  const minted = `#${registry.next}`;
  registry.identities
    .set(
    value,
    minted,
    );
  registry.next += 1;
  return minted;
}
