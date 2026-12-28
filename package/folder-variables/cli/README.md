# folder-variables

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Sets a project's variables after `cd`,
only as far as the person's allowed pairs of whole-text patterns permit.
Folders on `PATH` stay with `chromapm`,
and this program never touches `PATH`.

It is the small `cd` variable manager the owner asked for.
The design is in `doc/planning/variables-that-a-folder-sets-after-cd.md`.

## What it looks like

The recordings show the account's allowed file and the project's file,
then `cd work/some-project` sets `HCLOUD_LOCATION`,
and `cd ../..` takes it away again.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

The same scene in fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/folder-variables/cli/asset/readme/cd-into-a-project-sets-its-variable-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-fish-still-light.svg">
<img src="asset/readme/cd-into-a-project-sets-its-variable-in-fish-animated-light.svg" width="824" height="552" alt="Terminal recording in fish: folder-variables reads the allowed file and a project file, sets HCLOUD_LOCATION to nbg1 after cd work/some-project, prints &lt;nbg1&gt;, takes it away after cd ../.., and prints &lt;&gt;.">
</picture>
</a>

The same scene in bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/folder-variables/cli/asset/readme/cd-into-a-project-sets-its-variable-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-bash-still-light.svg">
<img src="asset/readme/cd-into-a-project-sets-its-variable-in-bash-animated-light.svg" width="824" height="552" alt="Terminal recording in bash: folder-variables reads the allowed file and a project file, sets HCLOUD_LOCATION to nbg1 after cd work/some-project, prints &lt;nbg1&gt;, takes it away after cd ../.., and prints &lt;&gt;.">
</picture>
</a>

The same scene in zsh:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/folder-variables/cli/asset/readme/cd-into-a-project-sets-its-variable-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-zsh-still-light.svg">
<img src="asset/readme/cd-into-a-project-sets-its-variable-in-zsh-animated-light.svg" width="824" height="552" alt="Terminal recording in zsh: folder-variables reads the allowed file and a project file, sets HCLOUD_LOCATION to nbg1 after cd work/some-project, prints &lt;nbg1&gt;, takes it away after cd ../.., and prints &lt;&gt;.">
</picture>
</a>

The same scene in PowerShell 7:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/folder-variables/cli/asset/readme/cd-into-a-project-sets-its-variable-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/cd-into-a-project-sets-its-variable-in-pwsh-still-light.svg">
<img src="asset/readme/cd-into-a-project-sets-its-variable-in-pwsh-animated-light.svg" width="824" height="552" alt="Terminal recording in PowerShell: folder-variables reads the allowed file and a project file, sets HCLOUD_LOCATION to nbg1 after cd work/some-project, prints &lt;nbg1&gt;, takes it away after cd ../.., and prints &lt;&gt;.">
</picture>
</a>

## What a person sees

A project says what it wants in `.folder-variables.jsonc`:

```jsonc
// ~/work/some-project/.folder-variables.jsonc
{
  "HCLOUD_LOCATION": "nbg1",
  "TEST_DATABASE": "app_${USER}",
  "KUBECONFIG": "${configDir}/kubeconfig.yaml",
  "NODE_OPTIONS": { "append": "--max-old-space-size=4096", "separator": " " }
}
```

The person says once what any project may set,
in `~/.config/folder-variables/allowed.jsonc`:

```jsonc
{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
    {
      "name": ["ACLOUDVENDOR_PROFILE", "BCLOUDVENDOR_PROFILE"],
      "value": ["production", "staging"],
      "in": ["~/work/customer-a", "~/work/customer-b"]
    },
    { "name": ["APP_ENV"], "value": ["prod", "abTesting"], "in": ["~/work/live/.*"] },
    { "name": ["APP_ENV"], "value": ["abTesting", "staging"], "in": ["~/work/dev/.*"] }
  ]
}
```

Every entry has three lists of regexes:
names,
values and folders.
A single text in place of a list and an empty list are mistakes.
Every name of an entry goes with every one of its values,
so names stand together only when they may have the same values.
`~` at the beginning of a folder pattern is the person's home folder,
and `.*` lets an entry count everywhere.

An entry fits when one of its names,
one of its values and one of its folders all fit.
All three are regexes that have to fit the whole text.
Several entries with the same name add up,
and none takes away what another allows.
Where two entries cover one folder,
the values of both count.
One entry that fits completely is enough:
a value of one entry never goes with a folder of another.
The folder that is checked is the real path of the folder that holds the project's file,
so a link that points at another project does not make that project count.
The nearest `.folder-variables.jsonc` from the current folder upwards counts,
and only that one.

After `cd` into the project an allowed variable is set,
and after leaving it is what it was before.
A variable the person changed meanwhile stays as they left it.
A value that no entry allows is not set,
and the terminal says so once and shows the line that would allow exactly this name and value here,
with every regex sign escaped.
The program never writes the allowed file.
Without the allowed file nothing is ever set,
and with a mistake in either file nothing is set and the terminal names the line.
Every name and value from either file is printed with the characters nobody can see made visible:
a line break,
an escape,
a control character or a direction sign.
`PATH` is never set,
and the message says that `chromapm` adds folders.

Some names make programs run other code,
and some lead a connection somewhere else.
A pair counts for one of them only when its name list names it letter by letter as an item of its own,
so `.*` and `LD_.*` do not open that door by accident.
The lists include the dynamic linker,
shells,
git,
ssh,
Node.js,
Python,
Perl,
Ruby,
Java,
make,
less,
editors and pagers,
build tools,
proxies and their small spellings,
certificate lists,
package registries and indexes,
Git configuration,
cloud endpoints,
container and Kubernetes configuration,
compiler and linker flags,
`RIPGREP_CONFIG_PATH`,
`FZF_DEFAULT_COMMAND`,
`FZF_DEFAULT_OPTS`,
`LESS`,
`BROWSER`,
`VIMINIT`,
`EXINIT`,
`INPUTRC`,
`IFS`,
`CDPATH`,
`HOME`,
`DOTNET_STARTUP_HOOKS`,
`PYTHONWARNINGS`,
`npm_config_`,
`CMAKE_`,
`GIT_DIR`,
`GIT_WORK_TREE`,
`GH_HOST`,
the names of this program,
of `chromapm` and of `secret`.
Families count by their endings and beginnings:
`_PAGER`,
`_EDITOR`,
`_COMMAND`,
`FLAGS`,
`_BASE_URL`,
`_API_URL`,
`_HOST`,
`_PROXY`,
`_CA_BUNDLE`,
`_COMPILER_LAUNCHER`,
`_LINKER`,
`_ENDPOINT_URL`.
A risky name that is not set says what it does,
also when no entry fits it at all.
`folder-variables doctor` names a value pattern that fits any text,
and a dot in a name or value pattern that is not written `[.]`;
the pair still counts.

## What a value can be

A value is either a text or an object with `append` and `separator`.

Inside a text,
`${NAME}` stands for the variable as it was before the project,
and `${configDir}` always stands for the real folder that holds the project's file,
even when a variable named `configDir` is set.
Other variables of the same file are not seen,
and nothing carries over from one project into the next.
There are no commands,
functions or default values.
A dollar sign means something only before a brace,
and `$${NAME}` stands for the plain text `${NAME}`.
What was inserted is never scanned again for more `${...}`.
The allowed value pattern checks the finished text,
so a key copied from another variable is checked too.
When a variable to insert is not set,
nothing is set for that name and the terminal says which one is missing.
Messages show the text of the project's file and never what was inserted,
except for the project's folder.
The suggested line leaves a gap in words,
such as `<what USER may be>`,
and the person narrows it.

The append form puts text behind what is there,
with `separator` between them:
a space,
a colon,
a comma or a semicolon.
When the variable was empty or not there,
the text stands alone.
The allowed value pattern checks only the new text after inserting.
On leaving,
that item is taken out as a whole item between its separators,
together with one separator,
so no half words and no empty items are left.
Several items appended at once go together.
A value that nobody touched becomes exactly what it was;
a value the person edited meanwhile stays as they left it.
When nothing else is left and the variable was not there before,
it is unset.
When the item is no longer there as a whole item,
nothing is touched.
A list of folders the person added to in front and behind loses only the appended item.
There is no `prepend`:
what stands in front of a list of folders wins over the person's own,
so whoever needs that writes the whole value with `${configDir}` and `${NAME}`,
and the pattern has to fit the whole value then.

## Loading the hook

Put `folder-variables` into a folder on `PATH`,
then type:

```sh
folder-variables init
```

It shows the shells of this computer in a list,
and the shells you tick get the hook in the file they read at start.
`folder-variables init --every-shell` does that for all of them without a question,
and `folder-variables init --no-shell` takes every line out again.
A line that you wrote by hand,
such as `eval "$(folder-variables init bash)"`,
counts as there,
and a line with the old `hook` command is replaced by the new line.
`folder-variables init fish`,
`bash`,
`zsh` or `pwsh` prints the hook itself.
The line works in shells without a prompt too,
so an agent's program that reads the start file once finds the project's variables.

The hook calls what was there before when it wraps `cd`;
in bash it wraps `pushd` and `popd` the same way.
In PowerShell it chains a `LocationChangedAction` that was there before and wraps a person's `prompt` function.
Another hook that wraps them works in either load order.
It keeps a person's `PROMPT_COMMAND`,
`fish_prompt` and `prompt` function,
their key bindings,
`$?`,
and `set -e`,
`set -u` and `pipefail` in bash.
In PowerShell on Linux a variable name keeps its case,
and setting an empty value is not the same as removing the variable.
A prompt without a change starts no program:
the hook compares the project's file and the text of both files with shell builtins,
or with the calls built into PowerShell and .NET,
with no marker files and no file times.
The program starts only when the project's file counts differently or the text of one of the two files changed.

What was set is written down in one exported variable,
`FOLDER_VARIABLES_RECORD`.
Apply reads it,
takes back what the old project set and prints plain export and unset lines,
or `set -gx` and `set -e` in fish,
or `$env:NAME = '...'` and `$env:NAME = $null` in PowerShell,
and a new record.
Without anything managed the record is unset.
A shell started inside another one,
such as `bash` in fish,
`pwsh` in bash or an agent,
inherits the record with the variables,
so it lets go of the project's values when it leaves too.
A record that cannot be read counts as empty and the terminal says so once.
`FOLDER_VARIABLES_HOOK` holds the number of the shell that loaded the hook,
so `doctor` can tell a hooked shell from a child shell that only inherited the number.

## `folder-variables doctor`

`doctor` changes nothing and reports in two parts.
First it names what is not in order:
the hook is not loaded in this terminal,
which includes a child shell that only inherited the hook number,
a shell of this computer lacks the line in its start file and the command that adds it,
a file cannot be read or has a mistake with its line,
or a pattern allows more than it seems.
Those make it end with status 1.
Then it says what the project of the current folder gets,
what it does not get and why,
which entry allowed each value,
and for every name of the project's file which value patterns it may have here.
A value that is not allowed is no fault and does not change the exit status.

## What it does not protect against

A program that already runs as the person can change the person's allowed file.
That is not something this protects against.
