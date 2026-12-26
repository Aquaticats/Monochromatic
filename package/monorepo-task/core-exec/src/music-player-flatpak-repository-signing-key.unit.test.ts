/**
 Exercises the refusal that keeps the single Flatpak file from trusting a key other than the one the release secret
 signs the repository with.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assertReleaseKeysMatchRepositoryPublicKey,
  RELEASE_SIGNING_PUBLIC_KEY_PATH,
} from '../dist/final/node/testing-release-step-programs.mjs';

//region Fixtures

const SECRET_KEY = '1111111111111111111111111111111111111111';
const OTHER_KEY = '2222222222222222222222222222222222222222';
const THIRD_KEY = '3333333333333333333333333333333333333333';

//endregion Fixtures

await describe({
  name: assertReleaseKeysMatchRepositoryPublicKey.name,
  children: [
    it({
      name: 'accepts the same fingerprints regardless of order, case or duplicates',
      fn: async () => {
        let error: unknown;
        try {
          assertReleaseKeysMatchRepositoryPublicKey({
            releaseKeyFingerprints: [SECRET_KEY, OTHER_KEY,],
            repositoryKeyFingerprints: [
              OTHER_KEY.toLowerCase(),
              SECRET_KEY,
              SECRET_KEY,
            ],
          },);
        }
        catch (caught) {
          error = caught;
        }
        expect(error,).toBeUndefined();
      },
    },),
    it({
      name: 'refuses a single file whose key file differs from the secret key, naming the file to renew',
      fn: async () => {
        let error: unknown;
        try {
          assertReleaseKeysMatchRepositoryPublicKey({
            releaseKeyFingerprints: [SECRET_KEY,],
            repositoryKeyFingerprints: [OTHER_KEY,],
          },);
        }
        catch (caught) {
          error = caught;
        }
        expect(error,).toBeInstanceOf(Error,);
        const { message, } = error as Error;
        expect(message,).toContain(SECRET_KEY,);
        expect(message,).toContain(OTHER_KEY,);
        expect(message,).toContain(`Renew ${RELEASE_SIGNING_PUBLIC_KEY_PATH}`,);
        expect(message,).toContain('Nothing was uploaded.',);
      },
    },),
    it({
      name: 'refuses a key file missing one of two keys and one holding an extra key',
      fn: async () => {
        for (const repositoryKeyFingerprints of [
          [SECRET_KEY,],
          [SECRET_KEY, OTHER_KEY, THIRD_KEY,],
        ]) {
          let error: unknown;
          try {
            assertReleaseKeysMatchRepositoryPublicKey({
              releaseKeyFingerprints: [SECRET_KEY, OTHER_KEY,],
              repositoryKeyFingerprints,
            },);
          }
          catch (caught) {
            error = caught;
          }
          expect(error,).toBeInstanceOf(Error,);
          const { message, } = error as Error;
          expect(message,).toContain(`Renew ${RELEASE_SIGNING_PUBLIC_KEY_PATH}`,);
        }
      },
    },),
    it({
      name: 'names the given public key path in the refusal',
      fn: async () => {
        const publicKeyPath = 'a/different/key.pub.asc';
        let error: unknown;
        try {
          assertReleaseKeysMatchRepositoryPublicKey({
            releaseKeyFingerprints: [],
            repositoryKeyFingerprints: [SECRET_KEY,],
            publicKeyPath,
          },);
        }
        catch (caught) {
          error = caught;
        }
        expect(error,).toBeInstanceOf(Error,);
        const { message, } = error as Error;
        expect(message,).toContain(`Renew ${publicKeyPath}`,);
      },
    },),
  ],
},);
