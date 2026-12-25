# The secret store without sops reads and changes one secret at a time

## Status

Discussed on 2026-12-24.
The owner then said:
"Build it.
Make your own choices."
What is being built is in [the decision about the first version](../decision/secret-store-first-version.md).
This page keeps what was said and tried before that.
The present store and sops are unchanged;
their design is [`doc/decision/env-local-json-store-loading.md`](../decision/env-local-json-store-loading.md).
The research and the leanings on this page are **Written by Claude**.

## The foundation the owner drew

Drawn on 2026-12-24,
after the page of four designs,
and the base for everything explored next.

- A key file at the user profile location,
  which only `secret` can read.
- A folder of secrets at the user profile location,
  holding every secret,
  each in its own file that the key file decrypts.
- A rules file at the user profile location that controls everything,
  for example which app passwords apply to which apps,
  and which app passwords have which privileges.
- A folder for app passwords at the user profile location.
  First drawn as encrypted app passwords that the key file decrypts,
  then changed:
  "we only store what's necessary for proving an app password used is in fact an approved and correct app password."
- "Each app should store its app password yourself",
  given as an impression;
  Claude agrees.
- "What we are never defending against:
  Programs reading each other's memory or env vars."
- It has to work on Alpine,
  Windows and macOS as well.
- The key is held by "a small service following the Bazel model" (answered 2026-12-24).
- The rules file is "protected,
  you confirm,
  and only the user-level rule file is protected" (answered 2026-12-24).
  Claude reads this as:
  a project may have a rules file too,
  which stays an ordinary file.
  By the owner's earlier answer such a file may only speak about the secrets beside it,
  so it can never open a secret of the user level.
- Asked how apps get their secrets,
  the owner called the question invalid:
  "Please prototype and use stuff as a user before throwing questions to me."
  The example in it,
  `secret run tofu plan`,
  also went against the earlier answer that programs are typed as usual.
- Working without a system keystore is paramount.
- Working without a person having to act,
  in normal use,
  is paramount too.
  "'Normal operation' - only counts starting apps,
  working around,
  doesn't count seeing/editing/updating individual secret manually as a human."
  So viewing or changing a secret by hand may ask the owner to confirm.
- "Not allowlisted = blocked."
- "And we support regex matching in a lot of places."
- App passwords are the top level of the rules file,
  and each one declares the apps that may use it.
  Claude had first put apps at the top,
  against the drawing.
- "My impression:
  apps should always be full paths."
  "Paths can also begin with ~/".

```jsonc
// ~/.config/secret/rules.jsonc
{
  "appPasswords": {
    "search": {
      "apps": ["/usr/local/bin/web-search"],
      "read": ["EXA_API_KEY", "LINKUP_API_KEY"]
    },
    "models": {
      "apps": ["/usr/bin/(pi|claude)"],
      "read": ["OPENAI_.*"]
    }
  }
}
```

Every entry is a regular expression that must match the whole text:
"It's better to make everything regex and no way to opt-out.
It would reduce potential user errors."

One error that leaves,
found in a trial:
a bare dot matches any character,
so `~/.local/bin/tool` also allowed `~/xlocal/bin/tool`,
which another program could create.
So `secret` refuses a dot that is not written `[.]`,
unless a quantifier follows it,
as in `OPENAI_.*`.
This check is Claude's addition.
The message for a blocked app suggests an entry written as such a pattern,
with `~/` for the home folder.
In the trial that line,
pasted as it was,
allowed exactly that app.

It has no secrets or rules kept inside a project,
which replaces the earlier split between a personal store and projects.

Tried the same day in a container,
with no terminal,
keystore or session bus:

- An app listed in the rules worked,
  because `secret` started it and gave it its app password,
  so the app stored nothing.
  That protects no better,
  as the memory trial shows,
  and the owner called the new password for each start "security theater".
- An app that is not listed,
  a missing or made-up app password,
  and an app password used for a secret outside its privileges were refused.
- Another program that started the listed app was not given the password or the secret.
- Reading the key file and editing the protected rules file were refused.
- A settings folder swapped in by another program was refused only because `secret` checked who wrote the rules.
- A listed app that sits in a folder the owner's programs can write to was rewritten,
  and the rewritten app got the secret.
- A program of the same short name placed first on the search path was refused,
  because the rules are compared with the full path after links are followed.
- An app listed by two app passwords was given both.
- A program that started the listed app itself,
  through `secret run`,
  read the secret from that app's memory.
  This computer lets a program read the memory of programs it started
  (`ptrace_scope` is 1).
- An app that kept its own app password and started as usual got its secret.
  A copied app password was refused when an unlisted program used it,
  because `secret` also checked which program was asking.
  The first version of that check believed the program's own arguments,
  and a program that named the listed app there got the secret.
  Looking at the program file itself stopped it.
  `secret` has to put its extra group right down for that look,
  or Linux hides the file from it.
  For a script it still sees only the interpreter,
  and has to believe which script is running.
  Code planted in the listed app through its environment still got the secret.
- With only a hash of each app password kept,
  `secret` cannot hand out a stored one,
  so it made a new random one for each start,
  kept its hash while the app ran,
  and removed the hash when the app ended.
  A leaked app password was refused after that,
  a hash used as an app password was refused,
  and another program could not add a hash of its own.
- A plain fast hash is enough as long as `secret` makes the app passwords itself,
  long and random.
  One chosen by a person would need a deliberately slow hash.
- `~/` worked in a plain path and in a pattern.
  It has to mean the home folder recorded for the account:
  a program that changed `HOME` to point at a folder of its own was refused.
- A Node.js tool has to be listed by its own file:
  listing `/usr/bin/node` would allow every Node.js program.

### What a review by DeepSeek found

DeepSeek looked for ways to break the layout on 2026-12-24.
Claude repeated the main ones on the trial program;
the results are in the evidence folder.

- `secret get ../key` printed the key file when a rule allowed `.*`.
  Fixed in the trial:
  a secret's name may hold only letters,
  digits and underscores.
- `sudo secret approve` overwrote a system file,
  because another program had put a link in place of the `protected` folder.
  The folder sits inside one the owner's programs can write to.
  Fixed in the trial:
  the folder is opened once,
  checked to be the administrator's and not a link,
  and only used through that opening.
- A program started with `no_new_privs` cannot use `secret` at all,
  since Linux then ignores the extra group right.
  Not fixed:
  it follows from giving the right to a program instead of to a service.
- There is no way yet to add,
  replace or end an app password.
- A pattern that is meant as a plain path but holds `+` does not match that path.
  Showing which files each pattern matches when rules are approved would reveal it.
- Its finding that suggested entries break for brackets did not hold on the trial program.
  They did break for quotation marks,
  which is fixed.

### Earlier systems that solve the same parts

Read on 2026-12-24.
A wider search is running.

- A key that only a helper program can read is an old pattern.
  [`ssh-keysign`](https://man.openbsd.org/ssh-keysign.8) is set to run as the administrator
  because the host keys are readable by nobody else,
  and [`unix_chkpwd`](https://man7.org/linux/man-pages/man8/unix_chkpwd.8.html)
  is "typically installed setuid root or setgid shadow" to check a password.
- systemd's [`run0`](https://www.freedesktop.org/software/systemd/man/latest/run0.html) moved away from that pattern.
  It uses a service instead,
  in particular for systems "where SetUID/SetGID support is not available",
  which is what [`no_new_privs`](https://docs.kernel.org/userspace-api/no_new_privs.html) causes.
- [SPIRE](https://github.com/spiffe/spire/blob/main/doc/plugin_agent_workloadattestor_unix.md)
  identifies a program by its path or by the SHA-256 of its file,
  as this layout does.
  It does so from a service,
  which has to run as the administrator or as the same person to see the program's file.
- [GitHub's tokens](https://github.blog/engineering/platform-security/behind-githubs-new-authentication-token-formats/)
  carry a prefix and a checksum,
  so a leaked one can be found by a search.
  App passwords could do the same.
- [systemd's credentials](https://systemd.io/CREDENTIALS/) call environment variables "problematic" for secrets,
  because child programs inherit them.

### One shape for Alpine, macOS and Windows

Written by Claude on 2026-12-24,
not decided.

A service that holds the key,
and that apps reach through a local connection,
exists on every system asked for.
A program with an extra group right does not:
Windows has nothing like it.

- **Tried on Linux**,
  under systemd and on Alpine without it.
  The listed app got its secret,
  also when started with `no_new_privs`,
  and an unlisted program was refused.
  The version with the group right worked on Alpine too,
  but not with `no_new_privs`.
- **Speed**,
  the middle of 40 requests:
  0.9 ms on Alpine for the service and 2.3 ms for the group right,
  4.0 ms for the service under systemd on the same busy computer.
  Starting the service anew for each request took 36.9 ms.
- **macOS**:
  a program without extra rights saw the path of the program that connected to it.
  [launchd](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingLaunchdJobs.html)
  starts such services.
  An installed service works;
  see "The service on a real Mac and a real Windows computer".
- **Windows**,
  read first in documentation and then tried:
  a service can ask [which process is at the other end](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getnamedpipeclientprocessid)
  of a named pipe,
  and [SPIRE](https://github.com/spiffe/spire/blob/main/doc/plugin_agent_workloadattestor_windows.md)
  identifies Windows programs by path.
  Chrome keeps its key with a privileged service there.
- The service has to look at the asking program as that person,
  or Linux hides the program's file from it.
- On Alpine every shell script looks like `/bin/busybox`.

`run0` cannot be the base:
it belongs to systemd,
which Alpine,
macOS and Windows do not have,
and it asks a person to confirm.
It can be one way to confirm a change made by hand,
beside `sudo`,
`doas` and the Windows administrator prompt.
`secret` only has to check that a change comes from the administrator,
and should name none of them.

Paths in the rules need one spelling for Windows,
such as `C:/Users/you/tools/x`,
since a backslash means something else in a pattern.

### What the owner's limit changes

- Putting a real value in an app's environment has no weak spot left that counts.
- Claude's argument against `secret` starting an app was that the app's memory can be read.
  That no longer counts.
  Starting an app through `secret` leaves no app password in a file for others to copy.

### What the wider search changes

DeepSeek's search is in [a research page](../research/prior-art-for-a-local-secret-store-2026-12-24.md).
The conclusions here are Claude's,
and not decided.

- **A service,
  not a program with an extra right.**
  bubblewrap,
  which many sandboxes use,
  [always sets `no_new_privs`](https://github.com/containers/bubblewrap/blob/main/README.md).
  1Password,
  the one product found that does this on Linux,
  macOS and Windows,
  uses a different check on each.
- **Never believe what a program says about itself.**
  SPIRE refused to use a program's command line,
  because ["it might be used with a false sense of security"](https://github.com/spiffe/spire/issues/5860).
  A tool that runs inside Node.js or Python can only be told apart by its command line.
  So such a tool should be started by `secret`,
  which then knows what it started,
  and asking with an app password should be for apps that are a program file of their own.
- **Hold on to the process,
  not its number.**
  polkit calls checking by process number alone
  ["now known broken"](https://polkit.pages.freedesktop.org/polkit/PolkitUnixProcess.html),
  since numbers are reused.
  The trial does exactly that.
- **A path in a folder your programs can write to proves little.**
  Microsoft says to
  ["avoid creating path conditions for standard user writable locations, such as a user profile"](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/working-with-applocker-rules).
  An entry that begins with `~/` is such a path.
- **Never fall back to something weaker.**
  Chrome's protection was bypassed because it
  ["silently falls back"](https://github.com/advisories/GHSA-763x-q553-5w8v) when its service could not be reached.
- **Hashes alone are fine for app passwords that `secret` makes itself.**
  OWASP calls SHA-256
  ["enough for a high-entropy random key"](https://cheatsheetseries.owasp.org/cheatsheets/Multi_Tenant_Security_Cheat_Sheet.html),
  with at least 128 bits of randomness.
- **A pattern also covers what is added later.**
  Kubernetes warns about this for its wildcards,
  [including things "created in the future"](https://kubernetes.io/docs/concepts/security/rbac-good-practices/).
  In sudo and AppArmor a simple wildcard stops at a slash;
  `.*` does not,
  so `~/tools/.*` covers every folder under it.
  `secret check` should list what each pattern covers now.

### One trial of everything together

Built and run by Claude on 2026-12-24,
in containers with CachyOS and Alpine.
Nothing here is decided.
A service holds the key,
the rules file has the owner's form,
some tools are started by `secret` and some apps ask for themselves.

What worked on both systems:

- Both ways gave the right secret,
  also with `no_new_privs`.
  A started tool kept its arguments and input,
  and got only the secrets its entry lists.
- A running app got a replaced secret at its next request,
  without a restart.
- Reading a secret by hand was refused without administrator rights and worked with them.
- An unlisted program,
  a copied app password,
  and a program claiming to be `secret` were blocked.
- With a mistake in the rules,
  or with the service stopped,
  nothing was given out,
  and the message said why.
- `secret check` listed the files each pattern covers now,
  and marked those that other programs could replace.
- The middle of 40 requests took between 2.8 and 5.8 ms over two runs on each system.

What it taught,
on CachyOS:

- **A path can be faked without administrator rights.**
  A program can give itself a private view of the disk
  and put its own file at a listed path there.
  Checking the path alone gave it the secret.
  Checking that the running file is the very file at that path stopped it.
- **A tool started by `secret` can be attacked from below.**
  In such a private view the listed tool stayed untouched,
  but the shell that runs it was swapped,
  and the thief got the secret.
  It stopped when `secret` refused to start tools for a program with a private view.
  The cost:
  `secret run` does not work inside sandboxes that use one.
  Asking with an app password still did.
- **`secret` has to be built in one piece.**
  Built the usual way,
  another program's code could be loaded into it through the environment,
  and the service trusts `secret`.
  Built with everything inside,
  that code did not load.

What it does not show:

- Encryption was left out,
  and the service was started by hand.
- An app that asks can still have code planted in it through its environment,
  as an earlier trial showed.
  `secret run` clears the environment first.
  Claude called it the stronger way for that reason;
  using it showed that this breaks ordinary settings,
  and that a listed tool can be made to give its secret away regardless.
- macOS and Windows were not part of it.

### Using it for everyday tasks

Done by Claude on 2026-12-24 with real `tofu`,
`hcloud`,
`gh` and `node`,
made-up keys,
and no network.
Nothing here is decided.

**A list of apps does not protect a secret that a listed tool gives away.**
An unlisted program was refused when it asked `secret`.
Then it used the listed tools as anyone would,
and had every key:

- `gh auth token` prints the token.
- `hcloud` sends its token to whatever address `HCLOUD_ENDPOINT` names.
- `tofu` shows a variable that a folder of the thief's own declares as an output.

Clearing the environment stopped only `hcloud`.
So Claude's earlier statement that only listed apps got secrets holds for the small stand-in programs of those trials,
not for real tools.

**What using real values was like**,
with a link named after each tool so that it is typed as usual:

- The tools and an own Node.js command worked.
- With the environment cleared,
  `hcloud` ignored the address set in the shell and turned to the real service,
  and `TF_LOG` did nothing.
  Keeping the person's settings and dropping only those that load code fixed both.
- A tool called by its full path,
  or from a task with a `PATH` of its own,
  got no secret and no message.
- With the service away,
  `tofu version` failed although it needs no secret.
- Own Node.js code that asks with an app password is seen as `node`.
  Another Node.js program with the copied password got the key.
- A plugin in a running program saw a replaced secret only when it asked again.

**What using stand-ins was like**,
with a stand-in in the environment of every program:

- All of those tasks worked as typed,
  by full path,
  in a server started by an agent,
  and in a running program after its secret was replaced.
- The same thief got only stand-ins.
  It could still use a service through the go-between.
- With the go-between away,
  every secure connection of that shell failed,
  also to sites without a secret.
- `tofu` was tried without a provider,
  since that needs the network.

**The Bazel model removes most of that weak spot.**
[Bazel](https://bazel.build/run/client-server) starts its server when a client finds none,
stops it after a time without use,
and replaces it when the version differs.
systemd did the same for the go-between:
it started at the first connection,
stopped when idle,
came back as the new version after its file was replaced,
came back after being killed,
and served five requests that arrived together while it was stopped.
In Bazel the client starts the server.
Here the system has to,
since a program of the owner's may not read the key.
Alpine has no systemd,
but its `inetd` did all of the same there,
from the package `busybox-extras`.
On macOS and Windows it was tried on real computers,
under "The service on a real Mac and a real Windows computer".

#### The service on a real Mac and a real Windows computer

Tried by Claude on 2026-12-24 with made-up keys and removed again:
macOS 27.2.1 on arm64,
and Windows 11 IoT Enterprise LTSC.

- **macOS does all of it.**
  `launchd` started the go-between at the first connection.
  It stopped when idle,
  came back as the new version and after being killed,
  and served five requests at once from a stop.
  A first use took about 170 ms and later ones about 16 ms,
  with the go-between written in Node.js.
- **Windows does it for apps that ask,
  not for the go-between.**
  A service starts when a program opens its named pipe:
  about 60 ms from a stop,
  1 ms while running.
  It ran under an account of its own.
  Windows' list of things that start a service has no "first connection to a port",
  which is what a go-between needs.
  So there the go-between has to keep running;
  the one in Node.js used 47 MiB.
- **The key stayed closed to ordinary programs on both.**
  On Windows a program without administrator rights could not read the store,
  stop the service or replace its files.
- **Windows names the asking program**,
  but only when the service looks as the person who asks,
  the same as on Linux.
  An unlisted copy of the same program was blocked.
- **The service's files must be on the Mac's own disk.**
  macOS did not let a system service read files on an external drive,
  and that drive ignored who owns a file.
- **A service that fails at its start is restarted without end on macOS**
  while a program waits for it.
  The first try did that more than 4,600 times in under five minutes
  before it was stopped,
  and the waiting program never got an answer.
  So the service has to stay up and answer with its error instead of ending.

The go-between needs programs to accept its certificate.
What was enough:

- Node.js:
  a setting,
  on all three.
- `gh`:
  a setting,
  on all three.
  On Linux it first seemed to need the system's trusted list.
  The cause was the AppArmor rule set for `gh` on the owner's computer,
  which did not let it read the certificate's folder.
  In `/usr/local/share/ca-certificates`,
  which that rule set allows,
  the setting was enough.
- `hcloud` on Linux:
  a setting.
- `curl`:
  a setting on Linux and macOS.
  The one that comes with Windows wants the certificate in Windows' own list,
  and an answer to whether the certificate was withdrawn.
  It worked once the certificate named the go-between as the place to ask,
  and the go-between answered.
  Without that,
  the `curl` setting `ssl-revoke-best-effort` was enough too.
- Python on Linux:
  a setting,
  once the certificate named the authority key that signed it.
- Adding the certificate to a Mac's own list was refused without a person at the screen,
  so that would be a step at installation.

#### Recorded in use

[A page with recordings](the-secret-store-without-sops-recorded-in-use.html) shows the store in use.
The owner asked for asciinema recordings when offered a small real version to try,
and Claude made them with a prototype on 2026-12-24.
Since 2026-12-25 the page shows the finished program instead,
because the owner asked for "the real one".
What this section and the next ones say about the prototype is how it was then.
What holds now is in [the decision](../decision/secret-store-first-version.md).

The prototype's rules file names each secret,
the sites it may go to,
the header it is sent in,
and other names programs know it by,
such as `TF_VAR_hcloud_token` for the token `hcloud` calls `HCLOUD_TOKEN`.
Stand-ins exist only in a shell opened with `secret shell`,
and stop counting when that shell ends.

#### Every kind of secret

The owner asked on 2026-12-24 how it is controlled which key goes to which site,
and why the recording made one believe it.
The recording had only shown `secret list` printing the rules.
Now one shows what each site received.
The owner also said:
"And the demo only shows keys that are api keys covering a fixed range of web addresses.
This is unrealistic and breaks one of the purposes of the demo:
Show how it behaves under every situation."

Claude then put each kind through the prototype,
with real `gh`,
`npm`,
`git`,
`curl`,
`psql`,
`restic` and `ssh`.

Stand-ins fit secrets that are sent to a website:

- in a header,
  in a named field of the text,
  or as a login name and password,
  also for `npm`,
  `git` over https and websockets;
- to one address or to many that follow a pattern.
  An address nobody listed,
  a site one is sent on to,
  and a false site with the wrong certificate did not get the real key.
  A pattern that is too wide did give it to a thief's site.

They do not work for:

- a program that still runs after its shell has closed;
- scheduled jobs and services that have no shell,
  which is not solved.

Other secrets need the real value in the program:

- Database passwords,
  passphrases and keys that sign.
  The program has to be listed.
  Any program that can start it can then get the value:
  `psql` printed its password when asked to.
- **A stand-in must never lock anything.**
  `restic` made a backup with a stand-in as its passphrase without complaint.
  From the next shell it could not be opened any more.
  So the kind of each secret has to be stated,
  and only those with a site may get a stand-in.
- SSH worked in a better way:
  an agent held by the service signs in,
  and no program can read the key.
  The same is possible for other kinds,
  but has to be built for each.

Tried after that:

- A certificate with a private key worked when the service showed it.
- A key in a file worked in the shell that wrote the file,
  not in the next one.
- A container worked when it shared the computer's network
  and was given the stand-in and the certificate.
- One real website,
  `postman-echo.com`,
  received a made-up key only when its rule allowed it.

#### HTTP/2, HTTP/3, websocket and programs that do not cooperate

The owner asked on 2026-12-24:
"Can we support http 2,
3,
and ws properly?"
and:
"On 'properly' - 'properly' sometimes means loosening
(within limits,
declarations,
defaults,
by us or user).
Can we also support programs that ignore the service,
or bring their own list of certificates properly?"

Claude wrote a service in Rust and tried it with `curl`,
`grpcurl`,
Node.js and a small Rust program.
How exceptions are written is a proposal,
not decided.

- HTTP/2,
  gRPC in all its forms and websocket work the usual way.
  Answers and uploads in parts are passed on as they come.
- HTTP/3 does not pass through a go-between that programs are pointed at.
  Programs that also speak HTTP/2 use that.
  For the others there is `secret run`.
- `secret run` starts a program in a network of its own
  where every name leads to the service.
  A program that ignored the service got its key swapped that way,
  and HTTP/3 worked.
  It can then only reach websites,
  so it is not for a whole shell.
- A program with its own list of certificates can be declared with `realValueFor`,
  for one secret.
  It gets the real value,
  and its connections go unopened to the sites of that secret and nowhere else.
  Another site and an address by number were blocked,
  and a program that asked the service for the value itself was refused.
  If the program can be made to print its key,
  a thief can still get it.

From strict to loose:
a stand-in;
a stand-in with all connections led to the service;
the real value with only its sites;
the real value without limits.
The first is the default,
and the last two have to be written in the rules.

`secret run` uses network and user namespaces of Linux.
It worked on Alpine too,
with a real website.
macOS and Windows have nothing as simple:
there such programs stay without a key,
or get the real one without limits.

#### What Gemini Neon found

The owner asked on 2026-12-24 for Gemini Neon,
through the `agy` command,
to look at the page.
It read the page,
its pictures and every recording.
Its verdict was no:
it would not replace sops with this as shown.
Claude repeated its attacks on the prototype the same evening.

Right,
and changed in the prototype:

- The service replaced the stand-in in every header and in the address.
  A site that repeats one of them back gave out the real key.
  Now it replaces only in the header,
  or the part of the address,
  that the rules name for that secret.
- Stand-ins could be guessed,
  so programs outside the shell could use them.
  Now each carries the shell it was made for and a proof from the key,
  and counts only while that shell runs.
  This does not stop a program of the same person from opening such a shell itself.
- `sudo secret show` did not ask again after one confirmation.
  A `sudo` rule for `secret` now makes it ask each time.
- The page said that app passwords exist only in two recordings,
  which a third contradicted,
  and several sentences claimed more than was shown.

Right,
and still true:

- A thief can do anything the key allows while it runs on the computer,
  such as deleting a server or adding a key of its own to the account.
  Only a key with fewer rights limits that.
- Programs with a built-in list of certificates refuse the service.
  A small Rust program did,
  and 7 `Cargo.lock` files in this repository contain such a list (`webpki-roots`).
- The key has to lie on the computer where the service can read it.
  Encryption then protects copies and backups,
  not against the administrator.
- Nothing has been tried against real sites.

Not so:

- The rules do match the whole name of a site.
  A look-alike site and a request that only claimed to be for GitHub got the stand-in,
  also before the changes.
- Starting when needed is not tied to systemd;
  it was tried on Alpine and on a Mac.
- Python's `requests` worked with a setting.

#### AppArmor and SELinux

After the recordings the owner said on 2026-12-24:
"My impression:
We should integrate (word used broadly) with apparmor/selinux when they are there,"
and "Other apps storing their own app passwords could benefit from apparmor/selinux too."

Tried by Claude the same day,
in virtual machines with Ubuntu 24.04 and Fedora 43.
What follows for the design is Claude's reading,
not decided.

Both put a label on a program when it starts,
and a service can ask the kernel for the label of whoever connects.

- **They tell two scripts of one interpreter apart.**
  A listed Python script got the secret and another one was refused,
  on both systems.
  Until now `secret` only saw `python` or `node`.
  The script has to be started directly:
  as `python3 script.py` it had no label of its own.
  Two Node.js scripts were told apart the same way when this was recorded for
  [the page](the-secret-store-without-sops-recorded-in-use.html#labels).
- **SELinux keeps the app password for its app.**
  Another program of the same person could not read the password file,
  look at it or move it.
  AppArmor cannot do that:
  it only limits programs that have a rule set,
  so any other program still read the file.
- **A rule set that only names an app is not enough.**
  Code planted through the environment ran with the app's label on both.
  A rule set that also restricts the app stopped that.
- **With restricting rules,
  every attack that was tried failed on SELinux.**
- **AppArmor needs two more things.**
  Any program without a rule set could claim the app's label,
  until `kernel.apparmor_restrict_unprivileged_unconfined` was set to 1.
  A private view of the disk also gave a thief's script the label,
  so the service has to refuse those.
  With all of it in place the attacks failed there too.

Where AppArmor is on but that setting is 0,
an ordinary program can claim another label:
`aa-exec` does it without any extra right.

What this does not change:

- It does not help for `gh`,
  `hcloud` or `tofu`.
  A thief can start those itself,
  and they then carry the right label.
  Stand-ins stay the answer for them.
- Alpine without a rule set,
  macOS and Windows have to work without it.

The owner also allowed on that day to widen the AppArmor rules on their computer
if Claude finds it appropriate.
Nothing was changed:
`gh` only needed the certificate in a folder its rule set already allows.

#### What stand-ins cannot cover

Of the secrets that active code uses,
read in that code on 2026-12-24,
nearly all are sent in a header,
which the go-between replaces.
IPinfo's token is sent in the web address:
the first go-between left the stand-in there and the pretend service refused it,
and it worked once the go-between replaced it there too.
OVH's application secret signs requests and is never sent,
and its consumer key is part of what is signed,
so that program needs the real values.
Secrets that only paused code or no code uses were judged by their names.
That is where an app password still has a job.

### There is no approve step

The owner asked on 2026-12-24 what "approving rule changes" meant,
since the rules have no approval workflow.
They do not:
it was one of Claude's three options for how the rules change,
and Claude had begun to write about it as if it were settled.

What remains is a question,
not a workflow.
If any program can write the rules file,
any program can list itself,
and "not allowlisted = blocked" stops holding.
Claude now ranks this first:
the one rules file is protected like the key,
and changing it by hand asks the owner to confirm,
as changing a secret may.
Without an approve step,
the system file that `secret approve` could overwrite is no longer at risk from it.

### What the layout leaves open

Shown with recorded trials and a rules editor in
[a page of choices](the-secret-store-without-sops-choices-the-drawn-layout-leaves-open.html);
the trials are in [the evidence folder](the-secret-store-without-sops-evidence/README.md).
None is decided.

- Whether only a program with an extra right can read the key,
  as in the trial,
  or a small service that runs all the time or starts when asked.
- How app passwords are added,
  replaced and ended.
- How `secret` recognises a tool that runs inside an interpreter such as Node.js,
  whatever way it was started.
- How an app password works from a container or another computer,
  where `secret` cannot see which program is asking.
- How the rules change:
  edited freely and approved with `sudo`,
  edited only with `sudo`,
  or edited freely.
- What a pattern must match:
  the whole name,
  or any part of it.
- Apps that only look for a variable:
  the real value in their environment,
  a stand-in,
  or not supported.
- Listed apps in folders the owner's programs can write to:
  allowed,
  checked by fingerprint,
  or run from a protected copy.
- What a blocked app is told.
- How the owner reads one secret by hand,
  which no trial covers yet.

## What the owner asked for

- Remove sops,
  because `sops --version` contacts the network by default.
- Read one secret without retrieving all of them.
- Remove or update one secret without seeing the others,
  and without the old value of that secret being shown.
- Whatever replaces sops meets all of these.
- Look deeper into whether an existing tool does this,
  because the owner doubts the claim that one has to be written.
- Reading or changing one secret leaves the others encrypted
  ("Others stay encrypted",
  the owner's pick of 2026-12-24).
  This rules out sops,
  which decrypts every entry on each read.
- DeepSeek searches for existing tools,
  and its findings are not rechecked.
  Meanwhile a design of our own is drafted.
- If we write our own,
  its language brings no unavoidable delay of 20 ms or more,
  and it is not Go.
- Moving to a new key is fine.
- fnox's weak spots
  (a swapped entry goes unnoticed,
  its size,
  settings merged from parent folders) "kinda bother" the owner.
- The tool can say which secrets are always or never put into the shell,
  and in which folders,
  and fills and clears them on `cd`,
  "and more".
  The reason is what Mise did from `~/.bashrc`:
  it put every secret,
  decrypted,
  into every shell.
- "Personal rule file allows every rule;
  rule file co-located with a secrets file in a project allows only rules applying to the secrets in the secrets file.
  Co-locate here means the rule file and the secrets file are siblings."
- An agent started from a shell that holds secrets gets them:
  "Let agents have them;
  this is sometimes considered misconfiguration and sometimes considered delibrately convenient."
- "Write our own in Rust",
  over adopting dotsecenv or fnox.
- "One file per secret",
  over one file holding all of them.
- "Work right away,
  and a project's rules can only DICTATE the secrets beside them
  AND cannot set its own env vars not named like the secrets."
- Rules files are arranged by what gets the secrets,
  and a project's file names no folder,
  because it covers its own.
  The personal file may name folders.
- There is no "never" setting:
  the owner called it dead on arrival,
  since a secret that is not listed goes nowhere.
- A program with a rule gets its secrets when typed as usual.
- Present secrets are split between the personal store and the project by where they are used.
- The command is `secret`.
- "Only our program" can read the key file.
- No time limit on loaded secrets,
  and no log of which program read what.
  Hiding secret values in a started program's output stays.

The first round of questions,
answered 2026-12-24,
also asked about readable secret names,
other tools that contact the network,
and silencing the check meanwhile.
The owner answered "N/A" to those three,
so they are undecided and nothing follows from them.

## What sops does today

Measured on 2026-12-24 with sops 3.13.3,
a throwaway key and a throwaway store,
inside `unshare --net`,
with `strace --trace=connect` counting connection attempts.

- `sops --version` tried `github.com` and then `api.github.com`.
  `SOPS_DISABLE_VERSION_CHECK=true` or `--disable-version-check` stops it.
  Its own warning says a future version will stop checking by default.
- `sops --decrypt` and `sops set` opened no connection,
  and neither did `age --version`.
- `sops decrypt --extract '["A"]'` printed only that value.
- `sops set --value-stdin` replaced one value and printed nothing.
- `sops unset` removed one value and printed nothing.
- With another entry damaged,
  `--extract` failed,
  so sops decrypts every entry to return one.

The all-at-once experience therefore comes from `env-local-json`:
its command line offers `edit`,
`exec` and `migrate-age-identity`,
and `edit` opens the whole decrypted store
(`package/env-local-json/core/src/cli-arguments.ts`).

Two places in the repository still ask for the version without switching the check off:
the `sops` `system_binary` in the root `BUILD`,
and the terminal recorder
(`package/terminal-recording/recorder/Containerfile`,
`package/terminal-recording/recorder/src/container-package-and-module-checks.ts`).

## Tools read so far

These came from memory and repository records,
not from a full search.
sops,
age and fnox were run on 2026-12-24;
the others were read in source that day.
The search's own page will be `doc/audit/existing-tools-that-store-secrets-one-at-a-time-search-2026-12-24.md`.

### fnox 1.54.0

- Encrypts each value separately with age,
  in `fnox.toml`,
  with the names readable.
- `fnox get NAME`,
  `fnox set NAME` (hidden prompt or stdin) and `fnox remove NAME` exist.
- Its age provider decrypts the requested value,
  plus any secret that one refers to.
- Run in a `bwrap` box without network,
  `fnox` `version`,
  `--version`,
  `get`,
  `set`,
  `list` and `remove` made no internet connection attempt,
  while `sops --version` made some in the same box.
- `fnox get` took 5.1 ms in the middle of 40 starts,
  where `true` took 1.1 ms in the same box.
- With another entry damaged,
  it still read the healthy one.
- With two entries' ciphertext swapped,
  it returned the wrong secret with no message.
- Its shell hook was run in Bash and fish on 2026-12-24:
  it set the secrets on entering a folder and cleared them on leaving.
  By default it sets every secret,
  which is what Mise did.
  With `env = "exec"` at the top of `fnox.toml`,
  only secrets marked `env = true` reached the shell,
  and one marked `env = false` reached neither the shell nor `fnox exec`.
- A subfolder cannot change only that setting:
  a `fnox.toml` there holding just `env = true` for a secret replaced the whole entry,
  and the secret was no longer found.
  The encrypted value has to be copied into each folder.
- `fnox exec --only NAME` limits what one command gets.
- Its guide tells the reader to review the settings of an unfamiliar checkout before using the shell hook.
  No approval step was found in its guides.
- Its guide says `fnox set` stores plain text when no provider is configured;
  this version refused instead.
- It merges the configuration of parent folders,
  so a store depends on where the command is run.
- It is large:
  it also carries cloud providers,
  a proxy,
  a daemon that is off by default,
  and an MCP server.
- [`doc/philosophy/secrets.md`](../philosophy/secrets.md) turned it down over its mise integration.
  mise has left this repository,
  so that reason no longer holds.

### passage

- A Bash script over the age program,
  with one encrypted file per secret.
- `show`,
  `insert` and `rm` act on one secret.
- Its source calls no network program.
- Its last commit is from 2024-08-30.

### gopass

- Handles secrets one at a time,
  with an age backend its docs call experimental.
- `gopass version` checks for updates by default (`updater.check`),
  the behavior sops is being removed for.

### dotenvx

- `dotenvx get NAME` and `dotenvx set NAME` act on one value.
- Sends anonymous telemetry unless switched off,
  so it fails the same requirement.

### age-encryption, the age library for JavaScript

- Encrypts and decrypts inside our own reader,
  with no program to start.
- Used on the whole store,
  it does not give access to one secret at a time.
  The first round recommended that,
  and the recommendation is withdrawn.
- One encrypted value per secret would work,
  with a file format and commands of our own.

### What the search found

[The search page](../audit/existing-tools-that-store-secrets-one-at-a-time-search-2026-12-24.md)
lists the tools that store secrets one at a time.
Claude read these two in source and documentation on 2026-12-24
for what the owner asked after the search began.
Neither was run.

- **ks** keeps one post-quantum age file per secret and refuses a swapped one,
  which is close to the storage drafted on this page.
  It has no shell hook and no rules.
  On Linux it opens only with a passphrase typed by a person,
  or with a session that expires,
  so programs started without a person could not read secrets.
- **dotsecenv** has a shell plugin for Bash,
  Zsh and fish that loads on `cd`,
  clears on leaving,
  puts previous values back,
  and asks before trusting a folder's file.
  An approved file can name any secret in the vaults,
  not only those beside it.
  No rule for a program and no "never" rule was found.
  It needs GnuPG,
  does not support Windows,
  and keeps old and removed values,
  still encrypted,
  until its vault is compacted.

No tool found meets the whole list.

## A design of our own, in draft

**Written by Claude**,
to compare with what the search finds.
Nothing in it is accepted.

### Storage

One file per secret,
`.secrets.local.d/<NAME>.age` in a project,
with the project's `rules.jsonc` in the same folder.
The `*.local.*` line of `.gitignore` already covers it,
and the tool also writes a `.gitignore` inside the folder for other repositories.
The personal secrets and rules are kept the same way in the owner's own settings folder.
Each secret's file is a standard age file,
so the `age` program opens it without our code.
Inside is the secret's name,
its value,
and a proof that needs the private key to make.

- Reading or changing one secret opens one file,
  so the others stay encrypted.
- A change is written to a new file that then takes the old one's name,
  so two commands changing different secrets never touch the same file and need no lock.
- The name inside is compared with the file's name,
  so a swapped or renamed file is refused instead of returning the wrong secret.
- The proof is checked before a secret is used.
  A project's rules work without approval,
  so without the proof a downloaded project could bring a "secret" named `LD_PRELOAD`,
  encrypted for the owner's public key,
  and run its own code from the owner's next command.
  The proof uses an existing library,
  not cryptography of our own.
- A deleted file,
  or one put back from an older copy,
  is not noticed.
- Names are readable without the key,
  as they are today.

### Commands

- `env-local-json list` prints names only.
- `env-local-json get NAME` prints one value.
- `env-local-json set NAME` takes the value from a hidden prompt or standard input,
  and never opens the old value.
- `env-local-json remove NAME` deletes one.
- `env-local-json exec --keys A,B -- program` stays as it is.
- `edit` goes,
  because it exists to show everything at once.

### Language

Rust,
with the `age` crate.
Node.js is out by the owner's limit:
an empty program already takes longer than that.
Times are the middle and slowest of 38 starts,
taken in turns with the other programs on 2026-12-24 on this machine under load (load average about 73 on 30 threads),
as two runs:

- `true`,
  which only starts and exits:
  1.5 and 2.0 ms,
  slowest 5.4 ms.
- Rust,
  reading one secret with a post-quantum key:
  1.9 and 2.3 ms,
  slowest 6.6 ms.
- The `age` program,
  reading one secret with the present kind of key:
  4.0 and 5.0 ms.
- Node.js,
  empty program:
  28.1 and 34.1 ms.
- Node.js,
  the throwaway version reading one secret:
  125.0 and 148.6 ms.

The Rust program made no connection attempt while reading.
The finished program needs a test of its own that times a read against `true`,
so the limit stays met.

### Which programs and folders get a secret

A secret goes nowhere by itself unless a rule names it.
A rule names secrets,
and either folders,
where the shell gets them,
or programs,
which get them when started.

- The personal rules file can hold any rule about any secret.
- A rules file beside a project's secrets can only name the secrets beside it.
  A rule there naming any other secret is an error,
  not ignored.
  The variable always has the secret's own name;
  only a personal rule can give it another.
- Programs started from a shell get what the shell holds,
  agents included.

- A rules file covers the folders inside its own too.
- A hook for Bash and fish runs the program when the folder changes.
  It sets what the new folder allows,
  clears what it does not,
  and puts back any value a variable had before.
- It prints the names it set and cleared,
  never the values.
- When a shell starts,
  a stored secret inherited from the program that started it is cleared too,
  unless a rule allows it there.

A project's `rules.jsonc`:

```jsonc
// ~/Monochromatic/.secrets.local.d/rules.jsonc
{
  // loaded in the shell anywhere inside this project
  "shell": ["IPINFO_TOKEN"],
  // given to tofu when it is started inside this project
  "programs": { "tofu": ["HCLOUD_TOKEN"] }
}
```

The personal one:

```jsonc
// ~/.config/secret/rules.jsonc
{
  "shell": ["EDITOR_LICENSE"],
  "programs": { "gh": ["GH_TOKEN"] },
  // a personal secret for one folder only
  "folders": { "~/work/client": { "shell": ["CLIENT_TOKEN"] } }
}
```

What this cannot do:
a program already running keeps the secrets it was started with,
and another program running as the same person can read them from it.

### Who can read the key

The key belongs to a system group of its own,
and only the installed `secret` program runs with that group.
Tested on 2026-12-24 in a container:
the installed program read a secret,
while `cat`,
another program with the same code,
and a copy of the installed program were refused.
A program that ran the installed one still got the secret.

- Installing,
  and updating the part that holds this right,
  needs the administrator password,
  so that part is kept small and separate.
- CI and containers use an ordinary key file.
- macOS and Windows are not tested.

### Rejected: passwords and approvals between the owner's own programs

Claude proposed three things on 2026-12-24,
and the owner found them "entirely wrong" and "incompatible with what we've talked about so far".

- Marking the secrets that need confirmation:
  "'mark' is useless when everything is to be marked."
- A password for each app,
  which the owner had suggested trying.
  The app must keep it where the owner's other programs can read it too,
  so it protects no better than keeping the secret there.
- The owner's system password for reads by hand and for rule changes.
  It contradicts rules that work right away,
  secrets loaded into the shell,
  and agents getting what the shell holds.

The reason under all three:
programs of one person look the same to Linux,
so a tool cannot give one of them a secret and reliably keep it from another.

### Stand-ins: ruling where a secret may go

Proposed by Claude on 2026-12-24,
not yet accepted.
Programs hold a stand-in value.
A go-between on the same computer replaces it with the real one,
only in requests to the service that secret belongs to.
fnox (`fnox proxy run`) and symvault (`symvault broker`) have the same idea for a single command.

Tried that day with throwaway keys and pretend services,
in a `bwrap` box without network:

- `curl`,
  Node.js,
  Python and `gh` each completed a request holding only a stand-in.
- Node.js needed `NODE_USE_ENV_PROXY=1`;
  without it the service refused the stand-in.
- `gh` was shown to work with the go-between's certificate in the system's trusted list.
- A host that owns no secret was passed through without being opened.
- A stand-in sent to another site was useless from outside.
- A replaced secret reached a program that was already running.
- A tool that signs with the secret itself failed,
  so such tools need the real value.
- With the go-between stopped,
  programs using secrets failed.

- A streamed answer arrived piece by piece.
- A container worked,
  given the go-between's port and certificate.
- The trial go-between,
  written in Node.js,
  took 8.6 ms for a request on a new connection where a direct one took 4.8 ms
  (middle of 60 tries taken in turns,
  with the service on the same computer).
- `curl` told to trust only the real authority refused the go-between,
  as any program with its own fixed list of certificates would.
- A go-between certificate limited to the listed services was accepted for one of them
  and refused for another site.

### Who may ask for a secret, in other tools

Read on 2026-12-24.

- [GNOME Keyring](https://wiki.gnome.org/Projects/GnomeKeyring/SecurityPhilosophy)
  answers every program of the same person,
  and calls hiding secrets between them "security theater" as long as the desktop cannot tell programs apart.
- [KDE Wallet](https://docs.kde.org/stable_kf6/en/kwalletmanager/kwalletmanager/introduction.html)
  says an open wallet "can be read by any user process",
  and has an [option to prompt](https://docs.kde.org/stable_kf6/en/kwalletmanager/kwalletmanager/wallet-access-control.html)
  when a program asks.
- [`ssh-add -c`](https://man.openbsd.org/ssh-add.1) marks single keys that need confirmation at each use;
  the others always answer.
- [1Password's command line](https://developer.1password.com/docs/cli/app-integration-security/)
  asks once for each terminal,
  and on Linux proves itself to the app with a group of its own,
  the method chosen here for the key.
- [Chrome on Windows](https://security.googleblog.com/2024/07/improving-security-of-chrome-cookies-on.html)
  has a privileged service check which program asks.

### Readers

`readEnvLocalJson({ keys })` already asks for secrets by name,
so the packages that call it keep their code.
The Pi driver takes the names from the folder listing instead of the sops file.
The reader starts the Rust program,
because loading the `age-encryption` library into a running Node.js program took 39.7 to 195.9 ms over five tries,
far more than starting the Rust program.
So the program has to be installed wherever secrets are read,
as sops is today.

### Key

A new post-quantum key replaces the present one,
and only that kind is supported.
The `age` crate already calls the present kind legacy
and says its support will be off by default in a later release
(`CHANGELOG.md` of version 0.13.0).

### What a throwaway version showed

Run on 2026-12-24 with age-encryption 0.4.0 and Node.js,
before the language limit was set.
It checks the storage and the commands,
not the program that would ship:

- `list`,
  `get`,
  `set` from standard input and from a hidden terminal prompt,
  and `remove` worked.
- With another secret's file damaged,
  the healthy one was still read.
- A swapped file was refused,
  naming the secret it really held.
- The `age` program opened a file it wrote.
- Decrypting as many secrets as the present store holds took 47.3 to 54.8 ms over three runs,
  inside one process on this machine.
- `age` warns that a file made for the present kind of key could be opened by a future quantum computer.

### What it costs

We own the commands,
the file layout and their tests,
where fnox would bring its commands ready made.

## Open

- The choices under "What the layout leaves open".
  They replace the question of [four designs](the-secret-store-without-sops-four-ways-secret-could-work.html),
  which the owner did not answer,
  drawing the layout instead.
- A review of this page by another vendor's model,
  before the owner is asked to confirm the whole.
- After that:
  how the present store is moved to the new key,
  and when sops is taken out of the installs,
  CI and the recorder image.
