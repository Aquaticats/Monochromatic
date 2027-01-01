/**
 Unit coverage for the pinned asciinema-player asset checksums and notices.
 */

import {
  createHash,
} from 'node:crypto';
import {
  readFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ASCIINEMA_PLAYER_CSS_SHA256,
  ASCIINEMA_PLAYER_MIN_JS_SHA256,
  ASCIINEMA_PLAYER_VERSION,
  THIRD_PARTY_NOTICES_FILE,
} from '../dist/final/node/index.mjs';

/**
 SHA-256 hex digest of one vendor file.
 */
async function sha256Of(fileName: string,): Promise<string> {
  const bytes = await readFile(new URL(`vendor/${fileName}`, import.meta.url),);
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

await describe({
  name: 'pinned asciinema-player vendor assets',
  children: [
    it({
      name: 'pins version 3.19.0',
      fn: async () => {
        expect(ASCIINEMA_PLAYER_VERSION,).toBe('3.19.0',);
      },
    },),
    it({
      name: 'matches the pinned SHA-256 of the player script',
      fn: async () => {
        expect(await sha256Of('asciinema-player.min.js',),).toBe(
          ASCIINEMA_PLAYER_MIN_JS_SHA256,
        );
      },
    },),
    it({
      name: 'matches the pinned SHA-256 of the player stylesheet',
      fn: async () => {
        expect(await sha256Of('asciinema-player.css',),).toBe(
          ASCIINEMA_PLAYER_CSS_SHA256,
        );
      },
    },),
    it({
      name: 'carries the Apache and solid-js MIT notices beside the assets',
      fn: async () => {
        const notices = await readFile(
          new URL(`vendor/${THIRD_PARTY_NOTICES_FILE}`, import.meta.url),
          'utf8',
        );
        expect(notices,).toContain('asciinema-player 3.19.0',);
        expect(notices,).toContain('avt 0.21.0',);
        expect(notices,).toContain('Apache License',);
        expect(notices,).toContain('Version 2.0',);
        expect(notices,).toContain('solid-js 1.9.18',);
        expect(notices,).toContain('Copyright (c) 2016-2025 Ryan Carniato',);
        expect(notices,).toContain('Permission is hereby granted',);
      },
    },),
  ],
},);
