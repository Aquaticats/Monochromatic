// Guard-inspection cases that are stale today, by inspection script, with only their case names.
// The check in inspect-guard-cases.test.ts is red for a stale case missing here and for a listed case that was mended.
/**
 Cases whose source anchor or named test no longer exists, grouped by the inspection script that owns them.
 */
export const staleCasesByScript: Readonly<Record<string, readonly string[]>> = {
  'inspect-language-guards.ts': [
    'hold-shows-kept-worker',
    'request-bound',
    'fence-revision-worker',
    'fence-file-worker',
    'fence-superseded-worker'
  ]
};
// A script with no stale cases is omitted; an empty list is the same as omission.
