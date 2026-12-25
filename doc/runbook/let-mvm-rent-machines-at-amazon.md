# Let `mvm` rent machines at Amazon

**Written by Claude**,
2026-12-25,
from Amazon's pages and the `aws` command's own help.
The owner walked them the same day;
it took from the first sign-in to the last one about ten minutes.

## What this does

Afterwards `mvm` can rent machines in your AWS account from this computer,
with a set of permissions that covers only what `mvm` does,
and with a sign-in that holds for up to 90 days.
It costs nothing by itself.

Two things change in the account and stay:

- Identity Center needs an AWS organization.
  Amazon makes one with your account at its head.
  An account that should join another organization later has to delete this one first.
- An account on Amazon's free plan becomes a paid one with that step,
  [as Amazon says](https://docs.aws.amazon.com/singlesignon/latest/userguide/enable-identity-center.html).

## The steps you run

1.  `! aws login --profile mvm-setup --region us-east-1` at the Claude Code prompt;
    the browser opens,
    choose your AWS sign-in.
2.  In the [Identity Center console](https://us-east-1.console.aws.amazon.com/singlesignon/home?region=us-east-1),
    **Enable** Identity Center for your account.
3.  There,
    set **Session duration** to 90 days.
4.  There,
    add yourself as a user.
5.  Write "done" to the session,
    which does its part.
6.  Accept the invitation in your mail and choose a password.
7.  `! aws sso login --profile mvm` at the Claude Code prompt.

## Why these are yours

- Signing in,
  the password and the second factor belong to you.
- The command that makes an Identity Center instance
  ([`aws sso-admin create-instance`](https://docs.aws.amazon.com/cli/latest/reference/sso-admin/create-instance.html))
  makes only the small kind for one account,
  which hands out no permissions to that account.
  The other kind is made in the console.
- A user made with a command
  [has no password](https://docs.aws.amazon.com/singlesignon/latest/userguide/addusers.html);
  one made in the console gets an invitation by mail.

## Setup

Status:
DONE

1.  Have at hand:
    your AWS account address and password (or a user of that account with administrator rights),
    and the mailbox that should receive the invitation.
2.  Check the command:
    `aws --version` prints 2.32.0 or higher.
    This computer has it from the system's packages.

## Steps

Status:
DONE

1.  At the Claude Code prompt type `! aws login --profile mvm-setup --region us-east-1`.
    Expected:
    `Attempting to open the login page for us-east-1 in your default browser.`
2.  In the browser choose your sign-in from the list,
    or sign in.
    Expected:
    the terminal says that the profile `mvm-setup` is set up.
3.  Open the [Identity Center console](https://us-east-1.console.aws.amazon.com/singlesignon/home?region=us-east-1).
    Expected:
    the upper right corner shows **N.
    Virginia**.
4.  If the page asks for **Instance configuration**,
    choose **Single-Region instance**.
    The other choice makes a key that Amazon charges for.
5.  Press **Enable**.
    Expected:
    the page **Enable IAM Identity Center with AWS Organizations**.
6.  Press **Enable** there.
    Expected:
    the dashboard of Identity Center.
7.  Choose **Settings**,
    then the tab **Authentication**.
8.  Beside **Session duration** press **Configure**.
9.  Under **User interactive sessions** choose **90 days** and press **Save**.
    Expected:
    the tab shows 90 days.
10. Choose **Users**,
    then **Add user**.
11. Fill in a **Username**,
    your **Email address** twice,
    and a first and last name.
    Leave **Send an email to this user with password setup instructions** chosen.
12. Press **Next**,
    **Next** and **Add user**.
    Expected:
    the user stands in the list.
13. Write "done" to the session,
    and which user name you chose.
    It works through "What the session does" and says when it has finished.
14. Open the mail with the subject **Invitation to join AWS IAM Identity Center**
    (from `no-reply@signin.aws.com` or `no-reply@login.awsapps.com`) and follow its link.
    Expected:
    a page to choose a password,
    and a second factor if the page asks for one.
15. At the Claude Code prompt type `! aws sso login --profile mvm` and allow the access in the browser.
    Expected:
    `Successfully logged into Start URL:`

## What the session does

It uses the profile `mvm-setup` and never prints the account's number.
The two policies are in `package/mvm/cli/src/backend/aws/permissions/`.

1.  Creates the policy `mvm-role-boundary`,
    the most that any role made by `mvm` can ever do.
2.  Creates the permission set `mvm` with the inline policy and twelve hours for each set of keys,
    and gives it to the new user for this account.
3.  Reads the account's limit for ordinary spot machines in the cheapest region for a machine with 8 processors.
    Below 64 it asks Amazon for 64,
    as the owner answered on 2026-12-25.
    That day the limit was 5 processors in most regions and 32 in `us-east-1` and `us-west-2`;
    `eu-west-3` was the cheapest over 14 days
    (its third-cheapest type with 8 processors cost 0.044 USD an hour on average),
    and the request for 64 there was sent at 02:51.
4.  Writes the profile `mvm` to `~/.aws/config`.
5.  Ends the sign-in of `mvm-setup` with `aws logout --profile mvm-setup`,
    because it has every right of the account.

## What to check

Status:
DONE

- `aws sts get-caller-identity --profile mvm --query Arn --output text` names `AWSReservedSSO_mvm_`.
- `MVM_AWS_PROFILE=mvm mvm --backend aws sizes` lists machines with their price.
- `aws iam list-users --profile mvm` is refused with `AccessDenied`:
  the sign-in can do no more than it should.

## Restore

Status:
TODO

1.  In the console under **AWS accounts** remove the user from the account.
2.  Under **Permission sets** delete `mvm`.
3.  In the IAM console delete the policy `mvm-role-boundary` and every role whose name starts with `mvm-`.
4.  Under **Settings**,
    tab **Management**,
    delete the Identity Center instance,
    and after it the organization in the Organizations console,
    if nothing else uses them.
5.  Remove the profiles `mvm` and `mvm-setup` from `~/.aws/config`.
