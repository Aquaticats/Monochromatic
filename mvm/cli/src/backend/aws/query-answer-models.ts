/**
 The Query XML model tables and scalar names shared by the parser.

 EC2, IAM and STS all answer the Query protocol in XML; each has its own model
 table taken from `aws-cli/2.37.9` botocore.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import ec2AnswerShapes from './ec2-answer-shapes.json' with { type: 'json' };
import iamAnswerShapes from './iam-answer-shapes.json' with { type: 'json' };
import stsAnswerShapes from './sts-answer-shapes.json' with { type: 'json' };

//region Types

/**
 Amazon services whose Query answers mvm reads directly.
 */
export type QueryAnswerService = 'ec2' | 'iam' | 'sts';

/**
 Scalar kinds of a Query model.
 */
export type QueryScalarKind =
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
export type QueryMemberModel = {
  readonly shape: string;
  readonly tag: string;
};

/**
 One shape in the model table.
 */
export type QueryShapeModel =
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
export type QueryOperationModel = {
  readonly root: string;
  readonly shape?: string;
  readonly resultWrapper?: string;
};

/**
 The model table shape.
 */
export type QueryModel = {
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
export const MODELS: Readonly<Record<QueryAnswerService, QueryModel>> = {
  ec2: isQueryModel(ec2AnswerShapes,)
    ? ec2AnswerShapes
    : {
      operations: {},
      shapes: {},
    },
  iam: isQueryModel(iamAnswerShapes,)
    ? iamAnswerShapes
    : {
      operations: {},
      shapes: {},
    },
  sts: isQueryModel(stsAnswerShapes,)
    ? stsAnswerShapes
    : {
      operations: {},
      shapes: {},
    },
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
 Whether a shape reference names a scalar kind.

 @param name - shape reference from the table

 @returns whether it is a scalar kind

 @example
 ```ts
 isScalarKind('string'); // true
 ```
 */
export function isScalarKind(name: string,): name is QueryScalarKind {
  return SCALAR_KINDS.has(name,);
}

//endregion Constants
