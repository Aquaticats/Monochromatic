/**
 Turning an EC2 Query XML answer into the JSON value the AWS CLI prints for the
 same call: the member names, lists, numbers, booleans and timestamp strings of
 the CLI's installed service model, with no field the CLI would not print.

 @module
 */

import ec2AnswerShapes from './ec2-answer-shapes.json' with { type: 'json' };

import {
  parseXmlRoot,
  type ParsedXmlElement,
} from './aws-answer-text.ts';
import { AwsCallError, } from './failure.ts';

//region Types

/**
 Scalar kinds of the EC2 model.
 */
type Ec2ScalarKind =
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
type Ec2MemberModel = {
  readonly shape: string;
  readonly tag: string;
};

/**
 One shape in the model table.
 */
type Ec2ShapeModel =
  | { readonly kind: Ec2ScalarKind }
    | {
      readonly kind: 'list';
      readonly member: string;
      readonly tag: string;
    }
    | {
      readonly kind: 'structure';
      readonly members: Readonly<Record<string, Ec2MemberModel>>;
    };

/**
 The model table shape.
 */
type Ec2Model = {
  readonly operations: Readonly<Record<string, {
    readonly root: string;
    readonly shape: string;
  }>>;
  readonly shapes: Readonly<Record<string, Ec2ShapeModel>>;
};

/**
 The four EC2 reads whose answers mvm reads directly.
 */
export type Ec2AnswerOperation =
  | 'DescribeInstanceTypes'
    | 'DescribeInstances'
    | 'DescribeRegions'
    | 'DescribeSpotPriceHistory';

//endregion Types

//region Constants

/**
 The model table, taken from `aws-cli/2.37.9` botocore `ec2/2016-11-15`.
 */
const model = ec2AnswerShapes as unknown as Ec2Model;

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
 Shape of a whole decimal integer.
 */
const INTEGER_TEXT = /^[+-]?\d+$/;

//endregion Constants

//region Helpers

/**
 Whether a shape reference names a scalar kind.

 @param name - shape reference from the table

 @returns whether it is a scalar kind

 @example
 ```ts
 isScalarKind('string'); // true
 ```
 */
function isScalarKind(name: string,): name is Ec2ScalarKind {
  return SCALAR_KINDS.has(name,);
}

/**
 The refusal for a scalar value that does not fit its kind.

 @param what - the call, as messages name it

 @param kind - scalar kind expected

 @returns the error to throw
 */
function unreadableValue(
  what: string,
  kind: Ec2ScalarKind,
): AwsCallError {
  return new AwsCallError(`aws ${what} answered a ${kind} value mvm cannot read`,);
}

/**
 Formats an XML timestamp as the CLI's JSON prints one: UTC with `+00:00`, and
 no fractional part when the instant has none.

 @param text - timestamp text of the XML answer

 @param what - the call, as messages name it

 @returns the CLI form of the timestamp

 @throws {@link AwsCallError} when the text is not a timestamp
 */
function cliTimestamp(
  text: string,
  what: string,
): string {
  /**
   Trimmed timestamp text.
   */
  const trimmed = text.trim();
  /**
   Milliseconds since the epoch, or NaN.
   */
  const milliseconds = Date.parse(trimmed,);
  if (!Number.isFinite(milliseconds,))
    throw unreadableValue(
      what,
      'timestamp',
    );
  /**
   UTC instant with millisecond digits.
   */
  const iso = new Date(milliseconds,)
    .toISOString();
  /**
   Fractional digits the XML wrote, when any.
   */
  const fractionMatch = /\.(\d+)/.exec(trimmed,);
  /**
   Fraction of a second in the CLI's six-digit microsecond form, empty when zero.
   */
  const fraction = (fractionMatch === null)
    ? ''
    : (() => {
      /**
       Up to six fractional digits padded to six.
       */
      const six = fractionMatch[1]!
        .slice(
        0,
        6,
      )
        .padEnd(
          6,
          '0',
        );
      return (six === '000000') ? '' : `.${six}`;
    })();
  return `${iso.slice(
    0,
    19,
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
function scalarValue(
  kind: Ec2ScalarKind,
  text: string,
  what: string,
): unknown {
  switch (kind) {
    case 'blob':
    case 'string':
      return text;
    case 'boolean':
      return text === 'true';
    case 'integer':
    case 'long': {
      /**
       Trimmed integer text.
       */
      const trimmed = text.trim();
      if (!INTEGER_TEXT.test(trimmed,))
        throw unreadableValue(
          what,
          kind,
        );
      return Number.parseInt(
        trimmed,
        10,
      );
    }
    case 'double':
    case 'float': {
      /**
       Trimmed decimal text.
       */
      const trimmed = text.trim();
      /**
       Parsed number.
       */
      const value = ((trimmed === '') ? Number.NaN : Number(trimmed,));
      if (!Number.isFinite(value,))
        throw unreadableValue(
          what,
          kind,
        );
      return value;
    }
    case 'timestamp':
      return cliTimestamp(
        text,
        what,
      );
  }
  throw unreadableValue(
    what,
    kind,
  );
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
function parseScalar(
  kind: Ec2ScalarKind,
  element: ParsedXmlElement,
  what: string,
): unknown {
  return scalarValue(
    kind,
    element.text,
    what,
  );
}

/**
 Parses an element as one shape.

 @param shapeName - scalar kind or the name of one shape in the table

 @param element - XML element carrying the value

 @param what - the call, as messages name it

 @returns the CLI JSON value

 @throws {@link AwsCallError} when the shape or value cannot be read
 */
function parseShape(
  shapeName: string,
  element: ParsedXmlElement,
  what: string,
): unknown {
  if (isScalarKind(shapeName,))
    return parseScalar(
      shapeName,
      element,
      what,
    );
  /**
   Shape definition the name refers to.
   */
  const shape = model.shapes[shapeName];
  if (shape === undefined)
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  if (shape.kind === 'list') {
    // The CLI's XML parser takes every child element of a list wrapper as an
    // item, whatever its tag: most wrappers hold `item`, some hold `member`.
    return element.children
      .map(function parseItem(item,) {
      return parseShape(
        shape.member,
        item,
        what,
      );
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
      if (child === undefined)
        continue;
      out[memberName] = parseShape(
        member.shape,
        child,
        what,
      );
    }
    return out;
  }
  return parseScalar(
    shape.kind,
    element,
    what,
  );
}

/**
 Reads one EC2 Query answer into the JSON value the AWS CLI prints for it.

 @param operation - the EC2 operation whose answer this is

 @param text - response body

 @param what - the call, as messages name it

 @returns the CLI's JSON value

 @throws {@link AwsCallError} when the body is not the expected XML answer

 @example
 ```ts
 const answer = parseEc2Answer({ operation: 'DescribeRegions', text, what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export function parseEc2Answer({
  operation,
  text,
  what,
}: {
  readonly operation: Ec2AnswerOperation;
  readonly text: string;
  readonly what: string;
},): unknown {
  /**
   Operation's root element and output shape in the model table.
   */
  const definition = model.operations[operation];
  if (definition === undefined)
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  /**
   Root element of the parsed body.
   */
  const root = parseXmlRoot(
    text,
    what,
  );
  if (root.tag !== definition.root)
    throw new AwsCallError(`aws ${what} printed something that is not XML`,);
  return parseShape(
    definition.shape,
    root,
    what,
  );
}

//endregion Parsing
