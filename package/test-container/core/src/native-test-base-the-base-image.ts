/**
 The base image names, tags and pull of the test base.
 */

import { createHash, } from 'node:crypto';
import { resolve, } from 'node:path';
import {
  NativeVerificationError,
  runCommand,
} from './native-verification-process.ts';

/**
 Repository path of the resolver command that prints the CachyOS base image for this host.
 */
const resolverPath = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'test-harness',
  'core-matrix',
  'src',
  'bin',
  'cachyos-image.ts',
);

/**
 Name the resolver reports in its error when the host has no CachyOS image, so the failure names this package's image.
 */
const resolverImageName = 'git-policy-cli-native-test-base';

/**
 Containerfile of the gate's base image, beside the package manifest.
 */
export const gateContainerfilePath: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'git-policy',
  'cli',
  'native-test-base.Containerfile',
);

/**
 Repository of the gate's base image; its tag names the CachyOS image, the Containerfile it came from and the arguments
 that build was given.
 */
export const gateRepository = 'localhost/git-policy-native-test-base';

/**
 Repository path of the browserslist data lock: the versions and sha512 digests of the pinned npm tarballs the gate's
 base image caches for `file-enforcer`'s `browserslist` rule (`browserslist-data.lock.json` at the repository root).
 */
export const browserslistDataLockPath: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
  'browserslist-data.lock.json',
);

/**
 Name of the build argument that carries the browserslist data lock into the gate base's Containerfile.
 */
export const browserslistDataLockArgument = 'BROWSERSLIST_DATA_LOCK';

/**
 Name of the build argument that carries the text of the download step's program into the gate base's Containerfile.
 */
export const browserslistDataDownloadArgument = 'BROWSERSLIST_DATA_DOWNLOAD';

/**
 Repository path of the download step's program: the program the gate base's build runs to fetch the pinned npm data
 tarballs, read as text because the Containerfile copies nothing from its build context.
 */
export const browserslistDataDownloadPath: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'git-policy',
  'cli',
  'native-test-base',
  'browserslist-data-download.py',
);

/**
 Containerfile of the end-to-end suite's base image.
 */
export const endToEndContainerfilePath: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'git-policy',
  'cli',
  'e2e',
  'concurrent-commits.Containerfile',
);

/**
 Repository of the end-to-end suite's base image; its tag names the CachyOS image and the Containerfile it came from.
 */
export const endToEndRepository = 'localhost/cli-git-concurrent-e2e';

/**
 Hexadecimal digits of a hash kept in the tag: enough to tell two images or two Containerfiles apart.
 */
const tagHashLength = 12;

/**
 Prefix of an image ID in `podman image inspect` output that is not part of the hash.
 */
const digestPrefix = 'sha256:';

/**
 The CachyOS image a pull left on the host.
 */
export type PulledCachyos = {
  /**
   CachyOS image reference the pull used, such as `docker.io/cachyos/cachyos-v4:latest`.
   */
  readonly cachyosImage: string;
  /**
   Content-addressed ID of the CachyOS image the pull left on the host, which derived bases are built on.
   */
  readonly cachyosImageId: string;
};

/**
 A derived base image and how it was reached.
 */
export type TestBase = {
  /**
   Content-addressed ID of the derived base image, which every stage of the gate image starts from.
   */
  readonly id: string;
  /**
   Tag of the derived base image, which names the CachyOS image and the Containerfile it came from.
   */
  readonly tag: string;
  /**
   Whether this run built the derived base; false when an earlier run already had.
   */
  readonly built: boolean;
} & PulledCachyos;

/**
 Short lowercase hexadecimal hash of a text or an image ID, for use in an image tag.

 @param text - text to hash; an image ID is hashed as its digits

 @returns the first digits of the SHA-256 of the text
 */
function shortHash(text: string): string {
  /**
   Full digest of the text.
   */
  const digest = createHash('sha256')
    .update(text)
    .digest('hex');
  return digest.slice(
    0,
    tagHashLength,
  );
}

/**
 Name the derived base image after its inputs: the pulled CachyOS image, the Containerfile and the arguments the build is
 given.

 @param repository - image repository the tag belongs to

 @param cachyosImageId - ID of the CachyOS image the pull left on the host, with or without the `sha256:` prefix

 @param containerfileText - text of the derived base's Containerfile

 @param buildArgumentsText - text of the arguments the build is given, which carry files the build reads instead of
 copying them; empty when the build takes none, which leaves the tag the one the Containerfile text alone produces

 @returns the image reference; it changes when an input changes and only then

 @example
 ```ts
 const tag = testBaseTag({ repository: 'localhost/x', cachyosImageId: '4872c09919c6...', containerfileText: 'FROM x\n' });
 ```
 */
export function testBaseTag({
  repository,
  cachyosImageId,
  containerfileText,
  buildArgumentsText = '',
}: {
  readonly repository: string;
  readonly cachyosImageId: string;
  readonly containerfileText: string;
  readonly buildArgumentsText?: string;
},): string {
  /**
   Image ID digits, so the same image is named the same with or without the `sha256:` prefix.
   */
  const digits = cachyosImageId.startsWith(digestPrefix)
    ? cachyosImageId.slice(digestPrefix.length)
    : cachyosImageId;
  /**
   Hash of the build's inputs: the Containerfile alone for a build that is given no arguments, so a tag recorded before
   the arguments existed still names the same image, and the arguments added after a newline otherwise.
   */
  const inputsHash = buildArgumentsText === ''
    ? shortHash(containerfileText,)
    : shortHash(`${containerfileText}\n${buildArgumentsText}`,);
  return `${repository}:${digits.slice(
    0,
    tagHashLength,
  )}-${inputsHash}`;
}

/**
 Ask the repository's resolver which CachyOS image this host's CPU runs.

 @returns the image reference on the `latest` tag

 @throws NativeVerificationError when the host is not x86-64, because this base has no Alpine variant, or the resolver prints nothing
 */
async function resolveCachyosImage(): Promise<string> {
  /**
   Result of the resolver; its trail goes to the terminal's error stream and its stdout holds only the image.
   */
  const resolved = await runCommand({
    command: 'node',
    args: [
      resolverPath,
      '--image-name',
      resolverImageName,
    ],
    capture: true,
  });
  /**
   The reference the resolver printed.
   */
  const image = resolved.stdout
    .trim();
  if (image === '')
    throw new NativeVerificationError('The CachyOS image resolver printed no image.');
  return image;
}

/**
 Read the content-addressed ID of an image held on the host.

 @param image - image reference or ID

 @returns the full ID without the `sha256:` prefix as the only member, or an empty list when the host holds no such image

 @example
 ```ts
 localImageIds();
 ```
 */
export async function localImageIds(image: string): Promise<readonly string[]> {
  /**
   Result of inspecting the image; a missing image is a normal answer here.
   */
  const inspected = await runCommand({
    command: 'podman',
    args: [
      'image',
      'inspect',
      image,
      '--format',
      '{{.Id}}',
    ],
    capture: true,
    allowFailure: true,
  });
  if (inspected.status !== 0)
    return [];
  /**
   The printed ID.
   */
  const id = inspected.stdout
    .trim();
  return [
    id.startsWith(digestPrefix)
      ? id.slice(digestPrefix.length)
      : id,
  ];
}

/**
 Pull the `latest` tag so the host holds the registry's current image, and report which image that is.

 `--policy=newer` asks the registry for the tag's digest and downloads only a different image, so an unchanged image
 costs one small request. A registry that cannot be reached is not a verdict on the image the host already holds: the
 run continues on it and says so, because a gate that cannot start offline would only teach people to stop running it.

 @returns the CachyOS image this host's CPU runs and the ID of the copy the host holds after the pull

 @throws NativeVerificationError when the host is not x86-64, or the pull fails and the host holds no copy of the image

 @example
 ```ts
 const source = await pullCachyosLatest();
 ```
 */
export async function pullCachyosLatest(): Promise<PulledCachyos> {
  /**
   CachyOS image this host's CPU runs.
   */
  const cachyosImage = await resolveCachyosImage();
  /**
   Result of the pull; a failure is judged below against what the host already holds.
   */
  const pulled = await runCommand({
    command: 'podman',
    args: [
      'pull',
      '--quiet',
      '--policy=newer',
      cachyosImage,
    ],
    capture: true,
    allowFailure: true,
  });
  /**
   The ID of the image the host holds, whatever the pull said.
   */
  const [cachyosImageId] = await localImageIds(cachyosImage);
  if (cachyosImageId === undefined)
    throw new NativeVerificationError(`Pulling ${cachyosImage} failed (status ${String(pulled.status ?? 'none')}) and the host holds no copy. ${pulled.stderr}`);
  if (pulled.status !== 0)
    console.warn(`Pulling ${cachyosImage} failed (status ${String(pulled.status ?? 'none')}); continuing with the copy the host holds, which may not be the registry's latest. ${pulled.stderr}`);
  return {
    cachyosImage,
    cachyosImageId,
  };
}
