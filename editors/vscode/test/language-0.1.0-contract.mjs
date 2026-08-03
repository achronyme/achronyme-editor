import assert from "node:assert/strict";
import fs from "node:fs";

const grammar = JSON.parse(
  fs.readFileSync(new URL("../syntaxes/achronyme.tmLanguage.json", import.meta.url), "utf8"),
);
const extension = JSON.parse(
  fs.readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);

function namedRules(value, output = new Map()) {
  if (Array.isArray(value)) {
    for (const item of value) namedRules(item, output);
  } else if (value && typeof value === "object") {
    if (typeof value.name === "string" && typeof value.match === "string") {
      output.set(value.name, value.match);
    }
    for (const item of Object.values(value)) namedRules(item, output);
  }
  return output;
}

const rules = namedRules(grammar.repository);

function assertRule(scope, matching, rejected) {
  const source = rules.get(scope);
  assert.ok(source, `missing TextMate scope ${scope}`);
  const pattern = new RegExp(source);
  for (const word of matching) {
    assert.match(word, pattern, `${scope} must match ${word}`);
  }
  for (const word of rejected) {
    assert.doesNotMatch(word, pattern, `${scope} must not match ${word}`);
  }
}

assertRule(
  "keyword.control.concurrent.ach",
  ["concurrent", "spawn", "await"],
  ["concurrently", "awaited", "let"],
);
assertRule(
  "support.function.builtin.task.ach",
  ["yield_now()", "channel_send(queue, value)", "cancel_check()"],
  ["open_file(path)", "tcp_connect(address)"],
);
assertRule(
  "support.function.builtin.file.ach",
  ["open_file(path)", "file_write(file, value)"],
  ["channel_send(queue, value)", "tcp_read(connection, 64)"],
);
assertRule(
  "support.function.builtin.network.ach",
  ["tcp_connect(address)", "tcp_listener_close(listener)"],
  ["file_read(file, 64)", "sleep(10)"],
);

const awaitMode = Object.values(grammar.repository)
  .flatMap((entry) => entry.patterns ?? [])
  .find((entry) => entry.captures?.["2"]?.name === "constant.language.await-mode.ach");
assert.ok(awaitMode, "missing contextual await outcome/race rule");
assert.match("as outcome", new RegExp(awaitMode.match));
assert.match("as race", new RegExp(awaitMode.match));

const semanticScopes = extension.contributes.semanticTokenScopes?.find(
  (entry) => entry.language === "achronyme",
)?.scopes;
assert.ok(semanticScopes, "missing Achronyme semantic token scope mappings");
assert.deepEqual(semanticScopes["keyword.async"], ["keyword.control.concurrent.ach"]);
assert.ok(
  semanticScopes["function.async"].includes("support.function.builtin.task.ach"),
  "async functions must map to the task builtin scope",
);
assert.deepEqual(semanticScopes["variable.async"], ["variable.other.task.ach"]);
