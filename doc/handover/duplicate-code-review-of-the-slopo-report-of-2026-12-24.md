# Handover: review of the slopo duplicate-code report of 2026-12-24

**Written by Claude**.
The earlier review,
its method and its verdict words are in
[the triage of the October report](slopo-cluster-issue-triage.md)
and [its ledger](../artifact/slopo-cluster-review-ledger.md).

## What the owner decided on 2026-12-24

- Asked whether to exclude `.git` and rerun,
  the owner chose "Exclude and rerun".
- Asked what to do with the real duplicates,
  the owner answered "Update issues and review every cluster."

## State

- `slopo.conf.yaml` leaves `.git` out since `2fbee66f8b0`,
  and the index was rebuilt after it.
- The report in `.slopo.local.dir/` is the one generated at 2026-12-24 18:42:36.
  It has 3400 clusters,
  none with a file under `.git/`.
  The report before it,
  of 18:07:48,
  had 3632,
  and 3365 of the hashes are in both.
- A script proved 345 of the 3400 clusters,
  and its rows are in `~/temp/agent/slopo-report-snapshot-2026-12-24/ledger-by-script.jsonl`.
  The other 3055 have no verdict.
- **A first review was thrown away on 2026-12-24.**
  Claude gave each of 61 DeepSeek agents a list of up to 50 clusters,
  most of them unrelated,
  against the rule that one agent gets one task.
  The owner said:
  "And the existing one agent many things work has to be discarded."
  The agents were stopped and their verdicts deleted.
  It cost 22.61 USD at the prices Pi records,
  spent on work that could not be used.
- The owner said on 2026-12-24 that Sonnet writes and DeepSeek reviews,
  and "Use your own Claude Code native sonnet subagents as writers."
- Asked what happens next,
  the owner chose "All open issues" on 2026-12-24:
  one native Sonnet subagent for each of the 33 issues of the October review that are still open
  brings that issue up to date.
  Claude advised against reviewing the 3055 clusters,
  because one agent for each pattern would be 2196 agents.
- Joined by overlapping lines and equal sets of files,
  the 3055 clusters make 2196 patterns,
  1878 of them of a single cluster.
- Every code unit has an embedding since the owner ran `slopo embed` with a working key on 2026-12-24.
- Voyage refused the key stored as `SLOPO_EMBEDDING_API_KEY` in `.env.local.json` that evening:
  "Provided API key is invalid."
  Whether the working key has been stored since is not known here.

## Running slopo with its key

`launcher exec` does not hand the key over;
`env-local-json` does.

```sh
# run from the repository root
node package/env-local-json/core/src/bin/env-local-json.ts exec --keys SLOPO_EMBEDDING_API_KEY -- slopo embed
pants --no-pantsd export-codegen //:slopo.analyze
```

## Groups known before the full review

- The cost-dismissal log lock stands in `package/claude-code-plugin/source` and `package/pi-plugin/cost-dismissal`.
  No open issue covers it.
  Both writers stay off by the owner's decision.
- Test and error code repeats across the `package/git-policy` test packages
  and `package/mutation-test/cli-cargo-mutants`.
  No open issue covers it.
- `shadow_identity` in the Cargo,
  pnpm and search shadows is copied on purpose,
  and `tests/shadow_identity_copies.rs` keeps the copies identical.
  The owner said on 2026-12-24:
  "We're designing and migrating to our mise+sops+age alternative which would hopefully make it cleaner."
  So the 60 clusters stay as they are now and are judged again when that design is settled.
  [The design page](../planning/the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md)
  named no shadow when read that day.
  What the copied code does is find the real program behind a shadow and stop shadows from starting each other,
  which is not about secrets.

## Two defects read in the source

Claude read both itself,
in the code and for the first in a throwaway repository,
so they do not rest on the review that was thrown away.

- `the_object_names_are_moved` in
  `worktree_clean_a_removals_proof.rs` of `package/git-policy/cli` cannot see a replaced object.
  It runs only for repositories whose references are in `reftable` storage,
  and looks for files under `refs/replace/`,
  which `git replace` did not make in such a repository.
  Git still compares the index with `HEAD` afterwards,
  as its own removal does.
- `waiting_removal_notices` in `worktree_waiting_removal_notices.rs` renames a notice before reading it,
  and never gives back one it cannot read.

## Bringing the open issues up to date

- One native Sonnet subagent writes the new text of one issue to
  `~/temp/agent/slopo-report-snapshot-2026-12-24/issues/issue-<number>-new-body.md`.
  The session then checks each claim at the source and posts the text with `gh issue edit`.
- Checked and posted on 2026-12-24:
  #613,
  #615,
  #622,
  #623,
  #624,
  #636,
  #637,
  #638,
  #639,
  #642,
  #643,
  #644,
  #647,
  #651,
  #670.
  Two texts held a false claim,
  which was corrected first:
  in #624 a private function had the name of the shared one,
  and #651 said no copy of the notification runner was left.
- Still to do:
  #611,
  #616,
  #617,
  #618,
  #619,
  #646,
  #648,
  #649,
  #652,
  #653,
  #654,
  #660,
  #665,
  #666,
  #667,
  #668,
  #669,
  #671.
  A text that lies in that folder and is not posted has not been checked.
- Titles whose count or package name is out of date:
  #613,
  #622,
  #642,
  #643,
  #644,
  #647 and #670.
- Claude Code runs 16 subagents at a time.

## Problems met beside the issues

Reproduced by Claude:

- `tomlSet` of `package/toml-edit/core` writes a wrong table for a path such as `['a', 0, 'b']`.
  With two `[[a.b]]` tables it keeps both and adds `[[a.0.b]]`,
  because `doAotReplace` in `src/set-aot.ts` turns the index into text.

Found again by Claude in the report or the source:

- The runner for one desktop notification stands three times,
  about 130 lines each:
  `package/pi-plugin/agent-settled-notification`,
  `package/pi-shared/subagent-driver` and `package/claude-cpu-cap/daemon`.
  No open issue covers it.
- `runDisposableHost` is the same in `package/pi-plugin/model-retirement`
  and `package/pi-plugin/qwen-token-plan-individual`.
- The key `5678f2672a8c` in `slopo.ignore.txt` matches nothing in the report of 2026-12-24,
  which lists that pair as `fe8df3e29e5c`.

Reported by a writer and not checked:

- `runDisposableHost` hands `spawn` a time limit with no `error` listener,
  so running into the limit would end the verifier.
- `package/fuzz/coverage-gate/README.md` calls a session's own choice an owner decision,
  and its line gate names the old `fuzz:coverage --write` task.
- `package/file-manager/variant-gtk-sticky/README.md` is out of date,
  and `doc/audit/file-manager-sticky-flow.md` says both prototypes' tests hold the same behaviour.
- `doc/troubleshooting/slopo-threshold-tuning.md` and `package/music-player/design/HANDOFF.md`
  still give a `mise run` command.
- `doc/planning/git-wrapper-open-issues-against-main.md` repeats the withdrawn claim about routes from #643.
- The triage comments of 2026-10-20 on #642 and #643 are about another issue's subject.
- #666 proposes a package for named errors,
  and `package/named-error/core` exists.
- `MainActivity.kt` of the Android player has an unused import and a stale comment.

## Next steps

1.  Check and post each text that comes in,
    then correct the titles.
2.  File issues for the groups that have none:
    the cost-dismissal log lock,
    the test and error code of the Git wrapper and cargo-mutants,
    the notification runner,
    and what the two disposable hosts share.
3.  Fix `tomlSet`,
    with a test that fails before it.
4.  Check the reported problems and fix those that hold.
