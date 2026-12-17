## Summary

<!-- What does this pull request change, and why? Link any related issue, e.g. "Closes #12". -->

## Type of change

- [ ] Correction to a code, constant or reason phrase
- [ ] New protocol
- [ ] New feature
- [ ] Bug fix
- [ ] Documentation only

## Sources

<!--
For new or corrected codes: link to the specifications and registries you used
(RFCs, IANA registries), and mention anything you deliberately left out.
-->

## Checklist

- [ ] I ran the checks from [CONTRIBUTING.md](https://github.com/markodowd/status-codes/blob/main/CONTRIBUTING.md#development-setup) (`cargo fmt`, `cargo clippy`, `cargo test --all-targets`, `cargo test --doc`, `cargo doc`).
- [ ] New codes are added through the `status_codes!` macro, in ascending order, with names and reason phrases from the specification.
- [ ] Tests cover new constants, range checks and reason phrases.
- [ ] `CHANGELOG.md` has an entry under `## [Unreleased]`.
- [ ] `README.md` is updated if needed (for a new protocol: the "Supported protocols" table).
- [ ] No existing constant or function was renamed or removed (or it is marked `#[deprecated]` instead, and explained above).
