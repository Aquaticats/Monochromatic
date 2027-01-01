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

/**
 The root sweep's guest test pool.
 */
export const sweepPool = {
  pool: 'git-policy-cli-store',
  root: '/home/zfs-step-8-sweep-fixture',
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
export function removeGuestPool(fixture: typeof addPool | typeof batchPool | typeof sweepPool,): readonly string[] {
  /**
   Use the device and the pool from the same recipe.
   */
  const {
    pool,
    root,
  } = fixture;
  /**
   Collect the list separately so that a failed inventory cannot look like an absent pool.
   Match the entire name between newlines without a pipeline or a second listing.
   */
  const containsPool = `*"
${pool}
"*`;
  /**
   The add checkout can leave an empty mount folder. Never walk into it to unlink its contents.
   */
  const mountFolder = `${root}/monochromatic-git-checkout`;
  return [
    `if test -L ${root} || test -L ${root}/pool.img || test -L ${root}/raw-key; then`,
    `  echo 'Refusing to change ${root}. The fixture folder, image or key is a symbolic link. Inspect the guest paths.' >&2`,
    '  exit 1',
    'fi',
    'names=$(zpool list -H -o name)',
    `case "
$names
" in ${containsPool})`,
    `  devices=$(zpool list -HPv -o name ${pool})`,
    `  if test "$devices" != "$(printf '%s\\n\\t%s' ${pool} ${root}/pool.img)" || ! test -f ${root}/pool.img; then`,
    `    echo 'Refusing to destroy ${pool}. Its only device must be ${root}/pool.img. Inspect zpool status -P ${pool}.' >&2`,
    '    exit 1',
    '  fi',
    `  zpool destroy ${pool}`,
    '  remaining=$(zpool list -H -o name)',
    `  case "
$remaining
" in ${containsPool})`,
    `    echo 'Pool ${pool} is still listed. Keeping the files in ${root}. Inspect zpool status -P ${pool}.' >&2`,
    '    exit 1 ;;',
    '  esac',
    `  rm --force ${root}/pool.img ${root}/raw-key ;;`,
    '*)',
    `  if test -e ${root}/pool.img || test -e ${root}/raw-key; then`,
    `    echo 'No imported pool ${pool} identifies the files in ${root}. Inspect them before reusing this fixture.' >&2`,
    '    exit 1',
    '  fi ;;',
    'esac',
    `if test -d ${mountFolder}; then rmdir ${mountFolder}; fi`,
    `if test -d ${root}; then rmdir ${root}; fi`,
  ];
}

//endregion Commands run under the fixture's guest hostname check
