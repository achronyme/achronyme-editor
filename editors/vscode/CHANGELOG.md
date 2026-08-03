# Changelog

All notable changes to the Achronyme VS Code extension are listed here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0] - 2026-08-03

Tracks Achronyme 0.1.0 and its structured-concurrency language surface.

### Added

- Syntax scopes for `concurrent`, `spawn`, `await`, outcome/race modes, task
  operations, owned file I/O, and owned TCP I/O.
- Parser-backed semantic tokens for declarations, task handles, async calls,
  builtins, parameters, types, methods, literals, and operators.
- Completion snippets and hover documentation for structured tasks, channels,
  timers, permits, owned resources, and cooperative cancellation.
- Automated TextMate and semantic-token contracts in local tests and CI.

### Changed

- Pinned parser and Circom diagnostics to the audited Achronyme 0.1.0 source
  revision.

## [0.2.0] - 2026-08-02

Tracks the language and CLI `0.0.1` release at an exact source revision. The
extension keeps its existing `0.2.x` version line so upgrades remain monotonic
while both crates and the VSIX drop the beta suffix.

### Changed

- Pinned the parser and Circom diagnostics to Achronyme source `0.0.1`.
- Pinned release builds to Rust 1.96.0 and added a plain SemVer release
  contract across the Rust crates and extension package.
- Included the repository's Apache-2.0 license in every packaged VSIX.
- Updated the bundled `brace-expansion` runtime dependency to 2.1.4.
- Made the release workflow safe to run from a branch: it builds four
  platform-specific VSIX artifacts and attaches them to GitHub Release only
  when the workflow runs from a matching version tag.
- Documented GitHub Release as the supported VSIX distribution channel; this
  release does not require VS Marketplace credentials.

## [0.2.0-beta.22]

Tracks the language repo's `0.1.0-beta.22` release. No editor-facing
behavior changes; the bump pulls in the upstream beta.22 compiler so
in-editor `.circom` diagnostics match the shipped toolchain.

### Changed

- Bumped editor crates and the extension to `0.2.0-beta.22`. The Cargo
  refs now pin an explicit `rev` at the beta.22 release commit instead
  of `branch = "main"`, so `cargo build --locked` is reproducible and
  the editor no longer floats onto unreleased upstream changes.

## [0.2.0-beta.21]

Tracks the language repo's `0.1.0-beta.21` release. No editor-facing
behavior changes; the bump exists to pull in the upstream walker fix
that unblocks SHA-256 imported from circomlib in `.ach prove` blocks
(see the language repo's release notes for context).

### Changed

- Bumped editor crates and the extension to `0.2.0-beta.21`. Cargo
  refs still pin `branch = "main"`; `Cargo.lock` refresh moves the
  resolved revision from beta.20 to the beta.21 release commit.

## [0.2.0-beta.20]

First Marketplace release. Brings circom support to parity with the
existing `.ach` story and updates the LSP to the beta.20 feature set.

### Added

- `.circom` language contribution — extension dispatch on `.circom`
  filenames, dedicated TextMate grammar, language configuration with
  comment / bracket rules.
- Circom diagnostics surfaced through `ach-lsp`:
  - Parser errors (E300-E306) and warnings.
  - Constraint analyzer codes E100-E102 (under-constrained signals),
    W101-W103 (double assignment, unused inputs).
  - Lowering errors (E200-E211) on self-contained sources — multi-file
    workspaces defer to the workspace-aware compile.
- Hover docs for circom keywords (`template`, `signal`, `pragma`,
  `component`, `include`, `function`, `var`) and the circomlib
  templates verified through the achronyme front-end (`Num2Bits`,
  `LessThan`, `IsZero`, `Poseidon`, `MiMCSponge`, `Pedersen`,
  `EdDSAPoseidonVerifier`, `Sha256`).
- Autocomplete for `.circom`: keywords, the three constraint
  operators (`<==`, `==>`, `<--`, `===`), the `template` /
  `signal input` / `signal output` / `include` snippets, and the
  circomlib component instantiations with canonical parameter shapes.
- Independent hover and completion tables per language so the same
  identifier (`Poseidon` vs `poseidon`) surfaces the right docs for
  the file you are editing instead of conflating the achronyme
  builtin with the circomlib component.

### Changed

- Re-licensed from GPL-3.0 to Apache-2.0 across the repository to
  match the rest of the Achronyme project.
- Bumped editor crates and the extension to `0.2.0-beta.20` so the
  VSIX matches the LSP capabilities shipped in the language repo.

### Fixed

- Hover docs for `mut` no longer inherit from `let` — `mut` is a
  standalone keyword with its own documentation.
- LSP core caught up with `Expr` AST shape changes in
  `achronyme-parser` so diagnostics work against current `.ach`
  syntax.
- Cleared clippy warnings in the `definitions` and `symbols`
  modules.

## [0.2.0-beta.18]

Internal pre-release; not published to the Marketplace. The full
feature set landed in `0.2.0-beta.20`.
