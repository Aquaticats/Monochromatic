# Variables that a folder sets after `cd`

## Status

Being built since 2026-12-27,
as `package/folder-variables/cli`.
The owner wrote:
"Build also a dedicated small cd env var manager anyway.
In the user wide config file,
the user specifies which env vars and values (as pairs of regexes) are allowed."
Everything else here was chosen by Claude.

This changes one sentence of
[the decision about chromapm and the launcher](../decision/chromapm-adds-folders-to-path-after-cd-and-the-environment-launcher-goes.md):
"Nothing of ours sets other variables in a terminal."
Folders on `PATH` stay with chromapm,
and this program never touches `PATH`.

## What a person sees

A project says what it wants,
in `.folder-variables.jsonc`:

```jsonc
// ~/work/some-project/.folder-variables.jsonc
{
  "HCLOUD_LOCATION": "nbg1"
}
```

The person says once what any project may set,
in one file for the whole account:

```jsonc
// ~/.config/folder-variables/allowed.jsonc
{
  // Everything is a regex and has to fit the whole text.
  // "in" are the folders of projects. ~ is your home folder.
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
    {
      "name": ["ACLOUDVENDOR_PROFILE", "BCLOUDVENDOR_PROFILE"],
      "value": ["production", "staging"],
      "in": ["~/work/customer-a", "~/work/customer-b"]
    }
  ]
}
```

After `cd` into the project the variable is set,
and after leaving it is what it was before.

`folder-variables init` shows the shells of this computer in a list,
and puts the hook into the start file of the shells that are ticked.
`folder-variables init --every-shell` does it for all of them without a question,
and `folder-variables init --no-shell` takes every line out.
A line written by hand counts as there,
and a line with the old `hook` command is replaced by the new line.
`folder-variables init fish`,
`bash`,
`zsh` or `pwsh` prints the hook itself.
The hook counts in shells without a prompt too,
so an agent's program that reads the start file once finds what the hook gives.
`folder-variables doctor` says when a shell of this computer lacks the line and what to type.

## How it decides

- An entry is three lists of regexes:
  names,
  values and folders.
  The owner first wanted one name,
  and changed that on 2026-12-27:
  "you might want to have ACLOUDVENDOR_PROFILE and BCLOUDVENDOR_PROFILE all allowed the same thing
  and this would get error prone with regex non-capturing groups."
  Every name of an entry goes with every one of its values.
  So names stand together only when they may have the same values,
  and `folder-variables doctor` shows for each name what it may be.
- A variable is set when one entry has a name,
  a value and a folder that fit.
  Nobody is asked about a project,
  and there is no list of trusted ones.
- Every entry has to say in which folders it counts.
  The owner chose that on 2026-12-27 ("Always"),
  against Claude's recommendation to leave it optional.
  An entry without `in` is a mistake in the file.
  The folder is the one that holds the file of the project,
  by its real path,
  so a link into an allowed folder does not help a project elsewhere.
  Whoever wants a value everywhere writes `.*`.
- A name can have several entries,
  each with values and folders of its own.
  The owner's example is a program that may be `prod` or `abTesting` in some folders
  and only `abTesting` or `staging` in others.
  One entry that fits is enough,
  so entries add up and none takes away what another allows.
  Where the folders of two entries overlap,
  the values of both count there,
  and `folder-variables doctor` says which entry allowed a value.
- What no entry allows is not set.
  The terminal says so on entering the project,
  each time,
  and again when one of the two files changed,
  but not while the person moves around inside of it.
  It shows the line that would allow exactly this name and this value.
  The program never writes that line itself.
- Without the file of the person nothing is ever set.
  With a mistake in it nothing is set either,
  and the terminal says where the mistake is.
- Some names make programs run other code,
  such as `LD_PRELOAD`,
  `NODE_OPTIONS`,
  `BASH_ENV`,
  `EDITOR` and `GIT_SSH_COMMAND`.
  A pair counts for one of them only when it names it letter by letter.
  So `.*` does not open that door by accident,
  and a person who wants it can still say so.
- A list of such names is never complete.
  So whole families belong to it by their endings,
  such as `_PAGER`,
  `_EDITOR`,
  `_COMMAND`,
  `FLAGS`,
  `_BASE_URL` and `_HOST`.
  It costs a person little,
  because names are mostly written out anyway.
- Some names lead a connection somewhere else,
  such as `HTTPS_PROXY`,
  `NPM_CONFIG_REGISTRY`,
  `SSL_CERT_FILE` and `AWS_ENDPOINT_URL`.
  With one of them a downloaded project could have a key sent to itself.
  They count only when a pair names them letter by letter,
  as those that run code.
- A pattern that allows more than it seems is pointed out.
  `folder-variables doctor` names a value that fits any text,
  and a dot in the name of a site that is not written `[.]`.
  The pair counts all the same.
- `PATH` is not set,
  and the message says that chromapm adds folders.
- The nearest file from the current folder upwards counts,
  and only that one.
  So a worktree has its own.

## What a value can be

```jsonc
// ~/work/some-project/.folder-variables.jsonc
{
  "HCLOUD_LOCATION": "nbg1",
  "TEST_DATABASE": "app_${USER}",
  "KUBECONFIG": "${configDir}/kubeconfig.yaml",
  "NODE_OPTIONS": { "append": "--max-old-space-size=4096", "separator": " " }
}
```

### Inserting

The owner chose "Variables and folder" on 2026-12-27.
A file that several people or worktrees share cannot know who uses it and where it is.

- `${NAME}` is a variable as it was before the project,
  and `${configDir}` is always the folder that holds the project's file.
  The owner chose that name,
  as it "avoids mistaking it for a PROJECT or some other env var",
  and TypeScript has
  [the same one](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-5-5.html)
  for the folder of a `tsconfig.json`.
  Other variables of the same file are not seen,
  and nothing carries over from one project into the next.
- There are no commands,
  functions or default values.
  A dollar sign means something only before a brace,
  and `$${NAME}` stands for the text `${NAME}`.
- The pattern checks the finished value.
  Otherwise a project could copy a key into a variable that goes somewhere else.
- When a variable to insert is not there,
  nothing is set and the terminal says which one is missing.
- Messages show the text of the file and never what was inserted,
  except for the folder of the project.
- The line that would allow a value has a gap for each inserted variable,
  such as `app_<what USER may be>`,
  and never `.*`.
  Copied as it is,
  it allows nothing,
  so the person has to think about what belongs there.
- A value is worked out on entering.
  A later change of the inserted variable counts after the next `cd` into the project.

### Appending

The owner asked "Should we only support append but not prepend?",
and Claude agreed.

- `append` puts a text behind what is there,
  with the `separator` between them:
  a space,
  a colon,
  a comma or a semicolon.
  When the variable was empty or not there,
  the text stands alone,
  because an empty part means the current folder in some lists of folders.
- The pattern checks only the new text.
  `NODE_OPTIONS` is why:
  `--max-old-space-size` sets the memory,
  and `--import` in the same variable runs code.
  With `--max-old-space-size=[0-9]+` a person allows the one and not the other.
- On leaving,
  only that text is taken out,
  also when something else was added meanwhile.
- There is no `prepend`.
  In a list of options the last one counts,
  so an appended one takes effect.
  In a list of folders the first one counts,
  so the person's own stay in front.
- Who needs the front inserts the variable,
  as in `"${configDir}/lib:${PKG_CONFIG_PATH}"`,
  and then has to write a pattern for the whole value.
  The owner wants that effort:
  "because prepending is arguably more risky here
  and this would make writing more intentional and knowledge-driven."

## How the shells do it

- The hook of a shell only decides when to ask,
  and the program decides everything else.
  It asks when another project's file counts than before,
  or when the text of that file or of the person's file is another one.
  A `cd` inside of a project,
  or between folders without one,
  asks nothing.
- What was set is written down in one exported variable,
  `FOLDER_VARIABLES_RECORD`:
  each name,
  what it was before and what the project made of it.
  The program reads it,
  takes back what belongs to the old project,
  sets what belongs to the new one and answers with a new record.
- A shell inside of another one,
  tmux and an agent get that record together with the variables,
  so they let go of them as well when they leave the folder.
  direnv and mise do the same.
- What was appended is taken out only where it stands as a whole item between its separators,
  together with one separator,
  so no half words and no empty items are left.

## What `folder-variables doctor` says

The name is the one that `secret doctor` and `wfwc doctor` have,
and that people know from `mise doctor`,
`brew doctor` and `npm doctor`.
It changes nothing.

- What is not in order:
  the hook is not loaded in this terminal,
  a shell of this computer lacks the line in its start file,
  a file cannot be read or has a mistake,
  or a pattern allows more than it seems.
- What the project of the current folder gets,
  what it does not get and why.
  A value that is not allowed is no fault,
  because that is what the file of the person is for.

## What must hold

- The hook asks before each prompt and when the folder changes,
  so `cd project && command` works in fish,
  bash,
  zsh and PowerShell 7.
- A variable that the person changed meanwhile stays as they left it.
- It works beside the hooks of chromapm and of `secret`,
  whatever order they are loaded in.
- A prompt without a change starts no program.
- A program that already runs as the person can change the file of the person.
  That is not something this protects against.

## What others do

Read on 2026-12-27.
No program was found that decides about the variables of a folder by pairs of patterns.

- sudo has the same pair for variables,
  in another place:
  "if the pattern includes an equal sign (=),
  both the variables name and value must match"
  (`env_keep` in the manual of `sudoers`).
  Its patterns know only `*`.
- Emacs has the same idea for the settings that a folder brings along
  ([Safety of File Variables](https://www.gnu.org/software/emacs/manual/html_node/emacs/Safe-File-Variables.html)):
  a list of pairs of a name and a value that count without a question,
  and a class of "risky" names that such a question never adds to the list.
  It asks about everything else,
  and it can trust a whole folder.
- sshd lets a person allow names with patterns (`AcceptEnv`),
  and not values.
  Its manual warns of `LD_PRELOAD`.
- direnv,
  mise,
  shadowenv and [cascade](https://github.com/unrss/cascade) ask about a file or a folder as a whole.
  What is allowed then can do anything.
- [envy](https://github.com/mre/envy) keeps the values themselves in the file of the person,
  so a project brings nothing.
