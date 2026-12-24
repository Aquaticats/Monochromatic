# Sending a bug report and a patch to the Git project from a Fastmail address

The steps for the person who reports the defect of
[`git-push-dry-run-with-push-options-ends-without-a-word.md`](../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md).
A person does them:
sending publishes a name and an address for good,
and the Git project asks that the sender write and understand what they send.
No agent bridge was tried for the sending itself,
for that reason.

Every `<…>` is yours to fill in.
Nothing here is text for the report.

## Report alone, or with the patch

Send the report alone first.
That is the recommendation,
because the patch beside the page was written by an AI agent,
and the Git project is strict about that:

- `SubmittingPatches` says that it
  ["will reject anything that looks AI generated"](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L581-L606),
  or that senders cannot explain.
- [Rules for agents](https://github.com/git/git/blob/fee46e4406b6c4f69591166fdbdeebec56cf1cf2/AGENTS.md?plain=1#L13-L35)
  that waited in its branch `seen` on 2026-12-24,
  not merged,
  say that an agent writes no code before the user has stated what should change and why.
  They add that breaking the rules may get a series ignored,
  and is likely to make reviewers ignore the sender's later series too.

The report loses nothing by it:
it can name the condition in the source and the change you suggest in one sentence of yours.
Send a patch when somebody asks for one or when you want to,
and then make the change yourself:
it is one condition in `send-pack.c` and one test.
The file beside the page is there to compare yours with.

## The short version

1. Write the report yourself,
   as `report.txt`,
   first line `Subject: …`,
   second line empty.
2. `git send-email --to=<your address> --suppress-cc=all report.txt`:
   it arrives as you meant it.
3. `git send-email --to=git@vger.kernel.org report.txt`:
   it shows at <https://lore.kernel.org/git/>.
   You can stop here.
4. For a patch:
   make the change yourself,
   write your own commit message,
   `git commit --signoff`,
   `git format-patch`.
5. Send the patch to yourself,
   apply what arrived with `git am`.
6. Send it to the list with `--in-reply-to` the report,
   copying whom `git-contacts` prints.

## What this proves

The report and the patch reach the list as plain text,
readable and applicable by a reviewer.

## Setup

Status:
TODO

1. A Fastmail plan with SMTP.
   [Basic plans have none](https://www.fastmail.help/hc/en-us/articles/360058752854#:~:text=Users%20on%20a%20Basic%20plan).
2. An app password:
   in the Fastmail web interface open **Settings**,
   then **Privacy & Security**,
   then **Manage app passwords and access**,
   then **New app password**
   ([Fastmail's page](https://www.fastmail.help/hc/en-us/articles/360058752854#:~:text=To%20generate%20an%20app%20password)).
   Expected:
   a password shown once.
3. A Linux machine with Git and `git send-email`:
   - Debian,
     Ubuntu,
     Fedora:
     package `git-email`.
   - Arch,
     CachyOS:
     package `git` with its optional `perl-io-socket-ssl` and `perl-authen-sasl`.
     Neither was on the owner's workstation on 2026-12-24:
     `sudo pacman --sync --needed perl-io-socket-ssl perl-authen-sasl`.
     AppArmor's `git` profile kept `git send-email` from starting there and lets it start since that day
     ([the page about it](../troubleshooting/apparmor-git-profile-stops-git-send-email-before-perl-loads.md)).

   Expected:
   `git send-email --help` opens its manual.
4. A clone of Git (about 380 MB;
   a full one,
   `git-contacts` reads history).
   Where AppArmor enforces the `git` profile of `apparmor.d`,
   Git may write only in the project folders the profile names,
   `~/Projects` among them:

   ```bash
   # shell
   mkdir --parents ~/Projects
   cd ~/Projects
   git clone https://github.com/git/git.git git-for-the-report
   cd git-for-the-report
   git remote set-url --push origin DISABLED
   git config user.name '<your name>'
   git config user.email '<your address>'
   git config sendemail.smtpServer smtp.fastmail.com
   git config sendemail.smtpServerPort 465
   git config sendemail.smtpEncryption ssl
   git config sendemail.smtpUser '<your address>'
   ```

   Server,
   port and encryption are
   [Fastmail's](https://www.fastmail.help/hc/en-us/articles/1500000278342#:~:text=smtp.fastmail.com).
   No password goes into a file:
   `git send-email` asks for it,
   and you type the app password.

## Steps

Status:
TODO

### The report

1. Run the recreation again on the Git you have,
   in the folder `doc/troubleshooting` of this repository:
   `sh git-push-dry-run-with-push-options-ends-without-a-word.sh`.
   Expected:
   a last line starting `RESULT: the defect was MET`.
2. Run the duplicate search of the page again (its section "The line to run on the day of sending").
   Expected:
   no report of this defect by someone else.
3. Write `report.txt` in the clone,
   in your own words,
   from the page's section "Facts to write from".
   `git bugreport` writes an empty form with the project's questions;
   it also adds facts about your machine,
   your `$SHELL` among them:
   read before keeping them.
4. Keep your lines of prose at 72 columns or fewer;
   a link or a command may be longer.
5. Send it to yourself:

   ```bash
   git send-email --to='<your address>' --suppress-cc=all report.txt
   ```

   Answer the prompt with **y**,
   then type the app password.
   Expected:
   `Result: 250`,
   and the mail in your inbox with your lines unbroken.
6. Send it to the list:

   ```bash
   git send-email --to=git@vger.kernel.org report.txt
   ```

   Expected:
   the output names a `Message-ID: <…>`.
   Note it.

One need not subscribe to send:
[the maintainer's note](https://github.com/git/git/blob/c6452a97db94b8778333ff63b2c2c32c153e8147/MaintNotes#L23-L26).
The list address is
[`git@vger.kernel.org`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/README.md?plain=1#L33-L36).

### The patch

1. Update the clone,
   which is on `master`,
   with `git pull --ff-only`.
   Then make the change and the test in it yourself
   (the page's sections "Root cause" and "A fix in Git,
   tested" say where and why),
   and try them:

   ```bash
   make -j8
   (cd t && ./t5545-push-options.sh)
   ```

   Expected:
   the last lines say `passed all 14 test(s)`,
   or fewer tests where no HTTP server is set up.
2. Compare your diff with the patch beside the page,
   and read yours until you can explain every line.
   Say in the commit message what help you had
   (the page's section "What a commit message there needs").
3. Commit,
   writing the message yourself in the editor that opens:

   ```bash
   git commit --signoff -- send-pack.c t/t5545-push-options.sh
   ```

   Expected:
   the message ends with your `Signed-off-by:` line.
   A tool on your machine that pushes after each commit answers that `DISABLED` is no repository:
   that is the address doing its work.
4. Make the mail,
   with anything meant for reviewers only typed below its `---` line:

   ```bash
   git format-patch --base=origin/master -o outgoing -1
   ```

   Expected:
   one file `outgoing/0001-….patch`.
5. Find whom to copy:

   ```bash
   perl contrib/contacts/git-contacts outgoing/0001-*.patch
   ```

   Expected:
   a few names with addresses
   (on 2026-12-24 it printed the maintainer and two contributors).
   [`SubmittingPatches`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L646-L652) asks for the list in **To** and these in **Cc**.
   Write to the maintainer only with the list copied
   ([why](https://github.com/git/git/blob/c6452a97db94b8778333ff63b2c2c32c153e8147/MaintNotes#L9-L16)).
6. Try it on yourself:

   ```bash
   git send-email --to='<your address>' --suppress-cc=all outgoing/0001-*.patch
   ```

   Expected:
   the mail arrives.
   Save it from Fastmail as raw message
   (the message's **Actions** menu),
   then

   ```bash
   git worktree add --detach ../git-for-the-report-am origin/master
   git -C ../git-for-the-report-am am '<absolute path of the saved file>'
   ```

   Expected:
   `Applying: …` and no error.
7. Send it as an answer to your report:

   ```bash
   git send-email --to=git@vger.kernel.org --in-reply-to='<Message-ID of the report>' \
     --cc-cmd='perl contrib/contacts/git-contacts' outgoing/0001-*.patch
   ```

   Expected:
   the prompt lists the list and the copied people.
   Read it,
   then **y**.

One mail instead of two also works:
the patch alone,
its commit message telling the problem.
Two keeps the report readable by someone who never reads the patch.

### With the Fastmail web interface instead

Possible for the report,
not for the patch:
a mail program that wraps or re-encodes lines breaks a patch
([`SubmittingPatches`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L687-L692) on inline patches).
For the report:
set **Settings**,
**Mail preferences**,
**Compose format** to **Plain text**
([Fastmail's page](https://www.fastmail.help/hc/en-us/articles/360058753734#:~:text=Compose%20format));
the list [drops mail that is not plain text](https://github.com/git/git/blob/c6452a97db94b8778333ff63b2c2c32c153e8147/MaintNotes#L28-L30).
Send it to yourself first and read the raw message for broken command lines.
This was not tried.

## What to check

Status:
TODO

- Both mails show at <https://lore.kernel.org/git/>,
  searched by your subject.
  If one is missing after an hour,
  it was probably not plain text,
  or it was taken for spam.

### After sending

- Review comes as replies,
  over days or weeks.
  Answer with **Reply all**,
  under the quoted lines you answer,
  quoting only those
  ([`MyFirstContribution`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/MyFirstContribution.adoc?plain=1#L1355-L1365)).
  Answering from Fastmail needs **Plain text** too.
  Write each answer yourself.
- A changed patch goes out whole,
  as version 2:
  amend the commit,
  then `git format-patch -v2 --base=origin/master -o outgoing -1`
  and send it with `--in-reply-to` the first patch mail.
  At most about [one new version a day](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L83-L85).
- The maintainer queues it on a branch `seen`;
  [being there is not acceptance](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L102-L107).
  "What's cooking" mails say when it moves to `next`,
  then `master`.
- A topic with unanswered comments that rests
  [four weeks may be dropped](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L137-L138).

## Restore

Status:
TODO

1. In the Fastmail web interface remove the app password:
   **Settings**,
   **Privacy & Security**,
   **Manage app passwords and access**.
   Do this once the review is over.
2. Delete the folders `git-for-the-report` and `git-for-the-report-am`.

A sent mail cannot be taken back.
