# Open issues outside the 2026-10-31 review, part 06 of 12, read against the tree on 2026-12-15

This file reads 95 open issues that the whole-repository review of 2026-10-31 did not file,
each against `origin/main` at `0260386ef8` on 2026-12-15.
All 95 come from the generated regex-necessity audit and are checked without a build or test run.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- 95 `holds`,
  0 `no longer holds`,
  0 `cannot tell`.
  Of the 95,
  43 hold at a moved TypeScript path under `package/ide/app/bin/`:
  `3d8d9fc3a7` converted them from `.mjs` to `.ts` and `592d78b143` moved `desktop-app/ide` to `ide/app`.
- 0 issues were met by a real run;
  all 95 are reader's observations from the static audit enumeration.
  Ten of them carry a probe measurement (915,
  916,
  930 to 937),
  none a failure.
- Loss while each stays:
  95 nothing a user meets;
  the open refactor work stays deferred.
  The 52 package-paused issues also wait on the paused packages.
- 0 were overtaken by the three later changes:
  none names the Git wrapper crate,
  the ZFS move,
  or `mpm-shadow` and `chromapm`.
- 0 duplicates;
  the sibling notes below name issues with the same pattern or statement.

## Entries

### 856
`holds` at the moved site `package/ide/app/bin/inspect-language.ts:158` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language.mjs:128`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 857
`holds` at the moved site `package/ide/app/bin/inspect-language-reap-rate.ts:56` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-reap-rate.mjs:51`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 858
`holds` at the moved site `package/ide/app/bin/inspect-language-reap-rate.ts:72` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-reap-rate.mjs:67`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 859
`holds` at the moved site `package/ide/app/bin/inspect-language-navigation-guards.ts:400` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-navigation-guards.mjs:89`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 860
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:65` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:64`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 861
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:91` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:90`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 862
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:98` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:97`.
The present code spells the escape as `/\u001b\[[0-9;]*m/g`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 863
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:99` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:98`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 864
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:102` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:101`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 865
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:106` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:105`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 866
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:107` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:106`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 867
`holds` at the moved site `package/ide/app/bin/inspect-language-lifecycle.ts:108` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-lifecycle.mjs:107`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 870
`holds` at the moved site `package/ide/app/bin/inspect-language-confinement.ts:177` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-confinement.mjs:158`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 871
`holds` at the moved site `package/ide/app/bin/inspect-language-confinement.ts:187` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-confinement.mjs:168`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 872
`holds` at the moved site `package/ide/app/bin/inspect-language-confinement.ts:204` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-confinement.mjs:174`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 873
`holds` at the moved site `package/ide/app/bin/inspect-language-confinement.ts:288` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-confinement.mjs:237`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 874
`holds` at the moved site `package/ide/app/bin/inspect-language-confinement.ts:295` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-language-confinement.mjs:244`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 875
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:61` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:55`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 876
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:112` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:103`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 877
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:121` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:112`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 878
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:129` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:117`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 879
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:262` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:224`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 880
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:318` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:271`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 881
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:322` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:272`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 882
`holds` at the moved site `package/ide/app/bin/inspect-idle-cost.ts:322` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-idle-cost.mjs:272`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 883
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:44` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:44`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 884
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:84` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:80`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 885
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:113` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:103`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 886
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:123` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:113`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 887
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:127` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:117`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 888
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:159` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:149`.
The present code spells the escape as `/\u001b\[[0-9;]*m/g`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 889
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:187` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:174`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 890
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:202` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:189`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 891
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:336` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:304`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 892
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:342` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:310`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 893
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:352` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:320`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 894
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:450` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:415`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 895
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:489` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:453`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 896
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:509` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:473`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 897
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:518` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:480`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 898
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:518` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:480`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 899
`holds` at the moved site `package/ide/app/bin/inspect-bundle.ts:530` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-bundle.mjs:492`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 900
`holds` at the moved site `package/ide/app/bin/inspect-find-guards.ts:611` (converted in `3d8d9fc3a7`,
moved in `592d78b143`);
the issue names the gone `package/desktop-app/ide/bin/inspect-find-guards.mjs:113`.
Reader's observation,
no real run met it;
nothing a user meets;
none of the three later changes overtook it;
no duplicate in this list.

### 902
`holds` at `package-paused/webapp-forge/server/src/worker/render.ts:35`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 903
`holds` at `package-paused/webapp-forge/server/src/worker/render.ts:40`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 904
`holds` at `package-paused/webapp-forge/server/src/worker/render-phase2.ts:46`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 905
`holds` at `package-paused/webapp-forge/server/src/worker/render-phase2.ts:51`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 906
`holds` at `package-paused/webapp-forge/server/src/worker/render-phase2.ts:56`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 907
`holds` at `package-paused/webapp-forge/server/src/worker/render-phase2.ts:61`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 908
`holds` at `package-paused/webapp-forge/server/src/storage/write-buffer.unit.test.ts:107`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 909
`holds` at `package-paused/webapp-forge/server/src/storage/adapter-s3.ts:163`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 910
`holds` at `package-paused/webapp-forge/server/src/storage/adapter-s3.ts:191`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 911
`holds` at `package-paused/webapp-forge/server/src/storage/adapter-s3.ts:200`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 912
`holds` at `package-paused/webapp-forge/server/src/server/routes/read.ts:237`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 913
`holds` at `package-paused/webapp-forge/server/src/server/routes/me.ts:165`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 914
`holds` at `package-paused/webapp-forge/server/src/server/routes/me.ts:185`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 915
`holds` at `package-paused/module/es/src/types/t object/t array/t p string/t typeof/f/t unknown/r s/p p/index.ts:135`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a 15-sample probe measured a semantic divergence,
not a failure and not a user-visible wrong result;
the package is paused and the body records an owner decision on modifier letters.
None of the three later changes overtook it;
no duplicate in this list.

### 916
`holds` at `package-paused/module/es/src/types/t object/t array/t p string/t typeof/f/t unknown/r s/p p/index.ts:138`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a 15-sample probe measured a semantic divergence,
not a failure and not a user-visible wrong result;
the package is paused and the body records an owner decision on modifier letters.
None of the three later changes overtook it;
no duplicate in this list.

### 917
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:55`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 918
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:56`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 919
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:57`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 920
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:58`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 921
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:59`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 922
`holds` at `package-paused/webapp-content/messages-demo/tsdown.client.config.ts:60`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 923
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.unit.test.ts:27`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 924
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.unit.test.ts:113`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
924 and 926 name the same pattern at two test fixtures;
926 is the sibling entry.

### 925
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.unit.test.ts:130`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
925 and 927 name the same pattern at two test assertions;
927 is the sibling entry.

### 926
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.unit.test.ts:139`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
924 and 926 name the same pattern at two test fixtures;
924 is the sibling entry.

### 927
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.unit.test.ts:156`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
925 and 927 name the same pattern at two test assertions;
925 is the sibling entry.

### 928
`holds` at `package-paused/webapp-content/messages-demo/src/lib/pagination.ts:134`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 929
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:78`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 930
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
931,
932,
933,
934,
935,
936 and 937 are the sibling entries.

### 931
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
932,
933,
934,
935,
936 and 937 are the sibling entries.

### 932
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
933,
934,
935,
936 and 937 are the sibling entries.

### 933
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
932,
934,
935,
936 and 937 are the sibling entries.

### 934
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
932,
933,
935,
936 and 937 are the sibling entries.

### 935
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
932,
933,
934,
936 and 937 are the sibling entries.

### 936
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
932,
933,
934,
935 and 937 are the sibling entries.

### 937
`holds` at `package-paused/webapp-content/messages-demo/src/lib/markdown-stream.ts:289`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
a timing probe measured the fence pattern,
not a failure;
the package is paused.
None of the three later changes overtook it;
930 to 937 name eight different patterns on the same statement;
930,
931,
932,
933,
934,
935 and 936 are the sibling entries.

### 938
`holds` at `package-paused/webapp-content/messages-demo/src/client/outbox.unit.test.ts:139`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 939
`holds` at `package-paused/webapp-content/messages-demo/src/client/editor/buffer-table.unit.test.ts:327`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
939,
940 and 941 name the same pattern at three assertions in buffer-table.unit.test.ts;
940 and 941 are the sibling entries.

### 940
`holds` at `package-paused/webapp-content/messages-demo/src/client/editor/buffer-table.unit.test.ts:338`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
939,
940 and 941 name the same pattern at three assertions in buffer-table.unit.test.ts;
939 and 941 are the sibling entries.

### 941
`holds` at `package-paused/webapp-content/messages-demo/src/client/editor/buffer-table.unit.test.ts:349`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
939,
940 and 941 name the same pattern at three assertions in buffer-table.unit.test.ts;
939 and 940 are the sibling entries.

### 942
`holds` at `package-paused/module/es/src/types/t boolean/t is/t p string/t hasQuotedSyntax/t singleQuote/f/t string/r s/p p/index.ts:33`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
942,
944 and 945 name the same pattern in three sibling files;
944 and 945 are the sibling entries.

### 943
`holds` at `package-paused/webapp-content/messages-demo/src/client/composer/helpers.ts:134`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 944
`holds` at `package-paused/module/es/src/types/t boolean/t is/t p string/t hasQuotedSyntax/t doubleQuote/f/t string/r s/p p/index.ts:33`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
942,
944 and 945 name the same pattern in three sibling files;
942 and 945 are the sibling entries.

### 945
`holds` at `package-paused/module/es/src/types/t boolean/t is/t p string/t hasQuotedSyntax/t backtick/f/t string/r s/p p/index.ts:33`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
942,
944 and 945 name the same pattern in three sibling files;
942 and 944 are the sibling entries.

### 946
`holds` at `package-paused/module/es/src/types/t string/t uuid/f/t never/random/r s/p n/index.unit.test.ts:16`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
946 and 947 name the same pattern at two assertions in the same test files;
947 is the sibling entry.

### 947
`holds` at `package-paused/module/es/src/types/t string/t uuid/f/t never/random/r s/p n/index.unit.test.ts:36`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
946 and 947 name the same pattern at two assertions in the same test files;
946 is the sibling entry.

### 948
`holds` at `package-paused/module/es/src/types/t object/t record/t p string/t rangeNumber/t int/w/t array t p string hasQuotedSyntax doubleQuote/inQuotes/r s/p n/index.ts:59`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 949
`holds` at `package-paused/webapp-edu/paper2vn/tsdown.client.config.ts:25`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 950
`holds` at `package-paused/webapp-edu/paper2vn/tsdown.client.config.ts:26`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 951
`holds` at `package-paused/webapp-edu/paper2vn/tsdown.client.config.ts:27`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 952
`holds` at `package-paused/webapp-edu/paper2vn/tsdown.client.config.ts:28`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.

### 953
`holds` at `package-paused/webapp-edu/paper2vn/tsdown.client.config.ts:29`;
the named regex still stands in the file.
Reader's observation,
no real run met it;
nothing a user meets;
the package is paused,
so only deferred cleanup work stays open.
None of the three later changes overtook it;
no duplicate in this list.
