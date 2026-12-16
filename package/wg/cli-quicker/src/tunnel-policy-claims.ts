/**
 Every claim in the runtime directory, and what the claims other interfaces hold.

 A claim is what keeps a table and a suppression preference out of another tunnel's
 reach between the moment they are chosen and the moment the kernel shows them,
 so the scan reads every record. A record it cannot read as a claim names no table
 and no preference to reserve, so it is moved beside itself and treated as absent
 instead of refusing every start and teardown over it.

 @module
 */

import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BypassStateError,
  isErrnoException,
} from './errors.ts';
import { bypassRuntimeDirectory, } from './tunnel-bypass-path.ts';
import {
  CLAIM_SUFFIX,
  parseClaimEntry,
  parseRecord,
  quarantineDamagedClaim,
  type PolicyClaim,
} from './tunnel-policy-claim.ts';

/**
 Sentinel standing for a claim record that could not be read as a claim and was moved aside.
 */
const CLAIM_UNREADABLE: unique symbol = Symbol(
  'file beside the directory holding no table, preference or family, so it was moved aside',
);

/**
 Sentinel standing for a claim file that went away before it could be read.
 */
const CLAIM_FILE_GONE: unique symbol = Symbol(
  'entry that had already been renamed or removed between listing the directory and opening it',
);

/**
 Reads every claim in the runtime directory.

 A record this program cannot read names no table to reserve and is moved beside
 itself with a warning, so it neither blocks every other start nor lets its table
 be allocated by a guess.

 @returns The claims.

 @throws {@link BypassStateError} when a record cannot be read as a claim.

 @example
 ```ts
 await readAllPolicyClaims();
 ```
 */
export async function readAllPolicyClaims(): Promise<readonly PolicyClaim[]> {
  /**
   Directory the claims live in.
   */
  const directory = bypassRuntimeDirectory();
  /**
   Names of the directory's entries.
   */
  const names = await claimNames({ directory, },);
  /**
   What reading each claim record answered, unreadable records included.
   */
  const read = await Promise.all(names.map(function readOne(entry,): Promise<PolicyClaim | typeof CLAIM_UNREADABLE> {
    return readClaimEntry({
      directory,
      entry,
    },);
  },),);
  return read.filter(function isClaim(claim,): claim is PolicyClaim {
    return claim !== CLAIM_UNREADABLE;
  },);
}

/**
 Lists the claim records in the runtime directory.

 @param directory - Directory the claims live in.

 @returns The entries that are claim records, in the order the directory lists them.

 @throws What the listing threw, other than the absence of the directory.
 */
async function claimNames(
  { directory, }: { readonly directory: string; },
): Promise<readonly string[]> {
  try {
    return (await readdir(directory,)).filter(function isClaim(entry,): boolean {
      return entry.endsWith(CLAIM_SUFFIX,);
    },);
  }
  catch (error) {
    if (isErrnoException(error,) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Reads one claim record from the directory.

 @param directory - Directory the claims live in.

 @param entry - The entry to read.

 @returns The claim.

 @throws {@link BypassStateError} when the record is not a claim.
 */
async function readClaimEntry(
  {
    directory,
    entry,
  }: {
    readonly directory: string;
    readonly entry: string;
  },
): Promise<PolicyClaim | typeof CLAIM_UNREADABLE> {
  /**
   Path of the record.
   */
  const path = join(
    directory,
    entry,
  );
  /**
   Record text, or the sentinel for a record that went away before it was read.
   */
  const text = await readClaimTextOrGone({ path, },);
  if (text === CLAIM_FILE_GONE) {
    // A record another reader quarantined between the listing and this read is no longer a claim to scan.
    return CLAIM_UNREADABLE;
  }
  try {
    /**
     Interface name the record claims to name, which the record itself checks.
     */
    const interfaceName = claimedInterfaceName({
      text,
      path,
    },);
    return parseClaimEntry({
      text,
      path,
      interfaceName,
    },);
  }
  catch (error) {
    if (!(error instanceof BypassStateError))
      throw error;
    await quarantineDamagedClaim({
      path,
      reason: error.message,
    },);
    return CLAIM_UNREADABLE;
  }
}

/**
 Reads the text of one claim record, tolerating its absence.

 @param path - Path of the record.

 @returns The text, or the sentinel for a record that is gone.

 @throws What the read threw, other than absence.

 @example
 ```ts
 await readClaimTextOrGone({ path: '/run/wg-quicker/tunnel-abc.policy.json' });
 ```
 */
async function readClaimTextOrGone(
  { path, }: { readonly path: string; },
): Promise<string | typeof CLAIM_FILE_GONE> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if ((isErrnoException(error,)) && (error.code === 'ENOENT'))
      return CLAIM_FILE_GONE;
    throw error;
  }
}

/**
 Reads the interface a record names, without checking the rest of its shape.

 @param text - Record text.

 @param path - Path of the record, for the message.

 @returns The interface name.

 @throws {@link BypassStateError} when the record names none.
 */
function claimedInterfaceName(
  {
    text,
    path,
  }: {
    readonly text: string;
    readonly path: string;
  },
): string {
  /**
   Parsed record.
   */
  const parsed = parseRecord({
    text,
    path,
  },);
  /**
   Interface name it carries, when it carries one.
   */
  const named = parsed.interfaceName;
  if ((typeof named) !== 'string')
    throw new BypassStateError(`tunnel policy claim names no interface: ${path}`,);
  return named;
}

/**
 The tables and suppression preferences other interfaces have claimed.

 @param interfaceName - Interface whose own claim is left out.

 @returns What the other claims hold.

 @example
 ```ts
 const taken = await policyResourcesTakenByOthers({ interfaceName: 'wg0' });
 ```
 */
export async function policyResourcesTakenByOthers(
  { interfaceName, }: { readonly interfaceName: string; },
): Promise<{
  readonly tables: ReadonlySet<number>;
  readonly preferences: ReadonlySet<number>;
}> {
  /**
   Every claim in the runtime directory.
   */
  const claims = await readAllPolicyClaims();
  /**
   Tables other interfaces hold.
   */
  const tables = new Set<number>();
  /**
   Preferences other interfaces hold, both of each pair.
   */
  const preferences = new Set<number>();
  for (const claim of claims) {
    if (claim.interfaceName === interfaceName)
      continue;
    tables.add(claim.table,);
    preferences.add(claim.suppressionPreference,);
    preferences.add(claim.suppressionPreference + 1,);
  }
  return {
    tables,
    preferences,
  };
}
