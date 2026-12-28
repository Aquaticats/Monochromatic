// Holds that the check-folder fixture removes the folders of green runs and keeps the folders a reader needs.
//
// What:  runs the fixture in child processes against a temporary target of this check's own, green and red, with a
//        folder named in `CHECK_HOME`, with old folders of dead and living processes, a young folder, another name, a
//        link, a read-only folder inside the tree, and a removal that cannot finish.
// Why:   every check that hands its subject a home makes a folder under `target/`; without removal the folders of
//        earlier runs accumulate and every worktree walks and copies them. A red run must keep its folder because
//        somebody reads it, and a folder a run named in `CHECK_HOME` belongs to that run.
//
// Usage: node e2e/the-check-fixture-removes-its-folders.check.ts

import {
  chmod,
  lutimes,
  mkdir,
  mkdtemp,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  aPidThatHasEnded,
  checkHomesUnder,
  claimsHeld,
  hold,
  makeControlFolder,
  namesIn,
  pathExists,
  runProbe,
} from './fixture.the-check-fixture-removes-its-folders.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region Constants

/**
 The subject named by a claim failure.
 */
const SUBJECT = 'the check-folder fixture';

/**
 Hours in one day.
 */
const HOURS_PER_DAY = 24;

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The age one day has in milliseconds.
 */
const ONE_DAY_MILLISECONDS = HOURS_PER_DAY
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 The age a stale control folder is given, well past one day.
 */
const STALE_AGE_MILLISECONDS = 2 * ONE_DAY_MILLISECONDS;

/**
 The mode a folder is given back to remove the check's own scratch tree.
 */
const WRITABLE_FOLDER_MODE = 0o755;

//endregion Constants

//region The temporary target and the controls

/**
 The check's own home, made before any control runs.
 */
const home = await useTheHomeACheckWritesUnder({ name: 'the-check-fixture-removes-its-folders', },);

/**
 The root of the temporary targets this check gives its probes.
 */
const TEMPORARY_TARGETS = join(
  home.temporary,
  'temporary-targets',
);
await mkdir(
  TEMPORARY_TARGETS,
  { recursive: true, },
);

/**
 Make one temporary target of this check's own for one control.

 @returns the temporary target's path
 */
async function makeTemporaryTarget(): Promise<string> {
  return await mkdtemp(join(
    TEMPORARY_TARGETS,
    'target-',
  ),);
}

{
  /**
   The temporary target of the green-run control.
   */
  const target = await makeTemporaryTarget();
  /**
   What the green probe answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  /**
   Whether the folder the green probe printed is gone.
   */
  const folderGone = !(await pathExists(run.folder,));
  hold({
    claim: 'a green run leaves no folder behind in its temporary target',
    holds: (run.status === 0)
      && (run.folder !== '')
      && ((await namesIn(checkHomesUnder(target))).length === 0)
      && folderGone,
    subject: SUBJECT,
  },);
}

{
  /**
   What the red probe answered.
   */
  const run = await runProbe({
    target: await makeTemporaryTarget(),
    exitStatus: 1,
  },);
  hold({
    claim: 'a red run keeps its folder and what it wrote',
    holds: (run.status === 1)
      && (await pathExists(run.folder,))
      && (await pathExists(join(
        run.folder,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the named-folder control.
   */
  const target = await makeTemporaryTarget();
  /**
   The folder the run names in `CHECK_HOME`.
   */
  const named = join(
    target,
    'named-home',
  );
  /**
   What the named-folder probe answered.
   */
  const run = await runProbe({
    target,
    checkHome: named,
    exitStatus: 0,
  },);
  hold({
    claim: 'a folder a run named in CHECK_HOME stays after a green run',
    holds: (run.status === 0)
      && (run.folder === named)
      && (await pathExists(join(
        named,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the stale dead-process control.
   */
  const target = await makeTemporaryTarget();
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   A process number whose process has already ended.
   */
  const dead = await aPidThatHasEnded();
  /**
   An old folder named for that dead process.
   */
  const old = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await makeControlFolder({
    path: old,
    old: true,
    staleAgeMilliseconds: STALE_AGE_MILLISECONDS,
  },);
  /**
   What the probe that sweeps the place answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  /**
   Whether the old folder of the dead process is gone.
   */
  const oldGone = !(await pathExists(old,));
  hold({
    claim: 'an old folder of a dead process goes at the start of a check',
    holds: (run.status === 0)
      && ((await namesIn(parent,)).length === 0)
      && oldGone,
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the stale living-process control.
   */
  const target = await makeTemporaryTarget();
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   An old folder named for this living process.
   */
  const old = join(
    parent,
    `probe-${String(process.pid,)}`,
  );
  await makeControlFolder({
    path: old,
    old: true,
    staleAgeMilliseconds: STALE_AGE_MILLISECONDS,
  },);
  /**
   What the probe that sweeps the place answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'an old folder of a living process stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        old,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the young dead-process control.
   */
  const target = await makeTemporaryTarget();
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   A process number whose process has already ended.
   */
  const dead = await aPidThatHasEnded();
  /**
   A young folder named for that dead process.
   */
  const young = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await makeControlFolder({
    path: young,
    old: false,
    staleAgeMilliseconds: STALE_AGE_MILLISECONDS,
  },);
  /**
   What the probe that sweeps the place answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a young folder of a dead process stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        young,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the another-name control.
   */
  const target = await makeTemporaryTarget();
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   An old folder with a name this fixture never writes.
   */
  const another = join(
    parent,
    'not-a-check-folder',
  );
  await makeControlFolder({
    path: another,
    old: true,
    staleAgeMilliseconds: STALE_AGE_MILLISECONDS,
  },);
  /**
   What the probe that sweeps the place answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a folder with another name stays',
    holds: (run.status === 0)
      && (await pathExists(join(
        another,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the link control.
   */
  const target = await makeTemporaryTarget();
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   The folder outside the place that the link names.
   */
  const outside = join(
    target,
    'outside-folder',
  );
  await makeControlFolder({
    path: outside,
    old: true,
    staleAgeMilliseconds: STALE_AGE_MILLISECONDS,
  },);
  /**
   A process number whose process has already ended.
   */
  const dead = await aPidThatHasEnded();
  /**
   A link named as if it were a check folder of that dead process.
   */
  const link = join(
    parent,
    `probe-${String(dead,)}`,
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  await symlink(
    outside,
    link,
  );
  /**
   The time the link is given, past one day ago.
   */
  const when = new Date(Date.now() - STALE_AGE_MILLISECONDS,);
  await lutimes(
    link,
    when,
    when,
  );
  /**
   What the probe that sweeps the place answered.
   */
  const run = await runProbe({
    target,
    exitStatus: 0,
  },);
  hold({
    claim: 'a link stays and its target is not removed through it',
    holds: (run.status === 0)
      && (await pathExists(link,))
      && (await pathExists(join(
        outside,
        'marker.txt',
      ),)),
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the read-only-folder control.
   */
  /**
   What the probe leaving a read-only folder answered.
   */
  const run = await runProbe({
    target: await makeTemporaryTarget(),
    sealed: true,
    exitStatus: 0,
  },);
  /**
   Whether the tree holding the read-only folder is gone.
   */
  const folderGone = !(await pathExists(run.folder,));
  hold({
    claim: 'a green run removes a tree that holds a folder without write permission',
    holds: (run.status === 0)
      && (run.stderr === '')
      && (run.folder !== '')
      && folderGone,
    subject: SUBJECT,
  },);
}

{
  /**
   The temporary target of the failed-removal control.
   */
  const target = await makeTemporaryTarget();
  /**
   What the probe whose parent cannot be written answered.
   */
  const run = await runProbe({
    target,
    sealParent: true,
    exitStatus: 0,
  },);
  /**
   The place the fixture writes its check folders under.
   */
  const parent = checkHomesUnder(target);
  /**
   Every non-empty line the probe printed on its error stream.
   */
  const failureLines = run.stderr
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  /**
   The first failure line, or empty text when the probe printed none.
   */
  const firstFailure = failureLines[0] ?? '';
  hold({
    claim: 'a removal that fails prints one line and leaves a green run green',
    holds: (run.status === 0)
      && (failureLines.length === 1)
      && firstFailure.startsWith('could not remove ',)
      && (await pathExists(run.folder,)),
    subject: SUBJECT,
  },);
  await chmod(
    parent,
    WRITABLE_FOLDER_MODE,
  );
}

//endregion The temporary target and the controls

console.log(`the check-folder fixture holds ${String(claimsHeld.length,)} claims`,);
