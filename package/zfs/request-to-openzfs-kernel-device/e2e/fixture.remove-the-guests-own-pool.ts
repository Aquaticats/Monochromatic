/**
 Remove the wrapper test pool and its fixture files in a disposable guest.

 @example
 ```ts
 removeGuestPool(addPool);
 ```
 */

//region Each recipe owns one file device in its own directory

/**
 The encrypted checkout the add tests mount.
 */
export const addPool = {
  pool: 'zfsstep10',
  root: '/home/zfs-step-10-fixture',
} as const;

/**
 The snapshot tests leave the checkout and clones unmounted.
 */
export const batchPool = {
  pool: 'zfsstep16',
  root: '/home/zfs-step-16-batch-fixture',
} as const;

//endregion Each recipe owns one file device in its own directory

//region Commands run under the fixture's guest hostname check

/**
 The same teardown applies to the mounted checkout and the unmounted snapshot tests.

 @param fixture - names fixed by the recipe that made the pool

 @returns commands for the guest shell with exit on failure enabled

 @example
 ```ts
 removeGuestPool(batchPool);
 ```
 */
export function removeGuestPool(fixture: typeof addPool | typeof batchPool,): readonly string[] {
  const {
    pool,
    root,
  } = fixture;
  return [
    `zpool destroy -f ${pool} 2>/dev/null || true`,
    `rm --recursive --force ${root}`,
  ];
}

//endregion Commands run under the fixture's guest hostname check
