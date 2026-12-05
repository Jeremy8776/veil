# Security assurance case

This page argues why Veil meets its security requirements, and points to the evidence. It
does not repeat the detail: follow the links.

## Requirements

What Veil promises, and what it does not, is in [TRANSPARENCY.md](TRANSPARENCY.md). In short:
only admitted members can read or change call media, names and chat; removed members lose
access to new media; helper nodes (relays, forwarders, rendezvous) never get conversation
keys; and Veil sends no telemetry and uses no default servers.

## Threat model and trust boundaries

The threat model is in [ARCHITECTURE.md §5.2](ARCHITECTURE.md#52-threat-model). The trust
boundaries are:

| Boundary | Untrusted side | Trusted side |
|---|---|---|
| Network | Every packet from the network, including from members | The local Veil process after decryption and checks |
| Helper nodes | Relays, forwarders, rendezvous nodes | Members holding the MLS group keys |
| Admission | Invite links and join requests | The host's approval and the MLS commit |
| Update | Downloaded packages | The signed release manifest checked against the built-in public key |
| Embedding host app | Calls from another application | The engine's provider contract |

The roadmap's [data ownership and trust boundaries](ROADMAP.md#data-ownership-and-trust-boundaries)
section explains who owns which data.

## Secure design principles applied

- **Least privilege:** helper nodes see metadata only; relay-only members stay relay-only.
- **Fail closed:** frames that fail authentication or replay checks are dropped; admission
  needs host approval; an update with a bad signature is refused.
- **Economy of mechanism:** published protocols only (MLS, RFC 9420) and audited libraries;
  no home-grown cryptography.
- **Complete mediation:** every received frame is decrypted and checked before use; group
  membership changes go through MLS commits.
- **Open design:** the protocol and code are public; the known leaks are listed in
  TRANSPARENCY.md.
- **No unsafe code** outside the documented FFI modules: the workspace sets
  `unsafe_code = "forbid"` (TRANSPARENCY.md §5 lists the exceptions).

## Countering common weaknesses

| Weakness | Counter-measure | Evidence |
|---|---|---|
| Memory errors | Rust, `unsafe` forbidden by default | `Cargo.toml` workspace lints |
| Malformed input from the network | Parsers reject invalid input; fuzzing of the frame, app-message and UPnP parsers | `fuzz/`, `.github/workflows/fuzz.yml` |
| Weak or misused cryptography | MLS via openmls, RustCrypto and dalek crates, 256-bit keys | [ARCHITECTURE.md §5.1](ARCHITECTURE.md#51-layers) |
| Vulnerable dependencies | cargo-deny advisories in CI and daily, Dependabot | `deny.toml`, `.github/workflows/audit.yml` |
| Code-level flaws | clippy with `-D warnings`, CodeQL required on `main`, SonarQube Cloud | `.github/workflows/ci.yml`, `codeql.yml` |
| Tampered updates or workflows | Signed release manifest, Authenticode, pinned actions, zizmor, tag-only release environment | [RELEASING.md](RELEASING.md), [CODE_SIGNING.md](CODE_SIGNING.md) |

## Known gaps

Veil has had no independent security audit. The known leaks and untested areas are in
TRANSPARENCY.md sections 2, 6 and 7. Report problems as described in
[SECURITY.md](../SECURITY.md).
