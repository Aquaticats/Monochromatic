# Redeploy the pnpr registry when a config.yaml change did not reach it

The agent tried the paths that need no owner credentials:
anonymous HTTPS reads of
`https://pnpr.c.aquati.cat`,
`gh run view --log-failed` on `pnpr-publish`,
and the pnpr source at
`pnpm/pnpm`.
The Coolify dashboard and SSH to the Coolify host need the owner's credentials,
and `doc/runbook/deploy-pnpr-registry.md` ("Why a person runs this") records that no Coolify API token
or host SSH access is shared with agents,
so a person runs these steps.

Use this when `pnpr-publish` answers a package name with HTTP 403 `E403` although
`package/config/pnpr/config.yaml` on `main` lists that name,
and public reads show the package was
never published.
Diagnosis:
`doc/troubleshooting/pnpr-config-change-not-redeployed.md`.

Before a person is asked:
a push to `main` that changes `package/config/pnpr/config.yaml` again starts a new deployment,
and on 2026-12-16 that alone ended the refusal,
two and a half minutes after the push.
So wait for the publish run of the next such push first.

## Setup

Status:
TODO | DONE

1.  Have a browser signed in to the Coolify dashboard as an administrator,
    with access to the
    project and application that hold the pnpr registry.
2.  In a local terminal,
    have `curl` and `gh`,
    signed in to GitHub with access to
    `Aquaticats/Monochromatic` and permission to read Actions runs and dispatch workflows.
3.  Confirm the starting state in the local terminal:

    ```sh
    # Health of the registry and the package that is still missing
    curl --silent https://pnpr.c.aquati.cat/-/ready
    curl --silent --write-out ' %{http_code}\n' \
      'https://pnpr.c.aquati.cat/npm/@monochromatic-dev%2ftype-guard-core'
    ```

    Expected:
    `/-/ready` prints `{"status":"ok","storage":"ok","auth":"ok"}`,
    and the package URL
    prints `Not Found 404`.

## Steps

Status:
TODO | DONE

1.  In Coolify,
    open the project that holds the pnpr registry,
    then open the **pnpr**
    application.
    Expected:
    the application page opens and lists its `pnpr` service.
2.  Open **Deployment Logs** for that application.
    Expected:
    the page lists deployments newest first,
    each with a commit identifier and a status.
    Write down the newest commit identifier and its status.
3.  Compare the newest commit identifier with `aafcbdb732e`,
    the merge that added
    `@monochromatic-dev/type-guard-core` to `package/config/pnpr/config.yaml`.
    Expected:
    either the newest deployment names a commit older than `aafcbdb732e`,
    or its status
    is a failure.
    If a newer deployment is already marked finished and the publish still answers
    403,
    copy its log and stop this step;
    the rest of this runbook still checks the client side.
4.  If step 3 found an older commit or a failed deployment,
    click **Deploy** on the application.
    Expected:
    a new deployment entry starts and its log streams.
    If it fails,
    copy the failure
    line from the log before retrying.
5.  Wait for the new deployment to finish.
    Expected:
    the deployment ends with the `pnpr` container running and its log contains
    `"message":"pnpr listening","listen":"0.0.0.0:7677"`.
    A failed deployment leaves the old
    container serving the old config.
6.  In the local terminal,
    run:

    ```sh
    # Confirm the restarted registry is healthy
    curl --silent https://pnpr.c.aquati.cat/-/ready
    ```

    Expected:
    `{"status":"ok","storage":"ok","auth":"ok"}`.
7.  Dispatch the targeted publish for the refused package:

    ```sh
    # Publish only the package the running config refused
    gh workflow run pnpr-publish.yml --repo Aquaticats/Monochromatic --ref main \
      --raw-field only='@monochromatic-dev/type-guard-core'
    ```

    Expected:
    the command exits 0 and prints the workflow run URL.
8.  Read the newest `pnpr-publish` run:

    ```sh
    # Find and inspect the dispatched run
    gh run list --workflow pnpr-publish.yml --repo Aquaticats/Monochromatic --limit 1
    gh run view <run-id> --repo Aquaticats/Monochromatic --log
    ```

    Expected:
    the newest run is `workflow_dispatch`,
    its log contains
    `published @monochromatic-dev/type-guard-core@0.0.1 with tag latest`,
    and the log contains no
    `npm error code E403`.
9.  Verify the public packument in the local terminal:

    ```sh
    # Confirm the published package is readable anonymously
    curl --silent --write-out ' %{http_code}\n' \
      'https://pnpr.c.aquati.cat/npm/@monochromatic-dev%2ftype-guard-core'
    ```

    Expected:
    HTTP 200 and a JSON document containing
    `"name":"@monochromatic-dev/type-guard-core"`.

## What to check

Status:
TODO | DONE

- The Coolify **Deployment Logs** newest entry names a commit at or after `aafcbdb732e` and ends
  successfully;
  its container log contains `"message":"pnpr listening","listen":"0.0.0.0:7677"`.
- `gh run view <run-id> --repo Aquaticats/Monochromatic --log` contains
  `published @monochromatic-dev/type-guard-core@0.0.1 with tag latest` and no
  `npm error code E403`.
- `curl --silent https://pnpr.c.aquati.cat/-/ready` prints
  `{"status":"ok","storage":"ok","auth":"ok"}`.
- The package URL prints HTTP 200 with `"name":"@monochromatic-dev/type-guard-core"`.

## Restore

Status:
TODO | DONE

These steps deploy the current `main` config and publish the version that was missing;
they create no disposable test state.
If the new deployment breaks the registry,
open **Deployment Logs** and
redeploy the previous successful deployment from its entry,
or revert the `config.yaml` change on
`main` and let the Watch paths deployment run.
Expected after a restore:
`curl --silent https://pnpr.c.aquati.cat/-/ready` prints `{"status":"ok","storage":"ok","auth":"ok"}`.
The published `@monochromatic-dev/type-guard-core@0.0.1` is the intended result and needs no undo.
