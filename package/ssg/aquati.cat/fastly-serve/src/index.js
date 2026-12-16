/// <reference types="@fastly/js-compute" />
/*
 * The Compute app behind fastly.aquati.cat: Fastly's static publisher over a KV Store, with the cache classes the
 * publisher cannot send added here.
 *
 * One publish writes a new named collection and promotes it to `live`, so `live` is what visitors get and the previous
 * collection is the rollback. Nothing is rebuilt or redeployed to publish content: the Wasm module below serves whatever
 * the store holds (package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md, "The Fastly side").
 */
import { PublisherServer } from '@fastly/compute-js-static-publish';

import rc from '../static-publish.rc.js';
import { cacheControlForPath, withCacheControl } from './cache-header-class.js';

/** The publisher, reading this app's own settings and the KV Store they name. */
const publisherServer = PublisherServer.fromStaticPublishRc(rc);

// eslint-disable-next-line no-restricted-globals
addEventListener('fetch', (event) => event.respondWith(handleRequest(event)));

/**
 * Serves one request from the published files, then the not-found page, each wearing its cache class.
 *
 * @param {FetchEvent} event - The request to answer.
 * @returns {Promise<Response>} The response.
 */
async function handleRequest(event) {
  const request = event.request;

  // This app configures no collection selection, so this names the default collection and no pathname; a selection
  // source added later would supply the path it looked up.
  const selection = publisherServer.resolveCollection(request);
  if (selection.response != null) {
    return selection.response;
  }

  // The class comes from the request path, which names the file the publisher serves: `autoExt` appends `.html` only
  // where the last segment has no extension, and a fingerprinted name always has one.
  const pathname = selection.pathname ?? new URL(request.url).pathname;
  const cacheControl = cacheControlForPath(pathname);

  const { response, fillPromise } = await publisherServer.serveRequestStreaming(request, {
    collectionName: selection.collectionName,
    pathname: selection.pathname,
    fallback: false,
  });
  event.waitUntil(fillPromise);
  if (response != null) {
    return withCacheControl(response, cacheControl);
  }

  // No file matched: the not-found page, which is an error and keeps the publisher's own `no-store`.
  const fallback = await publisherServer.serveFallbackStreaming(request, {
    collectionName: selection.collectionName,
  });
  event.waitUntil(fallback.fillPromise);
  return withCacheControl(fallback.response, cacheControl) ?? new Response('Not found', { status: 404 });
}
