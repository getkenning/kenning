# Code signing policy

What Kenning signs, who may sign it, and what it means for you.

## Today

| Signature | State |
|---|---|
| The updater's (minisign) | Every release. The app installs an update only if it matches the public key built into the app. |
| Build provenance (GitHub attestations) | Every release from 0.2.0 on. It says which commit and workflow built a file. |
| Windows code signing (Authenticode) | **Not yet.** Windows SmartScreen asks before the first run. |

To check a download yourself:

```bash
gh attestation verify Kenning_0.2.0_x64-setup.exe -R getkenning/kenning
```

or compare its SHA-256 with `SHA256SUMS.txt` on the release.

## What gets signed

Only files built from this repository by
[`release.yml`](../.github/workflows/release.yml) and
[`cli.yml`](../.github/workflows/cli.yml), from a version tag, on GitHub's
machines. Nothing built on someone's own computer is signed or released.

## Roles

Kenning has one maintainer, who holds every role:

- Author and reviewer: [@ptakkakh](https://github.com/ptakkakh)
- Approver of each release: [@ptakkakh](https://github.com/ptakkakh)

Changes from anyone else are reviewed in a pull request before they are
merged. A release starts as a draft and is published by hand.

## Privacy

Kenning has no accounts, analytics or crash reports. On-chain lookups are off
until you turn them on. Update checks are ticked during setup, where you can
untick them, and can be turned off in Settings; they ask github.com for the
latest version and send nothing of yours. The readme lists every host under
[Network](../README.md#network).

## Reporting

A signed file that does not come from this repository, or behaves in a way
this page does not describe: report it as [SECURITY.md](../SECURITY.md) says.
