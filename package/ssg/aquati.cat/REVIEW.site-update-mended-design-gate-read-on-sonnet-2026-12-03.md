<!-- Kept in the repository on 2026-12-03T03:30:00-05:00 by the session grilling the owner on the site update. The second gate read, on the mended design at 7d31935239, by a Claude Sonnet subagent: a second pass, same vendor as the session. Its findings are folded into the design's section "Corrections from the second gate read". Unapproved and non-final. -->

# Gate read of the aquati.cat site-update design, second pass (unapproved and non-final)

This is a same-vendor second pass by a Claude Code subagent on Sonnet,
not an independent review.
It covers `DESIGN.site-update-of-2026-12.md` (1646 lines) against `TODO.site-update-decisions-and-open-questions.md` and the mend diff `da778a9a10..7d31935239`.
Nothing here is approved,
final or complete.

Basis tags:
- **real invocation**:
  I ran it.
- **source**:
  I read the cited text,
  file or documentation.
- **inference**:
  I reasoned from the text.

The server's distro and systemd version are not recorded anywhere,
so findings that depend on them are marked conditional.

## Hygiene

- I edited no repository file and made no commit.
  I made no credentialed call and none to AWS,
  Fastly,
  the server or DNS.
- Scratch files are under `its scratch folder `:
  `caddy-check/`,
  `systemd-src/` and `sysupdate.d.txt`.
- I fetched public files with `curl`:
  systemd sources and NEWS from `raw.githubusercontent.com`,
  and two `docs.github.com` pages.
- I ran the repo toolchain's `caddy adapt` (v2.11.9) on a copy of the design's block in scratch.
  I did not run `caddy run`.
- Shell output dropped lines containing the college's name,
  although a JS read of the same files found them (`grep` and `rg` printed nothing for them).
  Treat shell greps for it as unreliable.

## Question A: decision coverage

Nothing a decision rules out is built in:
- There is no site release or tag prefix in this repository.
- No program of our own runs on the server.
- The S3 pointer is not the origin's channel.
- The client work is listed (lines 99-100,
  116-117),
  which is correct after D7.

### A1. Agents' throwaway access is not carried; the design contradicts it (Medium)
- **Where:**
  decisions 325-329 say agents get short-lived throwaway AWS and Fastly access,
  build and test on it,
  and the owner makes every live switch.
  Design line 1208 says "Every step here needs a credential no agent holds".
  Steps 8 and 10 (1320-1331,
  1345-1356) are owner console steps.
- **What fails:**
  no step has an agent run `publish:aws`,
  `publish:verify` or the Fastly publish against the test bucket,
  distribution and service before the owner's live switches.
  The owner does the testing the decision gave to agents.
- **Fix:**
  add a Part 2 step for the agent-run throwaway tests,
  add runbook steps for the owner to issue and revoke the short-lived role and token,
  and rewrite line 1208.
- **Basis:**
  source.

### A2. The college is withheld only in the about-page bullet (Medium)
- **Where:**
  D7 (decisions 350) says the site withholds the college's name in English and Catalan.
  Design line 89 states this only for the about page.
  Line 120 also carries the name in the PDF's local path (decisions 363-364 too).
- **What fails:**
  eight content files name it today:
  `about`,
  `portfolio-website`,
  `portfolio-done` and `portfolio-morph-apply`,
  in `en` and `ca` (`rg` over `src/content`).
  Step 9 (577-591) edits the portfolio pages without repeating the rule,
  and no control searches `dist/` or the PDFs for the name.
- **Fix:**
  state the rule for all eight files,
  add a control that searches `dist/` and the PDF text for the name and finds nothing,
  and replace the path in both documents with a neutral phrase.
- **Basis:**
  `rg` counts and the JS line search.

### A3. Provenance and stale text (Low)
- **Approval environment:**
  line 733 cites "(D5,
  adopted fixes)" for the approval environment.
  No decision holds it (see the unrecorded list).
- **Owner's choice:**
  lines 1008,
  1047-1048 and 1533 call the five-minute interval and the publish order the owner's choice.
  Decisions 191-194 and 240-241 call them adopted without a question,
  open to veto.
- **Already corrected:**
  "Where this design disagrees" items 1 and 2 (1515-1534),
  and lines 293 and 343-346,
  treat as live the decisions' wrong commit hash and wrong interval reason.
  The decisions file already corrected both (200-202,
  275-277,
  320-323).
- **Tag prefix:**
  lines 828-834 say the fifth round's "tag prefix selected by the timer" is satisfied.
  The decisions file calls it moot (284).
- **localStorage:**
  Part 5 item 9 (1468-1472) re-asks D6's `localStorage` choice and offers `sessionStorage` as the exit.
- **Fix:**
  reword each of these.

### A4. Smaller coverage gaps (Low)
- **GitHub links:**
  decisions 436-438 repair stale `github.com/Aquaticat/Monochromatic` links across the content.
  Design lines 110-111 attach the repair to the resume page.
  The stale links are in `portfolio-monochromatic` and `portfolio-website` (en and ca,
  four files).
- **PDF gate:**
  the gate's premise,
  "waits for the resume" (766),
  is spent.
  Lines 119-121 and decisions 360-371 say both PDFs were supplied.
  - The owner computes the expected hash from their own checkout,
    so the gate is circular.
  - It covers the resume only,
    not the CV.
  - Line 764 omits the package prefix on the path.
  - Step 12's `git log --oneline` (1369) cannot show a date.
  - The design already names the gate as a veto-open choice (1562-1565).
- **todo page:**
  lines 139-140 say `/zh/todo` and the others answer not-found "because the build still writes a page per slug".
  After the deletion the slug list holds no `todo` (`pages.ts:126-152`),
  so nothing writes those pages.
  The outcome is right;
  the reason is wrong.

## Question B: the mended parts

### B1. OIDC trust names an environment the assuming job lacks (High)
- **Where:**
  `aws` has no environment (719-720,
  732-739).
  Runbook step 7 (1311-1313) trusts `environment:site-publish`.
- **Evidence:**
  GitHub's OIDC reference says the subject claim "includes the environment name when the job references an environment" and carries the branch name only when it does not.
  So `aws` presents `repo:Aquaticats/Monochromatic:ref:refs/heads/main` (corrected 2026-12-04:
  this repository has the immutable subject on,
  so it presents `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main`;
  run 47337251580).
- **What fails:**
  `AssumeRoleWithWebIdentity` is refused on the first real publish.
  By then `release` has created the build and the origin has moved,
  so the origin is new and the mirrors are old.
- **Second problem:**
  step 7's check (1318),
  a dry run that prints the assumed role,
  has no job behind it.
  A dry run stops before `aws`.
- **Fix:**
  - Trust the branch subject (add `job_workflow_ref` if wanted),
    or give `aws` the environment and accept a second prompt.
  - Add an agent-runnable role-assume check on the throwaway role (this ties to A1).
- **Basis:**
  source (GitHub docs,
  fetched).

### B2. Public key is installed under a name systemd 251 to 257 ignores (High if the server's systemd is below 258; unread today)
- **Where:**
  lines 930-934 and 1241-1253,
  the mended M10.
- **Evidence:**
  - systemd's root `meson.build` defines `USER_KEYRING_PATH` as `import-pubring.gpg` in v255 and v257,
    and as `.pgp` only from v258 (with `.gpg` kept as legacy).
    NEWS lists the rename under "CHANGES WITH 258".
  - In v255 `pull-common.c` the single keyring chosen is `access(USER_KEYRING_PATH) ? user : vendor`.
  - The man page the design cites is from a current release (this machine has systemd 262).
    D8 accepts 251 and later.
- **What fails:**
  on 251 to 257 the `.pgp` file is never read.
  Every verification fails and no build installs.
  The step 3 check passes anyway,
  because it runs `gpgv` on the `.pgp` file.
  Requiring `.gpg` to be absent proves the wrong thing there.
- **Second problem:**
  systemd runs `gpg2` or `gpg`,
  not `gpgv` (`pull-common.c`),
  and `systemd-pull` (`sysupdate-resource.c` and `-transfer.c`).
  Step 4 checks neither is installed.
- **Fix:**
  - Install the same keyring under both names,
    or branch on `systemd-sysupdate --version`.
  - Check with `gpg --no-default-keyring --keyring <file> --verify`.
  - Add `command -v gpg` and a check that `systemd-pull` exists to step 4.
- **Basis:**
  source (systemd sources fetched).

### B3. `gpg --export-secret-keys` and `gpg --export` name no key (High if the owner's keyring holds other keys)
- **Where:**
  step 3,
  lines 1238-1242.
- **What fails:**
  with no user id,
  `--export-secret-keys` exports every secret key in the owner's keyring into `SITE_BUILDS_GPG_KEY`.
  `--export` writes every public key into the server's keyring,
  so the server would trust any of them (against D8's "the server holds its public key").
- **Fix:**
  pass the new key's fingerprint,
  or generate the key in a fresh `GNUPGHOME`.
  The key's two-year expiry (1238) will also stop every verification on its date.
  The design has no reminder or renewal step.
- **Basis:**
  inference from gpg's documented behaviour.

### B4. systemd-sysupdate binary path (Medium; the server's distro is unread)
- **Where:**
  `ExecStart=/usr/bin/systemd-sysupdate update` (990),
  and the bare `systemd-sysupdate` commands in steps 4,
  5 and 16.
- **Evidence:**
  on this machine (Arch,
  systemd 262) `/usr/bin/systemd-sysupdate` does not exist.
  The binary is `/usr/lib/systemd/systemd-sysupdate`,
  and the shipped `systemd-sysupdate-update.service` runs it from there.
  The design says it did not re-read `systemd-sysupdate(8)` (1014-1016,
  1501).
- **What fails:**
  the service dies with an exec failure at step 5,
  before the timer is enabled,
  so it fails safe.
  The runbook's bare commands may report "not found".
- **Fix:**
  have step 4 locate the binary and use its full path in the unit and the runbook.
- **Basis:**
  `ls`,
  `systemctl cat` and the shipped unit (real invocation).

### B5. No release exists when steps 4 to 6 run (Medium)
- **Where:**
  1263-1271,
  1277-1279,
  1303-1304.
  D2 says publish once,
  at the end.
- **What fails:**
  - The builds repository has no release until the first publish,
    so `releases/latest/download/SHA256SUMS` answers 404.
  - Step 4's check ("200") cannot pass,
    and its exit sends the owner to widen the production firewall in `hetzner.tf`.
  - Step 5's "answers 0" and step 6's "no update" cannot hold.
  - The enabled timer logs a failed fetch every five minutes until the first publish.
    That pollutes Part 5 item 8's "no failed fetch" check.
- **Fix:**
  - Measure firewall reach against an existing public release asset,
    using `--location` and printing `remote_ip`.
  - Say that 404 is the expected state before the first release.
  - Or enable the timer just before the first publish.
- **Basis:**
  inference,
  given the decision to publish once at the end.

### B6. The version string does not reach later jobs as written (Medium)
- **Where:**
  the chain at 728,
  and `needs.version.outputs.*` at 780-781,
  837,
  842,
  860 and 865.
- **Evidence:**
  GitHub's contexts page says the `needs` context holds outputs only from direct dependencies and not from dependencies of a dependency.
- **What fails:**
  with each job listing only its predecessor,
  `needs.version` is empty in `release`,
  `wait-origin`,
  `aws`,
  `fastly` and `verify`.
  - `release` would build `aquati.cat_.tar` and call `gh release create ""`,
    which fails after the approval.
  - The `version` job also needs a job-level `outputs:` map.
    Only `>> $GITHUB_OUTPUT` is shown (753).
  - Line 751 interpolates `${{ inputs.commit }}` into the script before the 40-hex check (Low).
- **Fix:**
  write `needs: [version, <predecessor>]` for each job,
  show the `outputs:` map,
  and pass the input through `env`.
- **Basis:**
  source.

### B7. Prune order and the missing `s3:GetObject` (Medium each)
- **Prune:**
  line 475-476 says the manifest has no entry for `site-build.json`.
  Line 852-855 says the job "writes `site-build.json` last,
  and prunes keys the manifest does not name" and skips `builds/`.
  If the prune follows the manifest write,
  it deletes the manifest.
  `/site-build.json` then answers 404 on the S3 name,
  and `verify` and `publish:aws` fail.
  Put the prune before the manifest write,
  or exclude `site-build.json` by name and assert it afterwards.
- **GetObject:**
  the role policy (1314) grants only Put,
  Delete and ListBucket.
  The job's last assertion reads `builds/<version>/SHA256SUMS` back (857-858).
  Rollback reads from `builds/` (1185-1187).
  Both need `s3:GetObject`,
  and `HeadObject` needs it too.
  The assertion fails with AccessDenied after the prune,
  and rollback fails.
  Add `s3:GetObject` and `s3:AbortMultipartUpload`.
- **Region:**
  line 1308 ("the region the distribution already uses") has no referent.
  CloudFront is global,
  and `configure-aws-credentials` requires a region.
- **Retention:**
  `builds/` has no retention rule (Low).
- **Basis:**
  inference from the design text.

### B8. Runbook order contradicts "publish once at the end" and the mirrors staying up (Medium)
- **Where:**
  steps 9 and 10 (1333-1356) sit under "Once",
  before the first publish (1365+).
- **What fails:**
  - Step 9's check (`publish:verify --base amazon.aquati.cat`,
    with a build id) needs the live bucket to hold a build.
    Only `aws`,
    after a real `release`,
    writes it.
  - After the live switch both AWS names answer 404 until the first publish,
    against D3.
  - Step 10 moves `fastly.aquati.cat` onto a service holding only a throwaway build.
- **Fix:**
  reorder as 1 to 8,
  then create the Compute service on its default domain,
  then the token,
  then the first publish.
  After that,
  do step 9 and the domain move,
  each followed by `verify`.
- **Basis:**
  inference.

### B9. "no-store on all four hostnames" has no mechanism on the mirrors (Medium, not verified)
- **Where:**
  246-257,
  466-473,
  486-487, 874.
- **What fails:**
  mirror headers come from per-object metadata,
  and the manifest rule forbids a `no-store` entry (473).
  Line 1331 and 1436 say a custom policy is outside the Free plan.
  I did not verify what CloudFront sends on a custom error response.
  The `verify` assertion "Cache-Control of each class" (486-487) may fail on the mirrors on a correct build.
- **Fix:**
  state what each name sends for an error,
  and assert `no-store` on the origin only.
- **Basis:**
  inference,
  unverified.

### B10. `test:caddy-block` does not say how it serves the block (Low)
- **Where:**
  492-495 and 516-543.
  The block listens on `aquati.cat`,
  with automatic HTTPS and a `/srv/...` root.
- **What fails:**
  a runner cannot bind 80/443 or obtain a certificate.
  Any textual rewrite of the address or root means the shipped lines are not what gets tested.
- **Fix:**
  specify a wrapper Caddyfile (global local certificates and ports,
  plus an import of the block).

### B11. Small items in the mended text (Low)
- **Timer sentence:**
  line 1022 says "with the timer enabled no release can reach the origin".
  It is inverted;
  it should say "without".
- **Timestamp:**
  `builtAt` (450) is a second timestamp,
  against "no second timestamp exists" (762).
- **Release job:**
  it shows no `GH_TOKEN` mapping (776-804),
  and no step places the downloaded artifact at `dist/`.
- **Dry run:**
  its `if:` mechanism is unwritten (629,
  693-696).
- **Rollback:**
  after a rollback to the oldest kept version,
  the next update's vacuum could delete the directory `current` points to.
  Doc:
  "no more than max minus one exist".
  Not run.
- **Date filter:**
  line 345 says a rename with content change "is an M".
  Git reports it as `R<100`,
  which `--diff-filter=AM` drops.
  I found no such commit in the `*.mdx` history (R100 only),
  so nothing is lost today.

## Choices no decision records (put to the owner as open to veto)

- **Builds repository:**
  public,
  created with `--add-readme` and one initial commit (name proposed in D9).
- **Bucket:**
  the name `aquaticats-aquati-cat-site` (global uniqueness unchecked),
  a missing region,
  and the `builds/` rollback prefix kept forever in the served bucket.
- **Approval environment:**
  `site-publish` with a required reviewer and "Prevent self-review" off.
  It gates `release` only,
  while the secrets are repository-level,
  so it protects no secret.
  The OIDC trust is tied to it.
- **Sweep as a gate:**
  the committed sweep driver (a new package feature) failing the publish on any console error,
  overflow or contrast failure.
- **Resume-PDF gate:**
  the `resume-pdf-sha256` input.
- **Server layout and timer:**
  - `InstancesMax=3`,
    `/srv/aquati.cat/releases`,
    seed `aquati.cat_0.0.0-seed` retired after "a week" (1401).
  - The transfer file name `70-aquati.cat.transfer` (renamed `70-aquati.cat.conf` on 2026-12-04,
    because systemd 255 reads only `.conf`),
    own unit and timer names (not the shipped timer),
    `OnBootSec=2min`,
    `RandomizedDelaySec=30s`.
  - A `/usr/bin/` path for the binary (see B4).
- **Build id and release:**
  - Build id format `YYYY.MM.DD.HHMMSS-<commit12>`,
    used as the tag,
    with an explicit `--latest`.
  - `dry-run` defaulting to true.
  - The `commit` input restricted to ancestors of `main`.
  - Seven-day artifact retention.
  - A 20-second poll with a 20-minute deadline.
- **Signing key:**
  ed25519 with a two-year expiry.
- **Public manifest:**
  `/site-build.json` on all four names,
  exposing the commit and file digests.
- **Cache rules:**
  `no-store` on errors (a third cache class),
  and `.pdf` excluded from fingerprinting and served `no-cache`.
- **Fastly token:**
  scopes `global` and `purge_select`,
  with no purge step anywhere.
- **404 page:**
  which language the single `404.html` uses.
- **Code and wording:**
  - The word pairs "Correct" and "Not this one".
  - `hyphens: auto` for Catalan.
  - The manifest's field values.
  - The `localStorage` key `theme`.
  - The replaced dev `Caddyfile`.
  - The `--from-release` rollback and the lack of a rollback task.
  - The `AllViewerExceptHostHeader` fallback.

## What I found sound

- **Caddy block (real invocation):**
  `caddy adapt` v2.11.9 on the block plus a file named exactly `tls13` holding the multi-line `tls { protocols tls1.3 }` exits 0.
  The output has the order `rewrite`,
  then `no-cache`,
  then the `@hashed` header,
  then `file_server`,
  with `precompressed` set to `br`,
  `gzip`,
  `zstd`.
  The error route runs `no-store`,
  `rewrite /404.html`,
  then `file_server`.
  The TLS policy carries `protocol_min` `tls1.3`.
  So the stand-in claim and the `route` ordering hold.
  I did not (the rest of this line was cut by the output filter when the page was written)
- **Timer enabling:**
  the mended H1 works as written.
  Step 6 enables the timer after the seed and the paste,
  and its checks are right (the exceptions are B4 and B5).
- **Release script order:**
  - It writes `notes.md` first.
    `gh release create` has `--latest` and the draft-then-upload-then-publish text,
    and warns that the steps are not atomic.
    The `--target` default is the default branch.
    `gh repo create` takes `--add-readme` and `--public` (local `--help`).
  - `sha256sum --binary` output matches systemd's parser.
    v255 `sysupdate-resource.c` expects a binary or text marker after the digest and refuses escaped names.
  - `Path` plus `/SHA256SUMS` and `.gpg` match the source,
    and redirects are followed (`src/import/curl-util.c:243` sets `FOLLOWLOCATION`).
  - Not independently checked:
    whether the version string is a valid `@v` (the transfer-file source calls `version_is_valid`).
- **Transfer file keys:**
  the `InstancesMax=` floor of 2 holds (v255 `sysupdate-transfer.c:227`).
  A relative `CurrentSymlink` resolves under the target path (v255 `sysupdate-transfer.c:1202`),
  giving `/srv/aquati.cat/releases/current`.
  `ReadOnly=` left off is fine.
- **Rollback swap:**
  `ln --symbolic --no-dereference --force` then `mv --no-target-directory` is one rename,
  which is sound.
- **Citations:**
  - `postprocess-excludes.ts:15-25`,
    `pages.ts:126-152`,
    `Caddyfile:9-10`,
    `mise.toml:57-60`,
    `hetzner.tf:360-367` and `:588-590`,
    `ide-release.yml:15`,
    `:50`,
    `:62-63`,
    `:614-616`,
    `:666` and `:748`,
    `toolchain.lock.json:347`,
    `README.md:79-84` and `:295-303`.
  - `src/build.ts:333` (`validLangs`) and the `cloudfront/README.md` 502 note.
  - `hetzner.tf` lists GitHub's ranges in `cdn_ips` (479-486) and widens `cdn_ips` to `/12` (584-590);
    `direction = "out"` rules exist (616+).
    Whether GitHub's `web` list covers `185.199.108.0/22` is unverified.
  - The `.agents/skills/choosing-technology` file and `playwright-image.yml` exist.
  - The diff-filter command on `about.mdx` printed eight commits on my run;
    the design's four dates are a subset.
    Every rename in `*.mdx` history is R100.
- **Decision coverage:**
  most rounds map cleanly to design parts (updated-date rule,
  not-found page,
  held branch first,
  triage bound,
  three exclusions,
  publish order,
  seed before paste,
  signing,
  firewall exit,
  five-minute interval).
