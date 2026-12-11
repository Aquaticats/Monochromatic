// Run the guest's pool cleanup in a private folder with a stand-in zpool.
// Each case checks the actual image and key after the command as well as its exit status.

import { strictEqual, } from 'node:assert/strict';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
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
  '      if test "$scenario" = foreign; then printf "\\tother.img\\n"; else printf "\\tfixture/pool.img\\n"; fi',
  '      if test "$scenario" = multiple; then printf "\\tother.img\\n"; fi ;;',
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
  const cwd = await mkdtemp(join(
    folder,
    scenario,
  ),);
  const root = join(cwd, 'fixture',);
  const image = join(root, 'pool.img',);
  const key = join(root, 'raw-key',);
  await writeFile(join(cwd, 'other.img',), scenario,);
  if (scenario !== 'empty') {
    await mkdir(root,);
    await writeFile(key, scenario,);
    if (scenario === 'linked')
      await symlink('../other.img', image,);
    else
      await writeFile(image, scenario,);
  }
  /**
   Substitute the local directory in the entire command, including the expected device name.
   */
  const steps = removeGuestPool(fixture,).join('\n',);
  const script = [
    ...standIn,
    steps.replaceAll(fixture.root, 'fixture',),
  ].join('\n',);
  const child = spawn('sh', ['-eu', '-c', script,], {
    cwd,
    env: {
      ...process.env,
      pool: fixture.pool,
      scenario,
    },
    stdio: 'ignore',
  },);
  await once(child, 'exit',);
  const expectedSuccess = scenario === 'empty' || scenario === 'own';
  const expectedDestroy = scenario === 'own' || scenario === 'busy' || scenario === 'retained';
  const label = `${fixture.pool} ${scenario}`;
  strictEqual(child.signalCode, null, label,);
  strictEqual(existsSync(join(cwd, 'attempted',),), expectedDestroy, label,);
  strictEqual(existsSync(image,), !expectedSuccess, label,);
  strictEqual(existsSync(key,), !expectedSuccess, label,);
  strictEqual(existsSync(join(cwd, 'other.img',),), true, label,);
  strictEqual(child.exitCode === 0, expectedSuccess, label,);
  console.log(`verified guest pool cleanup for ${label}`,);
}

for (const fixture of [addPool, batchPool,]) {
  await Promise.all(cases.map(function withReply(scenario,) {
    return check({
      fixture,
      scenario,
    },);
  },),);
}

//endregion Observe side effects on disposable files only
