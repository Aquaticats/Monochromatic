/**
 The names plan step 19's migration acts on, in one place: the pool it makes, the home dataset that holds the tree before
 the migration, the checkout path, the staging folder the page fills, the nested dataset inside the checkout, and the
 checkout dataset the page makes.

 They live here rather than beside the page's steps because two files name them now: the page's own steps, which write the
 route's root-owned configuration from them, and the reading that follows them, which plants a fault by naming another
 checkout (`package/git-policy/cli/e2e/step-19-guest-arms/migration-doctor-report.ts`). One file naming them is what keeps a
 page command and the reading that checks it from disagreeing about which tree the page moved.

 The file-backed image the pool stands on and the snapshot the page keeps stay in `fixture.ts`, where the layout round
 wrote them.

 @example
 ```ts
 const { migrationCheckout, migrationCheckoutDataset } = migrationLayoutNames;
 ```
 */

/**
 The migration arm's own pool, which no other arm of this driver touches.
 */
export const migrationPool: string = 'zfsstep19mig';

/**
 The home dataset the checkout's tree lives on before the migration.
 */
export const migrationHomeDataset: string = `${migrationPool}/ROOT/cos/home`;

/**
 The folder the home dataset is mounted at, which holds the checkout path.
 */
export const migrationHomePath: string = '/var/lib/zfs-step19-migration';

/**
 The checkout path the migration moves onto its own dataset.
 */
export const migrationCheckout: string = `${migrationHomePath}/Monochromatic`;

/**
 The folder the checkout dataset is filled and verified at before its mountpoint moves, which the page leaves to the
 operator.
 */
export const migrationStaging: string = '/mnt/checkout-migration';

/**
 The nested dataset inside the checkout, which stands for this machine's `zfsstep19` builder output.
 */
export const migrationNested: string = `${migrationPool}/nosnap-vm-builder-output`;

/**
 The checkout dataset the migration makes.
 */
export const migrationCheckoutDataset: string = `${migrationHomeDataset}/monochromatic-git-checkout`;
