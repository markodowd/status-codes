# Contributing to status-codes

Thanks for helping out! Bug reports, corrections to codes or phrases, and new
protocols are all welcome.

- **Found a wrong code or phrase?** Open an issue or a pull request that links
  to the specification showing the correct value.
- **Want to add a protocol?** Follow the guide below. If the protocol doesn't
  fit the crate's patterns (see [Before you start](#before-you-start)), open an
  issue to discuss it first.

Everyone taking part in this project is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Development setup

You need Rust 1.85 or later. Clone the repository, then run the same checks
as CI before opening a pull request:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

`cargo test --doc` also runs every Rust example in `README.md`, so README
examples must compile and pass.

CI runs the tests on both stable Rust and 1.85, and treats every warning as an
error.

## Adding a protocol

### Before you start

A protocol is a good fit when:

- it uses **numeric** status, reply or error codes (not words such as
  `+OK`/`-ERR`), and
- every code fits in a `u16` (0–65535).

Check the [list of protocols already supported](README.md#supported-protocols),
and search the open issues and pull requests in case someone is already working
on it.

### 1. Gather the codes from the specification

- Use the **official specification** (usually an RFC) and, where one exists,
  the **IANA registry**. Don't copy lists from blog posts, Wikipedia or other
  libraries without checking them against the source.
- Note which specification each code comes from. Codes added by a later RFC
  than the protocol's main one get a doc comment naming that RFC.
- Include codes from widely used extensions. Leave out codes that were only in
  drafts or obsolete versions, unless the protocol is still commonly used in
  that version (as with RTSP 1.0).

### 2. Create `src/<protocol>.rs`

Use a short, lower-case module name, such as `ftp` or `websocket`. Here is a
template for an imaginary protocol, `xyz`:

```rust
//! Descriptive XYZ status codes, for code readability.
//!
//! Codes come from RFC 9999 unless a doc comment names a later RFC.
//!
//! See:
//! - RFC 9999 - <https://www.rfc-editor.org/rfc/rfc9999#section-7>
//! - IANA registry - <https://www.iana.org/assignments/xyz-parameters>
//!
//! ```
//! use status_codes::xyz;
//!
//! assert_eq!(xyz::READY_200, 200);
//! assert_eq!(xyz::reason_phrase(xyz::READY_200), Some("Ready"));
//! assert!(xyz::is_success(xyz::READY_200));
//! ```

/// Returns `true` if `code` is in the 2xx (success) range.
pub const fn is_success(code: u16) -> bool {
    code >= 200 && code <= 299
}

/// Returns `true` if `code` is in the 4xx (error) range.
pub const fn is_error(code: u16) -> bool {
    code >= 400 && code <= 499
}

status_codes! {
    // 2xx Success
    READY_200 = 200, "Ready";
    /// RFC 10001.
    ALREADY_DONE_208 = 208, "Already Done";

    // 4xx Error
    NOT_ALLOWED_403 = 403, "Not Allowed";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(READY_200, 200);
        assert_eq!(NOT_ALLOWED_403, 403);
    }

    #[test]
    fn classes() {
        assert!(is_success(READY_200));
        assert!(is_error(NOT_ALLOWED_403));
        assert!(!is_success(199));
        assert!(!is_error(500));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(READY_200), Some("Ready"));
        assert_eq!(reason_phrase(NOT_ALLOWED_403), Some("Not Allowed"));
        assert_eq!(reason_phrase(299), None);
    }
}
```

#### The `status_codes!` list

The `status_codes!` macro (in `src/macros.rs`) creates the `pub const`
constants, the module's `CODES` list and its `reason_phrase` function from one
list. **Always add codes through it**, never as a separate `pub const`, so
that every code is in `CODES` and has a reason phrase.

- One entry per code: `NAME = number, "Reason Phrase";`
- List codes in ascending order, grouped by range under `// 2xx ...`-style
  comments using the specification's names for each range.
- Put `///` doc comments directly above an entry. The macro adds the number
  and phrase to the start of each constant's documentation, so doc comments
  only need extra information, such as the RFC the code comes from or "must
  not be sent".
- A number can only appear once per module. Defining a code twice is caught by
  CI as an unreachable pattern warning.

#### Naming constants

- The specification's name for the code, in `SCREAMING_SNAKE_CASE`, followed
  by `_` and the number: `SERVICE_UNAVAILABLE_503`.
- Drop punctuation: `Can't` becomes `CANT`, and `Request-URI` becomes
  `REQUEST_URI`.
- Shorten very long names to their key words, keeping them unambiguous within
  the module.

#### Writing reason phrases

- If the specification gives a name for the code, use that name exactly,
  including its punctuation and capitalisation (for example HTTP's
  `I'm a teapot` or SIP's `Call/Transaction Does Not Exist`).
- If the specification or registry only gives an abbreviated or inconsistent
  name, write it out in full Title Case and mention the original in a doc
  comment. For example, the WebSocket registry's `No Status Rcvd` becomes
  `No Status Received`, and its `Mandatory Ext.` becomes `Mandatory Extension`.
- If the specification doesn't name codes (as with FTP, SMTP and NNTP, where
  servers send their own text), write a short Title Case description of the
  code's meaning, and say so in the module's documentation.
- Keep acronyms in capitals: `OK`, `URI`, `TLS`, `HTTP`.

#### Range checks

- Add range checks only if the specification gives code ranges a meaning.
  Don't add them for protocols where codes are just a list, such as gRPC.
- Name them with the specification's own terms, not HTTP's, for example
  `is_provisional` for SIP or `is_transient_negative` for SMTP.
- Make them `pub const fn` taking and returning plain values, like the
  existing ones.
- Only reuse the shared FTP/SMTP checks in `src/reply.rs` if the protocol's
  specification gives its ranges exactly the same meanings. (NNTP looks
  similar but doesn't, so it has its own checks.)

#### Tests

Every module needs at least:

- a `values` test checking a few constants, including the first and last,
- a test for each range check, including values just outside each range,
- a `reason_phrases` test, including one phrase with unusual spelling or
  punctuation and one undefined code returning `None`,
- a module documentation example (the ```` ``` ```` block at the top of the
  file) showing a constant, `reason_phrase` and a range check.

### 3. Register the module in `src/lib.rs`

- Add `pub mod <protocol>;` in alphabetical order. It must come after
  `#[macro_use] mod macros;`, or the `status_codes!` macro won't be found.
- Add the module to the list in the crate documentation at the top of the
  file, and a line for it to the example below that list.
- Add a test for it to the `tests` module at the bottom of the file, passing
  its `CODES`, `reason_phrase` and range checks to `check`. This checks that
  `CODES` is in ascending order, that `reason_phrase` covers exactly those
  codes, and that every code is in exactly one range.

### 4. Update the documentation

- **`README.md`**: add a row to the "Supported protocols" table, and add a
  short example if the protocol has behaviour worth showing (such as
  WebSocket's reserved codes). README examples are run as tests.
- **`Cargo.toml`**: update `description` to mention the protocol. Only change
  `keywords` if the protocol is more widely used than one already listed;
  crates.io allows at most five.
- **`CHANGELOG.md`**: add an entry under `## [Unreleased]`, in an `### Added`
  section, naming the module and its specifications.
- **`.github/ISSUE_TEMPLATE/code_correction.yml`**: add the module to the
  "Module" dropdown, so people can report corrections for it.

### 5. Open a pull request

- Run all the checks in [Development setup](#development-setup).
- In the pull request description, link to the specifications and registry you
  used, and mention anything you left out and why.

## Changing existing codes

- **Fixing a value or phrase** that doesn't match the specification is a bug
  fix. Link to the specification in the pull request.
- **Renaming or removing a constant or function** breaks code that uses it, so
  it needs a new minor version (for example 0.2.0) while the crate is below
  1.0. Prefer adding a correctly named constant and marking the old one with
  `#[deprecated]`.
- **Deprecated names** are plain `pub const` items placed after the
  `status_codes!` list, set to the new constant, because each number can only
  appear once in the list. See the end of `src/http.rs` for examples:

  ```rust
  #[deprecated(note = "renamed to `URI_TOO_LONG_414` in RFC 9110")]
  pub const REQUEST_URI_TOO_LONG_414: u16 = URI_TOO_LONG_414;
  ```

## Releasing

For maintainers. Releases are published by the
[release workflow](.github/workflows/release.yml), using crates.io trusted
publishing, so no API token is needed.

1. Open a pull request that:
   - bumps `version` in `Cargo.toml` (and `Cargo.lock`, by running
     `cargo build`),
   - renames `## [Unreleased]` in `CHANGELOG.md` to
     `## [x.y.z] - YYYY-MM-DD`, adds a new empty `## [Unreleased]` above it,
     and updates the comparison links at the bottom.
2. Merge it once CI passes.
3. Tag the merged commit on `main` and push the tag:

   ```sh
   git switch main && git pull
   git tag -a vx.y.z -m "status-codes vx.y.z"
   git push origin vx.y.z
   ```

The workflow then checks that the tag matches `Cargo.toml`, is on `main` and
has a CHANGELOG section, runs the tests, publishes to crates.io, and creates
the GitHub release from the CHANGELOG section.

## License

By contributing, you agree that your contributions will be licensed under the
[MIT License](LICENSE), the same license as the rest of the project.
