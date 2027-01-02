# monochromatic-machine-image-recipe

Unapproved and non-final.
Written by Claude on 2027-01-02T09:05:37-05:00.
This is piece 1 of [`doc/planning/mvm-bakes-an-image-from-a-recipe-handed-in.md`](../../../doc/planning/mvm-bakes-an-image-from-a-recipe-handed-in.md):
reading a recipe,
checking it and computing its digest.
No provider is asked and no image is baked here.

A recipe is one folder holding `recipe.json` or one `.sh` or `.ps1` script.
A folder's `recipe.json` maps a system (`ubuntu`,
`cachyos` or `windows`) to its `base` and its `script`,
a relative path inside the folder.
A single script is a recipe for `ubuntu` or `cachyos` when it ends in `.sh`,
or for `windows` when it ends in `.ps1`,
unless the caller names the system.

`read_recipe` reads the folder or script in one pass,
refuses a wrong recipe with a sentence naming the file and what is wrong,
and returns the name,
system,
base,
script path,
files and digest.
What it refuses:

- a path that is missing,
  a link,
  or neither a regular file nor a folder;
- a folder without `recipe.json`,
  invalid JSON,
  a target that is not an object with string `base` and `script`,
  no target,
  or several targets when no system was chosen;
- an unknown system or a base the system does not know;
- a script path that leaves the folder (`..`,
  an absolute path,
  a backslash,
  a colon or an empty part),
  names no file in the folder,
  or is empty;
- a folder entry that is a link,
  a name that is not UTF-8,
  or a special file that is neither a regular file nor a folder;
- a recipe name holding anything but ASCII letters,
  digits and hyphens,
  or naming a built-in image;
- a recipe larger than `MAX_RECIPE_BYTES`,
  the largest message between a client and its server.

The digest is the first 32 hexadecimal characters of the SHA-256 of canonical JSON:
`{"base":...,"files":[{"executable":...,"path":...,"sha256":...},...],"system":...}`,
with files sorted by path and each file's `sha256` over its bytes.
It covers every byte of every file,
each file's relative name and whether any execute bit is set,
and the chosen system and base.
It leaves out file times,
the order a folder lists its entries in,
and where the recipe lies.
On a system without execute bits every file's `executable` is false.

What is open:
the bake command,
the server's recipe copy and the providers' bakes belong to later pieces.
The speed test of reading growth is still to be written.
