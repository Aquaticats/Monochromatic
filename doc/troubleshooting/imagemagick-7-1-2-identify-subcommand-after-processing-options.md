# ImageMagick 7.1.2-37 reads identify after processing options as an input file

## Symptom

Running ImageMagick's `identify` subcommand after image options fails with:

```text
magick: no decode delegate for this image format `identify' @ error/constitute.c/ReadImageInternal/764.
```

For example,
this command exits with status 1:

```sh
magick probe.png -crop 8x8+0+0 +repage identify -format '%w×%h\n'
```

Putting `-format` before `identify` does not print the image size either:
it exits with status 0 and writes an image file named `identify` in the working directory.

## Root cause

`magick` dispatches a command name only when it is the first argument.
`utilities/magick.c:145-165` looks up `argv[0]` in its command table,
then,
for `magick` only,
compares `argv[1]` with each subcommand name:
`identify` at `argv[1]` selects `IdentifyImageCommand`.
Once options have started,
a later `identify` argument reaches the normal image CLI instead.

`MagickWand/wandcli.c:111` sets `cli_wand->process_flags` to `MagickCommandOptionFlags`,
which in `MagickWand/wandcli-private.h:68-86` enables `ProcessImplicitRead` and `ProcessImplicitWrite`.
In `MagickWand/magick-cli.c:644-656`,
a non-option argument is handled as `-read`
when `ProcessImplicitRead` is set;
without the leading `-`,
`identify` is not an option (`MagickCore/option.c:2257`).

The ImageMagick 7.1.2-37 source at tag commit `7f2697b5372ddd9ee47a8ee9ddedfa996090b07f` shows the read path.
`MagickCore/constitute.c:761-766` throws `NoDecodeDelegateForThisImageFormat`
when no coder or delegate exists for the read filename `identify`.

## Verification

- Installed binary:
  `magick -version` reports `ImageMagick 7.1.2-37 Q16-HDRI x86_64 184dd4e82:20261206`.
- Working catalog:

  ```sh
  magick identify -format '%w×%h\n' probe.png
  magick probe.png -format '%w×%h\n' info:
  ```

  Both print the dimensions and exit with status 0.
- Failing catalog:

  ```sh
  magick probe.png -crop 8x8+0+0 +repage identify -format '%w×%h\n'
  ```

  This prints the error in section `Verification` and exits with status 1.
  The variant `magick probe.png -crop 8x8+0+0 +repage -format '%w×%h\n' identify`
  exits with status 0 while creating the file `identify`.

## Verified workarounds

- Keep `identify` as the first argument when using the subcommand form:

  ```sh
  magick identify -format '%w %h' probe.png
  ```

- Or use the direct form that reads the image and prints metadata to `info:`:

  ```sh
  magick probe.png -format '%w %h' info:
  ```

  The direct form takes the same processing options before `-format`,
  such as `-crop`,
  and does not create a file named `identify`.

## What does not work

- Putting `identify` after processing options treats it as an input filename
  and raises `no decode delegate for this image format`.
- Putting `-format` before `identify` at the end of the command writes an
  output file named `identify` with exit status 0 instead of printing metadata.

## Upstream filing decision

No `.out-of-scope/` entry matches this case.
Searches of `ImageMagick/ImageMagick` issues and pull requests for
`NoDecodeDelegateForThisImageFormat identify` and `identify subcommand decode delegate` returned no matching threads.
No upstream filing is warranted:

1.  **Upstream fault:**
    The behavior follows the documented CLI grammar,
    with the command name first
    and the last argument as an output filename;
    this is an invocation error.
2.  **Fixability:**
    ImageMagick could add a later subcommand form,
    but none is documented as expected.
3.  **Supported use case:**
    Not established.
4.  **Contribution policy:**
    No project contribution-policy claim is needed because there is no defect to report.
5.  **Expected upstream response:**
    None indicated.
6.  **Tested upstream fix:**
    None.
    The diagnosis is a corrected invocation,
    not an upstream patch.

### Draft, do not file as-is

~~~md
No upstream report is proposed.
The failure comes from passing `identify` after image options,
where ImageMagick 7.1.2-37 treats it as an input filename;
`magick identify ...` and `magick <image> ... info:` are the supported forms.
~~~
