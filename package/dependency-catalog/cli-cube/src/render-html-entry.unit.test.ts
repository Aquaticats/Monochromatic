/**
 Regression coverage for the report's real controller entry point.
 
 `renderHtml` accepts a bundler seam so its structure tests stay fast, but the
 default bundler must still resolve the browser controller from the source tree
 shipped beside this package. With the entry path naming a directory that does
 not exist, rolldown rejects with `UNRESOLVED_ENTRY` before any HTML exists.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { PackageProbe, } from './probe.ts';
import { renderHtml, } from '../dist/final/node/index.mjs';

/**
 One complete probe so the page has valid embedded data while the real
 browser controller bundle is built.
 */
const PROBE: PackageProbe = {
  catalogKey: 'preact',
  npmName: 'preact',
  resolvedVersion: '10.26.0',
  isLeaf: true,
  weeklyDownloads: 5_000_000,
  installSizeBytes: 250_000,
  packageAgeDays: 1_500,
  licenseClass: 'permissive',
  runtimeDepCount: 0,
  transitiveDepCount: 0,
  tsRatioOrNull: 0.99,
  sourceBytesOrNull: 200_000,
  daysSinceLastCommitOrNull: 14,
  repositoryUrlOrNull: 'https://github.com/preactjs/preact',
  isMonorepoHoused: false,
};

await describe({
  name: 'render-html entry',
  children: [
    it({
      name: 'default bundler resolves the real controller entry and inlines its bundle',
      timeout: 60_000,
      fn: async () => {
        const html = await renderHtml({
          probes: [
            PROBE,
          ],
        },);
        expect(html.startsWith('<!doctype html>',),).toBe(true,);
        expect(html,).toContain('globalThis.__PROBES__ =',);
        expect(html,).toContain('id="deck-canvas"',);
        expect(html,).toContain('scatter-leaf-',);
      },
    },),
  ],
},);
