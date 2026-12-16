/**
 Controls for the shared export download trigger.

 Firefox resolves a blob download asynchronously and ignores clicks on anchors
 outside the document, so the anchor must be attached while clicked and the
 object URL must stay alive until a later task before it is revoked and the
 anchor is removed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { triggerDownload, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Object URL returned by the fake URL implementation.
 */
const OBJECT_URL = 'blob:fixture-download-url';

/**
 Filename passed to the download trigger.
 */
const DOWNLOAD_FILENAME = 'doodle.svg';

/**
 Blob content passed to the download trigger.
 */
const BLOB_CONTENT = 'fixture export content';

//endregion Fixtures

//region Stand-ins

/**
 Anchor stand-in recording connection state, click timing and removal.
 */
type FakeAnchor = {
  href: string;
  download: string;
  rel: string;
  readonly style: { display: string; };
  isConnected: boolean;
  removed: boolean;
  click: () => void;
  remove: () => void;
};

/**
 Body stand-in that marks an appended anchor as connected.
 */
type FakeBody = {
  appendChild: (node: FakeAnchor,) => void;
};

//endregion Stand-ins

//region Helpers

/**
 Installs one global value, returning a disposable that restores or removes it.

 @param options - global name and stand-in value to install

 @returns disposable restoring the previous property state
 */
function installGlobal({
  name,
  value,
}: {
  readonly name: string;
  readonly value: unknown;
},): Disposable {
  const original = Object.getOwnPropertyDescriptor(
    globalThis,
    name,
  );
  Object.defineProperty(
    globalThis,
    name,
    {
      configurable: true,
      writable: true,
      value,
    },
  );
  return {
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(
          globalThis,
          name,
        );
      else
        Object.defineProperty(
          globalThis,
          name,
          original,
        );
    },
  };
}

/**
 Records what the fake anchor observed at its click call.

 @returns mutable record the anchor click updates
 */
function createClickObservation(): {
  count: number;
  attached: boolean;
  href: string;
  filename: string;
} {
  return {
    count: 0,
    attached: false,
    href: '',
    filename: '',
  };
}

//endregion Helpers

await describe({
  name: triggerDownload.name,
  // Browser globals and the fake timer clock are process-wide.
  concurrency: 1,
  children: [
    it({
      name: 'attaches the anchor before clicking and defers removal and URL revocation',
      fn: async function attachAndDeferRevoke(ctx,) {
        const clock = ctx.sinon.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout',], },);
        const revokedUrls: string[] = [];
        using _url = installGlobal({
          name: 'URL',
          value: {
            createObjectURL: function createObjectURL(_blob: Blob,): string {
              return OBJECT_URL;
            },
            revokeObjectURL: function revokeObjectURL(url: string,): void {
              revokedUrls.push(url,);
            },
          },
        },);
        const observation = createClickObservation();
        const anchors: FakeAnchor[] = [];
        const body: FakeBody = {
          appendChild: function appendChild(node: FakeAnchor,): void {
            node.isConnected = true;
          },
        };
        const documentStub = {
          body,
          createElement: function createElement(tagName: string,): FakeAnchor {
            if (tagName !== 'a')
              throw new Error(`unexpected element ${tagName}`,);
            const anchor: FakeAnchor = {
              href: '',
              download: '',
              rel: '',
              style: { display: '', },
              isConnected: false,
              removed: false,
              click: function click(): void {
                observation.count += 1;
                observation.attached = anchor.isConnected;
                observation.href = anchor.href;
                observation.filename = anchor.download;
              },
              remove: function remove(): void {
                anchor.isConnected = false;
                anchor.removed = true;
              },
            };
            anchors.push(anchor,);
            return anchor;
          },
        };
        using _document = installGlobal({
          name: 'document',
          value: documentStub,
        },);

        triggerDownload({
          blob: new Blob([BLOB_CONTENT,],),
          filename: DOWNLOAD_FILENAME,
        },);

        expect(anchors,).toHaveLength(1,);
        const [anchor,] = anchors;
        expect(observation.count,).toBe(1,);
        expect(observation.attached,).toBe(true,);
        expect(observation.href,).toBe(OBJECT_URL,);
        expect(observation.filename,).toBe(DOWNLOAD_FILENAME,);
        expect(revokedUrls,).toHaveLength(0,);
        expect(anchor?.isConnected,).toBe(true,);
        expect(anchor?.removed,).toBe(false,);

        clock.runAll();

        expect(revokedUrls,).toEqual([OBJECT_URL,],);
        expect(anchor?.removed,).toBe(true,);
      },
    },),
  ],
},);
