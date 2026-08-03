use super::*;

fn token_on_line<'a>(
    source: &str,
    tokens: &'a [SemanticToken],
    line: usize,
    text: &str,
) -> &'a SemanticToken {
    let source_line = source.lines().nth(line).unwrap();
    let byte_start = source_line.find(text).unwrap();
    let start = source_line[..byte_start].encode_utf16().count() as u32;
    let length = text.encode_utf16().count() as u32;
    tokens
        .iter()
        .find(|token| token.line == line as u32 && token.start == start && token.length == length)
        .unwrap_or_else(|| panic!("missing semantic token for `{text}` on line {line}: {tokens:?}"))
}

#[test]
fn legend_indices_are_stable() {
    assert_eq!(TOKEN_TYPES[SemanticTokenKind::Keyword as usize], "keyword");
    assert_eq!(
        TOKEN_TYPES[SemanticTokenKind::Function as usize],
        "function"
    );
    assert_eq!(TOKEN_MODIFIERS[2], "async");
    assert_eq!(TOKEN_MODIFIERS[3], "defaultLibrary");
}

#[test]
fn classifies_structured_tasks_and_async_builtins() {
    let source = "fn work(value) {\n    await sleep(value)\n}\nlet result = concurrent {\n    let worker = spawn work(5)\n    await worker\n}";
    let tokens = semantic_tokens(source);

    let function = token_on_line(source, &tokens, 0, "work");
    assert_eq!(function.kind, SemanticTokenKind::Function);
    assert_eq!(function.modifiers & MOD_DECLARATION, MOD_DECLARATION);
    assert_eq!(function.modifiers & MOD_ASYNC, MOD_ASYNC);

    let await_keyword = token_on_line(source, &tokens, 1, "await");
    assert_eq!(await_keyword.kind, SemanticTokenKind::Keyword);
    assert_eq!(await_keyword.modifiers & MOD_ASYNC, MOD_ASYNC);

    let sleep = token_on_line(source, &tokens, 1, "sleep");
    assert_eq!(sleep.kind, SemanticTokenKind::Function);
    assert_eq!(
        sleep.modifiers & (MOD_ASYNC | MOD_DEFAULT_LIBRARY),
        MOD_ASYNC | MOD_DEFAULT_LIBRARY
    );

    let concurrent = token_on_line(source, &tokens, 3, "concurrent");
    assert_eq!(concurrent.kind, SemanticTokenKind::Keyword);
    assert_eq!(concurrent.modifiers & MOD_ASYNC, MOD_ASYNC);

    let worker = token_on_line(source, &tokens, 4, "worker");
    assert_eq!(worker.kind, SemanticTokenKind::Variable);
    assert_eq!(
        worker.modifiers & (MOD_DECLARATION | MOD_READONLY | MOD_ASYNC),
        MOD_DECLARATION | MOD_READONLY | MOD_ASYNC
    );
}

#[test]
fn classifies_await_modes_as_contextual_keywords() {
    let source = "let recovered = await task as outcome\nlet first = await [left, right] as race";
    let tokens = semantic_tokens(source);

    for (line, text) in [(0, "outcome"), (1, "race")] {
        let token = token_on_line(source, &tokens, line, text);
        assert_eq!(token.kind, SemanticTokenKind::Keyword);
        assert_eq!(token.modifiers & MOD_ASYNC, MOD_ASYNC);
    }
}

#[test]
fn uses_utf16_positions_and_lengths() {
    let source = "let message = \"a😀\"";
    let tokens = semantic_tokens(source);
    let string = token_on_line(source, &tokens, 0, "\"a😀\"");
    assert_eq!(string.kind, SemanticTokenKind::String);
    assert_eq!(string.length, 5);
}
