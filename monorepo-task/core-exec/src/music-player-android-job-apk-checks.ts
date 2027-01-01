/**
 What a release APK must be, checked on what `aapt2`, `unzip` and `apksigner` printed about it. Every check reads text
 and answers with its complaints, none for text that passes, so the rules are tested without the Android tools.

 Imports nothing, so it runs wherever a step program does.

 @module
 */

//region What the APK must say and hold

/**
 Entries the APK's license notices must name, taken from each kind of thing they cover: Android libraries and native
 crates.
 */
export const REQUIRED_NOTICE_NAMES = [
  'androidx.media3:media3-session:',
  'androidx.compose.material3:material3:',
  'opus1 ',
  'oxideav-opus ',
  'rusty_vorbis ',
  'twox-hash ',
  'Opus decoder and original authors',
  'Mata Network AAC, MP3 and Vorbis decoders',
  'src/tag_dictionary.rs',
] as const;

/**
 The native library every APK carries for its own ABI.
 */
const NATIVE_LIBRARY = 'libmusicplayer_native.so';

/**
 ABI folders an APK must not hold besides its own.
 */
const ABI_FOLDERS = [
  'arm64-v8a',
  'x86_64',
  'armeabi-v7a',
  'x86',
] as const;

/**
 Start of the name of the shared objects two C-API crates build as by-products, which nothing loads.
 */
const UNUSED_LIBRARY_NAME = 'libturso';

/**
 Text of the `apksigner` line that carries the signing certificate's digest.
 */
const CERTIFICATE_LINE = 'certificate SHA-256 digest';

/**
 What separates a label from its value in `apksigner`'s lines.
 */
const LABEL_SEPARATOR = ': ';

/**
 The required notice entries a text does not name.

 @param notices - The license notices

 @returns The missing names, in the order of {@link REQUIRED_NOTICE_NAMES}

 @example
 ```ts
 const missing = missingNoticeNames(noticesText,);
 ```
 */
export function missingNoticeNames(notices: string,): readonly string[] {
  return REQUIRED_NOTICE_NAMES.filter(function absent(name: string,): boolean {
    return !notices.includes(name,);
  },);
}

/**
 What is wrong with an APK's identity, read from `aapt2 dump badging`: its first line must name the package, the version
 code and the version the run computed, and no line may call it debuggable.

 @param badging - What `aapt2 dump badging` printed

 @param asset - APK file name the complaint names

 @param expectedPackage - Application id

 @param versionCode - Version code the run computed

 @param version - Version name the run computed

 @returns The complaints, none for an APK of this identity

 @example
 ```ts
 const problems = badgingProblems({ badging, asset, expectedPackage: 'a.b', versionCode: '1', version: '0.0.1', },);
 ```
 */
export function badgingProblems(
  {
    badging,
    asset,
    expectedPackage,
    versionCode,
    version,
  }: {
    readonly badging: string;
    readonly asset: string;
    readonly expectedPackage: string;
    readonly versionCode: string;
    readonly version: string;
  },
): readonly string[] {
  /**
   The identity the first line must carry.
   */
  const expected = `package: name='${expectedPackage}' versionCode='${versionCode}' versionName='${version}'`;
  /**
   The lines of the dump.
   */
  const lines = badging.split('\n',);
  if (!(lines[0] ?? '').includes(expected,))
    return [`${asset} identity differs from: ${expected}`,];
  if (lines.some(function isDebuggable(line: string,): boolean {
    return line.startsWith('application-debuggable',);
  },))
    return [`${asset} is debuggable.`,];
  return [];
}

/**
 What is wrong with an APK's native libraries, read from `unzip -Z1`: its own ABI's library must be there, no other
 ABI's folder, and none of the unused by-product objects.

 @param listing - The archive's entry names, one per line

 @param abi - ABI the APK is for

 @param asset - APK file name the complaint names

 @returns The complaints, none for an APK that holds what it must

 @example
 ```ts
 const problems = listingProblems({ listing, abi: 'x86_64', asset: 'a.apk', },);
 ```
 */
export function listingProblems(
  {
    listing,
    abi,
    asset,
  }: {
    readonly listing: string;
    readonly abi: string;
    readonly asset: string;
  },
): readonly string[] {
  /**
   The archive's entry names.
   */
  const names = listing.split('\n',);
  /**
   Where the library of this ABI must be.
   */
  const library = `lib/${abi}/${NATIVE_LIBRARY}`;
  if (!names.includes(library,))
    return [`${library} is missing from ${asset}.`,];
  /**
   The library folders of the other ABIs.
   */
  const foreign = ABI_FOLDERS
    .filter(function isOther(folder: string,): boolean {
      return folder !== abi;
    },)
    .map(function folderOf(folder: string,): string {
      return `lib/${folder}/`;
    },);
  if (names.some(function isForeign(name: string,): boolean {
    return foreign.some(function startsName(folder: string,): boolean {
      return name.startsWith(folder,);
    },);
  },))
    return [`${asset} carries a native library for another ABI.`,];
  if (listing.includes(UNUSED_LIBRARY_NAME,))
    return [`${asset} packages a Turso shared object that nothing loads.`,];
  return [];
}

/**
 The signing certificate's SHA-256 digest, as the first `certificate SHA-256 digest` line of
 `apksigner verify --print-certs` prints it.

 @param certificates - What `apksigner` printed

 @returns The text after the line's last `: `, or nothing when no line names a digest

 @example
 ```ts
 const digest = certificateDigest('Signer #1 certificate SHA-256 digest: ab12',); // 'ab12'
 ```
 */
export function certificateDigest(certificates: string,): string {
  /**
   The first line that names the digest.
   */
  const line = certificates.split('\n',)
    .find(function namesDigest(candidate: string,): boolean {
      return candidate.includes(CERTIFICATE_LINE,);
    },);
  if (line === undefined)
    return '';
  return line.split(LABEL_SEPARATOR,)
    .at(-1,)
    ?? '';
}

/**
 What is wrong with an APK's signing certificate: a real release must carry the project certificate, and a throwaway build
 must not.

 @param digest - Digest of the APK's certificate

 @param asset - APK file name the complaint names

 @param useReleaseKey - Whether the run signs with the project release key

 @param projectDigest - Digest of the project release certificate

 @returns The complaints, none for the certificate the run must sign with

 @example
 ```ts
 const problems = certificateProblems({ digest: 'ab', asset: 'a.apk', useReleaseKey: true, projectDigest: 'ab', },);
 ```
 */
export function certificateProblems(
  {
    digest,
    asset,
    useReleaseKey,
    projectDigest,
  }: {
    readonly digest: string;
    readonly asset: string;
    readonly useReleaseKey: boolean;
    readonly projectDigest: string;
  },
): readonly string[] {
  if (useReleaseKey) {
    return digest === projectDigest
      ? []
      : [`${asset} certificate ${digest} is not the project release certificate.`,];
  }
  return digest === projectDigest ? ['A throwaway build carries the release certificate.',] : [];
}

//endregion What the APK must say and hold
