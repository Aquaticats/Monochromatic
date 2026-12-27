// Temporary red demonstration: each new claim is red when its line is taken out.
//
// What:  prints what each of the four claims answers against the reverted code, without stopping at the first.
// Why temporary: removed in the commit that puts the four lines back.

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import {
  holdTheAddSuiteStopSignalClaims,
} from './holding-the-add-suite-stop-signal-claims.ts';
import {
  makeWorld,
  runRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';

/** Folder this demonstration's worlds live in. */
const folder = join(
  import.meta.dirname,
  '..',
  'target',
  'red-demonstration',
);
await mkdir(
  folder,
  { recursive: true, },
);
console.log(
  'RED account share backend under auto:',
  backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.auto,
      name: 'suite-account',
    },
  },).kind,
);
/** World of the archive-first demonstration. */
const archiveWorld = join(
  folder,
  'archive',
);
await mkdir(
  archiveWorld,
  { recursive: true, },
);
/** Stand-in world of the archive-first demonstration. */
const archiveSetup = await makeWorld({
  world: archiveWorld,
  controls: {
    'archive-name': 'red-suite-archive',
    'create-records-machine': 'yes',
    'create-state': 'active',
    'require-archive-listed': 'yes',
    'run-commit-sleep-ms': '400',
  },
},);
/** What the suite said when no wait stood before its guests. */
const suiteRun = await runRecipeChild({
  args: [
    'zfs-add-suite',
    '--backend',
    'gcloud',
    '--name',
    'red-suite',
    '--log-dir',
    join(
      archiveWorld,
      'logs',
    ),
    '--suite-guests',
    '1',
  ],
  env: archiveSetup.env,
  state: archiveSetup.state,
},);
console.log(
  'RED guest asked before the archive machine:',
  suiteRun.said.includes('asked for before the archive machine',),
);
/** World of the end-with-process demonstration. */
const childWorld = join(
  folder,
  'child',
);
await mkdir(
  childWorld,
  { recursive: true, },
);
/** Stand-in world of the end-with-process demonstration. */
const childSetup = await makeWorld({
  world: childWorld,
  controls: {
    'create-records-machine': 'yes',
    'create-state': 'active',
  },
},);
childSetup.env.ZFS_SUITE_OWNER_PID = '777777';
/** What the child create asked the stand-in for. */
const childRun = await runRecipeChild({
  args: [
    'create',
    '--backend',
    'gcloud',
    '--name',
    'red-child-guest',
    '--log-dir',
    join(
      childWorld,
      'logs',
    ),
  ],
  env: childSetup.env,
  state: childSetup.state,
},);
console.log(
  'RED child create carries --end-with-process:',
  childRun.calls.some(function namesSuite(call: string,): boolean {
    return call.includes('--end-with-process 777777 ',);
  },),
);
try {
  await holdTheAddSuiteStopSignalClaims({ folder, },);
  console.log(
    'RED stop-signal claim:',
    'held where it should be red',
  );
}
catch (error: unknown) {
  console.log(
    'RED stop-signal claim:',
    String(error,),
  );
}
