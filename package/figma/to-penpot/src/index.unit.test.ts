import { execFile, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';
import { deflateRawSync, } from 'node:zlib';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  extractZipEntries,
  parseFigmaFile,
} from '@monochromatic-dev/figma-kiwi/ts';
import {
  FIGMA_EXPORT_FIXTURES,
  figmaExportFixturePath,
} from '@monochromatic-dev/figma-kiwi/ts/fixture.figma-export.ts';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import { ZipWriter, } from '@monochromatic-dev/zip-writer-core/ts';
import {
  convertFigmaToPenpot,
  figmaColorToHex,
  figmaToPenpot,
  serializePenpotZip,
} from '../dist/final/node/index.mjs';

/**
 UUID Penpot reserves for each page's implicit root frame.
 */
const ZERO_UUID = '00000000-0000-0000-0000-000000000000';

/**
 Background colour Penpot uses for an empty `.fig` or `.jam` page.
 */
const EXPECTED_FIG_PAGE_BACKGROUND = '#F5F5F5';

/**
 Background colour Penpot uses for an empty `.deck` page.
 */
const EXPECTED_DECK_PAGE_BACKGROUND = '#FFFFFF';

/**
 Byte length of the 16-byte canvas.fig header.
 */
const CANVAS_HEADER_SIZE = 16;

/**
 Format version of the minimal canvas.fig fixture; any version is accepted.
 */
const CANVAS_FORMAT_VERSION = 101;

/**
 Minimal empty Kiwi schema bytes: a definition count of zero.
 */
const EMPTY_SCHEMA_BYTES = new Uint8Array([0,],);

/**
 Rotation of the rotated fixture frame, in degrees.
 */
const QUARTER_TURN_DEGREES = 90;

/**
 Rotation of the rotated fixture frame, in radians.
 */
const QUARTER_TURN_RADIANS = (QUARTER_TURN_DEGREES * Math.PI) / 180;

/**
 Cosine of the rotated fixture frame's quarter turn.
 */
const QUARTER_TURN_COS = Math.cos(QUARTER_TURN_RADIANS,);

/**
 Sine of the rotated fixture frame's quarter turn.
 */
const QUARTER_TURN_SIN = Math.sin(QUARTER_TURN_RADIANS,);

/**
 Size of the rotated fixture frame in its own axes.
 */
const ROTATED_FRAME_SIZE = { height: 50, width: 100, } as const;

/**
 Translation of the rotated fixture frame's local origin.
 */
const ROTATED_FRAME_ORIGIN = { x: 10, y: 20, } as const;

/**
 Size of the scaled fixture frame before its matrix scale.
 */
const SCALED_FRAME_SIZE = { height: 20, width: 10, } as const;

/**
 Uniform scale carried by the scaled fixture frame's matrix.
 */
const SCALED_FRAME_FACTOR = 2;

/**
 Translation of the scaled fixture frame's local origin.
 */
const SCALED_FRAME_ORIGIN = { x: 100, y: 200, } as const;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Path of the CLI script the convert tests spawn.
 */
const CONVERT_SCRIPT = fileURLToPath(new URL('convert.ts', import.meta.url,),);

/**
 Package folder used as the CLI working directory.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('..', import.meta.url,),);

/**
 Reads this package's declared version from its manifest.
 
 @returns version string the package manifest carries
 
 @throws Error when the manifest has no string version
 */
async function readDeclaredVersion(): Promise<string> {
  /**
   Raw package manifest text.
   */
  const manifestText = await readFile(join(PACKAGE_FOLDER, 'package.json',), 'utf8',);
  /**
   Parsed manifest value, narrowed before reading its version.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (((typeof manifest) !== 'object') || (manifest === null))
    throw new Error(`${join(PACKAGE_FOLDER, 'package.json',)} has no string version`,);
  if (!('version' in manifest))
    throw new Error(`${join(PACKAGE_FOLDER, 'package.json',)} has no string version`,);
  if ((typeof manifest.version) !== 'string')
    throw new Error(`${join(PACKAGE_FOLDER, 'package.json',)} has no string version`,);
  return manifest.version;
}

/**
 Figma file value the shipped converter accepts.
 
 Taken from the artifact's own signature rather than from the parser's source
 type: the bundle inlines its dependencies, so the converter's declaration names
 its own absent-document symbol, which differs nominally from the parser's.
 */
type FigmaFile = Parameters<typeof convertFigmaToPenpot>[0]['figmaFile'];

// region Test fixtures

/**
 Assemble a FigmaFile around a node list.
 
 `meta`, `thumbnail`, and `schema` hold values the conversion never reads, so
 they stay fixed here; each fixture supplies only what its own scenario
 exercises.
 
 @param nodeChanges - NodeChange records the fixture exposes
 
 @param fileName - file name the conversion copies into the Penpot file
 
 @param fileType - Figma export kind, which selects canvases or slides as pages
 
 @returns FigmaFile the converter accepts
 */
function makeFigmaFile(
  {
    nodeChanges,
    fileName,
    fileType = 'fig',
  }: Readonly<{
    nodeChanges: Record<string, unknown>[];
    fileName: string;
    fileType?: FigmaFile['fileType'];
  }>,
): FigmaFile {
  return {
    fileType,
    meta: {
      backgroundColor: { r: 1, g: 1, b: 1, a: 1, },
      thumbnailSize: { width: 800, height: 600, },
      renderCoordinates: { x: 0, y: 0, width: 800, height: 600, },
      fileName,
      exportedAt: '2025-01-01T00:00:00Z',
      developerRelatedLinks: [],
    },
    thumbnail: new Uint8Array(0,),
    schema: { definitions: [], enumByName: new Map(), structByName: new Map(), },
    document: { __type: 'Message', type: 'MessageType.NODE_CHANGES', nodeChanges, },
    images: new Map(),
  };
}

/**
 Build a minimal Figma export archive the convert CLI can parse.
 
 The archive carries an empty Kiwi schema, no document frame, and a file name,
 which is enough for the converter's fallback page and the CLI's write step.
 
 @returns complete `.fig` archive bytes
 */
function buildMinimalFigmaExport(): Uint8Array {
  /**
   Header naming the fig file type and version 101.
   */
  const header = new Uint8Array(CANVAS_HEADER_SIZE,);
  header.set(new TextEncoder().encode('fig-kiwi',), 0,);
  new DataView(header.buffer,).setUint32(8, CANVAS_FORMAT_VERSION, true,);
  const compressedSchema = new Uint8Array(deflateRawSync(EMPTY_SCHEMA_BYTES,),);
  new DataView(header.buffer,).setUint32(12, compressedSchema.length, true,);
  /**
   ZIP writer accumulating the two entries parseFigmaFile requires.
   */
  const zip = new ZipWriter({ modifiedAt: new Date(0,), },);
  zip.add(
    'canvas.fig',
    new Uint8Array([
      ...header,
      ...compressedSchema,
    ],),
  );
  zip.add(
    'meta.json',
    JSON.stringify({ file_name: 'Minimal Export', },),
  );
  return zip.build();
}

/**
 Input file name and the output name the convert CLI must derive from it.
 */
const CONVERT_DEFAULT_OUTPUT_CASES = [
  { inputFileName: 'design.fig', expectedOutputFileName: 'design.penpot', },
  { inputFileName: 'design.FIG', expectedOutputFileName: 'design.penpot', },
  { inputFileName: 'design.fig.bak', expectedOutputFileName: 'design.fig.bak.penpot', },
  { inputFileName: 'design', expectedOutputFileName: 'design.penpot', },
] as const;

/** Build a minimal FigmaFile for testing without real file I/O. */
function buildTestFigmaFile(fileType: FigmaFile['fileType'] = 'fig',): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    // Document root
    { __type: 'NodeChange', guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT', name: 'Document', phase: 'NodePhase.CREATED', },
    // Canvas (page)
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
      backgroundColor: { r: 1, g: 1, b: 1, a: 1, },
    },
    // Frame on the canvas
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'My Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 100, m10: 0, m11: 1, m12: 200, },
      size: { x: 300, y: 400, },
      opacity: 0.8,
      visible: true,
      fillPaints: [{ __type: 'Paint', type: 'PaintType.SOLID',
        color: { r: 1, g: 0, b: 0, a: 1, }, opacity: 1, },],
      strokePaints: [{ __type: 'Paint', type: 'PaintType.SOLID',
        color: { r: 0, g: 0, b: 0, a: 1, }, },],
      strokeWeight: 2,
      strokeAlign: 'CENTER',
      cornerRadius: 8,
    },
    // NONE node the converter has no Penpot equivalent for
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.NONE',
      name: 'No Penpot Shape',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 10, y: 10, },
    },
    // Text inside the frame
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.TEXT',
      name: 'Hello',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 2, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 110, m10: 0, m11: 1, m12: 210, },
      size: { x: 200, y: 30, },
      characters: 'Hello World',
      fontSize: 24,
      fontName: 'Inter',
      fontWeight: 400,
      fillPaints: [{ __type: 'Paint', type: 'PaintType.SOLID',
        color: { r: 0, g: 0, b: 0, a: 1, }, },],
    },
  ];

  return makeFigmaFile({
    nodeChanges,
    fileName: 'Test File',
    fileType,
  },);
}

/** Build a FigmaFile that simulates a deck with slides. */
function buildTestDeckFile(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    // Document root
    { __type: 'NodeChange', guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT', name: 'Document', phase: 'NodePhase.CREATED', },
    // Canvas container
    { __type: 'NodeChange', guid: { sessionID: 0, localID: 1, }, type: 'NodeType.CANVAS',
      name: 'Page 1', phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', }, },
    // Internal Only Canvas (should be skipped)
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.CANVAS',
      name: 'Internal Only Canvas',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '~', },
      internalOnly: true,
    },
    // Slide grid
    { __type: 'NodeChange', guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.SLIDE_GRID', name: 'Presentation', phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', }, },
    // Slide row
    { __type: 'NodeChange', guid: { sessionID: 1, localID: 29, },
      type: 'NodeType.SLIDE_ROW', name: 'Slide row', phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 3, }, position: '!', }, },
    // Slide
    { __type: 'NodeChange', guid: { sessionID: 1, localID: 85, }, type: 'NodeType.SLIDE',
      name: 'Slide 1', phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 29, }, position: '!', }, },
    // Text inside the slide
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 86, },
      type: 'NodeType.TEXT',
      name: 'Title',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 85, }, position: '!', },
      characters: 'My Title',
      fontSize: 48,
      fontName: 'Inter',
      fontWeight: 700,
      fillPaints: [{ __type: 'Paint', type: 'PaintType.SOLID',
        color: { r: 0, g: 0, b: 0, a: 1, }, },],
    },
  ];

  return makeFigmaFile({
    nodeChanges,
    fileName: 'Test Deck',
    fileType: 'deck',
  },);
}

/**
 Build a FigmaFile whose frame carries a gradient, an image, and a solid paint.
 
 Only the solid paint has a Penpot fill counterpart, so the converted frame
 exercises the paint-type match in both directions: `PaintType.SOLID` converts
 while `PaintType.GRADIENT_LINEAR` and `PaintType.IMAGE` are dropped.
 */
function buildPaintFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'Painted Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 10, y: 10, },
      fillPaints: [
        {
          __type: 'Paint',
          type: 'PaintType.GRADIENT_LINEAR',
          color: { r: 0, g: 0, b: 1, a: 1, },
        },
        {
          __type: 'Paint',
          type: 'PaintType.IMAGE',
          color: { r: 0, g: 0, b: 0, a: 1, },
        },
        {
          __type: 'Paint',
          type: 'PaintType.SOLID',
          color: { r: 0, g: 1, b: 0, a: 1, },
        },
      ],
      strokePaints: [{
        __type: 'Paint',
        type: 'PaintType.GRADIENT_LINEAR',
        color: { r: 1, g: 0, b: 0, a: 1, },
      },],
      strokeWeight: 1,
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Paint Fixture',
  },);
}

/**
 Build a FigmaFile whose two text nodes pin the text fill policy.
 
 `Unsupported Fill Text` carries only a gradient paint, which has no Penpot
 fill, so the converter must fall back to opaque black. `Solid Fill Text` carries
 a solid paint, so the same fallback must not apply.
 */
function buildTextFillFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.TEXT',
      name: 'Unsupported Fill Text',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      characters: 'Gradient',
      fillPaints: [{
        __type: 'Paint',
        type: 'PaintType.GRADIENT_LINEAR',
        color: { r: 0, g: 0, b: 0, a: 1, },
      },],
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.TEXT',
      name: 'Solid Fill Text',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      characters: 'Solid',
      fillPaints: [{
        __type: 'Paint',
        type: 'PaintType.SOLID',
        color: { r: 1, g: 0, b: 1, a: 1, },
      },],
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Text Fill Fixture',
  },);
}

/**
 First SVG path every geometry fixture carries.
 */
const FIRST_FILL_PATH = 'M0 0L10 0L10 10Z';

/**
 Second SVG path every multi-entry geometry fixture carries.
 */
const SECOND_FILL_PATH = 'M2 2L4 2L4 4Z';

/**
 First stroke SVG path the stroke-geometry fixture carries.
 */
const FIRST_STROKE_PATH = 'M0 0L5 5';

/**
 Second stroke SVG path the stroke-geometry fixture carries.
 */
const SECOND_STROKE_PATH = 'M5 5L10 0';

/**
 Build a FigmaFile whose vector, boolean and line shapes carry geometry entries.
 
 It covers multi-entry fill and stroke geometry, entries without usable path
 text between valid ones, and shapes with no geometry at all.
 */
function buildGeometryFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.VECTOR',
      name: 'Two Fill Paths',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      fillGeometry: [
        { path: FIRST_FILL_PATH, windingRule: 'NONZERO', },
        { path: SECOND_FILL_PATH, windingRule: 'EVENODD', },
      ],
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Boolean Paths',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      fillGeometry: [
        { path: FIRST_FILL_PATH, },
        { path: SECOND_FILL_PATH, },
      ],
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.LINE',
      name: 'Two Stroke Paths',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
      strokeGeometry: [
        { path: FIRST_STROKE_PATH, },
        { path: SECOND_STROKE_PATH, },
      ],
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 5, },
      type: 'NodeType.VECTOR',
      name: 'Mixed Geometry Entries',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      fillGeometry: [
        { path: FIRST_FILL_PATH, },
        { windingRule: 'NONZERO', },
        { path: '', },
        { path: SECOND_FILL_PATH, },
      ],
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 6, },
      type: 'NodeType.VECTOR',
      name: 'No Geometry Paths',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      fillGeometry: [],
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Geometry Fixture',
  },);
}

/**
 Build a FigmaFile whose two frames carry a rotation and a matrix scale.
 
 The rotated frame turns a quarter turn around its local origin; the scaled
 frame's matrix doubles both of its axes.
 */
function buildTransformFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'Rotated Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      transform: {
        m00: QUARTER_TURN_COS,
        m01: -QUARTER_TURN_SIN,
        m02: ROTATED_FRAME_ORIGIN.x,
        m10: QUARTER_TURN_SIN,
        m11: QUARTER_TURN_COS,
        m12: ROTATED_FRAME_ORIGIN.y,
      },
      size: { x: ROTATED_FRAME_SIZE.width, y: ROTATED_FRAME_SIZE.height, },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.FRAME',
      name: 'Scaled Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      transform: {
        m00: SCALED_FRAME_FACTOR,
        m01: 0,
        m02: SCALED_FRAME_ORIGIN.x,
        m10: 0,
        m11: SCALED_FRAME_FACTOR,
        m12: SCALED_FRAME_ORIGIN.y,
      },
      size: { x: SCALED_FRAME_SIZE.width, y: SCALED_FRAME_SIZE.height, },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.FRAME',
      name: 'Zero Matrix Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
      transform: { m00: 0, m01: 0, m02: 0, m10: 0, m11: 0, m12: 0, },
      size: { x: ROTATED_FRAME_SIZE.width, y: ROTATED_FRAME_SIZE.height, },
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Transform Fixture',
  },);
}

/**
 Build a two-canvas FigmaFile, one frame on each canvas.
 
 Each canvas becomes a Penpot page, so the fixture carries two pages whose only
 top-level shapes are `FrameA` and `FrameB`.
 */
function buildTwoCanvasFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'FrameA',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 100, y: 100, },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.CANVAS',
      name: 'Page 2',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '#', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.FRAME',
      name: 'FrameB',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 3, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 100, y: 100, },
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Two Canvas Fixture',
  },);
}

/**
 Build a two-slide deck with one text node on each slide.
 
 Slides become Penpot pages, so each text is a top-level shape of its own page.
 */
function buildTwoSlideDeck(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.SLIDE_GRID',
      name: 'Presentation',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 29, },
      type: 'NodeType.SLIDE_ROW',
      name: 'Slide row',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 2, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 85, },
      type: 'NodeType.SLIDE',
      name: 'Slide 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 29, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 86, },
      type: 'NodeType.TEXT',
      name: 'Title 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 85, }, position: '!', },
      characters: 'First',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 87, },
      type: 'NodeType.SLIDE',
      name: 'Slide 2',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 29, }, position: '#', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 1, localID: 88, },
      type: 'NodeType.TEXT',
      name: 'Title 2',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 1, localID: 87, }, position: '!', },
      characters: 'Second',
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Two Slide Deck Fixture',
    fileType: 'deck',
  },);
}

/**
 Build a FigmaFile with a frame nested in another frame, and a text in the inner frame.
 
 The outer frame hangs off the canvas, the inner frame hangs off the outer frame,
 and the text hangs off the inner frame, so each shape's enclosing frame differs
 from its own id.
 */
function buildNestedFrameFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'Outer Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.FRAME',
      name: 'Inner Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 2, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.TEXT',
      name: 'Nested Text',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 3, }, position: '!', },
      characters: 'Nested',
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Nested Frame Fixture',
  },);
}

/**
 Decode a real Figma export into the value the shipped converter accepts.
 
 The parser reports an absent document with a unique symbol, and the converter's
 bundle inlines its own copy of that symbol, so the value decoded from the
 parser's source type is nominally distinct from the declaration the artifact
 ships. Both name the same runtime value; the single cast converting between them
 lives here instead of at each call site.
 
 @param path - absolute path to a `.fig`, `.deck`, or `.jam` export
 
 @returns decoded file typed as the converter's parameter
 */
/**
 Build a FigmaFile whose text nodes pin font family, fontId and alignment.
 
 Each text names a real Figma `FontName` struct (`{ family, style }`) and a
 Kiwi enum spelling for `textAlignHorizontal`; the last text omits both so the
 defaults are pinned too.
 */
function buildTextTypographyFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.TEXT',
      name: 'Left Inter',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      characters: 'Left',
      fontName: { family: 'Inter', style: 'Regular', },
      fontWeight: 400,
      fontSize: 20,
      textAlignHorizontal: 'TextAlignHorizontal.LEFT',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.TEXT',
      name: 'Center Inter',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      characters: 'Center',
      fontName: { family: 'Inter', style: 'Regular', },
      fontWeight: 400,
      fontSize: 20,
      textAlignHorizontal: 'TextAlignHorizontal.CENTER',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.TEXT',
      name: 'Right Work Sans',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
      characters: 'Right',
      fontName: { family: 'Work Sans', style: 'Regular', },
      fontWeight: 400,
      fontSize: 20,
      textAlignHorizontal: 'TextAlignHorizontal.RIGHT',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 5, },
      type: 'NodeType.TEXT',
      name: 'Justified Inter',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      characters: 'Justified',
      fontName: { family: 'Inter', style: 'Regular', },
      fontWeight: 400,
      fontSize: 20,
      textAlignHorizontal: 'TextAlignHorizontal.JUSTIFIED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 6, },
      type: 'NodeType.TEXT',
      name: 'Default Font',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      characters: 'Default',
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Text Typography Fixture',
  },);
}

/**
 Build a FigmaFile with one boolean operation per Figma mode plus a default.
 */
function buildBooleanOperationsFixture(): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Union Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      booleanOperation: 'BooleanOperation.UNION',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 3, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Subtract Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      booleanOperation: 'BooleanOperation.SUBTRACT',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 4, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Intersect Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
      booleanOperation: 'BooleanOperation.INTERSECT',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 5, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Exclude Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      booleanOperation: 'BooleanOperation.EXCLUDE',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 6, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Xor Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      booleanOperation: 'BooleanOperation.XOR',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 7, },
      type: 'NodeType.BOOLEAN_OPERATION',
      name: 'Default Bool',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '~', },
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Boolean Operations Fixture',
  },);
}

/**
 Build a FigmaFile whose one bad-guid frame carries a non-record guid value.
 
 @param guid - array or class instance standing where a GUID record belongs
 @param shapeName - name of the bad-guid frame the test looks for
 */
function buildBadGuidFixture(
  {
    guid,
    shapeName,
  }: Readonly<{
    guid: unknown;
    shapeName: string;
  }>,
): FigmaFile {
  const nodeChanges: Record<string, unknown>[] = [
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 0, },
      type: 'NodeType.DOCUMENT',
      name: 'Document',
      phase: 'NodePhase.CREATED',
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 1, },
      type: 'NodeType.CANVAS',
      name: 'Page 1',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 0, }, position: '!', },
    },
    {
      __type: 'NodeChange',
      guid: { sessionID: 0, localID: 2, },
      type: 'NodeType.FRAME',
      name: 'Valid Frame',
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '!', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 10, y: 10, },
    },
    {
      __type: 'NodeChange',
      guid,
      type: 'NodeType.FRAME',
      name: shapeName,
      phase: 'NodePhase.CREATED',
      parentIndex: { guid: { sessionID: 0, localID: 1, }, position: '#', },
      transform: { m00: 1, m01: 0, m02: 0, m10: 0, m11: 1, m12: 0, },
      size: { x: 10, y: 10, },
    },
  ];
  return makeFigmaFile({
    nodeChanges,
    fileName: 'Bad Guid Fixture',
  },);
}

/**
 Build a FigmaFile with no nodes so conversion manufactures its fallback page.
 
 @param fileType - Figma export kind whose fallback background is under test
 */
function buildEmptyFigmaFile(fileType: FigmaFile['fileType'],): FigmaFile {
  return makeFigmaFile({
    nodeChanges: [],
    fileName: `Empty ${fileType}`,
    fileType,
  },);
}

/**
 Return the Figma node types present in a fixture document.
 
 @param figmaFile - fixture whose document node list is inspected
 
 @returns node type strings in document order
 */
function fixtureNodeTypes(figmaFile: FigmaFile,): string[] {
  /**
   Decoded document payload, or the parser's absent-document symbol.
   */
  const { document, } = figmaFile;
  if ((typeof document) !== 'object')
    return [];
  /**
   Flat node list inside the decoded document.
   */
  const { nodeChanges, } = document;
  if (!Array.isArray(nodeChanges,))
    return [];
  return nodeChanges.map((node,) => {
    if ((typeof node) !== 'object')
      return '';
    if (node === null)
      return '';
    /**
     Node type string carried by this NodeChange entry.
     */
    const { type, } = node as Record<string, unknown>;
    return ((typeof type) === 'string') ? type : '';
  },);
}

/**
 Read the first paragraph record out of a converted text content tree.
 
 @param content - text shape content produced by the converter
 
 @returns paragraph attributes holding font and alignment fields
 */
function firstParagraphOf(content: unknown,): Record<string, unknown> {
  const root = content as { children: Record<string, unknown>[]; };
  const paragraphSet = nonNullishOrThrow(root.children[0],);
  const paragraphs = paragraphSet.children as Record<string, unknown>[];
  return nonNullishOrThrow(paragraphs[0],);
}

/**
 Return a skip reason for a real Figma export fixture that is not on disk.
 
 @param fixture - catalogue entry to check
 
 @returns false when the fixture exists, otherwise the reason to skip
 */
function missingRealExportSkipReason(
  fixture: Parameters<typeof figmaExportFixturePath>[0],
): boolean | string {
  /**
   Expected location of the catalogue's real Figma export on this machine.
   */
  const path = figmaExportFixturePath(fixture,);
  if (existsSync(path,))
    return false;
  return `real Figma export fixture is absent at ${path}`;
}

async function decodeFigmaExport(path: string,): Promise<FigmaFile> {
  return await parseFigmaFile(path,) as unknown as FigmaFile;
}

// endregion

await describe({
  name: '',
  children: [
    // region figmaColorToHex
    describe({
      name: figmaColorToHex.name,
      children: [
        it({
          name: 'converts white',
          fn: async () => {
            expect(figmaColorToHex({ r: 1, g: 1, b: 1, a: 1, },),).toBe('#FFFFFF',);
          },
        },),
        it({
          name: 'converts black',
          fn: async () => {
            expect(figmaColorToHex({ r: 0, g: 0, b: 0, a: 1, },),).toBe('#000000',);
          },
        },),
        it({
          name: 'converts red',
          fn: async () => {
            expect(figmaColorToHex({ r: 1, g: 0, b: 0, a: 1, },),).toBe('#FF0000',);
          },
        },),
        it({
          name: 'converts mid-gray',
          fn: async () => {
            expect(figmaColorToHex({ r: 0.5, g: 0.5, b: 0.5, a: 1, },),).toBe('#808080',);
          },
        },),
        it({
          name: 'clamps a channel above 1 to FF',
          fn: async () => {
            expect(figmaColorToHex({ r: 1.004, g: 0, b: 0, a: 1, },),).toBe('#FF0000',);
          },
        },),
        it({
          name: 'clamps a channel below 0 to 00',
          fn: async () => {
            expect(figmaColorToHex({ r: 0, g: -0.004, b: 0, a: 1, },),).toBe('#000000',);
          },
        },),
        it({
          name: 'clamps every channel independently',
          fn: async () => {
            expect(figmaColorToHex({ r: 1.004, g: -0.004, b: 0.5, a: 1, },),).toBe('#FF0080',);
          },
        },),
      ],
    },),
    // endregion

    // region convertFigmaToPenpot (fig)
    describe({
      name: 'convertFigmaToPenpot (fig)',
      children: [
        it({
          name: 'creates one page per canvas',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            expect(doc.pages.size,).toBe(1,);
          },
        },),
        it({
          name: 'sets file name from meta',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            expect(doc.file.name,).toBe('Test File',);
          },
        },),
        it({
          name: 'converts frame with fills and strokes',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            // Find the frame shape (not root frame)
            const shapes = [...doc.shapes.values(),].filter(s => s.name === 'My Frame');
            expect(shapes,).toHaveLength(1,);
            const frame = nonNullishOrThrow(shapes[0],);
            expect(frame.type,).toBe('frame',);
            expect(frame.fills,).toHaveLength(1,);
            expect(nonNullishOrThrow(frame.fills[0],).fillColor,).toBe('#FF0000',);
            expect(frame.strokes,).toHaveLength(1,);
            expect(nonNullishOrThrow(frame.strokes[0],).strokeWidth,).toBe(2,);
            expect(frame.r1,).toBe(8,);
          },
        },),
        it({
          name: 'converts text node',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            const textShapes = [...doc.shapes.values(),].filter(s => s.type === 'text');
            expect(textShapes,).toHaveLength(1,);
            const text = nonNullishOrThrow(textShapes[0],);
            expect(text.name,).toBe('Hello',);
            expect(text.growType,).toBe('auto-width',);
          },
        },),
        it({
          name: 'skips DOCUMENT and NONE types',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const nodeTypes = fixtureNodeTypes(figmaFile,);
            expect(nodeTypes,).toContain('NodeType.DOCUMENT',);
            expect(nodeTypes,).toContain('NodeType.NONE',);
            const doc = convertFigmaToPenpot({ figmaFile, },);
            // Only the frame and its text survive; the document and NONE nodes convert to nothing.
            expect([...doc.shapes.values(),].length,).toBe(2,);
          },
        },),
      ],
    },),
    // endregion

    // region paint conversion
    describe({
      name: 'paint conversion',
      children: [
        it({
          name: 'keeps a solid paint and drops gradient and image paints',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildPaintFixture(), },);
            const frame = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Painted Frame',),
            );
            expect(frame.fills,).toHaveLength(1,);
            expect(nonNullishOrThrow(frame.fills[0],).fillColor,).toBe('#00FF00',);
          },
        },),
        it({
          name: 'drops a gradient stroke paint',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildPaintFixture(), },);
            const frame = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Painted Frame',),
            );
            expect(frame.strokes,).toHaveLength(0,);
          },
        },),
        it({
          name: 'falls back to opaque black when a text node has no convertible fill',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTextFillFixture(), },);
            const text = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Unsupported Fill Text',),
            );
            expect(
              JSON.stringify(nonNullishOrThrow(text.content,),),
            ).toContain('#000000',);
          },
        },),
        it({
          name: 'keeps a text node solid fill instead of the black fallback',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTextFillFixture(), },);
            const text = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Solid Fill Text',),
            );
            const content = JSON.stringify(nonNullishOrThrow(text.content,),);
            expect(content,).toContain('#FF00FF',);
            expect(content,).not.toContain('#000000',);
          },
        },),
      ],
    },),
    // endregion

    // region text typography
    describe({
      name: 'text typography',
      children: [
        it({
          name: 'maps every Figma horizontal text alignment onto Penpot textAlign',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTextTypographyFixture(), },);
            const expectedByShapeName = new Map([
              ['Left Inter', 'left',],
              ['Center Inter', 'center',],
              ['Right Work Sans', 'right',],
              ['Justified Inter', 'justify',],
              ['Default Font', 'left',],
            ],);
            for (const [shapeName, expectedAlign,] of expectedByShapeName) {
              const shape = nonNullishOrThrow(
                [...doc.shapes.values(),].find(candidate => candidate.name === shapeName),
              );
              expect(firstParagraphOf(shape.content,).textAlign,).toBe(expectedAlign,);
            }
          },
        },),
        it({
          name: 'derives fontId and fontFamily from the Figma font family',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTextTypographyFixture(), },);
            const expectedByShapeName = new Map([
              ['Left Inter', { fontId: 'gfont-inter', fontFamily: 'Inter', },],
              ['Right Work Sans', { fontId: 'gfont-work-sans', fontFamily: 'Work Sans', },],
              ['Default Font', { fontId: 'sourcesanspro', fontFamily: 'Source Sans 3', },],
            ],);
            for (const [shapeName, expected,] of expectedByShapeName) {
              const shape = nonNullishOrThrow(
                [...doc.shapes.values(),].find(candidate => candidate.name === shapeName),
              );
              const paragraph = firstParagraphOf(shape.content,);
              expect(paragraph.fontId,).toBe(expected.fontId,);
              expect(paragraph.fontFamily,).toBe(expected.fontFamily,);
            }
          },
        },),
      ],
    },),
    // endregion

    // region boolean operation conversion
    describe({
      name: 'boolean operation conversion',
      children: [
        it({
          name: 'maps every Figma boolean operation onto its Penpot boolType',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildBooleanOperationsFixture(),
            },);
            const expectedByShapeName = new Map([
              ['Union Bool', 'union',],
              ['Subtract Bool', 'difference',],
              ['Intersect Bool', 'intersection',],
              ['Exclude Bool', 'exclude',],
              ['Xor Bool', 'exclude',],
              ['Default Bool', 'union',],
            ],);
            for (const [shapeName, expectedBoolType,] of expectedByShapeName) {
              const shape = nonNullishOrThrow(
                [...doc.shapes.values(),].find(candidate => candidate.name === shapeName),
              );
              expect(shape.boolType,).toBe(expectedBoolType,);
            }
          },
        },),
      ],
    },),
    // endregion

    // region shape geometry
    describe({
      name: 'shape geometry',
      children: [
        it({
          name: 'emits numeric geometry for a text shape whose size is missing',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTestDeckFile(), },);
            const title = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Title',),
            );
            expect(typeof title.x,).toBe('number',);
            expect(typeof title.y,).toBe('number',);
            expect(typeof title.width,).toBe('number',);
            expect(typeof title.height,).toBe('number',);
          },
        },),
        it({
          name: 'carries a rotated Figma frame into Penpot rotation, points, and transforms',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTransformFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate => candidate.name === 'Rotated Frame',),
            );
            const centerOffsetX = (
              (QUARTER_TURN_COS * ROTATED_FRAME_SIZE.width)
                - (QUARTER_TURN_SIN * ROTATED_FRAME_SIZE.height)
            ) / 2;
            const centerOffsetY = (
              (QUARTER_TURN_SIN * ROTATED_FRAME_SIZE.width)
                + (QUARTER_TURN_COS * ROTATED_FRAME_SIZE.height)
            ) / 2;
            const centerX = ROTATED_FRAME_ORIGIN.x + centerOffsetX;
            const centerY = ROTATED_FRAME_ORIGIN.y + centerOffsetY;
            const expectedX = centerX - (ROTATED_FRAME_SIZE.width / 2);
            const expectedY = centerY - (ROTATED_FRAME_SIZE.height / 2);
            const p1 = { x: ROTATED_FRAME_ORIGIN.x, y: ROTATED_FRAME_ORIGIN.y, };
            const p2 = {
              x: p1.x + (QUARTER_TURN_COS * ROTATED_FRAME_SIZE.width),
              y: p1.y + (QUARTER_TURN_SIN * ROTATED_FRAME_SIZE.width),
            };
            const p4 = {
              x: p1.x - (QUARTER_TURN_SIN * ROTATED_FRAME_SIZE.height),
              y: p1.y + (QUARTER_TURN_COS * ROTATED_FRAME_SIZE.height),
            };
            const p3 = {
              x: (p2.x + p4.x) - p1.x,
              y: (p2.y + p4.y) - p1.y,
            };
            expect(shape.rotation,).toBeCloseTo(QUARTER_TURN_DEGREES,);
            expect(shape.width,).toBeCloseTo(ROTATED_FRAME_SIZE.width,);
            expect(shape.height,).toBeCloseTo(ROTATED_FRAME_SIZE.height,);
            expect(shape.x,).toBeCloseTo(expectedX,);
            expect(shape.y,).toBeCloseTo(expectedY,);
            expect(shape.transform.a,).toBeCloseTo(QUARTER_TURN_COS,);
            expect(shape.transform.b,).toBeCloseTo(QUARTER_TURN_SIN,);
            expect(shape.transform.c,).toBeCloseTo(-QUARTER_TURN_SIN,);
            expect(shape.transform.d,).toBeCloseTo(QUARTER_TURN_COS,);
            expect(shape.transform.e,).toBe(0,);
            expect(shape.transform.f,).toBe(0,);
            expect(shape.transformInverse.a,).toBeCloseTo(QUARTER_TURN_COS,);
            expect(shape.transformInverse.b,).toBeCloseTo(-QUARTER_TURN_SIN,);
            expect(shape.transformInverse.c,).toBeCloseTo(QUARTER_TURN_SIN,);
            expect(shape.transformInverse.d,).toBeCloseTo(QUARTER_TURN_COS,);
            expect(shape.points[0].x,).toBeCloseTo(p1.x,);
            expect(shape.points[0].y,).toBeCloseTo(p1.y,);
            expect(shape.points[1].x,).toBeCloseTo(p2.x,);
            expect(shape.points[1].y,).toBeCloseTo(p2.y,);
            expect(shape.points[2].x,).toBeCloseTo(p3.x,);
            expect(shape.points[2].y,).toBeCloseTo(p3.y,);
            expect(shape.points[3].x,).toBeCloseTo(p4.x,);
            expect(shape.points[3].y,).toBeCloseTo(p4.y,);
            expect(shape.selrect.x,).toBeCloseTo(expectedX,);
            expect(shape.selrect.y,).toBeCloseTo(expectedY,);
            expect(shape.selrect.width,).toBeCloseTo(ROTATED_FRAME_SIZE.width,);
            expect(shape.selrect.height,).toBeCloseTo(ROTATED_FRAME_SIZE.height,);
          },
        },),
        it({
          name: 'scales a Figma frame by its matrix into Penpot size and points',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTransformFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate => candidate.name === 'Scaled Frame',),
            );
            const expectedWidth = SCALED_FRAME_SIZE.width * SCALED_FRAME_FACTOR;
            const expectedHeight = SCALED_FRAME_SIZE.height * SCALED_FRAME_FACTOR;
            expect(shape.rotation,).toBe(0,);
            expect(shape.width,).toBe(expectedWidth,);
            expect(shape.height,).toBe(expectedHeight,);
            expect(shape.x,).toBe(SCALED_FRAME_ORIGIN.x,);
            expect(shape.y,).toBe(SCALED_FRAME_ORIGIN.y,);
            expect(shape.transform,).toEqual({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0, },);
            expect(shape.transformInverse,).toEqual({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0, },);
            expect(shape.points,).toEqual([
              { x: SCALED_FRAME_ORIGIN.x, y: SCALED_FRAME_ORIGIN.y, },
              { x: SCALED_FRAME_ORIGIN.x + expectedWidth, y: SCALED_FRAME_ORIGIN.y, },
              {
                x: SCALED_FRAME_ORIGIN.x + expectedWidth,
                y: SCALED_FRAME_ORIGIN.y + expectedHeight,
              },
              { x: SCALED_FRAME_ORIGIN.x, y: SCALED_FRAME_ORIGIN.y + expectedHeight, },
            ],);
            expect(shape.selrect.width,).toBe(expectedWidth,);
            expect(shape.selrect.height,).toBe(expectedHeight,);
          },
        },),
        it({
          name: 'keeps a zero-scale Figma matrix finite with an identity inverse',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTransformFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate => candidate.name === 'Zero Matrix Frame',),
            );
            expect(shape.width,).toBe(0,);
            expect(shape.height,).toBe(0,);
            expect(shape.rotation,).toBe(0,);
            expect(shape.transform,).toEqual({ a: 0, b: 0, c: 0, d: 0, e: 0, f: 0, },);
            expect(shape.transformInverse,).toEqual({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0, },);
            for (const point of shape.points) {
              expect(Number.isFinite(point.x,),).toBe(true,);
              expect(Number.isFinite(point.y,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'keeps null geometry for bool and path shapes without measurable bounds',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const boolShape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Boolean Paths',),
            );
            const pathShape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'No Geometry Paths',),
            );
            for (const shape of [boolShape, pathShape,]) {
              expect(shape.x,).toBeNull();
              expect(shape.y,).toBeNull();
              expect(shape.width,).toBeNull();
              expect(shape.height,).toBeNull();
            }
          },
        },),
      ],
    },),
    // endregion

    // region empty file fallback page
    describe({
      name: 'empty file fallback page',
      children: [
        it({
          name: 'uses the fig page background for a .fig file with no canvas',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildEmptyFigmaFile('fig',),
            },);
            const page = nonNullishOrThrow([...doc.pages.values(),][0],);
            expect(page.background,).toBe(EXPECTED_FIG_PAGE_BACKGROUND,);
          },
        },),
        it({
          name: 'uses the fig page background for a .jam file with no canvas',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildEmptyFigmaFile('jam',),
            },);
            const page = nonNullishOrThrow([...doc.pages.values(),][0],);
            expect(page.background,).toBe(EXPECTED_FIG_PAGE_BACKGROUND,);
          },
        },),
        it({
          name: 'uses the deck page background for a .deck file with no slide',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildEmptyFigmaFile('deck',),
            },);
            const page = nonNullishOrThrow([...doc.pages.values(),][0],);
            expect(page.background,).toBe(EXPECTED_DECK_PAGE_BACKGROUND,);
          },
        },),
      ],
    },),
    // endregion

    // region record guard
    describe({
      name: 'record guard',
      children: [
        it({
          name: 'drops a node whose guid is an array',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildBadGuidFixture({
                guid: [],
                shapeName: 'Array Guid Frame',
              },),
            },);
            const names = [...doc.shapes.values(),].map(shape => shape.name);
            expect(names,).toContain('Valid Frame',);
            expect(names,).not.toContain('Array Guid Frame',);
          },
        },),
        it({
          name: 'drops a node whose guid is a class instance',
          fn: async () => {
            const instanceGuid = Object.assign(new Map<string, number>(), {
              sessionID: 0,
              localID: 4,
            },);
            const doc = convertFigmaToPenpot({
              figmaFile: buildBadGuidFixture({
                guid: instanceGuid,
                shapeName: 'Instance Guid Frame',
              },),
            },);
            const names = [...doc.shapes.values(),].map(shape => shape.name);
            expect(names,).toContain('Valid Frame',);
            expect(names,).not.toContain('Instance Guid Frame',);
          },
        },),
      ],
    },),
    // endregion

    // region path geometry
    describe({
      name: 'path geometry',
      children: [
        it({
          name: 'joins every fill geometry path of a vector',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate =>
                candidate.name === 'Two Fill Paths'
              ),
            );
            expect(shape.content,).toBe(`${FIRST_FILL_PATH} ${SECOND_FILL_PATH}`,);
          },
        },),
        it({
          name: 'joins every fill geometry path of a boolean shape',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate =>
                candidate.name === 'Boolean Paths'
              ),
            );
            expect(shape.content,).toBe(`${FIRST_FILL_PATH} ${SECOND_FILL_PATH}`,);
          },
        },),
        it({
          name: 'joins every stroke geometry path when no fill geometry exists',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate =>
                candidate.name === 'Two Stroke Paths'
              ),
            );
            expect(shape.content,).toBe(`${FIRST_STROKE_PATH} ${SECOND_STROKE_PATH}`,);
          },
        },),
        it({
          name: 'skips geometry entries without a usable path string',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate =>
                candidate.name === 'Mixed Geometry Entries'
              ),
            );
            expect(shape.content,).toBe(`${FIRST_FILL_PATH} ${SECOND_FILL_PATH}`,);
          },
        },),
        it({
          name: 'leaves content absent when no geometry path exists',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildGeometryFixture(), },);
            const shape = nonNullishOrThrow(
              [...doc.shapes.values(),].find(candidate =>
                candidate.name === 'No Geometry Paths'
              ),
            );
            expect(shape.content,).toBeUndefined();
          },
        },),
      ],
    },),
    // endregion

    // region parent linkage
    describe({
      name: 'parent linkage',
      children: [
        it({
          name: 'links a nested text to the frame that contains it',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTestFigmaFile(), },);
            const frame = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'My Frame',),
            );
            const text = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Hello',),
            );
            expect(text.parentId,).toBe(frame.id,);
          },
        },),
        it({
          name: 'anchors a canvas child to the page root frame, not to the canvas',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTwoCanvasFixture(), },);
            const frames = [...doc.shapes.values(),].filter(shape =>
              (shape.type === 'frame') && (shape.id !== ZERO_UUID)
            );
            expect(frames,).toHaveLength(2,);
            for (const frame of frames)
              expect(frame.parentId,).toBe(ZERO_UUID,);
          },
        },),
        it({
          name: 'points a canvas frame at the page root frame in frameId, not itself',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTestFigmaFile(), },);
            const frame = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'My Frame',),
            );
            expect(frame.frameId,).toBe(ZERO_UUID,);
          },
        },),
        it({
          name: 'points a nested frame at the outer frame in frameId, not itself',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildNestedFrameFixture(), },);
            const outer = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Outer Frame',),
            );
            const inner = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Inner Frame',),
            );
            expect(outer.frameId,).toBe(ZERO_UUID,);
            expect(inner.frameId,).toBe(outer.id,);
          },
        },),
        it({
          name: 'points a child shape at its enclosing frame in frameId',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildNestedFrameFixture(), },);
            const inner = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Inner Frame',),
            );
            const text = nonNullishOrThrow(
              [...doc.shapes.values(),].find(shape => shape.name === 'Nested Text',),
            );
            expect(text.frameId,).toBe(inner.id,);
          },
        },),
        it({
          name: 'anchors a slide child to the page root frame, not to the slide',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTwoSlideDeck(), },);
            const texts = [...doc.shapes.values(),].filter(shape => shape.type === 'text');
            expect(texts,).toHaveLength(2,);
            for (const text of texts)
              expect(text.parentId,).toBe(ZERO_UUID,);
          },
        },),
      ],
    },),
    // endregion

    // region page root frames
    describe({
      name: 'page root frames',
      children: [
        it({
          name: 'keeps one root frame per page, each listing its own children',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTwoCanvasFixture(), },);
            const pageIds = [...doc.pages.keys(),];
            expect(pageIds,).toHaveLength(2,);
            const rootFrames = pageIds.map(pageId =>
              nonNullishOrThrow(doc.rootFrames.get(pageId,),)
            );
            expect(rootFrames.map(frame => frame.id,),).toEqual([ZERO_UUID, ZERO_UUID,],);
            expect(rootFrames.map(frame => frame.pageId,),).toEqual(pageIds,);
            const childIdsByPage = pageIds.map(pageId =>
              [...doc.shapes.values(),]
                .filter(shape => shape.pageId === pageId)
                .map(shape => shape.id)
            );
            for (const [index, rootFrame,] of rootFrames.entries())
              expect(nonNullishOrThrow(rootFrame.shapes,),).toEqual(childIdsByPage[index],);
          },
        },),
        it({
          name: 'writes every page root frame into the archive',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTwoCanvasFixture(), },);
            const entries = await extractZipEntries(serializePenpotZip(doc,),);
            for (const pageId of doc.pages.keys()) {
              const rootFramePath = `files/${doc.file.id}/pages/${pageId}/${ZERO_UUID}.json`;
              expect(entries.has(rootFramePath,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'keeps a root frame for every slide page',
          fn: async () => {
            const doc = convertFigmaToPenpot({ figmaFile: buildTwoSlideDeck(), },);
            const pageIds = [...doc.pages.keys(),];
            expect(pageIds,).toHaveLength(2,);
            for (const pageId of pageIds) {
              const rootFrame = nonNullishOrThrow(doc.rootFrames.get(pageId,),);
              expect(nonNullishOrThrow(rootFrame.shapes,),).toHaveLength(1,);
            }
          },
        },),
      ],
    },),
    // endregion

    // region convertFigmaToPenpot (deck)
    describe({
      name: 'convertFigmaToPenpot (deck)',
      children: [
        it({
          name: 'creates one page per slide',
          fn: async () => {
            const deckFile = buildTestDeckFile();
            const doc = convertFigmaToPenpot({ figmaFile: deckFile, },);
            expect(doc.pages.size,).toBe(1,);
            const page = nonNullishOrThrow([...doc.pages.values(),][0],);
            expect(page.name,).toBe('Slide 1',);
          },
        },),
        it({
          name: 'skips internal-only canvases',
          fn: async () => {
            const deckFile = buildTestDeckFile();
            const doc = convertFigmaToPenpot({ figmaFile: deckFile, },);
            // Only 1 page (the slide), not 2 (slide + internal canvas)
            const pageNames = [...doc.pages.values(),].map(p => p.name);
            expect(pageNames,).not.toContain('Internal Only Canvas',);
          },
        },),
        it({
          name: 'converts slide child text',
          fn: async () => {
            const deckFile = buildTestDeckFile();
            const doc = convertFigmaToPenpot({ figmaFile: deckFile, },);
            const textShapes = [...doc.shapes.values(),].filter(s => s.type === 'text');
            expect(textShapes,).toHaveLength(1,);
            expect(nonNullishOrThrow(textShapes[0],).name,).toBe('Title',);
          },
        },),
      ],
    },),
    // endregion

    // region convertFigmaToPenpot (jam)
    describe({
      name: 'convertFigmaToPenpot (jam)',
      children: [
        it({
          name: 'creates pages from canvases',
          fn: async () => {
            const jamFile = buildTestFigmaFile('jam',);
            const doc = convertFigmaToPenpot({ figmaFile: jamFile, },);
            expect(doc.pages.size,).toBe(1,);
          },
        },),
      ],
    },),
    // endregion

    // region serializePenpotZip
    describe({
      name: serializePenpotZip.name,
      children: [
        it({
          name: 'produces a valid ZIP with manifest',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            const zipBuffer = await serializePenpotZip(doc,);
            expect(zipBuffer.length,).toBeGreaterThan(0,);

            // Verify it's a valid ZIP by checking magic bytes
            expect(zipBuffer[0],).toBe(0x50,); // 'P'
            expect(zipBuffer[1],).toBe(0x4B,); // 'K'
          },
        },),
        it({
          name: 'manifest has penpot/export-files type',
          fn: async () => {
            const figmaFile = buildTestFigmaFile();
            const doc = convertFigmaToPenpot({ figmaFile, },);
            expect(doc.manifest.type,).toBe('penpot/export-files',);
            expect(doc.manifest.version,).toBe(1,);
          },
        },),
      ],
    },),
    // endregion

    // region convert CLI
    describe({
      name: 'convert CLI',
      children: CONVERT_DEFAULT_OUTPUT_CASES.map(function mapCase(
        { inputFileName, expectedOutputFileName, },
      ) {
        return it({
          name: `keeps ${inputFileName} and writes ${expectedOutputFileName}`,
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'figma-to-penpot-convert-cli-',
            ),);
            /**
             Original export bytes the CLI must leave untouched.
             */
            const archive = buildMinimalFigmaExport();
            /**
             Input export path, carrying the extension case under test.
             */
            const inputPath = join(directory.path, inputFileName,);
            await writeFile(inputPath, archive,);
            await execFileAsync(
              process.execPath,
              [CONVERT_SCRIPT, inputPath,],
              {
                cwd: PACKAGE_FOLDER,
                encoding: 'utf8',
                timeout: 60_000,
              },
            );
            expect([...await readFile(inputPath,),],).toEqual([...archive,],);
            /**
             Converted archive the CLI wrote beside the input.
             */
            const written = await readFile(join(directory.path, expectedOutputFileName,),);
            expect([...written.subarray(0, 2,),],).toEqual([0x50, 0x4B,],);
          },
        },);
      },),
    },),
    // endregion

    // region figmaToPenpot
    describe({
      name: figmaToPenpot.name,
      children: [
        it({
          name: 'returns the archive without an output path',
          fn: async () => {
            const bytes = await figmaToPenpot({ figmaFile: buildTestFigmaFile(), },);
            expect(bytes,).toBeInstanceOf(Uint8Array,);
            // ZIP local-file header, the same signature serializePenpotZip emits.
            expect([...bytes.slice(0, 2,),],).toEqual([0x50, 0x4B,],);
            expect(bytes.length,).toBeGreaterThan(1_000,);
          },
        },),
        it({
          name: 'writes the archive it returns to the given output path',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'figma-to-penpot-output-',
            ),);
            const outputPath = join(directory.path, 'converted.penpot',);
            const bytes = await figmaToPenpot({
              figmaFile: buildTestFigmaFile(),
              outputPath,
            },);
            const written = await readFile(outputPath,);
            expect([...written,],).toEqual([...bytes,],);
          },
        },),
        it({
          name: 'rejects when the output path names a directory that does not exist',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'figma-to-penpot-absent-directory-',
            ),);
            const outputPath = join(
              directory.path,
              'absent',
              'converted.penpot',
            );
            let caught: unknown;
            try {
              await figmaToPenpot({
                figmaFile: buildTestFigmaFile(),
                outputPath,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as NodeJS.ErrnoException).code,).toBe('ENOENT',);
          },
        },),
      ],
    },),
    // endregion

    // region conversion options
    describe({
      name: 'conversion options',
      children: [
        it({
          name: 'prefers the caller file name over the Figma metadata one',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildTestFigmaFile(),
              options: { fileName: 'Renamed File', },
            },);
            expect(doc.file.name,).toBe('Renamed File',);
            expect(doc.manifest.files.map(file => file.name),).toEqual(['Renamed File',],);
          },
        },),
        it({
          name: 'records the caller generator string in the manifest',
          fn: async () => {
            const doc = convertFigmaToPenpot({
              figmaFile: buildTestFigmaFile(),
              options: { generatedBy: 'fixture-generator/9', },
            },);
            expect(doc.manifest.generatedBy,).toBe('fixture-generator/9',);
          },
        },),
        it({
          name: 'names this package and its declared version when no generator is given',
          fn: async () => {
            /**
             Converter output with the default manifest generator.
             */
            const doc = convertFigmaToPenpot({
              figmaFile: buildTestFigmaFile(),
            },);
            expect(doc.manifest.generatedBy,).toBe(`figma-to-penpot/${await readDeclaredVersion()}`,);
          },
        },),
      ],
    },),
    // endregion

    // region Integration: real file conversion
    describe({
      name: 'integration: real file conversion',
      children: [
        it({
          name: 'converts a real .fig file end-to-end',
          skip: missingRealExportSkipReason(FIGMA_EXPORT_FIXTURES.fig,),
          timeout: 30_000,
          fn: async () => {
            const figFile = await decodeFigmaExport(
              figmaExportFixturePath(FIGMA_EXPORT_FIXTURES.fig,),
            );
            const figDoc = convertFigmaToPenpot({ figmaFile: figFile, },);
            const figZip = serializePenpotZip(figDoc,);
            expect(figDoc.pages.size,).toBeGreaterThan(0,);
            expect(figDoc.shapes.size,).toBeGreaterThan(0,);
            expect(figZip.length,).toBeGreaterThan(1_000,);
          },
        },),
        it({
          name: 'converts a real .deck file end-to-end',
          skip: missingRealExportSkipReason(FIGMA_EXPORT_FIXTURES.deck,),
          timeout: 30_000,
          fn: async () => {
            const deckFile = await decodeFigmaExport(
              figmaExportFixturePath(FIGMA_EXPORT_FIXTURES.deck,),
            );
            const deckDoc = convertFigmaToPenpot({ figmaFile: deckFile, },);
            expect(deckDoc.pages.size,).toBeGreaterThanOrEqual(1,);
            for (const page of deckDoc.pages.values())
              expect(page.name,).not.toBe('Internal Only Canvas',);
          },
        },),
        it({
          name: 'converts a real .jam file end-to-end',
          skip: missingRealExportSkipReason(FIGMA_EXPORT_FIXTURES.jam,),
          timeout: 30_000,
          fn: async () => {
            const jamFile = await decodeFigmaExport(
              figmaExportFixturePath(FIGMA_EXPORT_FIXTURES.jam,),
            );
            const jamDoc = convertFigmaToPenpot({ figmaFile: jamFile, },);
            expect(jamDoc.pages.size,).toBeGreaterThan(0,);
            const frames = [...jamDoc.shapes.values(),].filter(s =>
              (s.type === 'frame') && (s.name !== 'Root Frame')
            );
            expect(frames.length,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    // endregion
  ],
},);
