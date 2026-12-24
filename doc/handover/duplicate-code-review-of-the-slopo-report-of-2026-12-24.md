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
- The report in `.slopo.local.dir/` is still the one generated at 2026-12-24 18:07:48.
  In it,
  233 of 3632 clusters exist only because of discarded copies
  under `.git/monochromatic-git-policy-cli/discarded/`.
- `slopo embed` fails:
  Voyage answers "Provided API key is invalid."
  to the stored `SLOPO_EMBEDDING_API_KEY`.
  The key reaches slopo with the length and prefix of a Voyage key.
  Only the owner can replace it.
- 332 of 85471 code units have no embedding,
  so `slopo analyze` refuses the rebuilt index.
- The review reads a report made from a copy of the index without those units.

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

## Next steps

1.  Review every cluster and keep one ledger row for each.
2.  Bring the open issues of the October review up to date with current paths and counts.
3.  File issues for groups that have none.
4.  When the key works,
    embed,
    analyze,
    and review the clusters whose hash changed.
