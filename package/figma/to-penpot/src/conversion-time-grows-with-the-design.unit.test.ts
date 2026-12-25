/**
 Time to turn a design export into a Penpot file grows with the design, not
 with its square.

 A large design is tens of thousands of layers, and a slide deck has a page for
 each slide, so each timing runs one shape at two sizes in turns on this
 thread's processor time and checks the ratio of the two, never an absolute
 time. Work in proportion to the design measures near 2 and work in proportion
 to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';
import type { FigmaFile, } from '@monochromatic-dev/figma-kiwi/ts';

import {
  convertFigmaToPenpot,
  type PenpotDocument,
  serializePenpotZip,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 82 to 101, measured
 1.84 to 2.47. The same shapes measured 3.96 and more when their code took the
 square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 The export as the conversion takes it.
 */
type ExportToConvert = Parameters<typeof convertFigmaToPenpot>[0]['figmaFile'];

/**
 A decoded export with the given layers.

 @param fileType - Kind of export, which decides what a page is

 @param nodeChanges - Every node of the document

 @returns Decoded export
 */
function exportOf({
  fileType,
  nodeChanges,
}: {
  readonly fileType: FigmaFile['fileType'];
  readonly nodeChanges: readonly Record<string, unknown>[];
},): ExportToConvert {
  return {
    fileType,
    document: { nodeChanges, },
    images: new Map(),
    meta: {
      backgroundColor: {
        a: 1,
        b: 1,
        g: 1,
        r: 1,
      },
      developerRelatedLinks: [],
      exportedAt: '2026-01-01T00:00:00.000Z',
      fileName: 'large design',
      renderCoordinates: {
        height: 1,
        width: 1,
        x: 0,
        y: 0,
      },
    },
    schema: {
      definitions: [],
      enumByName: new Map(),
      structByName: new Map(),
    },
    thumbnail: new Uint8Array(),
  } as unknown as ExportToConvert;
}

/**
 One node of the document.

 @param node - Its identifier, kind and the identifier of what holds it

 @returns Node change as the decoder answers it
 */
function nodeChange({
  localID,
  type,
  parent,
}: {
  readonly localID: number;
  readonly type: string;
  readonly parent: number;
},): Record<string, unknown> {
  return {
    guid: {
      sessionID: 1,
      localID,
    },
    parentIndex: {
      guid: {
        sessionID: 1,
        localID: parent,
      },
      position: String(localID,),
    },
    type,
    name: `node ${String(localID,)}`,
    size: {
      x: 10,
      y: 10,
    },
  };
}

/**
 One page holding very many rectangles.

 @param layers - Rectangles on the page

 @returns Decoded export
 */
function onePage(layers: number,): ExportToConvert {
  return exportOf({
    fileType: 'fig',
    nodeChanges: [
      nodeChange({
        localID: 1,
        type: 'NodeType.CANVAS',
        parent: 0,
      },),
      ...Array.from(
        { length: layers, },
        function layerAt(_unused, index,) {
          return nodeChange({
            localID: index + 2,
            type: 'NodeType.RECTANGLE',
            parent: 1,
          },);
        },
      ),
    ],
  },);
}

/**
 A converted deck with as many slides as shapes, one on each, every entry as
 small as the writer takes, so what grows is the looking for each page's shapes
 rather than the writing of them.

 @param slides - Slides of the deck

 @returns Penpot document
 */
function convertedDeck(slides: number,): PenpotDocument {
  /**
   One page for each slide.
   */
  const pages = new Map<string, unknown>();
  /**
   One shape on each page.
   */
  const shapes = new Map<string, unknown>();
  for (let index = 0; index < slides; index += 1) {
    pages.set(
      `page-${String(index,)}`,
      { id: `page-${String(index,)}`, },
    );
    shapes.set(
      `shape-${String(index,)}`,
      { pageId: `page-${String(index,)}`, },
    );
  }
  return {
    manifest: {},
    file: { id: 'file', },
    pages,
    rootFrames: new Map(),
    shapes,
    media: new Map(),
    storageObjects: new Map(),
    components: new Map(),
    colors: new Map(),
    typographies: new Map(),
    thumbnails: [],
  } as unknown as PenpotDocument;
}

//endregion Fixtures

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Work under test

 @param size - Size of the smaller input
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call.
   */
  const made = new Map<number, Input>();
  /**
   Timings of the two sizes.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow: (wanted,) => {
      /**
       Input of this size, made on the first round that asks.
       */
      const input = made.get(wanted,) ?? grow(wanted,);
      made.set(
        wanted,
        input,
      );
      return input;
    },
    run,
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'converts a page of very many layers in time that grows with them',
      fn: async () => {
        // Every node is indexed by its identifier and its holder, then walked
        // from the page: searching the nodes for each child would take their
        // square.
        expectGrowsWithInput({
          shape: 'convert',
          grow: onePage,
          run: (figmaFile,) => convertFigmaToPenpot({ figmaFile, },),
          size: 5_000,
        },);
      },
    },),

    it({
      name: 'writes a deck of very many slides in time that grows with them',
      fn: async () => {
        // As many pages as shapes: looking through every shape for those of
        // each page takes pages times shapes.
        expectGrowsWithInput({
          shape: 'write deck',
          grow: convertedDeck,
          run: serializePenpotZip,
          size: 5_000,
        },);
      },
    },),
  ],
},);
