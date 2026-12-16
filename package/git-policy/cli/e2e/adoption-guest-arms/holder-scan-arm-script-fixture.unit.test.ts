/**
 Guard: the holder-scan arm's script takes down a mount a previous run left before it removes the folder that mount
 stands on, which is what lets a second run of the arm in one guest start.

 The arm's own run ends with the checkout's dataset still mounted at that folder and a run killed part-way also leaves
 the clone it attached at the slot inside it, so the script's own `rm` meets a mount point unless the script unmounts
 what stands first.

 The script refuses a log the test binary's own skip line begins, so a pair of green runs cannot be a pair of arms that
 never ran: the guest test prints one line and returns, and nextest counts that as a pass.

 The script's builder is handed the backend, so this file loads and passes with no backend named in its environment,
 which is what a unit file beside a guest driver owes.
 */
import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { GUEST_BACKENDS, } from '../../bin/mvm-guest-backend.ts';

import {
  expectedScanMarkers,
  expectedScanMeasurements,
  scanCheckout,
} from './adoption-fixture.ts';
import { holderScanScript, } from './holder-scan-arm-script-fixture.ts';

/**
 The guest the script is built for, which no line this guard reads depends on.
 */
const GUEST_NAME = 'issue-6615-unit';

/**
 The log the script writes, which no line this guard reads depends on.
 */
const LOG = 'holder-scan-arm.log';

/**
 The line that removes the arm's checkout, which refuses with `Device or resource busy` while anything is mounted on it.
 */
const REMOVE = `rm --recursive --force ${scanCheckout}`;

/**
 The words the line that refuses a skipped log opens the pattern it hands `grep` with.
 */
const SKIP_PATTERN_OPENS_WITH = "grep --quiet '";

/**
 The line the holder-scan guest test prints when its own variable did not reach it, which is the line the script must
 refuse.

 Copied from the `println!` of `guest()` in `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_holder_scan_guest_tests.rs`, whose
 interpolation is the variable `CLI_GIT_ZFS_SCAN_GUEST` and nothing else.
 */
const SKIP_LINE =
  'SKIP clone_holder_scan::holder_scan_guest: CLI_GIT_ZFS_SCAN_GUEST is unset, so this arm runs only in the throwaway mvm guest';

/**
 The backend the script is built for, which this guard names rather than reading from its environment: the local guest's
 answer is the name the run gave it, and no line this guard reads depends on which backend it is.
 */
const BACKEND = GUEST_BACKENDS.libvirt;

/**
 The script the arm runs inside the guest.

 @returns the whole script, as the arm hands it to the guest
 */
function script(): string {
  return holderScanScript({
    chosen: {
      name: GUEST_NAME,
      logDir: 'target/holder-scan-script-fixture-logs',
    },
    log: LOG,
    backend: BACKEND,
  },);
}

/**
 The script's lines, which this guard reads in order.

 @returns one entry per line
 */
function lines(): readonly string[] {
  return script()
    .split('\n',);
}

/**
 Whether one line is the arm's removal of its checkout.

 @param line - one line of the script

 @returns true when the line removes the folder with `rm`
 */
function removesTheCheckout(line: string,): boolean {
  return line === REMOVE;
}

/**
 Whether one line unmounts every mount under the checkout, the slot a previous run's clone stands at included.

 @param line - one line of the script

 @returns true when the line reads the mount table for the checkout and unmounts what it names
 */
function unmountsUnderTheCheckout(line: string,): boolean {
  return line.includes('findmnt',) && line.includes(scanCheckout,);
}

/**
 The line of the script that refuses a log the test binary's own skip line begins, which is the arm's own check that it
 ran rather than returned.

 @returns the whole line, as the guest's shell reads it

 @throws Error when the script holds no line that greps for the arm's skip line, which is a script this guard cannot
 judge
 */
function lineThatRefusesASkippedLog(): string {
  /**
   The line that greps the arm's log for the test binary's skip line, which is the one line that hands `grep` a pattern
   this guard reads.
   */
  const line = lines()
    .find(function grepsForTheSkipLine(candidate,) {
      return candidate.includes(SKIP_PATTERN_OPENS_WITH,);
    },);
  if (line === undefined)
    throw new Error('the holder-scan script holds no line that greps for the arm\'s skip line',);
  return line;
}

/**
 The pattern the script hands the guest's `grep` on the line that refuses a skipped log, read out of the script text
 between the quotes of that line.

 @returns the pattern exactly as the guest's shell reads it

 @throws Error when the line closes no pattern, which is a script this guard cannot judge
 */
function patternOfTheSkipLine(): string {
  /**
   The line that greps for the arm's skip line.
   */
  const line = lineThatRefusesASkippedLog();
  /**
   Where the pattern begins.
   */
  const start = line.indexOf(SKIP_PATTERN_OPENS_WITH,) + SKIP_PATTERN_OPENS_WITH.length;
  /**
   The line from the pattern's first character to its end, which the quote that closes the pattern ends.
   */
  const rest = line.slice(start,);
  if (!rest.includes("'",))
    throw new Error(`the line that refuses a skipped log closes no pattern: ${line}`,);
  return line.slice(
    start,
    start + rest.indexOf("'",),
  );
}

/**
 Whether a real `grep` started with one pattern finds a line in one log.

 @param pattern - the pattern the arm hands the guest's `grep`

 @param log - the lines the log holds, one per line

 @returns true when `grep --quiet` exits zero on those lines

 @throws Error when `grep` could not be started at all, which is neither a match nor a miss
 */
function grepFinds({
  pattern,
  log,
}: {
  readonly pattern: string;
  readonly log: string;
},): boolean {
  /**
   The `grep` run, whose status is the answer.
   */
  const read = spawnSync(
    'grep',
    [
      '--quiet',
      pattern,
    ],
    { input: log, },
  );
  if (read.error !== undefined)
    throw read.error;
  return read.status === 0;
}

/**
 Whether one line unmounts the checkout itself.

 @param line - one line of the script

 @returns true when the line begins an `umount` that names the checkout
 */
function unmountsTheCheckout(line: string,): boolean {
  return line.startsWith('umount ',) && line.includes(scanCheckout,);
}

await describe({
  name: '',
  children: [
    describe({
      name: holderScanScript.name,
      children: [
        it({
          name: 'removes the folder, which is the line that refuses while a previous run\'s dataset stands there',
          fn: async () => {
            /**
             Where the script removes its checkout.
             */
            const remove = lines()
              .findIndex(removesTheCheckout,);
            expect(remove,).toBeGreaterThanOrEqual(0,);
          },
        },),
        it({
          name: 'unmounts every mount under its checkout before it removes the folder',
          fn: async () => {
            /**
             Where the script takes down every mount under the checkout, and where it removes the folder.
             */
            const underTheCheckout = lines()
              .findIndex(unmountsUnderTheCheckout,);
            /**
             Where the script removes its checkout.
             */
            const remove = lines()
              .findIndex(removesTheCheckout,);
            expect(underTheCheckout,).toBeGreaterThanOrEqual(0,);
            expect(underTheCheckout,).toBeLessThan(remove,);
          },
        },),
        it({
          name: 'refuses the log a skipped run writes, which begins with the test binary\'s own skip line',
          fn: async () => {
            expect(
              grepFinds({
                pattern: patternOfTheSkipLine(),
                log: `${SKIP_LINE}\n`,
              },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'does not refuse a log the arm performed',
          fn: async () => {
            expect(
              grepFinds({
                pattern: patternOfTheSkipLine(),
                log: [...expectedScanMarkers, ...expectedScanMeasurements,]
                  .join('\n',),
              },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'refuses a skipped log before it greps for the arm\'s markers',
          fn: async () => {
            /**
             The arm's first marker, which the script greps for first of all its markers.
             */
            const [firstMarker,] = expectedScanMarkers;
            if (firstMarker === undefined)
              throw new Error('the arm marks no line at all, so this guard has no marker to look for',);
            /**
             Where the script refuses a skipped log, and where it first greps for one of the arm's markers.
             */
            const skip = lines()
              .indexOf(lineThatRefusesASkippedLog(),);
            /**
             Where the script greps for the arm's first marker.
             */
            const marker = lines()
              .findIndex(function grepsForTheFirstMarker(candidate,) {
                return candidate.includes(firstMarker,);
              },);
            expect(skip,).toBeGreaterThanOrEqual(0,);
            expect(marker,).toBeGreaterThanOrEqual(0,);
            expect(skip,).toBeLessThan(marker,);
          },
        },),
        it({
          name: 'unmounts the checkout itself before it removes the folder',
          fn: async () => {
            /**
             Where the script unmounts the checkout itself, and where it removes the folder.
             */
            const theCheckout = lines()
              .findIndex(unmountsTheCheckout,);
            /**
             Where the script removes its checkout.
             */
            const remove = lines()
              .findIndex(removesTheCheckout,);
            expect(theCheckout,).toBeGreaterThanOrEqual(0,);
            expect(theCheckout,).toBeLessThan(remove,);
          },
        },),
      ],
    },),
  ],
},);
