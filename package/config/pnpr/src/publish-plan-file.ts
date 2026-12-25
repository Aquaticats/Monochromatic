import {
  fieldOf,
  isJsonRecord,
} from './json-shape.ts';

//region The plan the publish workflow's jobs share

/**
 One version the plan job found missing from the registry.
 */
export type PlannedVersion = {
  /**
   Package name.
   */
  readonly name: string;
  /**
   Repository-relative package directory.
   */
  readonly folder: string;
  /**
   Manifest version to publish.
   */
  readonly version: string;
};

/**
 Error for a plan that is not the plan job's output.
 */
export class PublishPlanShapeError extends Error {
  /**
   Creates the error naming what was wrong.

   @param found - What the text holds instead.

   @example
   ```ts
   throw new PublishPlanShapeError('not an array');
   ```
   */
  constructor(found: string,) {
    super(`PNPR_PLAN is not the plan job's output (${found}); give it the \`plan\` output of that job`,);
    this.name = 'PublishPlanShapeError';
  }
}

/**
 Reads the plan job's output.

 @param text - JSON array of planned versions.

 @returns The planned versions.

 @throws {@link PublishPlanShapeError} when the text holds anything else.

 @example
 ```ts
 readPublishPlan('[{"name":"@monochromatic-dev/x","folder":"package/a/x","version":"1.0.0"}]');
 ```
 */
export function readPublishPlan(text: string,): readonly PlannedVersion[] {
  /**
   Parsed value, untrusted until narrowed.
   */
  const value: unknown = JSON.parse(text,);
  if (!Array.isArray(value,))
    throw new PublishPlanShapeError('not an array',);
  return value.map(function toPlanned(item: unknown,): PlannedVersion {
    /**
     The fields every planned version carries.
     */
    const [
      name,
      folder,
      version,
    ] = [
      'name',
      'folder',
      'version',
    ].map(function read(key,) {
      return fieldOf({
        value: item,
        key,
      },);
    },);
    if ((!isJsonRecord(item,)) || ((typeof name) !== 'string')
      || ((typeof folder) !== 'string')
      || ((typeof version) !== 'string'))
      throw new PublishPlanShapeError(`an entry is ${JSON.stringify(item,)}`,);
    return {
      name,
      folder,
      version,
    };
  },);
}

//endregion The plan the publish workflow's jobs share
