# Windows dev-tools images leave Microsoft Build Tools out

The Windows `windows` and `windows-desktop` images carry the repository's dev
tools,
installed as a layer over the finished plain Windows template
([plan](../planning/mvm-default-images-carry-the-repositorys-dev-tools.md)).
This record covers one tool the plan asks about:
Microsoft's C++ Build Tools,
which provide `cl.exe` and `link.exe`.

## Decision

The images do not install Microsoft Build Tools.
The marker records `msvc=none`.
The GNU toolchain in the image (`gcc` and GNU `ld` from WinLibs MinGW-w64) is
the linker the repository's Windows GNU release job uses,
and the images build
and run Rust for `x86_64-pc-windows-gnu` with it.

## Why

### Size and install time

Microsoft documents the Build Tools' disk need as 2.3 GB to 60 GB depending on
the installed features,
and the Visual Studio installer's own requirement for
the current toolset (`--vcvars_ver`/latest MSVC for Desktop development with C++)
as 15.11 GB total space.
The repository's own installer tests and the container guide add that installing
Build Tools takes tens of minutes and needs far more memory than the other
tools:
the Microsoft container guide gives `-m 2GB` as the minimum for some
workloads and says the default 1 GB is not enough.
Our dev-tools layer bakes with a 6 GiB guest and a 30-minute script cap;
adding a multi-gigabyte MSI-tree install pushed that cap and the plain template's disk
margin.

The current plain templates are 7.47 GB (`windows`) and 12.09 GB
(`windows-desktop`).
A 15 GB Build Tools install would more than double the Server Core image and
exceed what the desktop template's free disk can hold without growing the
template again.

### Licence

Microsoft's Visual Studio 2022 Diagnostic Build Tools/Agent licence terms
state:

> Build Tools additional use right.
> Regardless of whether you have a Visual
> Studio license as described above,
> you may install and use copies of the
> software to compile and build C++ components that both have been released by
> their owner under an open-source software license approved by the Open Source
> Initiative and are reasonably required to build your applications ("Open
> Source Dependencies").
> You may not use the software pursuant to subsection (b) to develop and test
> the Open Source Dependencies,
> except,
> and only to the extent,
> minor
> modifications are necessary so that the Open Source Dependencies can be
> compiled and built with the software.

A dev-tools image is used by an agent to develop and test the repository's own
Rust crates,
not only to build third-party open-source dependencies at release
time,
and the licence also requires a Visual Studio licence for other C++
development.
An image handed to every guest therefore cannot rely on that additional use
right for all of its use.
Microsoft's own Q&A and download page also state that Build Tools require a
valid Visual Studio licence except for building open-source dependencies,
and that accepting the Build Tools terms does not establish a Community licence.

## What an MSVC job does instead

The `music-player-release` workflow builds its MSVC executables on GitHub's
`windows-2025` runner,
which already carries Visual Studio's `link.exe` and the
Windows SDK (`doc/decision/music-player-windows-linkers.md`).
An `mvm` Windows guest without MSVC can still:

- build and test the `x86_64-pc-windows-gnu` target with the image's Rust,
  MinGW-w64 `gcc` and GNU `ld`,
  which is the second Windows build the release
  workflow produces and the one whose linker decision the repository recorded;
- use `cargo nextest` (the MSVC-built binary needs the installed VC++
  redistributable,
  which the image carries);
- install Visual Studio Build Tools interactively if a job needs `link.exe`,
  under a Visual Studio licence that permits that work.

## Sources read on 2026-12-23

- Visual Studio 2022 System Requirements:
  <https://learn.microsoft.com/en-us/visualstudio/releases/2022/system-requirements>
  ("Requires 2.3 GB to 60 GB of available hard disk space").
- Install the Microsoft C++ (MSVC) Build Tools:
  <https://learn.microsoft.com/en-us/cpp/overview/acquire-msvc?view=msvc-170>
  ("Total space required 15.11 GB").
- Install Build Tools into a container:
  <https://learn.microsoft.com/en-us/visualstudio/install/build-tools-container?view=vs-2022>
  (`-m 2GB`,
  default 1 GB not enough for some workloads).
- Visual Studio 2022 Diagnostic Build Tools/Agent licence terms:
  <https://visualstudio.microsoft.com/wp-content/uploads/2022/07/Visual-Studio-2022-Diagnostic-Build-Tools_Agent-License_2022-July_EN.docx>.
- Microsoft Q&A on Build Tools for commercial use:
  <https://learn.microsoft.com/en-us/answers/questions/1683872/is-microsoft-c-build-tools-visual-studio-free-for>.
