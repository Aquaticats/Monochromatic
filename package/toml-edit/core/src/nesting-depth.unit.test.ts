/**
 Tests for the value nesting-depth cap shared by parsed documents and
 JavaScript value inputs.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  _emitContentNode,
  _jsValueToTomlText,
  _materializeDocument,
  emptyTomlEdit,
  MAX_VALUE_DEPTH,
  parseTOML,
  parseTomlEdit,
  tomlSet,
  tomlStringify,
  TomlEditError,
  type TomlEditState,
} from '@monochromatic-dev/toml-edit-core';

/**
 TOML source spelling one value nested in `depth` arrays.
 
 @param depth - Number of nested array containers
 @returns Document source assigning the nested array to `deep`
 */
function nestedArraysSource(depth: number,): string {
  return `deep = ${'['.repeat(depth,)}1${']'.repeat(depth,)}\n`;
}

/**
 TOML source spelling one value nested in `depth` inline tables.
 
 @param depth - Number of nested inline-table containers
 @returns Document source assigning the nested inline table to `deep`
 */
function nestedInlineTablesSource(depth: number,): string {
  return `deep = ${'{ a = '.repeat(depth,)}1${' }'.repeat(depth,)}\n`;
}

/**
 JavaScript value nested in `depth` arrays.
 
 @param depth - Number of nested array containers
 @returns Nested array value
 */
function nestedArrayValue(depth: number,): unknown {
  let value: unknown = 1;
  for (let level = 0; level < depth; level += 1) {
    value = [value,];
  }
  return value;
}

/**
 JavaScript value nested in `depth` plain objects.
 
 @param depth - Number of nested object containers
 @returns Nested object value
 */
function nestedObjectValue(depth: number,): unknown {
  let value: unknown = 1;
  for (let level = 0; level < depth; level += 1) {
    value = { a: value, };
  }
  return value;
}

/**
 The value node of the first top-level assignment in a parsed TOML document.
 
 @param source - TOML document holding one key-value assignment
 @returns Parser-owned value node
 */
function firstValueNode(source: string,): Parameters<typeof _emitContentNode>[0]['node'] {
  const program = parseTOML(source,);
  const [first] = program.body[0].body;
  if ((first === undefined) || (first.type !== 'TOMLKeyValue')) {
    throw new Error('Expected a parsed top-level key-value assignment',);
  }
  return first.value;
}

await describe({
  name: 'value nesting depth limit',
  children: [
    it({
      name: 'parses and round-trips arrays and inline tables nested to the limit',
      fn: async () => {
        const arrays = nestedArraysSource(MAX_VALUE_DEPTH,);
        expect(tomlStringify({ edit: parseTomlEdit({ source: arrays, },), },),).toBe(arrays,);

        const inlineTables = nestedInlineTablesSource(MAX_VALUE_DEPTH,);
        expect(tomlStringify({ edit: parseTomlEdit({ source: inlineTables, },), },),)
          .toBe(inlineTables,);
      },
    },),

    it({
      name: 'rejects an array document nested one past the limit with a clear package error',
      fn: async () => {
        expect(() => parseTomlEdit({
          source: nestedArraysSource(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(TomlEditError,);
        expect(() => parseTomlEdit({
          source: nestedArraysSource(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(`nesting depth exceeds the maximum of ${String(MAX_VALUE_DEPTH,)}`,);
      },
    },),

    it({
      name: 'rejects an inline-table document nested one past the limit with a clear package error',
      fn: async () => {
        expect(() => parseTomlEdit({
          source: nestedInlineTablesSource(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(TomlEditError,);
        expect(() => parseTomlEdit({
          source: nestedInlineTablesSource(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(`nesting depth exceeds the maximum of ${String(MAX_VALUE_DEPTH,)}`,);
      },
    },),

    it({
      name: 'accepts JavaScript arrays and objects set to the limit and refuses one past it',
      fn: async () => {
        const base = emptyTomlEdit();
        expect(() => tomlSet({
          edit: base,
          path: ['deep',],
          value: nestedArrayValue(MAX_VALUE_DEPTH,),
        },),).not.toThrow();
        expect(() => tomlSet({
          edit: base,
          path: ['deep',],
          value: nestedObjectValue(MAX_VALUE_DEPTH,),
        },),).not.toThrow();
        expect(() => tomlSet({
          edit: base,
          path: ['deep',],
          value: nestedArrayValue(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(TomlEditError,);
        expect(() => tomlSet({
          edit: base,
          path: ['deep',],
          value: nestedObjectValue(MAX_VALUE_DEPTH + 1,),
        },),).toThrow(TomlEditError,);
      },
    },),

    it({
      name: 'refuses JavaScript values encoded one past the limit',
      fn: async () => {
        const options = emptyTomlEdit().canonical;
        expect(() => _jsValueToTomlText({
          input: nestedArrayValue(MAX_VALUE_DEPTH,),
          options,
        },),).not.toThrow();
        expect(() => _jsValueToTomlText({
          input: nestedObjectValue(MAX_VALUE_DEPTH,),
          options,
        },),).not.toThrow();
        expect(() => _jsValueToTomlText({
          input: nestedArrayValue(MAX_VALUE_DEPTH + 1,),
          options,
        },),).toThrow(TomlEditError,);
        expect(() => _jsValueToTomlText({
          input: nestedObjectValue(MAX_VALUE_DEPTH + 1,),
          options,
        },),).toThrow(TomlEditError,);
      },
    },),

    it({
      name: 'refuses to materialize or emit a state carrying a value one past the limit',
      fn: async () => {
        const atLimit = parseTomlEdit({
          source: nestedArraysSource(MAX_VALUE_DEPTH,),
        },);
        expect(() => _materializeDocument({ edit: atLimit, },),).not.toThrow();
        const blocks = atLimit.blocks.map(function wrapValue(block,) {
          if (block.kind !== 'keyvalue') return block;
          const wrapped: typeof block = {
            ...block,
            value: {
              kind: 'array',
              elements: [block.value,],
              origin: { kind: 'synthetic', },
            },
          };
          return wrapped;
        },);
        const overLimit: TomlEditState = {
          ...atLimit,
          blocks,
        };
        expect(() => _materializeDocument({ edit: overLimit, },),).toThrow(TomlEditError,);
        expect(() => tomlStringify({ edit: overLimit, },),).toThrow(TomlEditError,);
      },
    },),

    it({
      name: 'refuses an AST value node nested one past the limit in the emitter seam',
      fn: async () => {
        const options = emptyTomlEdit().canonical;
        expect(() => _emitContentNode({
          node: firstValueNode(nestedArraysSource(MAX_VALUE_DEPTH,),),
          options,
        },),).not.toThrow();
        expect(() => _emitContentNode({
          node: firstValueNode(nestedArraysSource(MAX_VALUE_DEPTH + 1,),),
          options,
        },),).toThrow(TomlEditError,);
        expect(() => _emitContentNode({
          node: firstValueNode(nestedInlineTablesSource(MAX_VALUE_DEPTH + 1,),),
          options,
        },),).toThrow(TomlEditError,);
      },
    },),
  ],
},);
