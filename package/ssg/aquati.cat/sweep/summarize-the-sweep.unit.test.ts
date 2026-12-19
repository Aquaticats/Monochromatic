/**
 Tests the commands the sweep report names for running the sweep and its control.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  renderReport,
  type SweepSummary,
} from '../dist/final/node/index.mjs';

await describe({
  name: renderReport.name,
  children: [
    it({
      name: 'names the Pants commands that run the sweep and the control',
      fn: async () => {
        /**
         Minimal summary whose report still carries the run instructions.
         */
        const summary: SweepSummary = {
          schemaVersion: 1,
          distDir: '/made-up/dist',
          outDir: '/made-up/sweep-report',
          baseUrl: 'http://127.0.0.1:4173',
          pageCount: 1,
          loads: 0,
          arms: [],
          findings: [],
          fatalFindingCount: 0,
          reportedOnlyFindingCount: 0,
        };
        /**
         Rendered report text.
         */
        const report = renderReport({ summary, },);
        expect(report,).toContain('pants --no-pantsd run //:node -- package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts --dist <dir>',);
        expect(report,).toContain('pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.sweep.control',);
        expect(report,).not.toContain('mise run',);
      },
    },),
  ],
});
