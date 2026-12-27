/**
 Turning an Amazon Query XML answer into the JSON value the AWS CLI prints for
 the same call: the member names, lists, numbers, booleans and timestamp
 strings of the CLI's installed service model, with no field the CLI would not
 print.

 EC2, IAM and STS all answer the Query protocol in XML; each has its own model
 table taken from `aws-cli/2.37.9` botocore.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import ec2AnswerShapes from './ec2-answer-shapes.json' with { type: 'json' };
import iamAnswerShapes from './iam-answer-shapes.json' with { type: 'json' };
import stsAnswerShapes from './sts-answer-shapes.json' with { type: 'json' };

import {
  parseXmlRoot,
  type ParsedXmlElement,
} from './aws-answer-text.ts';
import { AwsCallError, } from './failure.ts';

//region Types

/**
 Amazon services whose Query answers mvm reads directly.
 */
export type QueryAnswerService = 'ec2' | 'iam' | 'sts';

/**
 Scalar kinds of a Query model.
 */
type QueryScalarKind =
  | 'blob'
    | 'boolean'
    | 'double'
    | 'float'
    | 'integer'
    | 'long'
    | 'string'
    | 'timestamp';

/**
 One structure member in the model table.
 */
type QueryMemberModel = {
  readonly shape: string;
  readonly tag: string;
};

/**
 One shape in the model table.
 */
type QueryShapeModel =
  | { readonly kind: QueryScalarKind }
    | {
      readonly kind: 'list';
      readonly member: string;
      readonly tag: string;
    }
    | {
      readonly kind: 'structure';
      readonly members: Readonly<Record<string, QueryMemberModel>>;
    };

/**
 One operation's root element, result wrapper and output shape.
 */
type QueryOperationModel = {
  readonly root: string;
  readonly shape: string | null;
  readonly resultWrapper?: string;
};

/**
 The model table shape.
 */
type QueryModel = {
  readonly operations: Readonly<Record<string, QueryOperationModel>>;
  readonly shapes: Readonly<Record<string, QueryShapeModel>>;
};

//endregion Types

//region Constants

/**
 Whether an imported value has the two top-level maps the model table needs.

 @param value - imported JSON value

 @returns whether it has the shape of the model table
 */
function isQueryModel(value: unknown,): value is QueryModel {
  return isRecord(value,)
    && isRecord(value.operations,)
    && isRecord(value.shapes,);
}

/**
 Model table of each service, taken from `aws-cli/2.37.9` botocore
 `ec2/2016-11-15`, `iam/2010-05-08` and `sts/2011-06-15`.
 */
const MODELS: Readonly<Record<QueryAnswerService, QueryModel>> = {
  ec2: isQueryModel(ec2AnswerShapes,) ? ec2AnswerShapes : { operations: {}, shapes: {}, },
  iam: isQueryModel(iamAnswerShapes,) ? iamAnswerShapes : { operations: {}, shapes: {}, },
  sts: isQueryModel(stsAnswerShapes,) ? stsAnswerShapes : { operations: {}, shapes: {}, },
};

/**
 Scalar kind names the model table uses in place of a shape reference.
 */
const SCALAR_KINDS: ReadonlySet<string> = new Set([
  'blob',
  'boolean',
  'double',
  'float',
  'integer',
  'long',
  'string',
  'timestamp',
],);

/**
 Fractional digits the CLI prints for a timestamp.
 */
const MICROSECOND_DIGITS = 6;

/**
 Fractional digits meaning a whole second.
 */
const ZERO_MICROSECONDS = '000000';

/**
 Position where the date and time end in an ISO timestamp.
 */
const ISO_UTC_END_INDEX = 19;

//endregion Constants

//region Helpers

/**
 Whether a shape reference names a scalar kind.

 @param name - shape reference from the table

 @returns whether it is a scalar kind
 */
function isScalarKind(name: string,): name is QueryScalarKind {
  return SCALAR_KINDS.has(name,);
}

/**
 The refusal for a scalar value that does not fit its kind.

 @param kind - scalar kind expected

 @param what - the call, as messages name it

 @returns the error to throw
 */
function unreadableValue({
  kind,
  what,
}: {
  readonly kind: QueryScalarKind;
  readonly what: string;
},): AwsCallError {
  return new AwsCallError(`aws ${what} answered a ${kind} value mvm cannot read`,);
}

/**
 Whether trimmed text is a decimal integer.

 @param text - trimmed scalar text

 @returns whether it holds an optional sign and digits only
 */
function isIntegerText(text: string,): boolean {
  if (text === '') {
    return false;
  }
  /**
   First digit position after an optional sign.
   */
  const start = ((text.startsWith('+')) || (text.startsWith('-'))) ? 1 : 0;
  if (start === text.length) {
    return false;
  }
  for (let index = start; index < text.length; index += 1) {
    /**
     Character at this digit position.
     */
    const digit = text.charAt(index,);
    if ((digit < '0') || (digit > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Leading digits of timestamp text after the decimal point.

 @param text - timestamp text

 @returns fractional digits the instant wrote, empty when none
 */
function fractionalDigitsOf(text: string,): string {
  /**
   Where the fractional part starts.
   */
  const dot = text.indexOf('.',);
  if (dot === (-1)) {
    return '';
  }
  /**
   Fractional digits collected so far.
   */
  const digits: string[] = [];
  for (let index = dot + 1; index < text.length; index += 1) {
    /**
     Character at this digit position.
     */
    const digit = text.charAt(index,);
    if ((digit < '0') || (digit > '9')) {
      break;
    }
    digits.push(digit,);
  }
  return digits.join('',);
}

/**
 Formats an XML timestamp as the CLI's JSON prints one: UTC with `+00:00`, and
 no fractional part when the instant has none.

 @param text - timestamp text of the XML answer

 @param what - the call, as messages name it

 @returns the CLI form of the timestamp

 @throws {@link AwsCallError} when the text is not a timestamp
 */
function cliTimestamp({
  text,
  what,
}: {
  readonly text: string;
  readonly what: string;
},): string {
  /**
   Trimmed timestamp text.
   */
  const trimmed = text.trim();
  /**
   Milliseconds since the epoch, or NaN.
   */
  const milliseconds = Date.parse(trimmed,);
  if (!Number.isFinite(milliseconds,)) {
    throw unreadableValue({
      kind: 'timestamp',
      what,
    },);
  }
  /**
   UTC instant with millisecond digits.
   */
  const iso = new Date(milliseconds,)
    .toISOString();
  /**
   Fractional digits the XML wrote, padded to the CLI's six digits.
   */
  const six = fractionalDigitsOf(trimmed,)
    .slice(
    0,
    MICROSECOND_DIGITS,
    )
    .padEnd(
    MICROSECOND_DIGITS,
    '0',
    );
  /**
   Fraction of a second in the CLI's form, empty when zero.
   */
  const fraction = (six === ZERO_MICROSECONDS) ? '' : `.${six}`;
  return `${iso.slice(
    0,
    ISO_UTC_END_INDEX,
  )}${fraction}+00:00`;
}

/**
 Converts one scalar XML text value to the CLI's JSON value of that kind.

 @param kind - scalar kind

 @param text - element text

 @param what - the call, as messages name it

 @returns the value

 @throws {@link AwsCallError} when the text does not fit the kind
 */
function scalarValue({
  kind,
  text,
  what,
}: {
  readonly kind: QueryScalarKind;
  readonly text: string;
  readonly what: string;
},): unknown {
  if ((kind === 'blob') || (kind === 'string')) {
    return text;
  }
  if (kind === 'boolean') {
    return text === 'true';
  }
  if ((kind === 'integer') || (kind === 'long')) {
    /**
     Trimmed integer text.
     */
    const trimmed = text.trim();
    if (!isIntegerText(trimmed,)) {
      throw unreadableValue({
        kind,
        what,
      },);
    }
    return Math.trunc(Number(trimmed,),);
  }
  if ((kind === 'double') || (kind === 'float')) {
    /**
     Trimmed decimal text.
     */
    const trimmed = text.trim();
    /**
     Parsed number.
     */
    const value = ((trimmed === '') ? Number.NaN : Number(trimmed,));
    if (!Number.isFinite(value,)) {
      throw unreadableValue({
        kind,
        what,
      },);
    }
    return value;
  }
  if (kind === 'timestamp') {
    return cliTimestamp({
      text,
      what,
    },);
  }
  throw unreadableValue({
    kind,
    what,
  },);
}

//endregion Helpers

//region Parsing

/**
 Parses one value of a scalar kind from an element.

 @param kind - scalar kind

 @param element - XML element

 @param what - the call, as messages name it

 @returns the value

 @throws {@link AwsCallError} when the text does not fit the kind
 */
function parseScalar({
  element,
  kind,
  what,
}: {
  readonly element: ParsedXmlElement;
  readonly kind: QueryScalarKind;
  readonly what: string;
},): unknown {
  return scalarValue({
    kind,
    text: element.text,
    what,
  },);
}

/**
 Parses an element as one shape.

 @param model - model table of the service

 @param shapeName - scalar kind or the name of one shape in the table

 @param element - XML element carrying the value

 @param what - the call, as messages name it

 @returns the CLI JSON value

 @throws {@link AwsCallError} when the shape or value cannot be read
 */
function parseShape({
  element,
  model,
  shapeName,
  what,
}: {
  readonly element: ParsedXmlElement;
  readonly model: QueryModel;
  readonly shapeName: string;
  readonly what: string;
},): unknown {
  if (isScalarKind(shapeName,)) {
    return parseScalar({
      element,
      kind: shapeName,
      what,
    },);
  }
  /**
   Shape definition the name refers to.
   */
  const shape = model.shapes[shapeName];
  if (shape === undefined) {
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  }
  if (shape.kind === 'list') {
    // The CLI's XML parser takes every child element of a list wrapper as an
    // item, whatever its tag: most wrappers hold `item`, some hold `member`.
    return element.children
      .map(function parseItem(item,) {
        return parseShape({
          element: item,
          model,
          shapeName: shape.member,
          what,
        },);
      },);
  }
  if (shape.kind === 'structure') {
    /**
     Object built member by member.
     */
    const out: Record<string, unknown> = {};
    for (const [
      memberName,
      member,
    ] of Object.entries(shape.members,)) {
      /**
       Child element carrying this member, when the reply has one.
       */
      const child = element.children
        .find(function sameTag(candidate,) {
          return candidate.tag === member.tag;
        },);
      if (child === undefined) {
        continue;
      }
      out[memberName] = parseShape({
        element: child,
        model,
        shapeName: member.shape,
        what,
      },);
    }
    return out;
  }
  return parseScalar({
    element,
    kind: shape.kind,
    what,
  },);
}

/**
 Reads one Query answer into the JSON value the AWS CLI prints for it.

 @param operation - the operation whose answer this is

 @param service - Amazon service that answered

 @param text - response body

 @param what - the call, as messages name it

 @returns the CLI's JSON value

 @throws {@link AwsCallError} when the body is not the expected XML answer

 @example
 ```ts
 const answer = parseQueryAnswer({ operation: 'DescribeRegions', service: 'ec2', text, what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export function parseQueryAnswer({
  operation,
  service,
  text,
  what,
}: {
  readonly operation: string;
  readonly service: QueryAnswerService;
  readonly text: string;
  readonly what: string;
},): unknown {
  /**
   Model table of the service that answered.
   */
  const model = MODELS[service];
  /**
   Operation's root element and output shape in the model table.
   */
  const definition = model.operations[operation];
  if (definition === undefined) {
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  }
  /**
   Root element of the parsed body.
   */
  const root = parseXmlRoot({
    what,
    xml: text,
  },);
  if (root.tag !== definition.root) {
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  }
  /**
   Element the output shape is read from: the result wrapper when the service
   puts one under the root, otherwise the root itself.
   */
  const start = (definition.resultWrapper === undefined)
    ? root
    : root.children
      .find(function sameTag(candidate,) {
        return candidate.tag === definition.resultWrapper;
      },);
  if (start === undefined) {
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  }
  if (definition.shape === null) {
    return {};
  }
  return parseShape({
    element: start,
    model,
    shapeName: definition.shape,
    what,
  },);
}

//endregion Parsing
