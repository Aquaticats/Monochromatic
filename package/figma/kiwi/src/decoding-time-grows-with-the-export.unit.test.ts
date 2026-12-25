/**
 Time to read a design export grows with the export, not with its square.

 A large design is tens of thousands of layers, and both the description of
 the message types and the layers themselves come from the file, so each
 timing reads one shape at two sizes in turns on this thread's processor time
 and checks the ratio of the two, never an absolute time. Work in proportion to
 the input measures near 2 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  expectLinearTimeGrowthAsync,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  decodeDocument,
  extractZipEntries,
  type KiwiDefinition,
  type KiwiSchema,
  type KiwiStruct,
  type KiwiStructField,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 67 to 82, measured
 1.71 to 2.27. The same shapes measured 3.18 and more when their code took the
 square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Type code of the Kiwi uint primitive.
 */
const UINT_TYPE = -4;

/**
 Type code of the Kiwi string primitive.
 */
const STRING_TYPE = -6;

/**
 Type code of the definition at index 1, the layer.
 */
const NODE_TYPE = 1;

/**
 Type code of the definition at index 2, the enum of layer kinds.
 */
const KIND_TYPE = 2;

/**
 Bit that says a variable length integer goes on.
 */
const CONTINUES = 128;

//endregion Bound

//region Fixtures

/**
 One field of a hand-built definition.

 @param field - Name, type code, wire tag and whether it repeats

 @returns Field descriptor
 */
function structField({
  name,
  type,
  tag,
  isArray = false,
}: {
  readonly name: string;
  readonly type: number;
  readonly tag: number;
  readonly isArray?: boolean;
},): KiwiStructField {
  return {
    isArray,
    name,
    type,
    value: tag,
  };
}

/**
 A schema whose document is a list of layers, each a message of the given
 fields, with an enum of the given number of kinds.

 @param nodeFields - Fields of the layer message

 @param kinds - Values of the enum of kinds

 @returns Schema with its lookup by name
 */
function schemaOf({
  nodeFields,
  kinds,
}: {
  readonly nodeFields: readonly KiwiStructField[];
  readonly kinds: number;
},): KiwiSchema {
  /**
   Message the document is.
   */
  const message: KiwiStruct = {
    name: 'Message',
    kind: 'MESSAGE',
    fields: [
      structField({
        name: 'nodeChanges',
        type: NODE_TYPE,
        tag: 1,
        isArray: true,
      },),
    ],
  };
  /**
   Message each layer is.
   */
  const node: KiwiStruct = {
    name: 'NodeChange',
    kind: 'MESSAGE',
    fields: nodeFields,
  };
  /**
   Every definition, at the index its type code names.
   */
  const definitions: readonly KiwiDefinition[] = [
    message,
    node,
    {
      name: 'NodeType',
      kind: 'ENUM',
      fields: Array.from(
        { length: kinds, },
        function kindAt(_unused, index,) {
          return {
            isArray: false,
            name: `KIND_${String(index,)}`,
            value: index,
          };
        },
      ),
    },
  ];
  return {
    definitions,
    enumByName: new Map(),
    structByName: new Map([
      ['Message', message,],
      ['NodeChange', node,],
    ],),
  };
}

/**
 Bytes of an unsigned integer in the wire's variable length form.

 @param value - Integer to write

 @returns Its bytes, least significant first
 */
function varUint(value: number,): number[] {
  /**
   Bytes written so far and what is left to write.
   */
  const written = {
    bytes: [] as number[],
    rest: value,
  };
  do {
    /**
     Seven bits of the rest.
     */
    const low = written.rest % CONTINUES;
    written.rest = Math.floor(written.rest / CONTINUES,);
    written.bytes.push(written.rest > 0 ? low + CONTINUES : low,);
  } while (written.rest > 0);
  return written.bytes;
}

/**
 A document listing layers that each hold the same bytes.

 @param layers - How many layers

 @param body - Tagged fields of one layer, without the end tag

 @returns Document bytes
 */
function documentOf({
  layers,
  body,
}: {
  readonly layers: number;
  readonly body: readonly number[];
},): Uint8Array {
  /**
   One layer: its fields, then the tag that ends the message.
   */
  const layer = [...body, 0,];
  /**
   Tag of the list, how many it holds, and nothing after them but the end tag.
   */
  const head = [1, ...varUint(layers,),];
  /**
   Bytes of the whole document, its end tag left as the zero the array starts with.
   */
  const bytes = new Uint8Array(head.length + (layers * layer.length) + 1,);
  bytes.set(head,);
  for (let index = 0; index < layers; index += 1) {
    bytes.set(
      layer,
      head.length + (index * layer.length),
    );
  }
  return bytes;
}

/**
 A ZIP archive of stored entries with empty content, which the reader still
 finds, checks and collects one by one.

 @param entries - How many files

 @returns Archive bytes
 */
function archiveOfEmptyFiles(entries: number,): Uint8Array {
  /**
   Name of each file.
   */
  const names = Array.from(
    { length: entries, },
    function nameAt(_unused, index,) {
      return new TextEncoder().encode(`images/${String(index,)}`,);
    },
  );
  /**
   Bytes of all names.
   */
  const nameBytes = names.reduce(
    function addName(total, name,) {
      return total + name.length;
    },
    0,
  );
  /**
   Sizes of the two header kinds and of the end record.
   */
  const sizes = {
    local: 30,
    central: 46,
    end: 22,
  };
  /**
   Archive being written, zero wherever a field stays empty.
   */
  const bytes = new Uint8Array((entries * (sizes.local + sizes.central)) + (nameBytes * 2) + sizes.end,);
  /**
   Writer of the little-endian fields.
   */
  const view = new DataView(bytes.buffer,);
  /**
   Where each local header starts, and where the central directory does.
   */
  const written = {
    offset: 0,
    headers: [] as number[],
  };
  for (const name of names) {
    written.headers.push(written.offset,);
    view.setUint32(
      written.offset,
      0x04_03_4B_50,
      true,
    );
    view.setUint16(
      written.offset + 26,
      name.length,
      true,
    );
    bytes.set(
      name,
      written.offset + sizes.local,
    );
    written.offset += sizes.local + name.length;
  }
  /**
   Start of the central directory.
   */
  const centralStart = written.offset;
  for (const [index, name,] of names.entries()) {
    view.setUint32(
      written.offset,
      0x02_01_4B_50,
      true,
    );
    view.setUint16(
      written.offset + 28,
      name.length,
      true,
    );
    view.setUint32(
      written.offset + 42,
      written.headers[index] ?? 0,
      true,
    );
    bytes.set(
      name,
      written.offset + sizes.central,
    );
    written.offset += sizes.central + name.length;
  }
  view.setUint32(
    written.offset,
    0x06_05_4B_50,
    true,
  );
  view.setUint16(
    written.offset + 8,
    entries,
    true,
  );
  view.setUint16(
    written.offset + 10,
    entries,
    true,
  );
  view.setUint32(
    written.offset + 12,
    written.offset - centralStart,
    true,
  );
  view.setUint32(
    written.offset + 16,
    centralStart,
    true,
  );
  return bytes;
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

/**
 Decodes the document of a built export.

 @param built - Schema and document bytes

 @returns Decoded document
 */
function decode({
  schema,
  documentData,
}: {
  readonly schema: KiwiSchema;
  readonly documentData: Uint8Array;
},): unknown {
  return decodeDocument({
    schema,
    documentData,
  },);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'decodes very many layers in time that grows with them',
      fn: async () => {
        // Each layer holds a name, a kind and a number, as most of a design
        // does.
        expectGrowsWithInput({
          shape: 'layers',
          grow: (layers,) => ({
            schema: schemaOf({
              nodeFields: [
                structField({
                  name: 'name',
                  type: STRING_TYPE,
                  tag: 1,
                },),
                structField({
                  name: 'type',
                  type: KIND_TYPE,
                  tag: 2,
                },),
                structField({
                  name: 'opacity',
                  type: UINT_TYPE,
                  tag: 3,
                },),
              ],
              kinds: 4,
            },),
            documentData: documentOf({
              layers,
              body: [1, 97, 0, 2, 3, 3, 1,],
            },),
          }),
          run: decode,
          size: 10_000,
        },);
      },
    },),

    it({
      name: 'decodes layers of a message with very many fields in time that grows with both',
      fn: async () => {
        // As many fields in the layer message as there are layers, each layer
        // empty: preparing the fields by tag again for every layer takes
        // fields times layers.
        expectGrowsWithInput({
          shape: 'many fields',
          grow: (count,) => ({
            schema: schemaOf({
              nodeFields: Array.from(
                { length: count, },
                function fieldAt(_unused, index,) {
                  return structField({
                    name: `field${String(index,)}`,
                    type: UINT_TYPE,
                    tag: index + 1,
                  },);
                },
              ),
              kinds: 1,
            },),
            documentData: documentOf({
              layers: count,
              body: [],
            },),
          }),
          run: decode,
          size: 50_000,
        },);
      },
    },),

    it({
      name: 'decodes values of a long enum in time that grows with both',
      fn: async () => {
        // As many kinds as layers, each layer of the last kind: looking for
        // the kind from the start of the enum takes kinds times layers.
        expectGrowsWithInput({
          shape: 'long enum',
          grow: (count,) => ({
            schema: schemaOf({
              nodeFields: [
                structField({
                  name: 'type',
                  type: KIND_TYPE,
                  tag: 1,
                },),
              ],
              kinds: count,
            },),
            documentData: documentOf({
              layers: count,
              body: [1, ...varUint(count - 1,),],
            },),
          }),
          run: decode,
          size: 10_000,
        },);
      },
    },),

    it({
      name: 'unpacks an export of very many files in time that grows with them',
      fn: async () => {
        /**
         Archives already built, by size.
         */
        const built = new Map<number, Uint8Array>();
        const {
          base,
          doubled,
          ratio,
        } = await expectLinearTimeGrowthAsync({
          grow: (entries,) => {
            /**
             Archive of this size, built on the first round that asks.
             */
            const archive = built.get(entries,) ?? archiveOfEmptyFiles(entries,);
            built.set(
              entries,
              archive,
            );
            return archive;
          },
          run: async (archive,) => {
            /**
             Every file of the archive by name.
             */
            const files = await extractZipEntries(archive,);
            expect(files.size > 0,).toBe(true,);
          },
          size: 8_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `unpack: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);
