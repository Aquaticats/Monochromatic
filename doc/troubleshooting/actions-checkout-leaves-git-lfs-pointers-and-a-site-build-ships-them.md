# actions/checkout leaves Git LFS files as pointer text, and a site build copies the pointers as images

Recorded 2026-12-04T08:50:00-05:00,
after the aquati.cat publish of that morning
(build `2026.12.04.124636-e3b3f06f8575`,
run 47337251580) served every raster image of the site as its Git LFS pointer.

## Symptom

Every photo and screenshot on aquati.cat showed its alternative text in place of the picture,
on the origin and both mirrors.
The image requests answered 200 with the right type:

```text
$ curl --silent --write-out '%{http_code} %{content_type} %{size_download}\n' --output /dev/null https://aquati.cat/portfolio-website-homepage.2ea16bb0a7.avif
200 image/avif 131
$ curl --silent https://aquati.cat/portfolio-website-homepage.2ea16bb0a7.avif
version https://git-lfs.github.com/spec/v1
oid sha256:511ed95e904417a48803995e60d3aaf04927146012c0f0c1744f3cc1b3ed76be
size 114544
```

The committed file is 114544 bytes.
No check in the workflow failed:
`publish:verify` compares served files with the build's own manifest,
which listed the pointers,
and the sweep read requests and console messages,
and a pointer answers 200 and logs nothing.
The PDFs were unaffected,
because `.gitattributes` puts only raster image patterns in LFS.

## Root cause

`.gitattributes` at the repository root sends `*.png`,
`*.jpg`,
`*.jpeg`,
`*.gif`,
`*.webp`,
`*.heif`,
`*.avif` and `*.jxl` through the `lfs` filter,
so Git stores a pointer for each and Git LFS swaps the file in on checkout.
`actions/checkout` does that swap only when asked:
its `lfs` input is `'Whether to download Git-LFS files'` with `default: false`
([`action.yml` lines 83 to 85 at the pinned commit][checkout-lfs],
the commit `.github/workflows/site-publish.yml` pins).
The site's build job set `fetch-depth: 0` and `persist-credentials: false` and no `lfs`,
so the runner's tree held the pointer text at every image path.

The build copies `src/content/` and `public/` into `dist/` unchanged
(`package/ssg/aquati.cat/src/build/assets.ts`,
`generateAssets`),
fingerprints each copy by its bytes,
and converts a raster to AVIF only when it has no `.avif` sibling
(`package/ssg/aquati.cat/src/image/format.ts`),
which every image here has.
So nothing in the build read an image as an image,
and the pointers shipped under fingerprinted names.

The pointer's shape is fixed by the [Git LFS specification][lfs-spec]:
"Pointer files must be less than 1024 bytes in size",
"The first key is _always_ `version`",
and the version is compared by simple string comparison,
with the pre-release `https://hawser.github.com/spec/v1` still read.

[checkout-lfs]: https://github.com/actions/checkout/blob/de0fac2e4500dabe0009e67214ff5f5447ce83dd/action.yml#L83-L85
[lfs-spec]: https://github.com/git-lfs/git-lfs/blob/8e6e9f1894d8ec89b74222c3fc00cb183959afd9/docs/spec.md#L10-L32

## Verification

- `gh api repos/actions/checkout/contents/action.yml?ref=de0fac2e4500dabe0009e67214ff5f5447ce83dd`,
  decoded,
  shows the `lfs` input with `default: false` at lines 83 to 85.
- The runner image carries Git LFS:
  `images/ubuntu/Ubuntu2404-Readme.md` in `actions/runner-images` lists `Git LFS 3.8.1`
  (read 2026-12-04).
- The LFS server `.lfsconfig` names (`https://monochromatic-lfs.aquaticat.workers.dev`)
  answered an anonymous `POST /objects/batch` download request for the pointer's object with 200
  and a download link (2026-12-04),
  so a runner needs no credential to pull.
- The repository holds 1689 files under the LFS patterns,
  about 248 MB;
  `package/ssg/aquati.cat` holds 20 of them.

## Verified workaround

The build job pulls the site's own LFS objects after the checkout
(`.github/workflows/site-publish.yml`,
step "Fetch the site's pictures,
fonts and documents from Git LFS"):

```yaml
# .github/workflows/site-publish.yml
- name: Fetch the site's pictures, fonts and documents from Git LFS
  run: |
    git lfs install --local
    git lfs pull --include="package/ssg/aquati.cat/**"
```

and the build refuses a pointer before it writes anything
(`package/ssg/aquati.cat/src/build/refuse-git-lfs-pointer-files.ts`,
called from `generateAssets`),
naming each pointer and the same `git lfs pull` command.
Its suite fails when the check is removed:
with `isGitLfsPointerFile` forced to answer false,
`test:unit` failed the two pointer cases and the refusal case
(2026-12-04,
commit `515f014eed`).
The sweep also fails a page whose image does not decode
(`package/ssg/aquati.cat/sweep/page-metrics.ts`),
and its control plants this very pointer as an `image/avif` data URL
and requires the finding in every load (commit `eb0dbe5522`).

Tradeoff:
the pull covers one package,
so a site that starts using an LFS image from elsewhere in the repository needs the `--include` widened;
the build's refusal says so the first time it happens.

## What does not work

- `lfs: true` on `actions/checkout`:
  it downloads every LFS object of the commit,
  about 248 MB for 20 files the site needs.
- Relying on `publish:verify` or a request-status check:
  the pointer is a real file the build listed,
  so its digest matches and it answers 200.

## Upstream filing decision

Nothing to file.
The `lfs` default is documented in the action's own `action.yml`,
and the defect was this repository's workflow.
`.out-of-scope/` holds no entry for `actions/checkout` or Git LFS.
