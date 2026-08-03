/// Static hover documentation for Achronyme keywords, global functions,
/// methods, and static namespaces.
///
/// Returns a Markdown string for the given word, or `None` if the word is not
/// a known keyword, global, method, or type namespace.
pub fn hover_for(word: &str) -> Option<&'static str> {
    if let Some(documentation) = crate::language_0_1::keyword_hover(word) {
        return Some(documentation);
    }
    if let Some(builtin) = crate::language_0_1::host_builtin(word) {
        return Some(builtin.hover);
    }

    match word {
        // ── Keywords ──────────────────────────────────────────────
        "let" => Some(
            "```ach\nlet name = expr\n```\n\
             Declare an immutable variable. Use `mut` instead for mutable bindings.",
        ),
        "mut" => Some(
            "```ach\nmut name = expr\n```\n\
             Declare a mutable variable, allowing reassignment with `name = new_value`.",
        ),
        "fn" => Some(
            "```ach\nfn name(params) { body }\nfn name(params) -> Type { body }\n```\n\
             Define a function. Functions are first-class values and can capture their environment as closures.",
        ),
        "if" => Some(
            "```ach\nif cond { body } else { body }\n```\n\
             Conditional expression. In circuits, compiles to `mux` (both branches are evaluated).",
        ),
        "else" => Some(
            "```ach\nif cond { body } else { body }\n```\n\
             Else branch of a conditional.",
        ),
        "while" => Some(
            "```ach\nwhile cond { body }\n```\n\
             Loop while condition is true. Not available in circuit mode.",
        ),
        "for" => Some(
            "```ach\nfor item in list { body }\nfor i in 0..n { body }\n```\n\
             Iterate over a list or range. In circuits, loops are statically unrolled.",
        ),
        "in" => Some(
            "```ach\nfor item in collection { body }\n```\n\
             Used with `for` to iterate over a collection or range.",
        ),
        "return" => Some(
            "```ach\nreturn expr\n```\n\
             Return a value from the current function.",
        ),
        "break" => Some(
            "```ach\nbreak\n```\n\
             Exit the innermost loop. Not available in circuit mode.",
        ),
        "continue" => Some(
            "```ach\ncontinue\n```\n\
             Skip to the next iteration of the innermost loop. Not available in circuit mode.",
        ),
        "forever" => Some(
            "```ach\nforever { body }\n```\n\
             Infinite loop. Use `break` to exit. Not available in circuit mode.",
        ),
        "public" => Some(
            "```ach\npublic name\n```\n\
             Declare a public input in a standalone circuit file.\n\n\
             In circuit/prove params: `name: Public` or `name: Public Field[N]`.",
        ),
        "witness" => Some(
            "```ach\nwitness name\nwitness arr[n]\n```\n\
             Declare a private input in a standalone circuit file.\n\n\
             In circuit params: `name: Witness` or `name: Witness Field[N]`.\n\
             In prove blocks, witnesses are auto-captured from outer scope.",
        ),
        "prove" => Some(
            "```ach\nprove(hash: Public) { body }\nprove name(root: Public) { body }\n```\n\
             Compile a circuit via ProveIR and generate a ZK proof inline.\n\n\
             Only public inputs are declared — all other referenced variables are auto-captured as witnesses.\n\
             Named proves (`prove name(...)`) desugar to `let name = prove name(...)`.",
        ),
        "circuit" => Some(
            "```ach\ncircuit name(root: Public, leaf: Witness, path: Witness Field[3]) {\n    body\n}\n```\n\
             Define a reusable circuit. Parameters require `Public` or `Witness` visibility.\n\n\
             Call with keyword args: `name(root: val, leaf: val)`.\n\
             Import from files: `import circuit \"./file.ach\" as name`.",
        ),
        "Public" => Some(
            "`Public` — Visibility modifier for circuit/prove parameters.\n\n\
             Public inputs are part of the proof statement (visible to verifiers).\n\n\
             ```ach\ncircuit hash_check(output: Public, secret: Witness) { ... }\nprove(hash: Public) { ... }\n```",
        ),
        "Witness" => Some(
            "`Witness` — Visibility modifier for circuit parameters.\n\n\
             Witness inputs are private (known only to the prover).\n\n\
             ```ach\ncircuit merkle(root: Public, path: Witness Field[3]) { ... }\n```\n\n\
             In prove blocks, witnesses are auto-captured — no `Witness` annotation needed.",
        ),
        "Bool" => Some(
            "`Bool` — Boolean type annotation.\n\n\
             ```ach\nlet flag: Bool = true\ncircuit check(flag: Public Bool) { ... }\n```",
        ),
        "import" => Some(
            "```ach\nimport \"./module.ach\" as mod\nimport { func } from \"./module.ach\"\nimport circuit \"./circuit.ach\" as name\n```\n\
             Import a module, selective names, or a circuit file.",
        ),
        "export" => Some(
            "```ach\nexport fn name(params) { body }\nexport let NAME = expr\n```\n\
             Mark a function or constant as public API, accessible from other modules via `import`.",
        ),
        "as" => Some(
            "```ach\nimport \"./module.ach\" as alias\n```\n\
             Assign a namespace alias to an imported module.",
        ),
        "true" => Some("`true` — Boolean literal."),
        "false" => Some("`false` — Boolean literal."),
        "nil" => Some("`nil` — The absence of a value."),

        // ── Global functions (16) ───────────────────────────────
        "print" => Some(
            "```ach\nprint(args...)\n```\n\
             Print values to stdout, separated by spaces, followed by a newline.",
        ),
        "typeof" => Some(
            "```ach\ntypeof(value) -> String\n```\n\
             Returns the type name of a value (`\"Int\"`, `\"String\"`, `\"Bool\"`, `\"List\"`, `\"Map\"`, `\"Field\"`, `\"BigInt256\"`, `\"BigInt512\"`, `\"Proof\"`, `\"Function\"`, `\"Native\"`).",
        ),
        "assert" => Some(
            "```ach\nassert(condition)\n```\n\
             Assert that a condition is true. Raises `AssertionFailed` if false.",
        ),
        "time" => Some(
            "```ach\ntime() -> Int\n```\n\
             Returns the current Unix timestamp in milliseconds.",
        ),
        "gc_stats" => Some(
            "```ach\ngc_stats() -> Map\n```\n\
             Returns a map with GC statistics: `collections`, `total_freed`, and `heap_size`.",
        ),
        "proof_json" => Some(
            "```ach\nproof_json(proof) -> String\n```\n\
             Extract the proof data as a JSON string.",
        ),
        "proof_public" => Some(
            "```ach\nproof_public(proof) -> String\n```\n\
             Extract the public inputs as a JSON string.",
        ),
        "proof_vkey" => Some(
            "```ach\nproof_vkey(proof) -> String\n```\n\
             Extract the verification key as a JSON string.",
        ),
        "poseidon" => Some(
            "```ach\nposeidon(left, right) -> Field\n```\n\
             Poseidon 2-to-1 hash over BN254. Available in both VM and circuit mode (361 constraints).",
        ),
        "poseidon_many" => Some(
            "```ach\nposeidon_many(a, b, c, ...) -> Field\n```\n\
             Left-fold Poseidon hash of multiple field elements. Requires at least 2 arguments.",
        ),
        "verify_proof" => Some(
            "```ach\nverify_proof(proof) -> Bool\n```\n\
             Verify that a proof is valid.",
        ),
        "bigint256" => Some(
            "```ach\nbigint256(value) -> BigInt256\n```\n\
             Create a 256-bit unsigned integer from an Int or String (`\"0x...\"`, `\"0b...\"`). VM only.",
        ),
        "bigint512" => Some(
            "```ach\nbigint512(value) -> BigInt512\n```\n\
             Create a 512-bit unsigned integer from an Int or String (`\"0x...\"`, `\"0b...\"`). VM only.",
        ),
        "from_bits" => Some(
            "```ach\nfrom_bits(bits, width) -> BigInt\n```\n\
             Create a BigInt from a list of bits. `width` must be `256` or `512`.",
        ),
        "parse_int" => Some(
            "```ach\nparse_int(str) -> Int\n```\n\
             Parse a string as an integer.",
        ),
        "join" => Some(
            "```ach\njoin(list, separator) -> String\n```\n\
             Join a list of values into a string with the given separator.",
        ),

        // ── Methods ─────────────────────────────────────────────
        // These use `.method()` syntax on a value.

        // -- Universal / multi-type --
        "len" => Some(
            "```ach\nvalue.len() -> Int\n```\n\
             Returns the length of a String, List, or Map.",
        ),
        "to_string" => Some(
            "```ach\nvalue.to_string() -> String\n```\n\
             String representation. Available on Int, String, Field, BigInt, Bool, and List.\n\
             Lists format as `[1, 2, 3]` with recursive element formatting.",
        ),
        "to_hex" => Some(
            "```ach\nbigint.to_hex() -> String\n```\n\
             Hex string representation of a BigInt, prefixed with `0x`.",
        ),

        // -- List --
        "push" => Some(
            "```ach\nlist.push(item)\n```\n\
             Append an item to a list.",
        ),
        "pop" => Some(
            "```ach\nlist.pop() -> value\n```\n\
             Remove and return the last element from a list.",
        ),
        "map" => Some(
            "```ach\nlist.map(fn) -> List\n```\n\
             Apply `fn` to each element and return a new list with the results.",
        ),
        "filter" => Some(
            "```ach\nlist.filter(fn) -> List\n```\n\
             Return a new list keeping only elements where `fn(element)` is true.",
        ),
        "reduce" => Some(
            "```ach\nlist.reduce(init, fn) -> value\n```\n\
             Fold the list with an accumulator. `fn(acc, element)` is called for each element.",
        ),
        "for_each" => Some(
            "```ach\nlist.for_each(fn)\n```\n\
             Call `fn(element)` on each element. Returns `nil`.",
        ),
        "find" => Some(
            "```ach\nlist.find(fn) -> value | nil\n```\n\
             Return the first element where `fn(element)` is true, or `nil` if none found.",
        ),
        "any" => Some(
            "```ach\nlist.any(fn) -> Bool\n```\n\
             Return `true` if `fn(element)` is true for at least one element.",
        ),
        "all" => Some(
            "```ach\nlist.all(fn) -> Bool\n```\n\
             Return `true` if `fn(element)` is true for every element.",
        ),
        "sort" => Some(
            "```ach\nlist.sort(fn) -> List\n```\n\
             Return a sorted copy of the list. `fn(a, b)` should return negative, zero, or positive.",
        ),
        "flat_map" => Some(
            "```ach\nlist.flat_map(fn) -> List\n```\n\
             Apply `fn` to each element (must return a list) and flatten the results one level.",
        ),
        "zip" => Some(
            "```ach\nlist.zip(other) -> List\n```\n\
             Pair corresponding elements from two lists into `[a[i], b[i]]` sub-lists. Truncates to the shorter length.",
        ),

        // -- Map --
        "keys" => Some(
            "```ach\nmap.keys() -> List\n```\n\
             Returns all keys of a map as a list of strings.",
        ),
        "values" => Some(
            "```ach\nmap.values() -> List\n```\n\
             Returns all values of a map as a list.",
        ),
        "entries" => Some(
            "```ach\nmap.entries() -> List\n```\n\
             Returns a list of `[key, value]` pairs.",
        ),
        "contains_key" => Some(
            "```ach\nmap.contains_key(key) -> Bool\n```\n\
             Check if a key exists in the map.",
        ),
        "get" => Some(
            "```ach\nmap.get(key, default) -> value\n```\n\
             Get the value for `key`, returning `default` if not found.",
        ),
        "set" => Some(
            "```ach\nmap.set(key, value)\n```\n\
             Add or update an entry in the map.",
        ),
        "remove" => Some(
            "```ach\nmap.remove(key) -> value\n```\n\
             Remove and return the value for `key`.",
        ),

        // -- String --
        "substring" => Some(
            "```ach\nstr.substring(start, end) -> String\n```\n\
             Extract a substring by character indices `[start, end)`.",
        ),
        "index_of" => Some(
            "```ach\nstr.index_of(substr) -> Int\n```\n\
             Find the first occurrence of `substr`. Returns `-1` if not found.",
        ),
        "split" => Some(
            "```ach\nstr.split(delimiter) -> List\n```\n\
             Split a string by a delimiter into a list of strings.",
        ),
        "trim" => Some(
            "```ach\nstr.trim() -> String\n```\n\
             Remove leading and trailing whitespace.",
        ),
        "replace" => Some(
            "```ach\nstr.replace(search, replacement) -> String\n```\n\
             Replace all occurrences of `search` with `replacement`.",
        ),
        "to_upper" => Some(
            "```ach\nstr.to_upper() -> String\n```\n\
             Convert a string to uppercase.",
        ),
        "to_lower" => Some(
            "```ach\nstr.to_lower() -> String\n```\n\
             Convert a string to lowercase.",
        ),
        "chars" => Some(
            "```ach\nstr.chars() -> List\n```\n\
             Split a string into a list of single-character strings.",
        ),
        "starts_with" => Some(
            "```ach\nstr.starts_with(prefix) -> Bool\n```\n\
             Return `true` if the string starts with `prefix`.",
        ),
        "ends_with" => Some(
            "```ach\nstr.ends_with(suffix) -> Bool\n```\n\
             Return `true` if the string ends with `suffix`.",
        ),
        "contains" => Some(
            "```ach\nstr.contains(substr) -> Bool\n```\n\
             Return `true` if the string contains `substr`.",
        ),
        "repeat" => Some(
            "```ach\nstr.repeat(n) -> String\n```\n\
             Repeat the string `n` times.",
        ),

        // -- Int --
        "abs" => Some(
            "```ach\nint.abs() -> Int\n```\n\
             Returns the absolute value.",
        ),
        "min" => Some(
            "```ach\nint.min(other) -> Int\n```\n\
             Returns the smaller of two integers.",
        ),
        "max" => Some(
            "```ach\nint.max(other) -> Int\n```\n\
             Returns the larger of two integers.",
        ),
        "pow" => Some(
            "```ach\nint.pow(exp) -> Int\n```\n\
             Raise to the power of `exp`.",
        ),
        "to_field" => Some(
            "```ach\nint.to_field() -> Field\n```\n\
             Convert an integer to a BN254 field element.",
        ),

        // -- Field --
        "to_int" => Some(
            "```ach\nfield.to_int() -> Int\n```\n\
             Convert a field element to an integer. The value must fit in 64 bits.",
        ),

        // -- BigInt --
        "to_bits" => Some(
            "```ach\nbigint.to_bits() -> List\n```\n\
             Convert a BigInt to a list of `0`/`1` integers in LSB-first order.",
        ),
        "bit_and" => Some(
            "```ach\nbigint.bit_and(other) -> BigInt\n```\n\
             Bitwise AND of two BigInts.",
        ),
        "bit_or" => Some(
            "```ach\nbigint.bit_or(other) -> BigInt\n```\n\
             Bitwise OR of two BigInts.",
        ),
        "bit_xor" => Some(
            "```ach\nbigint.bit_xor(other) -> BigInt\n```\n\
             Bitwise XOR of two BigInts.",
        ),
        "bit_not" => Some(
            "```ach\nbigint.bit_not() -> BigInt\n```\n\
             Bitwise NOT of a BigInt.",
        ),
        "bit_shl" => Some(
            "```ach\nbigint.bit_shl(n) -> BigInt\n```\n\
             Shift a BigInt left by `n` bits.",
        ),
        "bit_shr" => Some(
            "```ach\nbigint.bit_shr(n) -> BigInt\n```\n\
             Shift a BigInt right by `n` bits.",
        ),

        // ── Static namespaces ───────────────────────────────────
        "Int" => Some(
            "```ach\nInt::MAX\nInt::MIN\n```\n\
             60-bit signed integer type.\n\n\
             - `Int::MAX` — largest representable integer\n\
             - `Int::MIN` — smallest representable integer",
        ),
        "Field" => Some(
            "```ach\nField::ZERO\nField::ONE\nField::ORDER\n```\n\
             BN254 scalar field element type.\n\n\
             - `Field::ZERO` — additive identity\n\
             - `Field::ONE` — multiplicative identity\n\
             - `Field::ORDER` — prime modulus of BN254 Fr",
        ),
        "BigInt" => Some(
            "```ach\nBigInt::from_bits(bits, width) -> BigInt\n```\n\
             BigInt type namespace.\n\n\
             - `BigInt::from_bits(bits, width)` — construct a BigInt from an LSB-first bit list. `width` must be `256` or `512`.",
        ),

        _ => None,
    }
}

/// Hover documentation for `.circom` source. Independent table from
/// [`hover_for`] because the tokens overlap semantically — `Poseidon`
/// inside an `.ach` `circuit` block calls the achronyme builtin, while
/// inside a `.circom` template it's a circomlib component instantiation
/// with different parameter conventions.
pub fn circom_hover_for(word: &str) -> Option<&'static str> {
    match word {
        // Circom keywords / structural tokens
        "template" => Some(
            "```circom\ntemplate Name(params) { ... }\n```\n\
             Define a parametric circuit template. Parameters are\n\
             compile-time constants used to size signals and unroll loops.",
        ),
        "component" => Some(
            "```circom\ncomponent main = Foo(8);\ncomponent inst = Bar(n);\n```\n\
             Instantiate a template. The `main` component is the circuit's\n\
             entry point and binds public/witness inputs.",
        ),
        "signal" => Some(
            "```circom\nsignal input  in;\nsignal output out;\nsignal       internal;\n```\n\
             Declare a circuit signal. Inputs come from the witness, outputs\n\
             land on the public R1CS boundary, and bare signals are\n\
             internal wires constrained by `<==` or `===`.",
        ),
        "include" => Some(
            "```circom\ninclude \"bitify.circom\";\n```\n\
             Pull a `.circom` file into this compilation unit. The path is\n\
             resolved against the file's own directory first, then against\n\
             each `[circom] libs` entry in `achronyme.toml`.",
        ),
        "function" => Some(
            "```circom\nfunction nbits(a) { var n = 1; while (n < a) { n *= 2; } return n; }\n```\n\
             Compile-time helper evaluated during lowering — no constraints\n\
             emitted. Use for parametric sizing (`nbits`, `log2`, etc.).",
        ),
        "var" => Some(
            "```circom\nvar tmp = 0;\nfor (var i = 0; i < n; i++) { tmp += in[i]; }\n```\n\
             Compile-time variable. Holds field values during template\n\
             instantiation; never appears in the constraint system.",
        ),
        "pragma" => Some(
            "```circom\npragma circom 2.0.0;\n```\n\
             Required directive at the top of every `.circom` file.\n\
             Declares the circom language version this file targets.",
        ),

        // Circomlib templates — round-trip-verified through the achronyme
        // circom front-end (Poseidon, MiMCSponge, EdDSA, SHA-256 produce
        // R1CS that matches circom 2.2.3 ± a handful of constraints).
        "Num2Bits" => Some(
            "```circom\ntemplate Num2Bits(n) {\n  signal input in;\n  signal output out[n];\n}\n```\n\
             Decompose a field element into `n` little-endian bits. Each\n\
             output bit is constrained boolean. Standard width is 254 for\n\
             full-field decomposition.",
        ),
        "LessThan" => Some(
            "```circom\ntemplate LessThan(n) {\n  signal input in[2];\n  signal output out;\n}\n```\n\
             Boolean output: `1` if `in[0] < in[1]`, else `0`. Both inputs\n\
             must fit in `n` bits — no automatic range check.",
        ),
        "IsZero" => Some(
            "```circom\ntemplate IsZero() {\n  signal input in;\n  signal output out;\n}\n```\n\
             Boolean output: `1` if `in == 0`, else `0`. Uses a hint signal\n\
             to avoid a division constraint.",
        ),
        "Poseidon" => Some(
            "```circom\ntemplate Poseidon(nInputs) {\n  signal input inputs[nInputs];\n  signal output out;\n}\n```\n\
             Poseidon hash over BN254. ZK-friendly, ~240 constraints for\n\
             `Poseidon(2)`. Use for Merkle trees and commitments inside\n\
             circuits.",
        ),
        "MiMCSponge" => Some(
            "```circom\ntemplate MiMCSponge(nInputs, nRounds, nOutputs) {\n  signal input ins[nInputs];\n  signal input k;\n  signal output outs[nOutputs];\n}\n```\n\
             MiMC sponge hash (Feistel construction). Standard parameters:\n\
             `MiMCSponge(2, 220, 1)` produces a 2→1 hash in ~3,087\n\
             constraints. Used by Tornado Cash for Merkle proofs.",
        ),
        "Pedersen" => Some(
            "```circom\ntemplate Pedersen(n) {\n  signal input in[n];\n  signal output out[2];\n}\n```\n\
             Pedersen hash on Baby Jubjub. Output is a curve point\n\
             `(x, y)`. Roughly 4 constraints per input bit; useful when\n\
             collision resistance is needed without Poseidon's algebraic\n\
             structure.",
        ),
        "EdDSAPoseidon" | "EdDSAPoseidonVerifier" => Some(
            "```circom\ntemplate EdDSAPoseidonVerifier() {\n  signal input enabled;\n  signal input Ax; signal input Ay;\n  signal input S;  signal input R8x; signal input R8y;\n  signal input M;\n}\n```\n\
             EdDSA signature verifier on Baby Jubjub with Poseidon as the\n\
             hash. Constrains `S * B == R8 + Hash(R8 || A || M) * A`. Most\n\
             expensive circomlib primitive — tens of thousands of\n\
             constraints.",
        ),
        "Sha256" => Some(
            "```circom\ntemplate Sha256(nBits) {\n  signal input in[nBits];\n  signal output out[256];\n}\n```\n\
             SHA-256 over `nBits` input bits. ~30,000 constraints for\n\
             SHA-256(64) — the heaviest circomlib primitive in regular\n\
             use. Prefer Poseidon for in-circuit hashing when you can.",
        ),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_have_hover() {
        for kw in [
            "let", "mut", "fn", "if", "else", "while", "for", "in", "return", "break", "continue",
            "forever", "public", "witness", "prove", "circuit", "true", "false", "nil", "import",
            "export", "as", "Public", "Witness", "Bool",
        ] {
            assert!(hover_for(kw).is_some(), "missing hover for keyword `{kw}`");
        }
    }

    #[test]
    fn concurrency_language_has_hover() {
        for word in [
            "concurrent",
            "spawn",
            "await",
            "outcome",
            "race",
            "yield_now",
            "channel_send",
            "open_file",
            "tcp_connect",
            "cancel_check",
        ] {
            let documentation = hover_for(word)
                .unwrap_or_else(|| panic!("missing Achronyme 0.1.0 hover for `{word}`"));
            assert!(
                documentation.contains("```ach"),
                "hover for `{word}` must include an Achronyme code block"
            );
        }
    }

    #[test]
    fn builtins_have_hover() {
        // Global functions (16)
        for name in [
            "print",
            "typeof",
            "assert",
            "time",
            "gc_stats",
            "proof_json",
            "proof_public",
            "proof_vkey",
            "poseidon",
            "poseidon_many",
            "verify_proof",
            "bigint256",
            "bigint512",
            "from_bits",
            "parse_int",
            "join",
        ] {
            assert!(
                hover_for(name).is_some(),
                "missing hover for global function `{name}`"
            );
        }

        // Methods (45)
        for name in [
            "len",
            "push",
            "pop",
            "keys",
            "values",
            "entries",
            "contains_key",
            "get",
            "set",
            "remove",
            "substring",
            "index_of",
            "split",
            "trim",
            "replace",
            "to_upper",
            "to_lower",
            "chars",
            "starts_with",
            "ends_with",
            "contains",
            "repeat",
            "map",
            "filter",
            "reduce",
            "for_each",
            "find",
            "any",
            "all",
            "sort",
            "flat_map",
            "zip",
            "abs",
            "min",
            "max",
            "pow",
            "to_field",
            "to_string",
            "to_hex",
            "to_int",
            "to_bits",
            "bit_and",
            "bit_or",
            "bit_xor",
            "bit_not",
            "bit_shl",
            "bit_shr",
        ] {
            assert!(
                hover_for(name).is_some(),
                "missing hover for method `{name}`"
            );
        }

        // Static namespaces (3)
        for name in ["Int", "Field", "BigInt"] {
            assert!(
                hover_for(name).is_some(),
                "missing hover for static namespace `{name}`"
            );
        }
    }

    #[test]
    fn unknown_returns_none() {
        assert!(hover_for("my_variable").is_none());
        assert!(hover_for("foobar").is_none());
    }

    #[test]
    fn hovers_contain_code_block() {
        // Every keyword/global/method hover should have a code block (except simple literals)
        for word in ["let", "fn", "poseidon", "len", "bit_and", "Int", "Field"] {
            let doc = hover_for(word).unwrap();
            assert!(
                doc.contains("```"),
                "hover for `{word}` should contain a code block"
            );
        }
    }

    #[test]
    fn circom_keywords_have_hover() {
        for kw in [
            "template",
            "component",
            "signal",
            "include",
            "function",
            "var",
            "pragma",
        ] {
            assert!(
                circom_hover_for(kw).is_some(),
                "missing circom hover for `{kw}`"
            );
        }
    }

    #[test]
    fn circomlib_templates_have_hover() {
        for name in [
            "Num2Bits",
            "LessThan",
            "IsZero",
            "Poseidon",
            "MiMCSponge",
            "Pedersen",
            "EdDSAPoseidonVerifier",
            "Sha256",
        ] {
            let doc = circom_hover_for(name)
                .unwrap_or_else(|| panic!("missing circom hover for circomlib template `{name}`"));
            assert!(
                doc.contains("```circom"),
                "hover for `{name}` should contain a circom code block"
            );
        }
    }

    #[test]
    fn circom_hover_doesnt_leak_ach_tokens() {
        // `let`, `fn`, `circuit` belong to .ach, not .circom — circom hover
        // should ignore them so the editor doesn't confuse the user with
        // wrong-language docs.
        for word in ["let", "fn", "circuit", "prove", "mut", "import"] {
            assert!(
                circom_hover_for(word).is_none(),
                "circom hover should NOT match .ach token `{word}`"
            );
        }
    }

    #[test]
    fn poseidon_hover_differs_per_language() {
        // `Poseidon` is a builtin in .ach AND a circomlib component in
        // .circom — the two tables must serve different docs so the
        // editor doesn't confuse a user copy-pasting between contexts.
        let ach = hover_for("poseidon").expect("ach hover for poseidon");
        let circom = circom_hover_for("Poseidon").expect("circom hover for Poseidon");
        assert_ne!(
            ach, circom,
            "the two languages must surface different docs for `poseidon`/`Poseidon`"
        );
        assert!(
            circom.contains("```circom"),
            "circom hover must use circom code block"
        );
        assert!(ach.contains("```ach"), "ach hover must use ach code block");
    }
}
