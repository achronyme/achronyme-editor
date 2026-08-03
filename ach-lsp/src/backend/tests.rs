use super::*;

#[test]
fn valid_source_produces_no_diagnostics() {
    let text = "let x = 1 + 2";
    let (_prog, errors) = achronyme_parser::parse_program(text);
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, text)
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert!(diags.is_empty());
}

#[test]
fn structured_concurrency_source_produces_no_diagnostics() {
    let text = r#"
fn work(value) {
    await yield_now()
    value * 2
}

let answer = concurrent {
    let task = spawn work(21)
    await task
}
"#;
    let (program, errors) = achronyme_parser::parse_program(text);
    assert!(
        errors.is_empty(),
        "Achronyme 0.1.0 source produced parser errors: {errors:?}"
    );
    let debug_ast = format!("{program:#?}");
    for expected in ["Concurrent", "Spawn", "Await"] {
        assert!(
            debug_ast.contains(expected),
            "Achronyme 0.1.0 source was not parsed as {expected}: {debug_ast}"
        );
    }
}

#[test]
fn semantic_token_capability_matches_the_core_legend() {
    let options = semantic_tokens_options();
    let token_types: Vec<_> = options
        .legend
        .token_types
        .iter()
        .map(SemanticTokenType::as_str)
        .collect();
    let token_modifiers: Vec<_> = options
        .legend
        .token_modifiers
        .iter()
        .map(SemanticTokenModifier::as_str)
        .collect();
    assert_eq!(token_types, ach_lsp_core::semantic_tokens::TOKEN_TYPES);
    assert_eq!(
        token_modifiers,
        ach_lsp_core::semantic_tokens::TOKEN_MODIFIERS
    );
    assert_eq!(options.full, Some(SemanticTokensFullOptions::Bool(true)));
}

#[test]
fn single_error_maps_correctly() {
    let text = "let x =";
    let (_prog, errors) = achronyme_parser::parse_program(text);
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, text)
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert!(!diags.is_empty(), "should report at least one error");
    assert_eq!(diags[0].severity, Some(DiagnosticSeverity::ERROR));
    assert_eq!(diags[0].source.as_deref(), Some("ach"));
}

#[test]
fn multiple_errors_all_reported() {
    let text = "let x =\nlet y =";
    let (_prog, errors) = achronyme_parser::parse_program(text);
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, text)
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert!(
        diags.len() >= 2,
        "expected at least 2 diagnostics, got {}",
        diags.len()
    );
}

#[test]
fn line_col_converted_to_zero_based() {
    use achronyme_parser::diagnostic::SpanRange;
    let errors = vec![achronyme_parser::Diagnostic::error(
        "test error",
        SpanRange::new(0, 5, 3, 7, 3, 12),
    )];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, "")
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(diags[0].range.start.line, 2);
    assert_eq!(diags[0].range.start.character, 6);
    assert_eq!(diags[0].range.end.line, 2);
    assert_eq!(diags[0].range.end.character, 11);
}

#[test]
fn point_span_extends_to_end_of_line() {
    use achronyme_parser::diagnostic::SpanRange;
    let text = "let x = ;";
    let errors = vec![achronyme_parser::Diagnostic::error(
        "expected expression",
        SpanRange::point(1, 9, 8),
    )];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, text)
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(diags[0].range.start.character, 8);
    assert_eq!(diags[0].range.end.character, text.len() as u32);
}

#[test]
fn severity_mapping() {
    use achronyme_parser::diagnostic::SpanRange;
    let make = |sev: achronyme_parser::Severity| {
        let mut diagnostic = achronyme_parser::Diagnostic::error("x", SpanRange::point(1, 1, 0));
        diagnostic.severity = sev;
        diagnostic
    };
    let errors = vec![
        make(achronyme_parser::Severity::Error),
        make(achronyme_parser::Severity::Warning),
        make(achronyme_parser::Severity::Note),
        make(achronyme_parser::Severity::Help),
    ];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, "")
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(diags[0].severity, Some(DiagnosticSeverity::ERROR));
    assert_eq!(diags[1].severity, Some(DiagnosticSeverity::WARNING));
    assert_eq!(diags[2].severity, Some(DiagnosticSeverity::INFORMATION));
    assert_eq!(diags[3].severity, Some(DiagnosticSeverity::HINT));
}

#[test]
fn diagnostic_code_preserved() {
    use achronyme_parser::diagnostic::SpanRange;
    let errors = vec![
        achronyme_parser::Diagnostic::warning("unused", SpanRange::point(1, 1, 0))
            .with_code("W001"),
    ];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, "")
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(
        diags[0].code,
        Some(NumberOrString::String("W001".to_string()))
    );
}

#[test]
fn diagnostic_without_code() {
    use achronyme_parser::diagnostic::SpanRange;
    let errors = vec![achronyme_parser::Diagnostic::error(
        "oops",
        SpanRange::point(1, 1, 0),
    )];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, "")
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(diags[0].code, None);
}

#[test]
fn message_preserved() {
    use achronyme_parser::diagnostic::SpanRange;
    let errors = vec![achronyme_parser::Diagnostic::error(
        "undefined variable: `foo`",
        SpanRange::point(1, 1, 0),
    )];
    let diags: Vec<Diagnostic> = ach_lsp_core::diagnostics::map_diagnostics(&errors, "")
        .into_iter()
        .map(convert::diagnostic)
        .collect();
    assert_eq!(diags[0].message, "undefined variable: `foo`");
}
