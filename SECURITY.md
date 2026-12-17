# Security Policy

## Supported versions

Security fixes are released for the latest `0.1.x` version only. Please
upgrade to the latest release before reporting a problem.

| Version | Supported |
|---|---|
| Latest 0.1.x | Yes |
| Older 0.1.x releases | No; upgrade to the latest 0.1.x |

## Scope

`status-codes` contains only constants and `const fn` lookups. It has no
dependencies, does no input/output, and uses no `unsafe` code, which the
compiler enforces with `#![forbid(unsafe_code)]`. Security problems are
therefore unlikely. Examples of what would count:

- a crash (panic) or excessive resource use in one of the crate's functions,
- a problem in the published crate itself, such as unexpected code or files
  in the package on crates.io.

An incorrect status code, constant or reason phrase is not a security issue.
Please report those publicly with the
["Wrong code or reason phrase" issue form](https://github.com/markodowd/status-codes/issues/new?template=code_correction.yml).

## Reporting a vulnerability

**Please do not report security problems in public issues, pull requests or
discussions.**

Report them privately using either:

- GitHub's private vulnerability reporting:
  [Report a vulnerability](https://github.com/markodowd/status-codes/security/advisories/new), or
- email: <contact@markodowd.dev>

Please include:

- a description of the problem and its impact,
- the affected version or versions,
- steps or code to reproduce it.

## What to expect

- You will get a reply acknowledging your report within 7 days.
- Once the problem is confirmed, a fix will be released as a new patch version
  on crates.io, and the affected versions will be yanked if needed.
- For confirmed vulnerabilities, a security advisory will be published on
  GitHub and submitted to the [RustSec Advisory Database](https://rustsec.org/),
  so tools such as `cargo audit` can warn users.
- You will be credited in the advisory unless you prefer not to be.
