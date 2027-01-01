/**
 Reads the Remove-Item parameter table and resolves one written name.

 A parameter PowerShell accepts by an unambiguous prefix resolves to the parameter
 it shortens, so `-Rec` is `-Recurse` and `-Exc` is `-Exclude`. A name that matches
 no parameter or more than one leaves the caller to leave that whole command alone.

 @module
 */

//region Constants

/**
 Default PowerShell names and aliases of `Remove-Item`, lower-cased.
 */
const REMOVE_ITEM_NAMES: ReadonlySet<string> = new Set([
  'remove-item',
  'ri',
  'del',
  'erase',
  'rd',
]);

/**
 Remove-Item switch parameters that take no value, without their dashes, lower-cased.
 */
const REMOVE_ITEM_SWITCH_PARAMETERS: readonly string[] = [
  'confirm',
  'debug',
  'force',
  'recurse',
  'verbose',
  'whatif',
];

/**
 Remove-Item aliases that name a deleted path, lower-cased.
 */
const REMOVE_ITEM_PATH_PARAMETER_ALIASES: readonly string[] = [
  'lp',
];

/**
 Remove-Item parameters whose next word is a path the command deletes, without their dashes.
 */
const REMOVE_ITEM_PATH_PARAMETERS: readonly string[] = [
  'literalpath',
  'path',
];

/**
 Remove-Item parameters whose next word is a value but not a path to delete, without their dashes.
 */
const REMOVE_ITEM_VALUE_PARAMETERS: readonly string[] = [
  'credential',
  'erroraction',
  'errorvariable',
  'exclude',
  'filter',
  'include',
  'informationaction',
  'informationvariable',
  'outbuffer',
  'outvariable',
  'pipelinevariable',
  'progressaction',
  'stream',
  'warningaction',
  'warningvariable',
];

/**
 Every Remove-Item parameter name this table knows, for unambiguous prefix matching.
 */
const REMOVE_ITEM_PARAMETER_NAMES: readonly string[] = [
  ...REMOVE_ITEM_SWITCH_PARAMETERS,
  ...REMOVE_ITEM_PATH_PARAMETERS,
  ...REMOVE_ITEM_VALUE_PARAMETERS,
  ...REMOVE_ITEM_PATH_PARAMETER_ALIASES,
];

/**
 Sentinel returned when a parameter name matches no known PowerShell parameter.
 */
const NO_REMOVE_ITEM_PARAMETER: unique symbol = Symbol('an option matched nothing this table recognizes',);

//endregion Constants

//region Types

/**
 What one Remove-Item parameter name selects.
 */
type RemoveItemParameter =
  | {
    /**
     A switch that takes no value.
     */
    readonly kind: 'switch';
  }
    | {
    /**
     A parameter that takes a value.
     */
      readonly kind: 'value';
    /**
     Whether its value names a deleted path.
     */
      readonly isPath: boolean;
    };

//endregion Types

//region Reads

/**
 Resolves one Remove-Item parameter name, including an unambiguous shortened prefix.

 @param rawName - parameter name without its leading dash, lower-cased

 @returns what the parameter selects, or the sentinel when the table does not know it

 @example
 ```ts
 resolveRemoveItemParameter('rec'); // switch
 resolveRemoveItemParameter('exc'); // value, not a path
 ```
 */
function resolveRemoveItemParameter(rawName: string,): RemoveItemParameter | typeof NO_REMOVE_ITEM_PARAMETER {
  if (rawName.length === 0)
    return NO_REMOVE_ITEM_PARAMETER;
  if (REMOVE_ITEM_SWITCH_PARAMETERS.includes(rawName,))
    return { kind: 'switch', };
  if (REMOVE_ITEM_PATH_PARAMETER_ALIASES.includes(rawName,)
    || REMOVE_ITEM_PATH_PARAMETERS.includes(rawName,))
    return {
      kind: 'value',
      isPath: true,
    };
  if (REMOVE_ITEM_VALUE_PARAMETERS.includes(rawName,))
    return {
      kind: 'value',
      isPath: false,
    };
  /**
   Known parameter names that start with the written prefix.
   */
  const matches = REMOVE_ITEM_PARAMETER_NAMES
    .filter(function startsWithPrefix(name,): boolean {
      return name.startsWith(rawName,);
    },);
  if (matches.length !== 1)
    return NO_REMOVE_ITEM_PARAMETER;
  /**
   The one parameter name the prefix resolved to.
   */
  const matched = matches[0] ?? '';
  if (REMOVE_ITEM_SWITCH_PARAMETERS.includes(matched,))
    return { kind: 'switch', };
  return {
    kind: 'value',
    isPath: REMOVE_ITEM_PATH_PARAMETERS.includes(matched,)
      || REMOVE_ITEM_PATH_PARAMETER_ALIASES.includes(matched,),
  };
}

//endregion Reads

export {
  NO_REMOVE_ITEM_PARAMETER,
  REMOVE_ITEM_NAMES,
  resolveRemoveItemParameter,
};
export type { RemoveItemParameter, };
