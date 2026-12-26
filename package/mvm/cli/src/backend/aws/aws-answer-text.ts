/**
 Reading XML answer text with `fast-xml-parser` turned down: entities are not
 processed by the library, tag values stay text, and only the five XML
 entities and numeric character references are decoded here.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';
import {
  XMLParser,
  XMLValidator,
} from 'fast-xml-parser';
import type { ReadonlyDeep, } from 'type-fest';

import { AwsCallError, } from './failure.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Deepest element nesting a reply may have. EC2 Query replies use fewer than ten
 levels; a much deeper one is refused rather than walked without bound.
 */
const DEEPEST_ELEMENT_LEVEL = 64;

/**
 Highest Unicode code point a numeric character reference may name.
 */
const MAX_UNICODE_CODE_POINT = 1_114_111;

/**
 The five entities XML defines, by name.
 */
const NAMED_ENTITIES: Readonly<Record<string, string>> = {
  amp: '&',
  apos: '\'',
  gt: '>',
  lt: '<',
  quot: '"',
};

/**
 Nesting inside one parsed element.
 */
export type ParsedXmlElement = {
  readonly children: readonly ParsedXmlElement[];
  readonly tag: string;
  readonly text: string;
};

/**
 Options of the XML reader used for answers and refusals: a tree in document
 order, attributes ignored, no number guessing, no library entity decoding.
 */
const XML_OPTIONS = {
  ignoreAttributes: true,
  parseAttributeValue: false,
  parseTagValue: false,
  preserveOrder: true,
  processEntities: false,
  trimValues: false,
} as const;

//endregion Constants

//region Errors

/**
 The text is not the XML answer expected.

 @param what - the call, as messages name it

 @returns the error to throw
 */
function notXml(what: string,): AwsCallError {
  return new AwsCallError(`aws ${what} printed something that is not XML`,);
}

/**
 The XML holds an entity reference outside the five XML defines.

 @param what - the call, as messages name it

 @returns the error to throw
 */
function unknownEntity(what: string,): AwsCallError {
  return new AwsCallError(`aws ${what} printed something that is not XML`,);
}

//endregion Errors

//region Entities

/**
 Decodes the five XML entities and numeric character references; any other
 entity reference is refused so a document type's entity is never expanded.

 @param text - text as the library left it

 @param what - the call, as messages name it

 @returns the decoded text

 @throws {@link AwsCallError} on a reference outside the five entities and numbers

 @example
 ```ts
 decodeXmlEntities({ text: 'a &amp; b', what: 'ec2 describe-regions' });
 ```
 */
export function decodeXmlEntities({
  text,
  what,
}: {
  readonly text: string;
  readonly what: string;
},): string {
  /**
   Decoded pieces in order.
   */
  const out: string[] = [];
  /**
   Position in the text being read.
   */
  const state = { at: 0, };
  while (state.at < text.length) {
    /**
     Where the next reference opens.
     */
    const start = text.indexOf(
      '&',
      state.at,
    );
    if (start === (-1)) {
      out.push(text.slice(state.at,),);
      break;
    }
    out.push(text.slice(
      state.at,
      start,
    ),);
    /**
     Where that reference closes.
     */
    const end = text.indexOf(
      ';',
      start + 1,
    );
    if (end === (-1)) {
      throw unknownEntity(what,);
    }
    /**
     The reference's name or number.
     */
    const body = text.slice(
      start + 1,
      end,
    );
    if (body.startsWith('#',)) {
      /**
       Character code the reference names.
       */
      const code = ((body.startsWith(
        'x',
        1
      )) || (body.startsWith(
        'X',
        1
      )))
        ? Math.trunc(Number(`0x${body.slice(2,)}`,),)
        : Math.trunc(
          Number(body.slice(1,),),
        );
      if ((!Number.isInteger(code,)) || (code < 0)
        || (code > MAX_UNICODE_CODE_POINT)) {
        throw unknownEntity(what,);
      }
      out.push(String.fromCodePoint(code,),);
    }
    else {
      /**
       Text of a named entity.
       */
      const replacement = Object.hasOwn(
        NAMED_ENTITIES,
        body,
      ) ? NAMED_ENTITIES[body] : undefined;
      if (replacement === undefined) {
        throw unknownEntity(what,);
      }
      out.push(replacement,);
    }
    state.at = end + 1;
  }
  return out.join('',);
}

//endregion Entities

//region Tree

/**
 Whether an ordered node is a text node.

 @param node - one node of the ordered tree

 @returns whether it holds `#text`
 */
function isTextNode(node: ReadonlyDeep<Record<string, unknown>>,): boolean {
  return (typeof node['#text']) === 'string';
}

/**
 Whether a value is an array of unknown entries.

 @param value - value to check

 @returns whether it is an array
 */
function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

/**
 Converts one ordered node to an element.

 @param node - ordered node from the library

 @param what - the call, as messages name it

 @param level - nesting depth, counted for the bound

 @returns the element

 @throws {@link AwsCallError} when the node is not an element or is nested too deep
 */
function elementOfNode({
  level,
  node,
  what,
}: {
  readonly level: number;
  readonly node: ReadonlyDeep<Record<string, unknown>>;
  readonly what: string;
},): ParsedXmlElement {
  if (level > DEEPEST_ELEMENT_LEVEL) {
    throw notXml(what,);
  }
  /**
   Element tag of this node.
   */
  const tag = Object.keys(node,)
    .find(function notText(key,) {
      return key !== '#text';
    },);
  if (tag === undefined) {
    throw notXml(what,);
  }
  /**
   Children of the ordered node.
   */
  const orderedChildren = node[tag];
  if (!isUnknownArray(orderedChildren,)) {
    throw notXml(what,);
  }
  /**
   Child elements and direct text parsed so far.
   */
  const state = {
    children: [] as ParsedXmlElement[],
    text: '',
  };
  for (const child of orderedChildren) {
    if (!isRecord(child,)) {
      continue;
    }
    /**
     Child node as a deeply read-only record.
     */
    const record: ReadonlyDeep<Record<string, unknown>> = child;
    /**
     Direct text of this child node, when it is a text node.
     */
    const textValue = record['#text'];
    if ((typeof textValue) === 'string') {
      state.text += decodeXmlEntities({
        text: textValue,
        what,
      },);
      continue;
    }
    state.children
      .push(elementOfNode({
        level: level + 1,
        node: record,
        what,
      },),);
  }
  return {
    children: state.children,
    tag,
    text: state.text,
  };
}

/**
 Parses one XML document and returns its root element, refusing a cut-off,
 trailing or otherwise malformed document.

 @param xml - response body

 @param what - the call, as messages name it

 @returns its root element

 @throws {@link AwsCallError} when the text is not one well-formed element

 @example
 ```ts
 parseXmlRoot({ what: 'ec2 describe-regions', xml: '<DescribeRegionsResponse/>' });
 ```
 */
export function parseXmlRoot({
  what,
  xml,
}: {
  readonly what: string;
  readonly xml: string;
},): ParsedXmlElement {
  try {
    // oxlint-disable-next-line typescript/no-deprecated -- fast-xml-parser deprecates XMLValidator in favor of a separate package this task does not add; the validator still checks what its parser accepts
    if (XMLValidator.validate(xml,) !== true) {
      throw notXml(what,);
    }
    /**
     Ordered tree the library built.
     */
    const parsed: unknown = new XMLParser(XML_OPTIONS,)
      .parse(xml,);
    if (!isUnknownArray(parsed,)) {
      throw notXml(what,);
    }
    for (const node of parsed) {
      if (!isRecord(node,)) {
        continue;
      }
      /**
       Node as a deeply read-only record.
       */
      const record: ReadonlyDeep<Record<string, unknown>> = node;
      if (isTextNode(record,)) {
        continue;
      }
      /**
       Tag of this node, which is a processing instruction or declaration when
       it opens with `?` or `!`.
       */
      const tag = Object.keys(record,)
        .find(function notText(key,) {
          return key !== '#text';
        },);
      if ((tag === undefined) || tag.startsWith('?',)
        || tag.startsWith('!',)) {
        continue;
      }
      return elementOfNode({
        level: 0,
        node: record,
        what,
      },);
    }
  }
  catch (error: unknown) {
    if (error instanceof AwsCallError) {
      throw error;
    }
    // The library's message names only the tag and position; the body is never repeated.
    l.debug(`aws ${what}: the XML reader refused the body: ${caughtValueText(error,)}`,);
    throw notXml(what,);
  }
  throw notXml(what,);
}

//endregion Tree
