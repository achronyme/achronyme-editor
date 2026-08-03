# Achronyme Editor

[![CI](https://github.com/achronyme/achronyme-editor/actions/workflows/ci.yml/badge.svg)](https://github.com/achronyme/achronyme-editor/actions/workflows/ci.yml)

Editor tooling for [Achronyme](https://github.com/achronyme/achronyme), a programming language for zero-knowledge circuits.

---

## Features

- **Syntax highlighting** - TextMate grammar for `.ach` files, including structured concurrency and capability-based file/network I/O
- **Semantic highlighting** - LSP tokens distinguish declarations, task handles, async calls, builtins, parameters, types, methods, strings, numbers, and operators
- **Parse error diagnostics** — Real-time squiggles with error messages as you type
- **Hover documentation** — Hover over keywords, global functions, type methods, and static namespaces for inline docs
- **Autocompletion** - 30 keywords, 43 global functions, 47 type methods, 6 static namespace members, and 16 code snippets
- **Run button** — Play button in the editor title bar to execute `.ach` files via `ach run` in an integrated terminal
- **Auto-download CLI** — Downloads `ach` from GitHub Releases if not found; checks for updates on each activation

---

## Installation

### VS Code (development mode)

```bash
# Build the language server
cargo build --release -p ach-lsp

# Copy the binary where the extension expects it
mkdir -p editors/vscode/bin
cp target/release/ach-lsp editors/vscode/bin/

# Install extension dependencies
cd editors/vscode && npm install && npm run build

# Launch VS Code with the extension
code --extensionDevelopmentPath=editors/vscode
```

Open any `.ach` file to get syntax highlighting, diagnostics, and hover.

### Custom LSP binary path

If `ach-lsp` is installed elsewhere (e.g. via `cargo install`), set `achronyme.lspPath` in VS Code settings:

```json
{
  "achronyme.lspPath": "/path/to/ach-lsp"
}
```

---

## Project Structure

```
achronyme-editor/
├── ach-lsp/                   Language server (Rust)
│   └── src/
│       ├── main.rs            Tokio + tower-lsp-server stdio setup
│       ├── backend.rs         LanguageServer protocol and semantic token provider
│       ├── document.rs        Document store + text utilities
│       └── convert.rs         Core-to-LSP protocol conversions
├── ach-lsp-core/              Parser-backed editor intelligence
│   └── src/
│       ├── semantic_tokens.rs Semantic classification for .ach source
│       ├── hover.rs           Static hover table (keywords + builtins)
│       └── completion.rs      Keyword, builtin, and snippet completions
├── editors/vscode/            VS Code extension
│   ├── src/
│   │   ├── extension.ts       LSP client, Run command, launches ach-lsp
│   │   └── download.ts        Auto-download/update ach CLI from GitHub Releases
│   ├── syntaxes/              TextMate grammar
│   └── language-configuration.json
└── .github/workflows/ci.yml
```

---

## Supported Syntax

The TextMate grammar highlights:

| Element | Examples |
|---------|---------|
| Keywords | `fn`, `let`, `mut`, `if`, `else`, `for`, `while`, `return`, `prove` |
| Concurrency | `concurrent`, `spawn`, `await`, `outcome`, `race` |
| Task and I/O calls | `yield_now`, `channel_send`, `open_file`, `tcp_connect`, ... |
| Control | `import`, `export`, `as`, `from` (contextual), `break`, `continue` |
| Imports | `import "path" as alias`, `import { x, y } from "path"` |
| Exports | `export fn`, `export let`, `export { x, y }` |
| Literals | `42`, `0pxFF`, `0i256d42`, `"string"`, `true`, `false`, `nil` |
| Globals | `print`, `poseidon`, `channel`, `open_file`, `tcp_connect`, ... (43 global functions) |
| Methods | `.push()`, `.map()`, `.filter()`, `.len()`, `.keys()`, ... (47 type methods) |
| Statics | `Int::MAX`, `Field::ZERO`, `Field::ORDER`, `BigInt::from_bits`, ... |

---

## Development

```bash
# Format + lint + build + test (Rust)
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo build --workspace
cargo test --workspace

# Build + typecheck (VS Code extension)
cd editors/vscode
npm run build
npm run typecheck
npm test
```

---

## License

Licensed under the [Apache License, Version 2.0](./LICENSE).

See [`NOTICE`](./NOTICE) for attribution. Unless you explicitly state otherwise,
any contribution intentionally submitted for inclusion in this project shall be
licensed as above, without any additional terms or conditions.
