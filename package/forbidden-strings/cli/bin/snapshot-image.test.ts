// Checks the base image guard of the snapshot image builder against pinned references.
// What: CachyOS latest references pass; a bare image ID, a version tag and a digest are refused.
// Why: a pinned base builds only on a host that still holds that image, and the container base record forbids it.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ScannerVerificationError } from './scanner-run.ts';
import { assertCachyosLatestBaseImage } from './snapshot-image.ts';

/**
 Digits of a bare Podman image ID, which the guard refuses.
 */
const BARE_IMAGE_ID_DIGITS = 64;

/**
 A made-up bare image ID of the length Podman reads as one.
 */
const BARE_IMAGE_ID = 'a'.repeat(BARE_IMAGE_ID_DIGITS,);

void test('allows every CachyOS image on its latest tag', () => {
  for (const base of [
    'docker.io/cachyos/cachyos-v4:latest',
    'docker.io/cachyos/cachyos-v3:latest',
    'docker.io/cachyos/cachyos:latest',
  ])
    assert.doesNotThrow(() => assertCachyosLatestBaseImage(base), base,);
});

void test('refuses a bare image ID, a version tag, a digest and another image', () => {
  for (const base of [
    BARE_IMAGE_ID,
    'docker.io/cachyos/cachyos-v4:2026.01',
    'docker.io/cachyos/cachyos-v4:latest@sha256:abcdef',
    'docker.io/library/ubuntu:24.04',
  ]) {
    assert.throws(
      () => assertCachyosLatestBaseImage(base),
      function isBaseRefusal(error: unknown,): boolean {
        return (error instanceof ScannerVerificationError) && error.message.includes('doc/decision/container-base-distro.md');
      },
      base,
    );
  }
});
