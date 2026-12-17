/**
 Package tasks for `@monochromatic-dev/ssg-aquati.cat`, the tasks a CI workflow
 calls, in the form `@monochromatic-dev/monorepo-task-cli` executes.

 `.github/workflows/site-publish.yml` publishes the site through `task-run`, and
 `task-run` loads a package's tasks from a `task.ts` beside its `mise.toml`
 (`package/monorepo-task/cli/src/load.ts`, `loadPackageTasks`); a package that
 has only a `mise.toml` cannot be called from a workflow at all
 (`doc/decision/mise-free-ci.md`, "Replacement"). So this file mirrors the
 `mise.toml` tasks CI reaches: the build chain, the lint and unit-test fanout,
 and every publish, sweep and Caddy-block task.

 The tasks it does not mirror stay in `mise.toml`, which the decision keeps as
 the local task system: `dev`, `dev:watch` and `dev:serve` (a file watcher and a
 server, which `task-run` has no equivalent for), `format`, `format:fonts` and
 `format:images` (source regeneration run by hand), `generate:favicons`,
 `build:site:clean`, `build:search` and `audit:weight` (the last reads a root
 task `task-run` does not carry). No workflow calls any of them.
 */

import type {
  PackageTaskFile,
} from '../../monorepo-task/cli/src/types.ts';

export default {
  //region The site build, in the order mise ran it

  'build': {
    description: 'Build SSG pipeline: clean, i18n + client JS, then site, then postprocess (pagefind + fingerprint), compress',
    // The order is load bearing and mise's `run` array held it: a clean after the JS build, or a compress before the
    // site, leaves a tree no publish can use. `depends` is the ordered sequence `task-run` runs before a body.
    depends: [
      'build:clean',
      'build:js:client',
      'build:js:node',
      'build:site',
      'build:postprocess',
      'build:compress',
    ],
  },
  'build:clean': {
    description: 'Remove dist/ before rebuild so stale artifacts (e.g. logs or editor state accidentally written with cwd=dist) never get packaged by build:compress',
    run: 'rm -rf dist',
  },
  'build:js': { extends: 'build:js', },
  'build:js:client': { extends: 'build:js:client', },
  'build:js:node': { extends: 'build:js:node', },
  'build:site': {
    description: 'Build static site from MDX content',
    run: 'node src/build.ts',
  },
  'build:postprocess': {
    description: 'Run pagefind and content-hash assets (pagefind runs in parallel with phases 1+2 of fingerprinting)',
    run: 'node src/build/postprocess.ts',
  },
  'build:compress': {
    description: 'Compress dist/ with zstd via node:zlib (worker_threads)',
    run: 'node src/build/compress.ts',
  },

  //endregion The site build, in the order mise ran it

  //region Lint and unit tests, which the repository's fanout tasks reach

  'lint': { extends: 'lint', },
  'lint:types': { extends: 'lint:types', },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['build:js:node'],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['build:js:node'],
  },
  'test:unit': {
    extends: 'test:unit',
    depends: [
      'build',
      'build:js:node',
      'build:js:client',
    ],
  },

  //endregion Lint and unit tests, which the repository's fanout tasks reach

  //region The publish tasks and the checks beside them

  'publish:manifest': {
    description: 'Write dist/site-build.json for the build id the workflow stamped, listing every file a visitor is served',
    run: 'node publish/manifest-task.ts',
  },
  'publish:verify': {
    description: 'Ask every named base which build it serves and print one line per assertion; --only-content asserts the content tree alone and makes no request',
    run: 'node publish/verify-task.ts',
  },
  'publish:aws': {
    description: 'Write one build to the S3 bucket CloudFront reads: uploads from the manifest, the rollback copy, the prune, then site-build.json last',
    run: 'node publish/aws-task.ts',
  },
  'publish:fastly': {
    description: "Publish dist/ to the Fastly KV Store as the build's own collection, promote it to live, then delete the collections that expired",
    run: 'node publish/fastly-task.ts',
  },
  'publish:cloudfront-function': {
    description: "Render the distribution's viewer-request function from its template and the languages the content holds",
    run: 'node publish/cloudfront-function-task.ts',
  },
  'test:cloudfront-function': {
    description: "Assert the checked-in CloudFront rewrite function is the render of its template and the content's languages",
    depends: ['build:js:node',],
    run: 'node publish/cloudfront-function.unit.test.ts',
  },
  'test:caddy-block': {
    description: 'Serve the checked-in Caddy site block over a throwaway dist/ and assert every cache class and the not-found page as a response; pass another Caddyfile path to read that one by the same assertions',
    run: 'node src/build/caddy-block.integration.test.ts',
  },
  'test:sweep': {
    description: 'Serve a built tree on loopback and sweep every page at 320px and 1280px in both colour schemes, writing a report; fails on any finding the publish blocks on',
    run: 'node sweep/run-the-sweep-over-a-build.ts',
  },
  'test:sweep:control': {
    description: 'Prove the sweep can fail and pass: red on a tree with planted defects (a 900px box, a 2.85:1 date and an image that does not decode), green on a clean one',
    run: 'node sweep/run-the-control-of-the-sweep.ts',
  },

  //endregion The publish tasks and the checks beside them
} satisfies PackageTaskFile;
