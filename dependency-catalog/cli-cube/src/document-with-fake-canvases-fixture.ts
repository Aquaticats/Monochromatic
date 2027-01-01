/**
 A `document` for tests that build textured layers in Node, which has none: it hands out canvases whose drawing
 context accepts every call the texture painter makes and draws nothing.

 @module
 */

/**
 Stands in for every drawing call that returns nothing.
 */
function drawNothing(): void {
  // No test reads a pixel.
}

/**
 Answers a text measurement with one width for every text.

 @returns Text metrics holding the width alone, which is all the texture painter reads.
 */
function measureText(): { readonly width: number; } {
  return { width: 10, };
}

/**
 Minimal Canvas2D context covering every method the texture painter calls.
 */
const FAKE_CONTEXT = {
  fillStyle: '',
  font: '',
  textAlign: '',
  textBaseline: '',
  lineJoin: '',
  strokeStyle: '',
  lineWidth: 0,
  fillRect: drawNothing,
  strokeText: drawNothing,
  fillText: drawNothing,
  measureText,
  save: drawNothing,
  restore: drawNothing,
  translate: drawNothing,
  rotate: drawNothing,
};

/**
 Hands out the shared stand-in context.

 @returns The context every fake canvas draws on.
 */
function getContext(): typeof FAKE_CONTEXT {
  return FAKE_CONTEXT;
}

/**
 Puts the stand-in `document` in place until the returned value leaves its scope.

 @returns Count of the canvases handed out so far, and the disposal that puts the earlier `document` back.

 @example
 ```ts
 using fakeDocument = documentWithFakeCanvases();
 fakeDocument.createdCanvases(); // 0
 ```
 */
export function documentWithFakeCanvases(): Disposable & { readonly createdCanvases: () => number; } {
  /**
   Original document descriptor, restored on disposal.
   */
  const originalDocument = Object.getOwnPropertyDescriptor(
    globalThis,
    'document',
  );
  /**
   Every canvas the stand-in has handed out so far.
   */
  const canvases: object[] = [];
  Object.defineProperty(
    globalThis,
    'document',
    {
      configurable: true,
      value: {
        createElement: function createElement(): object {
          /**
           Canvas whose size the painter sets and whose context is shared.
           */
          const canvas = {
            width: 0,
            height: 0,
            getContext,
          };
          canvases.push(canvas,);
          return canvas;
        },
      },
    },
  );
  return {
    createdCanvases: function createdCanvases(): number {
      return canvases.length;
    },
    [Symbol.dispose](): void {
      if (originalDocument === undefined) {
        Reflect.deleteProperty(
          globalThis,
          'document',
        );
        return;
      }
      Object.defineProperty(
        globalThis,
        'document',
        originalDocument,
      );
    },
  };
}
