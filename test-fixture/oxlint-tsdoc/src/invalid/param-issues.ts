// Fixture: parameter documentation violations.
// Expected violations:
//   tsdoc(check-param-names): mismatched param name
//   tsdoc(require-param): missing @param tags
//   tsdoc(require-param-name): @param without a name
//   tsdoc(require-param-description): @param without description
//   tsdoc(valid-types): @param with the missing name leaves the hyphen as its first token

/**
 @param x - wrong name
 */
function mismatchedParam(value: string,): void {}

/**
 Adds numbers.
 */
function missingAllParams(a: number, b: number,): void {}

/**
 @param a - first
 */
function missingSecondParam(a: number, b: number,): void {}

/**
 @param name
 */
function paramWithoutDescription(name: string,): void {}

/**
 @param - a description with no parameter name
 */
function paramWithoutName(value: string,): void {}

export {};
