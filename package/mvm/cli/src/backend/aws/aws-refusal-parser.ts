/**
 Reading Amazon's error code and message from an XML or JSON refusal body, the
 way the CLI's own parser reads them, without repeating the body in any log.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  parseXmlRoot,
  type ParsedXmlElement,
} from './aws-answer-text.ts';
import type { AwsAnswerProtocol, } from './aws-request-types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel returned when no error element exists.
 */
const NO_ELEMENT: unique symbol = Symbol('missing error element in refusal body');

//region Shape

/**
 The code and message of one refusal.
 */
export type AwsRefusalWords = {
  readonly code: string;
  readonly message: string;
};

//endregion Shape

//region XML

/**
 Finds the first element with one tag in a bounded walk.

 @param root - element to search

 @param tag - tag looked for

 @returns the element, or {@link NO_ELEMENT}
 */
function firstElementNamed({
  root,
  tag,
}: {
  readonly root: ParsedXmlElement;
  readonly tag: string;
},): ParsedXmlElement | typeof NO_ELEMENT {
  /**
   Elements still to look at.
   */
  const stack: ParsedXmlElement[] = [root,];
  while (stack.length > 0) {
    /**
     Element at the front of the walk.
     */
    const current = stack.pop();
    if (current === undefined) {
      break;
    }
    if (current.tag === tag) {
      return current;
    }
    for (const child of current.children) {
      stack.push(child,);
    }
  }
  return NO_ELEMENT;
}

/**
 Text of one child element, by its tag.

 @param parent - element holding the child

 @param tags - child tags to try in order

 @returns the text, or empty text
 */
function childText({
  parent,
  tags,
}: {
  readonly parent: ParsedXmlElement;
  readonly tags: readonly string[];
},): string {
  for (const tag of tags) {
    /**
     Child element of that tag.
     */
    const child = parent.children
      .find(function sameTag(candidate,) {
        return candidate.tag === tag;
      },);
    if (child !== undefined) {
      return child.text;
    }
  }
  return '';
}

/**
 Reads code and message from a Query XML refusal body.

 @param body - response body

 @returns the words, empty when the body holds no error element
 */
function xmlRefusalWords(body: string,): AwsRefusalWords {
  try {
    /**
     Root element of the error document.
     */
    const root = parseXmlRoot({
      what: 'refusal body',
      xml: body,
    },);
    /**
     Error element, or the root itself when it is one.
     */
    const error = (root.tag === 'Error')
      ? root
      : firstElementNamed({
        root,
        tag: 'Error',
      },);
    if (error === NO_ELEMENT) {
      return {
        code: '',
        message: '',
      };
    }
    return {
      code: childText({
        parent: error,
        tags: [
          'Code',
          'code',
        ],
      },),
      message: childText({
        parent: error,
        tags: [
          'Message',
          'message',
        ],
      },),
    };
  }
  catch (error: unknown) {
    // The message names only the tag and position, not the body.
    // Fast XML parser failures name only the tag and position, not the body.
    l.debug(`an XML refusal body could not be parsed: ${caughtValueText(error,)}`,);
    return {
      code: '',
      message: '',
    };
  }
}

//endregion XML

//region JSON

/**
 Code after the CLI's colon and `#` rewriting.

 @param rawCode - code the body carries

 @param status - HTTP status fallback

 @returns the rewritten code
 */
function shortCode({
  rawCode,
  status,
}: {
  readonly rawCode?: string;
  readonly status: number;
},): string {
  /**
   Code before any colon or hash suffix is removed.
   */
  const base = rawCode ?? String(status,);
  /**
   Code before the first colon, or the whole code.
   */
  const colon = base.indexOf(':',);
  /**
   Code after removing a colon suffix.
   */
  const beforeColon = (colon === (-1)) ? base : base.slice(
    0,
    colon
  );
  /**
   Where the CLI keeps the part after a hash.
   */
  const hash = beforeColon.lastIndexOf('#',);
  return (hash === (-1)) ? beforeColon : beforeColon.slice(hash + 1,);
}

/**
 Reads code and message from a JSON refusal body, taking the part after `#`
 and before `:` as the CLI's parser does.

 @param body - response body

 @param status - HTTP status, the code the CLI falls back to when no `__type` stands

 @returns the words
 */
function jsonRefusalWords({
  body,
  headerCode,
  status,
}: {
  readonly body: string;
  readonly headerCode?: string;
  readonly status: number;
},): AwsRefusalWords {
  try {
    /**
     Parsed JSON value.
     */
    const parsed: unknown = JSON.parse(body,);
    if (!isRecord(parsed,)) {
      return {
        code: String(status,),
        message: '',
      };
    }
    /**
     Raw code the body carries, when any.
     */
    const rawCode = ((typeof parsed.__type) === 'string')
      ? parsed.__type
      : (((typeof parsed.code) === 'string')
        ? parsed.code
        : (((typeof parsed.Code) === 'string') ? parsed.Code : undefined));
    /**
     Message the body carries, when any.
     */
    const message = ((typeof parsed.message) === 'string')
      ? parsed.message
      : (((typeof parsed.Message) === 'string') ? parsed.Message : '');
    /**
     Code of the answer, preferring the error-type header a REST-JSON service sends.
     */
    const chosen = ((headerCode === undefined) || (headerCode === '')) ? rawCode : headerCode;
    return {
      code: shortCode({
        ...((chosen === undefined) ? {} : { rawCode: chosen, }),
        status,
      },),
      message,
    };
  }
  catch (error: unknown) {
    // The message may quote the body, which can hold identifiers, so only its class is logged.
    /**
     Class name of the parse failure.
     */
    const kind = Error.isError(error,) ? error.name : 'parse failure';
    l.debug(`a JSON refusal body could not be parsed: ${kind}`,);
    return {
      code: String(status,),
      message: '',
    };
  }
}

//endregion JSON

/**
 Reads Amazon's error code and message out of one refusal body.

 @param body - response body

 @param protocol - `query` for XML and `json` for JSON services

 @param status - HTTP status of the answer

 @returns the code and message

 @example
 ```ts
 refusalWords({ body: '{"__type":"ThrottlingException","message":"Rate exceeded"}', protocol: 'json', status: 400 });
 ```
 */
export function refusalWords({
  body,
  headerCode,
  protocol,
  status,
}: {
  readonly body: string;
  readonly headerCode?: string;
  readonly protocol: AwsAnswerProtocol;
  readonly status: number;
},): AwsRefusalWords {
  return (protocol === 'query')
    ? xmlRefusalWords(body,)
    : jsonRefusalWords({
      body,
      ...((headerCode === undefined) ? {} : { headerCode, }),
      status,
    },);
}
