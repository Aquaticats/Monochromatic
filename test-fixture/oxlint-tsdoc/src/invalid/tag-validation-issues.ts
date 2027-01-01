// Fixture: tag name and type annotation violations.
// Expected violations:
//   tsdoc(check-tag-names): JSDoc-only and unknown tags
//   tsdoc(check-access): conflicting access modifiers
//   tsdoc(no-types): JSDoc-style {Type} annotations
//   tsdoc(require-returns): missing @returns on a value-returning function
//   tsdoc(tag-lines): missing blank line before @internal
//   tsdoc(valid-types): @param tag missing hyphen, empty inline tag, unclosed inline tag
//   tsdoc(check-param-names): malformed @param name does not match parameter name
//   tsdoc(require-param): malformed @param leaves parameter undocumented

/**
 @type {string}
 */
const jsdocTypeTag = 'hello';

/**
 @typedef {object} Options
 */
type JsdocTypedefTag = { debug: boolean; };

/**
 @return value
 */
function jsdocReturnTag(): number {
  return 1;
}

/**
 @foobar unknown
 */
function unknownTag(): void {}

/**
 Confusing access.
 
 @public
 @internal
 */
function conflictingAccess(): void {}

/**
 @param {string} name - with type
 */
function jsdocTypeAnnotation(name: string,): void {}

/**
 @returns {number} the result
 */
function jsdocReturnType(): number {
  return 1;
}

/**
 Mentions an empty inline tag {@link}.
 */
function emptyInlineTag(): void {}

/**
 Mentions an unclosed inline tag {@link Foo.
 */
function unclosedInlineTag(): void {}

export {};
