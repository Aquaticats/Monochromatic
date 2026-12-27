// Guard-inspection cases that are stale today, by inspection script, with only their case names.
// The check in inspect-guard-cases.test.ts is red for a stale case missing here and for a listed case that was mended.
/**
 Cases whose source anchor or named test no longer exists, grouped by the inspection script that owns them.
 */
export const staleCasesByScript: Readonly<Record<string, readonly string[]>> = {
  'inspect-language-guards.ts': [
    'hint-timeout-first',
    'hint-timeout-reload',
    'pull-timeout-reload',
    'hint-window',
    'hold-shows-kept',
    'hold-shows-kept-worker',
    'hold-newer-wins',
    'request-bound',
    'cause-reaches-reason',
    'crash-cause-reaches-reason',
    'scratch-per-process',
    'fence-revision-worker',
    'fence-file-worker',
    'fence-superseded-worker'
  ],
  'inspect-source-guards.ts': [
    'clip-edges',
    'clip-origin',
    'failed-job-freed',
    'tall-window-edge',
    'selected-ink-visual-row',
    'pass-again-after-new-width',
    'tile-heights-merged',
    'overscan-early-return',
    'empty-tail-not-a-row',
    'view-follows-visual-row',
    'reveal-measures-its-line',
    'tile-taken-by-the-step',
    'minimap-scroll-notes-bands',
    'minimap-lead-down',
    'minimap-lead-up',
    'hints-asked-lines',
    'hints-asked-lines-window',
    'hint-skip-noted',
    'hint-skip-empty-answer',
    'hint-skip-empty-answer-window',
    'hint-skip-empty-uncover',
    'tile-slices-applied',
    'tile-slices-applied-skipped',
    'tile-slices-applied-drawn',
    'first-tile-slices-applied',
    'first-tile-frame-asked',
    'first-tile-frame-asked-control',
    'first-tile-replaced-noted',
    'wheel-flicked-bound',
    'wheel-end-tile-accepted',
    'pointer-shown-offset-unset'
  ]
};
// A script with no stale cases is omitted; an empty list is the same as omission.
