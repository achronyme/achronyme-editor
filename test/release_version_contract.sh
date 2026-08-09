#!/bin/sh

set -eu

project_root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
editor_version="0.3.1"
source_version="0.1.1"
source_revision="b1774e88671a1889146804cb812cb099eb9cc006"
metadata_file=$(mktemp)
trap 'rm -f "$metadata_file"' EXIT HUP INT TERM

cd "$project_root"

grep -qx "version = \"$editor_version\"" ach-lsp-core/Cargo.toml
grep -qx "version = \"$editor_version\"" ach-lsp/Cargo.toml
grep -qx 'channel = "1.96.0"' rust-toolchain.toml
cmp LICENSE editors/vscode/LICENSE

if grep -Eq 'VSCE_PAT|Publish to VS Marketplace|vsce publish' \
    .github/workflows/release.yml; then
    printf '%s\n' 'release workflow must distribute VSIX files through GitHub Releases only' >&2
    exit 1
fi
grep -Fq 'files: dist/*.vsix' .github/workflows/release.yml
grep -Fq \
    '[GitHub Releases](https://github.com/achronyme/achronyme-editor/releases)' \
    editors/vscode/README.md
grep -Fq 'code --install-extension' editors/vscode/README.md

test "$(grep -c "rev = \"$source_revision\"" ach-lsp-core/Cargo.toml)" -eq 3
test "$(grep -c "rev = \"$source_revision\"" ach-lsp/Cargo.toml)" -eq 1

EDITOR_VERSION="$editor_version" node <<'EOF'
const fs = require("node:fs");

const manifest = JSON.parse(fs.readFileSync("editors/vscode/package.json", "utf8"));
const lockfile = JSON.parse(fs.readFileSync("editors/vscode/package-lock.json", "utf8"));
const expected = process.env.EDITOR_VERSION;

if (manifest.version !== expected || lockfile.version !== expected ||
    lockfile.packages[""].version !== expected) {
  throw new Error("VS Code package versions do not match " + expected);
}

const braceExpansion = lockfile.packages["node_modules/brace-expansion"];
if (!braceExpansion || braceExpansion.version !== "2.1.4") {
  throw new Error("VSIX must bundle brace-expansion 2.1.4");
}
EOF

cargo metadata --locked --format-version 1 > "$metadata_file"
METADATA_FILE="$metadata_file" \
SOURCE_VERSION="$source_version" \
SOURCE_REVISION="$source_revision" \
EDITOR_VERSION="$editor_version" \
    node <<'EOF'
const fs = require("node:fs");
const metadata = JSON.parse(fs.readFileSync(process.env.METADATA_FILE, "utf8"));
const local = metadata.packages.filter((pkg) =>
  pkg.name === "ach-lsp" || pkg.name === "ach-lsp-core");

if (local.length !== 2 || local.some((pkg) => pkg.version !== process.env.EDITOR_VERSION)) {
  throw new Error("Rust editor package versions do not match " + process.env.EDITOR_VERSION);
}

const upstream = metadata.packages.filter((pkg) =>
  pkg.source && pkg.source.includes("github.com/achronyme/achronyme.git"));
if (upstream.length === 0 ||
    upstream.some((pkg) => pkg.version !== process.env.SOURCE_VERSION) ||
    upstream.some((pkg) => !pkg.source.includes(process.env.SOURCE_REVISION))) {
  throw new Error("Achronyme source dependencies do not match the release pin");
}
EOF

printf 'release version contract verified: editor %s, source %s\n' \
    "$editor_version" "$source_version"
