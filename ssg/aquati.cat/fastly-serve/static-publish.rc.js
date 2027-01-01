/*
 * The publisher's own settings for this app, in the shape @fastly/compute-js-static-publish's scaffold writes, edited by
 * hand so each value says what this site needs.
 *
 * The runtime reads this file: it names the KV Store the app reads per request.
 */

/** @type {import('@fastly/compute-js-static-publish').StaticPublishRc} */
const rc = {
  // The published files live in a Fastly KV Store, never in the Wasm module, so a publish redeploys nothing.
  storageMode: 'kv-store',
  kvStore: {
    // The store the service is bound to (design, runbook step 10). One store holds this site's collections.
    kvStoreName: 'site-content',
  },
  // The prefix of every key a publish writes, so one store could hold another project's keys beside these.
  publishId: 'aquaticat',
  // What visitors get. Each publish writes a collection named for its build and promotes it to this name, so the
  // previous collection stays as the rollback (design, Part 3, "Rollback, name by name").
  defaultCollectionName: 'live',
  // Where `publish-content --local` writes the simulated store, which is never committed. The design's own names.
  staticPublisherWorkingDir: './compute-js/static-publisher',
};

export default rc;
