/**
 Finds the Slint crates cargo-about leaves without text and checks their license files.
 
 @module
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { crateKey, } from './notice-sections.ts';
import type {
  CargoAboutOutput,
  SlintLicense,
} from './types.ts';

/**
 SHA-256 of the Slint royalty-free 2.0 license text in the crates and in the vendored copy.
 */
export const SLINT_LICENSE_CHECKSUM: string = '5167f5056e850419106ab6265efbdca7cba4d99c849d1445ca0bbf6a1e2315fe';

/**
 Hashes one text with SHA-256 and returns lowercase hexadecimal.
 
 @param text - text to hash
 
 @returns hexadecimal digest
 
 @example
 ```ts
 const digest = sha256('text');
 ```
 */
function sha256(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Splits a cargo license expression into its identifier tokens.
 
 @param expression - SPDX expression from a crate manifest
 
 @returns identifiers and operators with parentheses removed
 
 @example
 ```ts
 const tokens = licenseTokens('MIT OR (Apache-2.0 AND BSD-3-Clause)');
 ```
 */
function licenseTokens(expression: string,): string[] {
  return expression
    .replaceAll(
    '(',
    ' ',
    )
    .replaceAll(
    ')',
    ' ',
    )
    .replaceAll(
    '\t',
    ' ',
    )
    .replaceAll(
    '\n',
    ' ',
    )
    .split(' ',)
    .filter(function nonEmpty(token: string,): boolean {
      return token.length > 0;
    },);
}

/**
 Reads one crate's license file and returns whether it carries the vendored text.
 
 @param path - license file inside the crate
 
 @returns whether the file exists and hashes to the pinned checksum
 
 @example
 ```ts
 const matches = crateShipsVendoredLicense('/crate/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md');
 ```
 */
async function crateShipsVendoredLicense(path: string,): Promise<boolean> {
  try {
    /**
     Bytes of the crate's license file.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return sha256(text,) === SLINT_LICENSE_CHECKSUM;
  }
  catch (error) {
    if (Error.isError(error,)) return false;
    throw error;
  }
}

/**
 Finds Slint crates missing from cargo-about's license texts and verifies every copy of the license.
 
 @param about - cargo-about output listing every crate
 
 @param coveredByAbout - crate keys cargo-about already gave a license text
 
 @param slintLicense - vendored Slint license the program carries, when it uses Slint
 
 @returns map from `name version` to each Slint crate's license file path
 
 @throws when an uncovered crate is not Slint, no Slint crate exists for a program that needs one, or any license file differs from the pinned checksum
 
 @example
 ```ts
 const crates = await findSlintCrates({ about, coveredByAbout, slintLicense });
 ```
 */
export async function findSlintCrates({
  about,
  coveredByAbout,
  slintLicense,
}: {
  readonly about: CargoAboutOutput;
  readonly coveredByAbout: ReadonlySet<string>;
  readonly slintLicense?: SlintLicense;
}): Promise<Map<string, string>> {
  /**
   Slint crates mapped to the path of their own license file.
   */
  const slintCrates = new Map<string, string>();
  for (const item of about.crates) {
    /**
     `name version` key of this crate.
     */
    const key = crateKey(item.package,);
    if (coveredByAbout.has(key,)) continue;
    /**
     License expression offered by this crate's manifest.
     */
    const offered = licenseTokens(item.license ?? '',);
    if ((slintLicense === undefined) || (!offered.includes(slintLicense.id,))) {
      throw new Error(
        `cargo-about gave no license text for ${key} (license ${JSON.stringify(item.license ?? '',)}), and it is not a Slint crate; check about.toml`,
      );
    }
    slintCrates.set(
      key,
      join(
        dirname(item.package
          .manifest_path
          ?? '',),
        'LICENSES',
        `${slintLicense.id}.md`,
      ),
    );
  }
  if (slintLicense === undefined) return slintCrates;
  if (slintCrates.size === 0) {
    throw new Error(`No Slint crate found: the program must carry ${slintLicense.id} and its text`,);
  }
  if (sha256(slintLicense.text,) !== SLINT_LICENSE_CHECKSUM) {
    throw new Error(`${slintLicense.textPath} does not match the checksum recorded in this script; review it first`,);
  }
  /**
   Slint crate entries as deeply readonly pairs before the parallel checks.
   */
  const entries: readonly (readonly [
    string,
    string
  ])[] = [...slintCrates,];
  /**
   Result of checking every Slint crate's own license file in parallel.
   */
  const checks = await Promise.all(entries.map(async function checkCrate(
    entry: readonly [
      string,
      string
    ],
  ): Promise<{
    readonly key: string;
    readonly file: string;
    readonly matches: boolean;
  }> {
    /**
     Crate key and license file path of this entry.
     */
    const [key, file] = entry;
    return {
      key,
      file,
      matches: await crateShipsVendoredLicense(file,),
    };
  },));
  /**
   First crate whose own license file differs from the vendored text.
   */
  const changed = checks.find(function differs(check,): boolean {
    return !check.matches;
  },);
  if (changed !== undefined) {
    throw new Error(`${changed.key} does not ship ${changed.file} with the vendored license text; review the new Slint license first`,);
  }
  return slintCrates;
}
