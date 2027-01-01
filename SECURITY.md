# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/leaptick/security/advisories/new>.

Include the leaptick version or commit, the call, and the input that shows the problem. Expect an acknowledgement within a
few days. Fixes are developed privately and disclosed with the patched release, crediting the reporter unless you prefer
otherwise.

## Threat model

leaptick reads dates, durations, formats and tables of leap seconds or earth orientation as text. The text is not trusted.

**In scope**, for any text:

- memory unsafety of any kind (none should be possible without `unsafe`);
- a panic, a hang, or memory use out of proportion to the input.

**Out of scope:**

- Functions that are documented to panic, such as `Epoch::from_gregorian` with a day that does not exist, and a
  `Duration` made from a number that is not finite. Use the `maybe_` and `try_` functions for values from outside.
- A table that is well-formed and wrong. Take leap seconds and UT1 from a source you trust.
- Behaviour that is documented in `docs/COMPAT.md`.
