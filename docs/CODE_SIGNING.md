# Code signing policy

Windows files are signed with [Azure Artifact Signing](https://learn.microsoft.com/azure/artifact-signing/)
under UCS Care Group Limited, the publisher Windows shows.

This applies to Veil's Windows release files: `veil-<version>-windows-x64.msi` and the
programs in it and in `veil-<version>-windows-x64-portable.zip` (`veil-app.exe`,
`veil-node.exe`, `veil-probe.exe`).

## How a release is signed

- Every signed file is built from this repository's source by
  [`.github/workflows/release.yml`](../.github/workflows/release.yml) on GitHub-hosted
  runners. Nothing built on a personal machine is signed.
- Only a version tag (`v*`) signs: the Windows job then runs in the `release` environment and
  signs in to Azure with GitHub's OIDC token. Azure accepts that token only from
  `UCSLabs/veil`'s `release` environment, and there is no client secret to leak. A manual
  run from a branch builds unsigned files.
- The release stays a draft until a maintainer reads it and presses Publish.
- macOS and Linux files are not part of this. `SHA256SUMS.txt` lists every release file, and
  Veil's own release key signs that list for the app's updater
  ([TRANSPARENCY.md](TRANSPARENCY.md), "Installing an update").

## Team roles

| Role | Members |
|---|---|
| Committers and reviewers | [Jeremy8776](https://github.com/Jeremy8776) |
| Approvers | [Jeremy8776](https://github.com/Jeremy8776) |

Every member uses multi-factor authentication on GitHub and Azure.

## Privacy

Veil sends nothing to its authors and has no built-in servers. What it sends, to whom, and
how to turn each part off is set out in [TRANSPARENCY.md](TRANSPARENCY.md) (sections 2 and
3): call traffic goes only to the people and servers in your call, and the update check asks
GitHub for the latest release once per start unless you turn it off.

## For maintainers: how it is set up

- Azure (UCS Medical tenant, subscription "Application Systems"): the Artifact Signing account
  `mailcraftsigning` (West Europe, Basic) and its public-trust profile `mailcraft-public`,
  shared with MailCraft because Basic allows one such profile.
  lean: shared profile; a second Basic account (about $10 a month) if Veil needs its own.
- The app registration `veil-release-signing` has no secret. Its federated credential trusts
  `repo:UCSLabs@278048116/veil@1459200433:environment:release` (GitHub's immutable subject
  format), and it holds "Artifact Signing Certificate Profile Signer" on that profile only.
- GitHub, `release` environment secrets: `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`,
  `AZURE_SIGNING_ENDPOINT` (`https://weu.codesigning.azure.net/`), `AZURE_SIGNING_ACCOUNT`,
  `AZURE_CERT_PROFILE`. Without them the Windows files are unsigned and the job warns.
- [`packaging/windows/sign.ps1`](../packaging/windows/sign.ps1) runs signtool with the pinned,
  hash-checked Artifact Signing client.

The SignPath Foundation steps in `release.yml` stay unused until `SIGNPATH_API_TOKEN` is set.
