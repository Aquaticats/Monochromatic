/**
 Carry the trusted native test build into a disposable ZED guest.
 A released Git executable has no Rust test entry points.
 Select just the binary test from the existing nextest archive or a packed guest build.
 The digest ties the guest copy to the file whose test names this host checked.
 The caller supplies a trusted archive built for the host and guest.
 */

import { createReadStream, } from 'node:fs';
import {
  lstat,
  readFile,
} from 'node:fs/promises';
import { createHash, } from 'node:crypto';
import {
  join,
  resolve,
} from 'node:path';
import { guestBackend, } from '../../bin/mvm-guest-backend.ts';
import { HOST_COMMAND_TIMEOUT_MS, } from '../../bin/mvm-guest-bounds.ts';
import { GuestDriverError, } from '../../bin/mvm-guest-error.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { host, } from '../../bin/mvm-guest-host-command.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';
import { ensureTheGuestSharedFolder, } from '../../bin/mvm-guest-shared-folder.ts';
import {
  judgeTest,
  zedletTest,
} from './zed-arms.ts';

//region Check the exact test names before paying for a guest

/**
 The file to transfer and the digest the guest must verify before executing it.
 */
export type GuestTest = {
  /**
   Absolute path inside a private extraction directory.
   */
  readonly path: string;
  /**
   Hex digest of that file's bytes.
   */
  readonly digest: string;
};

/**
 Accept ordinary names in Cargo target paths.
 Reject parent components, escapes, control characters and shell punctuation.

 @param part - one path component from the archive

 @returns whether extraction can take this literal name
 */
function isTargetPart(part: string,): boolean {
  if ((part.length === 0) || (part === '.')
    || (part === '..'))
    return false;
  for (const character of part) {
    if (!'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.-'.includes(character,))
      return false;
  }
  return true;
}

/**
 Check the characters shared by Cargo's suffix and the digest in the guest command.

 @param digits - the text the producer gave this step

 @returns whether it is a nonempty lowercase hex string
 */
function isLowercaseHex(digits: string,): boolean {
  if (digits.length === 0)
    return false;
  for (const digit of digits) {
    if (!'0123456789abcdef'.includes(digit,))
      return false;
  }
  return true;
}

/**
 Cargo names this target with a nonempty hexadecimal suffix.

 @param file - the literal name at the end of the path

 @returns whether the test name is followed by a hash
 */
function isNativeBinary(file: string,): boolean {
  /**
   Hash separator included to distinguish similarly named targets.
   */
  const prefix = 'native_binary-';
  return file.startsWith(prefix,) && isLowercaseHex(file.slice(prefix.length,),);
}

/**
 Select one test executable without assuming a Cargo profile or target layout.
 Only literal, relative paths under `target` may reach the extraction command.

 @param listing - names from the same archive the caller will unpack

 @returns the sole native binary test member

 @throws GuestDriverError when no unambiguous test target can be extracted
 */
function binaryMember(listing: string,): string {
  /**
   Both the flat deps folder and Cargo's per-target build folders end in the same test name.
   */
  const matches = listing
    .split('\n',)
    .filter(function namesTheTest(line,) {
      /**
       Only a relative member inside target can be extracted.
       */
      const parts = line.split('/',);
      return (parts[0] === 'target')
        && parts.every(isTargetPart,)
        && isNativeBinary(parts.at(-1,) ?? '',);
    },);
  /**
   The single match, independent of archive order.
   */
  const [file] = matches;
  if ((file === undefined) || (matches.length !== 1))
    throw new GuestDriverError(`Expected one native_binary test executable under target in the test archive, found ${String(matches.length,)}. Supply a trusted build with --test-archive.`,);
  return file;
}

/**
 Check both test selectors and remember the exact bytes to push.

 @param chosen - the run whose logs keep the archive listing and test names

 @param archive - trusted native test archive

 @param directory - this run's empty private extraction folder

 @returns the verified target and its digest

 @throws GuestDriverError when the target is missing, ambiguous or lacks either test

 @example
 ```ts
 const binary = await checkGuestTest({ chosen, archive, directory });
 ```
 */
export async function checkGuestTest({
  chosen,
  archive,
  directory,
}: {
  readonly chosen: GuestFacts;
  readonly archive: string;
  readonly directory: string;
},): Promise<GuestTest> {
  /**
   An absolute input so tar never interprets a colon in a relative name as a remote host.
   */
  const source = resolve(archive,);
  /**
   The only entry to extract, selected without unpacking any sibling.
   */
  const listing = 'native-test-archive.log';
  await host({
    chosen,
    command: 'tar',
    args: [
      '--list',
      '--force-local',
      '--file',
      source,
    ],
    log: listing,
  },);
  /**
   A literal path under target.
   */
  const member = binaryMember(await readFile(
    join(
      chosen.logDir,
      listing,
    ),
    'utf8',
  ),);
  await host({
    chosen,
    command: 'tar',
    args: [
      '--extract',
      '--force-local',
      '--no-same-owner',
      '--no-same-permissions',
      '--file',
      source,
      '--directory',
      directory,
      '--',
      member,
    ],
    log: 'unpack-native-test.log',
  },);
  /**
   The archive member must be a file of its own.
   */
  const path = resolve(
    directory,
    member,
  );
  if (!(await lstat(path,)).isFile())
    throw new GuestDriverError(`The test archive member ${member} is not a regular file.`,);
  /**
   Save an actual list, because zero selected tests still exit successfully.
   */
  const names = 'guest-test-names.log';
  await host({
    chosen,
    command: path,
    args: [
      '--list',
      '--exact',
      zedletTest,
      judgeTest,
    ],
    log: names,
  },);
  /**
   Full lines prevent a sibling with a longer name from satisfying the check.
   */
  const lines = (await readFile(
    join(
      chosen.logDir,
      names,
    ),
    'utf8',
  )).split('\n',);
  for (const test of [
    zedletTest,
    judgeTest,
  ]) {
    if (!lines.includes(`${test}: test`,))
      throw new GuestDriverError(`${source} lacks ${test}. Supply the current native test build with --test-archive.`,);
  }
  /**
   Stream the executable so memory use does not follow the size of the test suite.
   */
  const hash = createHash('sha256',);
  for await (const part of createReadStream(path,)) {
    if (!(part instanceof Uint8Array))
      throw new GuestDriverError(`Expected bytes while reading ${path} for the guest checksum.`,);
    hash.update(part,);
  }
  return {
    path,
    digest: hash.digest('hex',),
  };
}

//endregion

//region Deliver only the verified test executable

/**
 Transfer one file and check the installed copy before ZED can run it.
 Creating the fixture directory exclusively protects a previous run's test binary.

 @param chosen - the guest this run owns

 @param binary - test executable checked before guest creation

 @throws GuestDriverError when the transfer, fresh directory or digest check fails

 @example
 ```ts
 await installGuestTest({ chosen, binary });
 ```
 */
export async function installGuestTest({
  chosen,
  binary,
}: {
  readonly chosen: GuestFacts;
  readonly binary: GuestTest;
},): Promise<void> {
  /**
   The backend decides where the guest sees an uploaded file.
   */
  const backend = guestBackend();
  if (!isLowercaseHex(binary.digest,))
    throw new GuestDriverError('Expected a lowercase hex digest for the guest test.',);
  /**
   The digest is also the name shared by the upload and its installation.
   */
  const name = `zed-test-${binary.digest}`;
  await ensureTheGuestSharedFolder({ chosen, },);
  await host({
    chosen,
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'push',
      chosen.name,
      binary.path,
      backend.pushDestinationOf(name,),
    ],
    log: 'push-zed-test.log',
  },);
  await guest({
    chosen,
    script: [
      'set -eu',
      'mkdir --mode=0755 /opt/lost-events',
      'cd /opt/lost-events',
      `install --mode=0755 ${backend.guestSharedFolder}/${name} native_binary`,
      `echo '${binary.digest}  native_binary' | sha256sum --check`,
      'echo /opt/lost-events/native_binary > binary',
    ].join('\n',),
    log: 'install-zed-test.log',
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}

//endregion
