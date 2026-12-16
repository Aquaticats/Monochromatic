# Open issues outside the 2026-10-31 review, part 05 of 12, read against the tree on 2026-12-15

This file is the unapproved and non-final report of part 05 of 12 of the read of 95 open issues that the whole-repository review of 2026-10-31 did not file,
the issues numbered 746 to 855 with the gaps the brief lists.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Every issue was read with `gh issue view <number>`,
all 95 were open on 2026-12-15,
and every named code site was checked with `git show origin/main:<path>` against `origin/main` at `0260386ef8`;
no build and no test suite ran.
For each issue,
"the three later changes" means the split of the Git wrapper's crate,
the move of the checkout to ZFS on 2026-12-13,
and `chromapm` replacing `mpm-shadow`.

## Counts

- Holds today:
  94 hold,
  1 no longer holds (issue 833),
  and 0 cannot tell.
- Real run met the state:
  0;
  all 95 are AI-audit reader observations and refactor plans.
- Lost while it stays:
  95 lose nothing a user meets;
  the cost named is the unstarted refactor and the lint-gate debt tracked by issue 679.
- Overtaken by the three later changes:
  0 of 95;
  no entry is touched by the wrapper-crate split,
  the ZFS checkout move,
  or `chromapm` replacing `mpm-shadow`.
- Paths moved by other commits:
  25 entries;
  11 are in `forbidden-strings` (issues 823 to 833) and 14 in the IDE app (issues 839 to 855),
  and 24 of those still hold at their new paths.
- Another issue saying the same thing:
  none;
  no two issues name the same regex at the same site.
  Several share an old line or a pattern at different sites,
  as noted in their entries.

## Entries

### Issue 746

Holds today:
yes.
The regex `/text="[^"]+"/` is present at `package/music-player/design/search-page-question.mjs:235` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 747,
which names the other regex on that line).

### Issue 747

Holds today:
yes.
The regex `/content-desc="[^"]+"/` is present at `package/music-player/design/search-page-question.mjs:235` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 746,
which names the other regex on that line).

### Issue 748

Holds today:
yes.
The regex `/bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/` is present at `package/music-player/design/search-page-question.mjs:241` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 749

Holds today:
yes.
The regex `/<script\s+[^>]*src=|<link\s+[^>]*href=/i` is present at `package/music-player/design/search-page-question.mjs:386` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 750,
which names the other regex on that line).

### Issue 750

Holds today:
yes.
The regex `/navigator\.clipboard|clipboardData|execCommand\(\s*['"]copy/` is present at `package/music-player/design/search-page-question.mjs:386` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 749,
which names the other regex on that line).

### Issue 751

Holds today:
yes.
The regex `/data:image\/png;base64,([A-Za-z0-9+/=]+)/g` is present at `package/music-player/design/search-page-question.mjs:408` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it uses the same regex as issue 752 at another site,
figure instead of html).

### Issue 752

Holds today:
yes.
The regex `/data:image\/png;base64,([A-Za-z0-9+/=]+)/g` is present at `package/music-player/design/search-page-question.mjs:509` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it uses the same regex as issue 751 at another site,
html instead of figure).

### Issue 753

Holds today:
yes.
The regex `/^search-filename-(?:comparison|actual-player)-[a-z0-9-]+\.png$/` is present at `package/music-player/design/search-filename-comparison.mjs:45` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 754

Holds today:
yes.
The regex `/__FILENAME_REVIEW_IMAGES__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/search-filename-comparison.mjs:278` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 755

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/search-filename-comparison.mjs:279` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 756

Holds today:
yes.
The regex `/<input\b[^>]*\btype="radio"|name="placement"|name="visibility"|data\.get\('(placement|visibility)'\)|<textarea\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/search-filename-comparison.mjs:282` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 757

Holds today:
yes.
The regex `/^scan-indicator-(?:inner|cover)-[a-z-]+-(?:light|dark)-s(?:100|200)\.png$/` is present at `package/music-player/design/scan-indicator.mjs:165` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 758

Holds today:
yes.
The regex `/<form\b/gi` is present at `package/music-player/design/scan-indicator.mjs:836` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 759

Holds today:
yes.
The regex `/<script\b/gi` is present at `package/music-player/design/scan-indicator.mjs:839` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 760,
which names the other regex on that line).

### Issue 760

Holds today:
yes.
The regex `/<script\b[^>]*\bsrc\b/i` is present at `package/music-player/design/scan-indicator.mjs:839` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 759,
which names the other regex on that line).

### Issue 761

Holds today:
yes.
The regex `/__SCAN_INDICATOR_[A-Z_]+__/` is present at `package/music-player/design/scan-indicator.mjs:847` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 762

Holds today:
yes.
The regex `/https?:\/\/|@import|url\(|<link\b/i` is present at `package/music-player/design/scan-indicator.mjs:853` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 763

Holds today:
yes.
The regex `/<input\b/i` is present at `package/music-player/design/scan-indicator.mjs:858` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 764

Holds today:
yes.
The regex `/<(?:textarea|select)\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/scan-indicator.mjs:861` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 765

Holds today:
yes.
The regex `/<textarea\b/gi` is present at `package/music-player/design/scan-indicator.mjs:867` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 766

Holds today:
yes.
The regex `/<select\b/gi` is present at `package/music-player/design/scan-indicator.mjs:867` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 767

Holds today:
yes.
The regex `/<script\b/gi` is present at `package/music-player/design/scan-indicator-test.mjs:943` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 768

Holds today:
yes.
The regex `/need\(\{ rule: '([a-z-]+)',/g` is present at `package/music-player/design/scan-indicator-test.mjs:958` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 769

Holds today:
yes.
The regex `/<script>([\s\S]*?)<\/script>/` is present at `package/music-player/design/keyboard-map-test.mjs:26` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 770

Holds today:
yes.
The regex `/^first-run-access-(?:inner|cover)-[a-z-]+-(?:light|dark)-s(?:100|200)(?:-end)?\.png$/` is present at `package/music-player/design/first-run-access.mjs:63` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 771

Holds today:
yes.
The regex `/<figure data-scene="([a-z-]+)"/gu` is present at `package/music-player/design/first-run-access.mjs:257` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 772

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/first-run-access.mjs:260` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 773

Holds today:
yes.
The regex `/__FIRST_RUN_REVIEW_IMAGES__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/first-run-access.mjs:261` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 774

Holds today:
yes.
The regex `/<input\b[^>]*\btype="radio"|name="placement"|name="visibility"|<textarea\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/first-run-access.mjs:263` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 775

Holds today:
yes.
The regex `/\d+ visits contributed views/u` is present at `package/music-player/design/first-run-access-test.mjs:369` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 776

Holds today:
yes.
The regex `/^feedback-overlay-(?:inner|cover)-[a-z-]+-(?:light|dark)-s(?:100|200)\.png$/` is present at `package/music-player/design/feedback-overlay.mjs:64` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 777

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/feedback-overlay.mjs:220` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 778

Holds today:
yes.
The regex `/__FEEDBACK_OVERLAY_IMAGES__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/feedback-overlay.mjs:221` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 779

Holds today:
yes.
The regex `/<input\b[^>]*\btype="radio"|<textarea\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/feedback-overlay.mjs:223` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 780

Holds today:
yes.
The regex `/^cover-picker-revisit-p[45]-(?:light|dark)-s(?:100|200)\.png$/` is present at `package/music-player/design/cover-picker-revisit.mjs:44` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 781

Holds today:
yes.
The regex `/<figure data-variant="([a-z0-9]+)"/gu` is present at `package/music-player/design/cover-picker-revisit.mjs:197` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 782

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/cover-picker-revisit.mjs:202` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 783

Holds today:
yes.
The regex `/__COVER_PICKER_REVIEW_IMAGES__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/cover-picker-revisit.mjs:203` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 784

Holds today:
yes.
The regex `/<input\b[^>]*\btype="radio"|<textarea\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/cover-picker-revisit.mjs:205` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 785

Holds today:
yes.
The regex `/\d+ visits? contributed views/u` is present at `package/music-player/design/cover-picker-revisit-test.mjs:263` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 786

Holds today:
yes.
The regex `/<script\s+[^>]*src=|<link\s+[^>]*href=/i` is present at `package/music-player/design/command-question.mjs:206` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 787,
which names the other regex on that line).

### Issue 787

Holds today:
yes.
The regex `/navigator\.clipboard|clipboardData|execCommand\(\s*['"]copy/` is present at `package/music-player/design/command-question.mjs:206` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 786,
which names the other regex on that line).

### Issue 788

Holds today:
yes.
The regex `/data:image\/png;base64,([A-Za-z0-9+/=]+)/g` is present at `package/music-player/design/command-question.mjs:211` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it uses the same regex as issue 789 at another site,
html instead of figure).

### Issue 789

Holds today:
yes.
The regex `/data:image\/png;base64,([A-Za-z0-9+/=]+)/g` is present at `package/music-player/design/command-question.mjs:290` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it uses the same regex as issue 788 at another site,
figure instead of html).

### Issue 790

Holds today:
yes.
The regex `/<input[^>]*type="radio"[^>]*checked/` is present at `package/music-player/design/command-question.mjs:334` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 791

Holds today:
yes.
The regex `/type="radio"/g` is present at `package/music-player/design/command-question.mjs:357` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 792,
which names the other regex on that line).

### Issue 792

Holds today:
yes.
The regex `/<fieldset>/g` is present at `package/music-player/design/command-question.mjs:357` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 791,
which names the other regex on that line).

### Issue 793

Holds today:
yes.
The regex `/class="capture/g` is present at `package/music-player/design/command-question.mjs:360` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issues 794 and 795,
which name the other regexes on that line).

### Issue 794

Holds today:
yes.
The regex `/data-scheme="dark"/g` is present at `package/music-player/design/command-question.mjs:360` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issues 793 and 795,
which name the other regexes on that line).

### Issue 795

Holds today:
yes.
The regex `/data-scheme="light"/g` is present at `package/music-player/design/command-question.mjs:361` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issues 793 and 794,
which name the other regexes on that line).

### Issue 796

Holds today:
yes.
The `new RegExp` constructor remains at `doc/handover/ts-index-imports-build-all.rewrite-ts-imports.ts:83` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (issue 797 names the escaping regex inside this constructor,
not this constructor).

### Issue 797

Holds today:
yes.
The regex `/[.*+?^${}()|[\]\\]/g` is present at `doc/handover/ts-index-imports-build-all.rewrite-ts-imports.ts:85` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (issue 796 names the constructor that contains this escaping regex,
not this regex).

### Issue 798

Holds today:
yes.
The regex `/from\s*['"][^'"]+['"]/` is present at `doc/handover/ts-index-imports-build-all.detect-merge-sites.ts:90` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 799,
which names the other regex on that line).

### Issue 799

Holds today:
yes.
The regex `/^import\s+['"][^'"]+['"]/` is present at `doc/handover/ts-index-imports-build-all.detect-merge-sites.ts:90` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 798,
which names the other regex on that line).

### Issue 800

Holds today:
yes.
The regex `/^import\s+type\b/` is present at `doc/handover/ts-index-imports-build-all.detect-merge-sites.ts:97` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 801

Holds today:
yes.
The regex `/from\s*['"]([^'"]+)['"]/` is present at `doc/handover/ts-index-imports-build-all.detect-merge-sites.ts:98` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 802,
which names the other regex on that line).

### Issue 802

Holds today:
yes.
The regex `/^import\s*['"]([^'"]+)['"]/` is present at `doc/handover/ts-index-imports-build-all.detect-merge-sites.ts:98` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 801,
which names the other regex on that line).

### Issue 803

Holds today:
yes.
The `new RegExp` constructor remains at `doc/handover/ts-index-imports-build-all.analyze-resolution.ts:192` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (issue 804 names the escaping regex inside this constructor,
not this constructor).

### Issue 804

Holds today:
yes.
The regex `/[.*+?^${}()|[\]\\]/g` is present at `doc/handover/ts-index-imports-build-all.analyze-resolution.ts:194` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (issue 803 names the constructor that contains this escaping regex,
not this regex).

### Issue 805

Holds today:
yes.
The regex `/^track-menu-(?:inner|cover)-[a-z-]+-(?:light|dark)-s(?:100|200)\.png$/` is present at `package/music-player/design/track-menu.mjs:57` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 806

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/track-menu.mjs:218` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 807

Holds today:
yes.
The regex `/__TRACK_MENU_IMAGES__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/track-menu.mjs:219` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 808

Holds today:
yes.
The regex `/<input\b[^>]*\btype="radio"|<textarea\b(?:[^"'<>]|"[^"]*"|'[^']*')*?\srequired(?:\s|=|>)/i` is present at `package/music-player/design/track-menu.mjs:221` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 809

Holds today:
yes.
The regex `/^template-editor-(?:inner|cover)-[a-z-]+-(?:light|dark)-s(?:100|200)\.png$/` is present at `package/music-player/design/template-editor.mjs:56` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 810

Holds today:
yes.
The regex `/<input\b[^>]*type="(?:radio|checkbox)"|<select\b[^>]*\bname=|<[a-z]+\b[^>]*\srequired[\s>=]/i` is present at `package/music-player/design/template-editor.mjs:310` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 811

Holds today:
yes.
The regex `/\$[^$]*\bif\(/` is present at `package/music-player/design/template-editor.mjs:314` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 812,
which names the other regex on that line).

### Issue 812

Holds today:
yes.
The regex `/<script\b[\s\S]*?<\/script>/g` is present at `package/music-player/design/template-editor.mjs:315` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none (it shares the old line with issue 811,
which names the other regex on that line).

### Issue 813

Holds today:
yes.
The regex `/<form\b/g` is present at `package/music-player/design/template-editor.mjs:318` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 814

Holds today:
yes.
The regex `/__TEMPLATE_EDITOR_[A-Z]+__|<script\b[^>]*\bsrc=|<link\b[^>]*\bhref=|<img\b[^>]*\bsrc="https?:/i` is present at `package/music-player/design/template-editor.mjs:319` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 815

Holds today:
yes.
The regex `/\d+ visits contributed views/u` is present at `package/music-player/design/template-editor-test.mjs:427` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 823

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-pcre.ts:131`,
where the regex `/\(\?P<[A-Za-z_][A-Za-z0-9_]*>/gu` is present on `origin/main` inside a disable block whose comment cites issues 823 and 824 as the replacement to come.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 824

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-pcre.ts:142`,
where the regex `/(?<quantifier>[*+?}])\?/gu` is present on `origin/main` inside a disable block whose comment cites issues 823 and 824 as the replacement to come.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 825

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:188`,
where the regex `/^\[\[rules\]\]\s*$/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 826

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:217`,
where the regex `/^\[\[rules\.(?<name>[\w]+)\]\]\s*$/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 827

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:246`,
where the regex `/^id\s*=\s*"(?<value>[^"]*)"/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 828

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:260`,
where the regex `/^description\s*=\s*"(?<value>(?:[^"\\]|\\.)*)"/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 829

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:281`,
where the regex `/^regex\s*=\s*'''/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 830

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:295`,
where the regex `/^path\s*=\s*'''/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 831

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:309`,
where the regex `/^secretGroup\s*=\s*(?<value>\d+)/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 832

Holds today:
yes.
The code moved from `package/cli/forbidden-strings/src/mise.port-betterleaks.ts` to `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts:320`,
where the regex `/^skipReport\s*=\s*true/u` is present on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 833

Holds today:
no longer holds.
Commit `eb72268792` converted `package/cli/forbidden-strings/bin/render-docs.mjs` to `package/forbidden-strings/cli/bin/render-docs.ts` and replaced the heading regex with the `headingTags` set at `package/forbidden-strings/cli/bin/render-docs.ts:229`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the refactor already happened,
so keeping the issue open loses only tracking time.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 839

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/language-confinement-probe.cjs` to `package/ide/app/bin/language-confinement-probe.cjs:170`,
where `status.match(new RegExp(...))` still builds a regex at the same site on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 840

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-watch-limit.mjs` to `package/ide/app/bin/inspect-watch-limit.ts:85`,
where the site still holds the regex `/\x1b\[[0-9;]*m/g` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 841

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-watch-limit.mjs` to `package/ide/app/bin/inspect-watch-limit.ts:159`,
where the site still holds the regex `/path=(\S+)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 842

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-watch-limit.mjs` to `package/ide/app/bin/inspect-watch-limit.ts:211`,
where the site still holds the regex `/^(?:\d+\s+)?(\d+\.\d+)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 843

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-watch-guards.mjs` to `package/ide/app/bin/inspect-watch-guards.ts:1021`,
where the site still holds the regex `/1 (?:test|passed)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 844

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-theme-guards.mjs` to `package/ide/app/bin/inspect-theme-guards.ts:262`,
where the site still holds the regex `/1 (?:test|passed)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 845

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-source-guards.mjs` to `package/ide/app/bin/inspect-source-guards.ts:2784`,
where the site still holds the regex `/1 (?:test|passed)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 849

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-sidebar-guards.mjs` to `package/ide/app/bin/inspect-sidebar-guards.ts:349`,
where the site still holds the regex `/1 (?:test|passed)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 850

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-server-watches.mjs` to `package/ide/app/bin/inspect-server-watches.ts:121`,
where the site still holds the regex `/^\d+$/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 851

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-server-watches.mjs` to `package/ide/app/bin/inspect-server-watches.ts:153`,
where the site still holds the regex `/^inotify wd:/gm` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 852

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-server-watches.mjs` to `package/ide/app/bin/inspect-server-watches.ts:221`,
where the site still holds the regex `/^inotify wd:\S+ ino:([0-9a-f]+)/gm` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 853

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-search-guards.mjs` to `package/ide/app/bin/inspect-search-guards.ts:441`,
where the site still holds the regex `/1 (?:test|passed)/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 854

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-refresh-latency.mjs` to `package/ide/app/bin/inspect-refresh-latency.ts:66`,
where the site still holds the regex `/^[a-z_]+$/` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.

### Issue 855

Holds today:
yes.
The code moved from `package/desktop-app/ide/bin/inspect-log-stall.mjs` to `package/ide/app/bin/inspect-log-stall.ts:267`,
where the site still holds the regex `/\u001b\[[0-9;]*m/g` on `origin/main`.
Real run:
no;
the issue's own evidence is the AI audit's code enumeration,
and the issue is a refactor plan,
not a state a real run met.
Lost while it stays:
nothing a user meets;
the cost is the unstarted refactor and lint-gate debt tracked by issue 679.
Overtaken by the three later changes:
no.
Another issue saying the same thing:
none.
