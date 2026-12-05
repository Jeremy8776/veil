# Governance

Veil is a small project run by its maintainers. UCS Labs (the UCSLabs GitHub organisation)
owns the repository, the release environment and the signing accounts.

## How decisions are made

- **Product direction and the roadmap:** the lead maintainer decides, after discussion in
  issues or pull requests. Decisions that change the mission or trust model are recorded in
  [docs/ROADMAP.md](docs/ROADMAP.md) or as an ADR in [docs/adr/](docs/adr/).
- **Code changes:** go through a pull request. CI must pass, including the required checks
  on `main`. [CODEOWNERS](.github/CODEOWNERS) asks the right maintainer to review.
- **Releases, signing and supply chain:** the organisation owner decides, following
  [docs/RELEASING.md](docs/RELEASING.md) and [docs/CODE_SIGNING.md](docs/CODE_SIGNING.md).
- **Disagreement:** discuss it on the issue or pull request. If the maintainers still
  disagree, the lead maintainer decides product questions and the organisation owner decides
  release and security-process questions.

## Roles

| Role | Who | Responsibilities |
|---|---|---|
| Lead maintainer | @Jeremy8776 | Product direction, roadmap, architecture, default code review, triage of issues |
| Organisation owner and release maintainer | @benandez | Repository and organisation settings, releases, Windows signing, CI, dependency and supply-chain policy, review of security-sensitive paths (see CODEOWNERS), security reports |
| Maintainer | @James-Chapman | Code and review, with write access |
| Contributor | Anyone | Issues and pull requests, as in [CONTRIBUTING.md](CONTRIBUTING.md) |

Maintainers have write access to the repository. Only organisation owners change settings,
secrets and branch protection.

## Continuity

Veil must keep going if any one person stops. In particular:

- The code, issues, releases and CI live in the UCSLabs organisation, not a personal account.
- Release builds and signing run in GitHub Actions. Windows signing uses Azure Artifact
  Signing through a federated identity, so no person holds a signing certificate.
- The release-manifest signing key is kept as a secret of the `release` environment; its
  public half is in `crates/veil-app/release-key.pub`.
- Every maintainer can review, merge and tag a release. The release steps are written down
  in [docs/RELEASING.md](docs/RELEASING.md).
- If a maintainer leaves, an organisation owner removes their access and reassigns their
  CODEOWNERS entries.
