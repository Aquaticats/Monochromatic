/**
 Comparing the public halves of the private signing keys in the release secret with the committed public key file
 that the single Flatpak file embeds.

 @module
 */

/**
 Path of the committed armored public key file, relative to the repository root.
 */
export const RELEASE_SIGNING_PUBLIC_KEY_PATH = 'package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc';

/**
 Fingerprints normalized to uppercase, without duplicates, in sorted order.

 @param fingerprints - Fingerprints as GnuPG lists them

 @returns the same fingerprints in one comparable order

 @example
 ```ts
 normalizedFingerprints(['ABCD', 'abcd']);
 // ['ABCD']
 ```
 */
function normalizedFingerprints(fingerprints: readonly string[],): readonly string[] {
  return [...new Set(fingerprints.map(function normalize(fingerprint: string,): string {
    return fingerprint.trim()
      .toUpperCase();
  },),)].toSorted();
}

/**
 Refuse a release whose private signing keys do not have exactly the public halves in the committed public key file.

 A single Flatpak file embeds that committed file as the key a future update may trust. When the secret signs the
 repository with another key, a new single file would trust the wrong key and could not update from the repository.

 @param releaseKeyFingerprints - Fingerprints of the private keys in `FLATPAK_GPG_PRIVATE_KEY`

 @param repositoryKeyFingerprints - Fingerprints of the public keys in the committed key file

 @param publicKeyPath - Path of the committed public key file, relative to the repository root

 @throws {@link Error} When the two lists differ, naming the file to renew

 @example
 ```ts
 assertReleaseKeysMatchRepositoryPublicKey({
   releaseKeyFingerprints: ['ABCD'],
   repositoryKeyFingerprints: ['ABCD'],
 });
 ```
 */
export function assertReleaseKeysMatchRepositoryPublicKey({
  releaseKeyFingerprints,
  repositoryKeyFingerprints,
  publicKeyPath = RELEASE_SIGNING_PUBLIC_KEY_PATH,
}: {
  readonly releaseKeyFingerprints: readonly string[];
  readonly repositoryKeyFingerprints: readonly string[];
  readonly publicKeyPath?: string;
}): void {
  /**
   Fingerprints of the keys the release secret holds.
   */
  const release = normalizedFingerprints(releaseKeyFingerprints,);
  /**
   Fingerprints of the keys the committed public key file holds.
   */
  const repository = normalizedFingerprints(repositoryKeyFingerprints,);
  /**
   Whether both lists hold the same fingerprints in the same order.
   */
  const matches = (release.length === repository.length)
    && release.every(function sameAt(
      fingerprint: string,
      index: number,
    ): boolean {
      return fingerprint === repository[index];
    },);
  if (matches) return;
  /**
   The refusal text, naming the file to renew last.
   */
  const message = [
    `The Flatpak repository public key file ${publicKeyPath} does not match the signing keys in the`,
    `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY secret (secret keys: ${release.join(', ',) || 'none'};`,
    `file keys: ${repository.join(', ',) || 'none'}). Nothing was uploaded.`,
    `Renew ${publicKeyPath} so it holds the public halves of the keys in that secret, then rebuild the single file.`,
  ].join(' ',);
  throw new Error(message,);
}
