// Run the guest's pool cleanup in a private folder with a stand-in zpool.
// Each case checks the actual image and key after the command as well as its exit status.

import { strictEqual, } from 'node:assert/strict';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  addPool,
  batchPool,
  removeGuestPool,
} from './fixture.remove-the-guests-own-pool.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region A listing, a device check and a destroy that may not take effect

/**
 The stand-in prints the tab before the device that zpool list -HPv prints in a real guest.
 The marker records a destroy attempt even if the program refuses it.
 */
const standIn = [
  'zpool() {',
  '  case "$*" in',
  '    "list -H -o name")',
  '      test "$scenario" != unreadable || return 1',
  '      echo other',
  '      if test "$scenario" != empty && test "$scenario" != unimported && test ! -f gone; then echo "$pool"; fi ;;',
  '    "list -HPv -o name $pool")',
  '      test "$scenario" != unknown || return 1',
  '      echo "$pool"',
  String.raw`      if test "$scenario" = foreign; then printf "\tother.img\n"; else printf "\tfixture/pool.img\n"; fi`,
  String.raw`      if test "$scenario" = multiple; then printf "\tother.img\n"; fi ;;`,
  '    "destroy $pool" | "destroy -f $pool")',
  '      : > attempted',
  '      test "$scenario" != busy || return 1',
  '      if test "$scenario" != retained; then : > gone; fi ;;',
  '    *) return 1 ;;',
  '  esac',
  '}',
] as const;

/**
 One test process owns all the folders under this root.
 */
const { folder, } = await useTheHomeACheckWritesUnder({ name: 'guest-pool-removal', },);

/**
 Each state has distinct expectations for what was attempted and what was removed.
 */
const cases = [
  'own',
  'empty',
  'unimported',
  'unreadable',
  'unknown',
  'foreign',
  'multiple',
  'busy',
  'retained',
  'linked',
] as const;

//endregion A listing, a device check and a destroy that may not take effect

//region Observe side effects on disposable files only

/**
 Run the same commands in the fixture directory without addressing a real device.

 @param fixture - layout under test

 @param scenario - listing or destroy result selected in the stand-in

 @throws Error if a refusal changes a file or the selected pool does not determine the outcome

 @example
 ```ts
 await check({ fixture: batchPool, scenario: 'foreign' });
 ```
 */
async function check({
  fixture,
  scenario,
}: {
  readonly fixture: typeof addPool | typeof batchPool;
  readonly scenario: typeof cases[number];
},): Promise<void> {
  /**
   Each concurrent case gets a separate directory with its own marker files.
   */
  const cwd = await mkdtemp(join(
    folder,
    scenario,
  ),);
  /**
   Paths resolve relative to the test's own directory, including the stand-in device.
   */
  const root = join(
    cwd,
    'fixture',
  );
  /**
   The listing identifies this file even when a link stands in for it.
   */
  const image = join(
    root,
    'pool.img',
  );
  await writeFile(
    join(
      cwd,
      'other.img',
    ),
    scenario,
  );
  if (scenario !== 'empty') {
    await mkdir(root,);
    await writeFile(
      join(
        root,
        'raw-key',
      ),
      scenario,
    );
    await (scenario === 'linked'
      ? symlink(
        '../other.img',
        image,
      )
      : writeFile(
        image,
        scenario,
      ));
  }
  /**
   Substitute the local directory in the entire command, including the expected device name.
   */
  const steps = removeGuestPool(fixture,)
    .join('\n',);
  /**
   The test parent provides the harness. Only the fixture's actual commands are under test.
   */
  const script = [
    ...standIn,
    steps.replaceAll(
      fixture.root,
      'fixture',
    ),
  ].join('\n',);
  /**
   Start the same shell as the guest driver with a disposable working directory.
   */
  const child = spawn(
    'sh',
    [
      '-eu',
      '-c',
      script,
    ],
    {
      cwd,
      env: {
        ...process.env,
        pool: fixture.pool,
        scenario,
      },
      stdio: 'ignore',
    },
  );
  await once(
    child,
    'exit',
  );
  /**
   An empty fixture can be reused. Every uncertain state must keep its files.
   */
  const expectedSuccess = (scenario === 'empty') || (scenario === 'own');
  /**
   A correct device can still refuse removal or remain listed after returning success.
   */
  const expectedDestroy = (scenario === 'own')
    || (scenario === 'busy')
    || (scenario === 'retained');
  /**
   Check file names without following a symbolic link to the other device.
   */
  const files = await readdir(
    cwd,
    { recursive: true, },
  );
  /**
   Report which of the two recipes and which response produced the unexpected result.
   */
  const label = `${fixture.pool} ${scenario}`;
  strictEqual(
    child.signalCode,
    null,
    label,
  );
  strictEqual(
    files.includes('attempted',),
    expectedDestroy,
    label,
  );
  strictEqual(
    files.includes('fixture/pool.img',),
    !expectedSuccess,
    label,
  );
  strictEqual(
    files.includes('fixture/raw-key',),
    !expectedSuccess,
    label,
  );
  strictEqual(
    files.includes('other.img',),
    true,
    label,
  );
  strictEqual(
    child.exitCode === 0,
    expectedSuccess,
    label,
  );
}

/**
 Both recipes see every case independently.
 */
const fixtures = [
  addPool,
  batchPool,
] as const;

await Promise.all(fixtures.flatMap(function exercise(fixture,) {
  return cases.map(function withReply(scenario,) {
    return check({
      fixture,
      scenario,
    },);
  },);
},),);

/**
 Each pool runs the entire set of cases.
 */
const names = fixtures.map(function name(fixture,) {
  return fixture.pool;
},);

console.log(`Verified cleanup for ${names.join(', ',)} with each of ${cases.join(', ',)}.`,);

//endregion Observe side effects on disposable files only
