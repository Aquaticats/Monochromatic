# Which files Git LFS keeps

## Status

Accepted for fonts,
videos and PDFs.
On 2026-12-31 the owner was told that moving the fonts,
videos and PDFs to Git LFS was the easiest remaining cut of the shallow clone,
and answered "Do it."
The exceptions are **Written by Claude**;
the owner has not accepted or rejected them.

## Decision

Git LFS keeps raster images,
fonts,
videos and PDFs.
The patterns are in `.gitattributes` at the repository root.

These stay whole in Git:

- the fonts a build puts inside a program or a page:
  those of the IDE,
  the system monitor,
  the desktop music player,
  the game and the word counter;
- the small recordings in `package/music-player/desktop-app/fixture/`,
  which tests compile in.

## Why the exceptions

A checkout that does not download LFS files leaves a short text file,
the pointer,
in place of each one.
The jobs that build and release these programs,
on Linux,
Windows and macOS,
download nothing from Git LFS.
`include_bytes!` takes a pointer without an error,
so a release would ship without its font.
The site build is different:
its job downloads the files,
and it refuses a pointer
([the incident](../troubleshooting/actions-checkout-leaves-git-lfs-pointers-and-a-site-build-ships-them.md)).

To move one of these fonts later,
first make every job that builds the program download it,
and make the build refuse a pointer.

## What a new file needs

- A job whose tests read an LFS file names it:
  an `lfs:` need in `package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts`.
- GitHub shows no preview of a video or PDF kept here,
  because the files are on the project's own LFS server.
