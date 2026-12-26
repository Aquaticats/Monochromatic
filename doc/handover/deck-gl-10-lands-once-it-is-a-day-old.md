# deck.gl 10 lands once it is a day old

Written by Claude on 2026-12-26.
The owner asked for the peer conflict of deck.gl 9.4 with luma.gl 10 to be fixed,
and for the deprecated packages to go.

The deprecated packages are gone from `main`.
The move to deck.gl 10 waits on the branch `build/star-deck-gl-10-and-the-single-yuku-package`,
which names `10.0.0-rc.3` in the catalog:
`minimumReleaseAge` in `pnpm-workspace.yaml` admits 10.0.0 from 2026-12-26T11:22:33Z.

What is left,
in order:

1.  In the catalog on that branch,
    set the three `@deck.gl/*` rows to `>=10.0.0` and run `pnpm install`.
2.  Run `write.sandbox-deps` of `package/monorepo-task/pants-build`,
    then `lint.types`,
    `test.unit` and `lint` of `package/dependency-catalog/cli-cube`.
3.  Open a report in `agent-browser`:
    no page error,
    and the planes,
    axes and glyphs draw.
4.  Merge the branch into `main`,
    run `pnpm install` there,
    and delete this file.

The user unit `deck-gl-10-is-a-day-old` ends at that time.
