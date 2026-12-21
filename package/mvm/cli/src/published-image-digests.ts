/**
 Resolve checksums for downloads whose addresses can change between updates.
 A missing or ambiguous digest stops the download before the cache is written.

 @module
 */

import { createHash, } from 'node:crypto';
import { basename, } from 'node:path';
import type { ImageDigest, } from './registry.ts';

//region The publishers' current metadata

/** Latest WinFsp release and the SHA-256 for each attached file. */
export const WINFSP_RELEASE = 'https://api.github.com/repos/winfsp/winfsp/releases/latest';

/** Number of hex digits a complete SHA-256 value requires. */
const SHA256_LENGTH = createHash('sha256',).digest('hex',).length;

/** Prefix GitHub uses before a release asset's hexadecimal digest. */
const GITHUB_SHA256 = 'sha256:';

/** Location and publisher digest for one verified download. */
export type PublishedImage = {
  /** Address from which to fetch the bytes. */
  readonly url: string;
  /** Evidence tied to this specific image. */
  readonly digest: ImageDigest;
};

/** Failure to establish the identity of a download before using it. */
export class ImageVerificationError extends Error {
  override readonly name = 'ImageVerificationError';
}

/**
 Require the whole checksum, including any leading zeroes.

 @param hex - publisher or local receipt field

 @param source - location to name when its evidence is incomplete

 @returns normalized SHA-256

 @throws ImageVerificationError when the checksum is absent, incomplete or malformed

 @example
 ```ts
 const digest = checkedSha256({ hex, source: 'SHA256SUMS' });
 ```
 */
export function checkedSha256({ hex, source, }: {
  readonly hex: string;
  readonly source: string;
},): ImageDigest {
  if ((hex.length !== SHA256_LENGTH) || (/[^a-f0-9]/iu).test(hex,))
    throw new ImageVerificationError(`Missing or invalid SHA-256 in ${source}. Check the published checksum before retrying.`,);
  return { algorithm: 'sha256', hex: hex.toLowerCase(), };
}

/**
 Read a publisher response without accepting a failed request as an image.

 @param url - publisher address to identify if the request fails

 @returns successful HTTP response

 @throws ImageVerificationError on an unsuccessful response or a transport downgrade

 @example
 ```ts
 const response = await downloadResponse(WINFSP_RELEASE);
 ```
 */
export async function downloadResponse(url: string,): Promise<Response> {
  /** Reply after following the publisher's redirects. */
  const response = await fetch(url,);
  if (!response.ok)
    throw new ImageVerificationError(
      `failed to download from ${url}: ${String(response.status,)} ${response.statusText}`,
    );
  if (url.startsWith('https://',) && response.url && (!response.url.startsWith('https://',))) {
    await response.body?.cancel();
    throw new ImageVerificationError(`The HTTPS download from ${url} ended at a non-HTTPS destination.`,);
  }
  return response;
}

//endregion The publishers' current metadata

//region Match the selected file before taking its digest

/**
 Identify a single Ubuntu image by basename in the checksum list beside it.

 @param url - selected cloud image, which can change in place

 @returns exact image URL and its advertised digest

 @throws ImageVerificationError if a single intact matching line cannot be read

 @example
 ```ts
 const image = await currentUbuntuImage(url);
 ```
 */
export async function currentUbuntuImage(url: string,): Promise<PublishedImage> {
  /** Ubuntu publishes the file list alongside its current build. */
  const checksums = new URL('SHA256SUMS', url,).href;
  /** The caller selected this specific file, excluding manifest and metadata variants. */
  const file = basename(new URL(url,).pathname,);
  /** Response for this build directory. */
  const response = await downloadResponse(checksums,);
  /** GNU checksum format uses a space then a binary or text marker. */
  const lines = (await response.text()).split('\n',);
  /** A duplicate is ambiguous even when one line is well formed. */
  const matches = lines.filter(function namesImage(line,) {
    return line.endsWith(` *${file}`,) || line.endsWith(`  ${file}`,);
  },);
  const [line,] = matches;
  if ((matches.length !== 1) || (line === undefined))
    throw new ImageVerificationError(`Expected one checksum for ${file} in ${checksums}. Found ${String(matches.length,)}.`,);
  return {
    url,
    digest: checkedSha256({
      hex: line.slice(0, line.indexOf(' ',),),
      source: checksums,
    },),
  };
}

/**
 Resolve WinFsp's installer and digest from the same release response.

 @returns exact MSI and its GitHub asset fingerprint

 @throws ImageVerificationError if the release has no single checksummed installer

 @example
 ```ts
 const installer = await currentWinFspInstaller();
 ```
 */
export async function currentWinFspInstaller(): Promise<PublishedImage> {
  /** GitHub's response is external input. */
  const response = await downloadResponse(WINFSP_RELEASE,);
  const release: unknown = await response.json();
  if (
    (typeof release !== 'object') || (release === null) || (!('assets' in release))
      || (!Array.isArray(release.assets,))
  )
    throw new ImageVerificationError(`No WinFsp asset list in ${WINFSP_RELEASE}.`,);
  /** Download links and their digests must come from the same asset. */
  const assets: readonly unknown[] = release.assets;
  const matches = assets.filter(function isInstaller(asset,) {
    return (typeof asset === 'object') && (asset !== null) && ('name' in asset)
      && (typeof asset.name === 'string') && asset.name.startsWith('winfsp-',)
      && asset.name.endsWith('.msi',) && (!asset.name.includes('tests',));
  },);
  const [installer,] = matches;
  if (
    (matches.length !== 1) || (typeof installer !== 'object') || (installer === null)
      || (!('browser_download_url' in installer)) || (typeof installer.browser_download_url !== 'string')
      || (!installer.browser_download_url.startsWith('https://github.com/winfsp/winfsp/releases/download/',))
      || (!('digest' in installer)) || (typeof installer.digest !== 'string')
      || (!installer.digest.startsWith(GITHUB_SHA256,))
  )
    throw new ImageVerificationError(`Expected one HTTPS WinFsp installer with a SHA-256 in ${WINFSP_RELEASE}.`,);
  return {
    url: installer.browser_download_url,
    digest: checkedSha256({
      hex: installer.digest.slice(GITHUB_SHA256.length,),
      source: WINFSP_RELEASE,
    },),
  };
}

//endregion Match the selected file before taking its digest
