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

## Next steps

1.  Review every cluster and keep one ledger row for each.
2.  Bring the open issues of the October review up to date with current paths and counts.
3.  File issues for groups that have none.
4.  After any later `slopo analyze`,
    review the clusters whose hash has no ledger row.
