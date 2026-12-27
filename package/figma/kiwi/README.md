# @monochromatic-dev/figma-kiwi

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Parser for Figma's exported binary file formats (.
fig,
.
deck,
.
jam).

These files use the Kiwi serialization format (github.
com/evanw/kiwi) with a ZIP container.
This package extracts and decodes the complete file contents including the scene graph,
metadata,
and embedded images.

## File structure

All three formats share the same ZIP-based container:

- `canvas.fig`:
   Binary blob:
   16-byte header (8-byte prelude `fig-kiwi`,
   `fig-deck`,
   or `fig-jam.`,
   then a little-endian uint32 format version,
   then the little-endian uint32 byte length of the schema chunk) + deflate-compressed Kiwi schema +
   little-endian uint32 zstd frame size prefix + zstd-compressed document data.
   The header's schema chunk length bounds the compressed schema;
   the size prefix and zstd frame begin at the next byte.
   A pre-zstd export has no size prefix or zstd frame after the schema.
- `meta.json`:
   File metadata (background color,
   render bounds,
   export timestamp)
- `thumbnail.png`:
   Preview image
- `images/`:
   Referenced image assets (SHA-1 hash filenames)

## Usage

```typescript
import {
  FIGMA_DOCUMENT_ABSENT,
  parseFigmaFile,
} from '@monochromatic-dev/figma-kiwi';

const file = await parseFigmaFile('/path/to/design.fig',);

console.log(file.fileType,); // "fig" | "deck" | "jam"
console.log(file.meta.fileName,);
if (file.document !== FIGMA_DOCUMENT_ABSENT) {
  const { nodeChanges, } = file.document;
  if (Array.isArray(nodeChanges,))
    console.log(nodeChanges.length,);
}
console.log(file.images.size,);
console.log(file.canvasVersion,); // e.g. 101 or 106
```

Any `canvas.fig` format version is read from the header and reported as `canvasVersion`;
only the 8-byte prelude selects the file type.
The document is decoded only from a zstd frame,
so a pre-zstd export yields `FIGMA_DOCUMENT_ABSENT` without a diagnostic.
An unrecognized prelude throws an error that quotes it and lists the accepted ones.
An archive entry whose decompressed bytes do not match the CRC32 in its central directory header is refused.

## Decoded document structure

The document is a `Message` struct containing `nodeChanges`:
an array of `NodeChange` messages,
each representing a node in the scene graph.
Each node has fields like:

- `guid`:
   Unique identifier (sessionID + localID)
- `type`:
   Node type (DOCUMENT,
   CANVAS,
   FRAME,
   TEXT,
   ELLIPSE,
   etc.)
- `name`:
   Node name
- `visible`:
   Visibility flag
- `opacity`:
   Opacity value
- `parentIndex`:
   Parent reference (guid + position string)
- `transform`:
   2D transform matrix
- `size`:
   Dimensions (x,
   y)
- Many more properties depending on node type

## Kiwi encoding details

Figma uses the stock Kiwi binary format from evanw/kiwi with these encoding rules:

- **MESSAGE**:
   Tagged fields with `tag(varuint)` + value,
   terminated by tag 0
- **STRUCT**:
   All fields in order without tags or terminators
- **ENUM**:
   Single varuint value
- **float**:
   VarFloat encoding (1 byte for 0.0,
   4 bytes otherwise with bit rotation)
- **string**:
   Null-terminated UTF-8
- **Array**:
   `count(varuint)` followed by count values

See `RESEARCH.md` for the full reverse engineering notes.
