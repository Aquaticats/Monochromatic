/**
 The deny-list every forbidden-strings scan case plants: one named rule per violation a case can place, in the scanner's own
 tail rule-file format.

 Each rule is named so an assertion says which rule fired rather than which line number matched. The name rule matches a
 whole path segment; the space and comma rules span the byte a shell would split a name at, so a name that reached the
 scanner in pieces stops matching instead of passing quietly.

 @module
 */

/**
 The rule name of the fixture's content rule.
 */
export const FIXTURE_RULE = 'ci-scope-fixture-sentinel';

/**
 The literal the fixture's content rule forbids.
 */
export const SENTINEL = 'zzq-scope-violation-sentinel';

/**
 The rule name of the fixture's pathname rule, which matches one whole name segment.
 */
export const NAME_RULE = 'ci-scope-fixture-name';

/**
 The name segment the fixture's pathname rule forbids.
 */
export const NAME_SENTINEL = 'zzqnametoken';

/**
 The rule name of the fixture rule that spans a space, so a name split there stops matching.
 */
export const SPACE_RULE = 'ci-scope-fixture-space';

/**
 The rule name of the fixture rule that spans a comma, for the same reason.
 */
export const COMMA_RULE = 'ci-scope-fixture-comma';

/**
 The committed shared appendix's path in the checkout, which the scan composes its deny-list from.

 It is the same name the real repository's appendix has, because the program reads that relative path from the checkout it
 runs in.
 */
export const APPENDIX_PATH: string = 'forbidden-strings.append.txt';

/**
 The fixture deny-list, holding one named rule per violation a case can place.
 */
export const FIXTURE_RULES: string = [
  '# Fixture deny-list for the CI scan-scope regression tests.',
  `==> ${FIXTURE_RULE} <==`,
  SENTINEL,
  `==> ${NAME_RULE} <==`,
  NAME_SENTINEL,
  `==> ${SPACE_RULE} <==`,
  'zzq name',
  `==> ${COMMA_RULE} <==`,
  'zzq,name',
  '==> ci-scope-fixture-line <==',
  'zzqline',
  '',
].join('\n',);
