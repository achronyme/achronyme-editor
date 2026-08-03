//! Semantic token classification for Achronyme source.

use std::collections::{HashMap, HashSet};

use achronyme_parser::lexer::Lexer;
use achronyme_parser::token::{Token, TokenKind};

mod types;

pub use types::*;

pub fn semantic_tokens(source: &str) -> Vec<SemanticToken> {
    let Ok(tokens) = Lexer::tokenize(source) else {
        return Vec::new();
    };
    let async_functions = async_function_names(&tokens);
    let declarations = declaration_tokens(&tokens, &async_functions);

    tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            let (kind, modifiers) = declarations
                .get(&index)
                .copied()
                .or_else(|| classify_token(&tokens, index, &async_functions))?;
            let span = &token.span;
            let byte_start = span.byte_start.min(source.len());
            let byte_end = span.byte_end.min(source.len());
            let line_start = source[..byte_start]
                .rfind('\n')
                .map_or(0, |position| position + 1);
            Some(SemanticToken {
                line: span.line_start.saturating_sub(1) as u32,
                start: source[line_start..byte_start].encode_utf16().count() as u32,
                length: source[byte_start..byte_end].encode_utf16().count() as u32,
                kind,
                modifiers,
            })
        })
        .filter(|token| token.length > 0)
        .collect()
}

fn declaration_tokens(
    tokens: &[Token],
    async_functions: &HashSet<String>,
) -> HashMap<usize, (SemanticTokenKind, u32)> {
    let mut declarations = HashMap::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Fn => {
                if let Some(name_index) = next_ident(tokens, index + 1) {
                    let mut modifiers = MOD_DECLARATION;
                    if async_functions.contains(&tokens[name_index].lexeme) {
                        modifiers |= MOD_ASYNC;
                    }
                    declarations.insert(name_index, (SemanticTokenKind::Function, modifiers));
                    mark_parameters(tokens, name_index + 1, &mut declarations);
                }
            }
            TokenKind::Circuit | TokenKind::Prove => {
                if let Some(name_index) = named_callable(tokens, index + 1) {
                    declarations.insert(name_index, (SemanticTokenKind::Function, MOD_DECLARATION));
                    mark_parameters(tokens, name_index + 1, &mut declarations);
                } else {
                    mark_parameters(tokens, index + 1, &mut declarations);
                }
            }
            TokenKind::Let | TokenKind::Mut => {
                if let Some(name_index) = next_ident(tokens, index + 1) {
                    let mut modifiers = MOD_DECLARATION;
                    if token.kind == TokenKind::Let {
                        modifiers |= MOD_READONLY;
                    }
                    if is_spawn_binding(tokens, name_index) {
                        modifiers |= MOD_ASYNC;
                    }
                    declarations.insert(name_index, (SemanticTokenKind::Variable, modifiers));
                }
            }
            TokenKind::For => {
                if let Some(name_index) = next_ident(tokens, index + 1) {
                    declarations.insert(name_index, (SemanticTokenKind::Variable, MOD_DECLARATION));
                }
            }
            _ => {}
        }
    }
    declarations
}

fn next_ident(tokens: &[Token], start: usize) -> Option<usize> {
    tokens
        .iter()
        .enumerate()
        .skip(start)
        .take(3)
        .find_map(|(index, token)| (token.kind == TokenKind::Ident).then_some(index))
}

fn named_callable(tokens: &[Token], start: usize) -> Option<usize> {
    let name_index = next_ident(tokens, start)?;
    (tokens.get(name_index + 1)?.kind == TokenKind::LParen).then_some(name_index)
}

fn mark_parameters(
    tokens: &[Token],
    start: usize,
    declarations: &mut HashMap<usize, (SemanticTokenKind, u32)>,
) {
    let Some(open_index) = tokens
        .iter()
        .enumerate()
        .skip(start)
        .take_while(|(_, token)| token.kind != TokenKind::LBrace)
        .find_map(|(index, token)| (token.kind == TokenKind::LParen).then_some(index))
    else {
        return;
    };

    let mut depth = 0usize;
    let mut expects_name = true;
    for (index, token) in tokens.iter().enumerate().skip(open_index) {
        match token.kind {
            TokenKind::LParen => depth += 1,
            TokenKind::RParen => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            }
            TokenKind::Comma if depth == 1 => expects_name = true,
            TokenKind::Ident if depth == 1 && expects_name => {
                declarations.insert(index, (SemanticTokenKind::Parameter, MOD_DECLARATION));
                expects_name = false;
            }
            _ => {}
        }
    }
}

fn is_spawn_binding(tokens: &[Token], name_index: usize) -> bool {
    tokens.get(name_index + 1).map(|token| token.kind) == Some(TokenKind::Assign)
        && tokens.get(name_index + 2).map(|token| token.kind) == Some(TokenKind::Spawn)
}

fn async_function_names(tokens: &[Token]) -> HashSet<String> {
    let mut names = HashSet::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Fn {
            continue;
        }
        let Some(name_index) = next_ident(tokens, index + 1) else {
            continue;
        };
        let Some(open_index) = tokens
            .iter()
            .enumerate()
            .skip(name_index + 1)
            .find_map(|(position, token)| (token.kind == TokenKind::LBrace).then_some(position))
        else {
            continue;
        };
        let mut depth = 0usize;
        let mut has_task_effect = false;
        for body_token in tokens.iter().skip(open_index) {
            match body_token.kind {
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        break;
                    }
                }
                TokenKind::Concurrent | TokenKind::Spawn | TokenKind::Await => {
                    has_task_effect = true;
                }
                TokenKind::Ident => {
                    has_task_effect |= crate::language_0_1::host_builtin(&body_token.lexeme)
                        .is_some_and(|builtin| builtin.task_effect);
                }
                _ => {}
            }
        }
        if has_task_effect {
            names.insert(tokens[name_index].lexeme.clone());
        }
    }
    names
}

fn classify_token(
    tokens: &[Token],
    index: usize,
    async_functions: &HashSet<String>,
) -> Option<(SemanticTokenKind, u32)> {
    let token = &tokens[index];
    let previous = index
        .checked_sub(1)
        .and_then(|position| tokens.get(position));
    let next = tokens.get(index + 1);

    match token.kind {
        TokenKind::Integer | TokenKind::FieldLit | TokenKind::BigIntLit => {
            Some((SemanticTokenKind::Number, 0))
        }
        TokenKind::StringLit => Some((SemanticTokenKind::String, 0)),
        TokenKind::Concurrent | TokenKind::Spawn | TokenKind::Await => {
            Some((SemanticTokenKind::Keyword, MOD_ASYNC))
        }
        TokenKind::Print => Some((SemanticTokenKind::Function, MOD_DEFAULT_LIBRARY)),
        kind if is_keyword(kind) => Some((SemanticTokenKind::Keyword, 0)),
        kind if is_operator(kind) => Some((SemanticTokenKind::Operator, 0)),
        TokenKind::Ident => classify_identifier(tokens, index, previous, next, async_functions),
        _ => None,
    }
}

fn classify_identifier(
    tokens: &[Token],
    index: usize,
    previous: Option<&Token>,
    next: Option<&Token>,
    async_functions: &HashSet<String>,
) -> Option<(SemanticTokenKind, u32)> {
    let token = &tokens[index];
    if is_await_mode(tokens, index) {
        return Some((SemanticTokenKind::Keyword, MOD_ASYNC));
    }
    if previous.is_some_and(|token| token.kind == TokenKind::As) {
        return Some((SemanticTokenKind::Namespace, MOD_DECLARATION | MOD_READONLY));
    }
    if previous.is_some_and(|token| token.kind == TokenKind::Dot) {
        let kind = if next.is_some_and(|token| token.kind == TokenKind::LParen) {
            SemanticTokenKind::Method
        } else {
            SemanticTokenKind::Property
        };
        return Some((kind, MOD_DEFAULT_LIBRARY));
    }
    if previous.is_some_and(|token| token.kind == TokenKind::ColonColon) {
        return Some((SemanticTokenKind::Property, MOD_READONLY));
    }
    if next.is_some_and(|token| token.kind == TokenKind::ColonColon)
        || matches!(token.lexeme.as_str(), "Field" | "Bool" | "Int" | "BigInt")
    {
        return Some((SemanticTokenKind::Type, 0));
    }
    if next.is_some_and(|token| token.kind == TokenKind::LParen) {
        let mut modifiers = 0;
        if let Some(builtin) = crate::language_0_1::host_builtin(&token.lexeme) {
            modifiers |= MOD_DEFAULT_LIBRARY;
            if builtin.task_effect {
                modifiers |= MOD_ASYNC;
            }
        } else if is_core_builtin(&token.lexeme) {
            modifiers |= MOD_DEFAULT_LIBRARY;
        }
        if async_functions.contains(&token.lexeme) {
            modifiers |= MOD_ASYNC;
        }
        return Some((SemanticTokenKind::Function, modifiers));
    }
    Some((SemanticTokenKind::Variable, 0))
}

fn is_await_mode(tokens: &[Token], index: usize) -> bool {
    if !matches!(tokens[index].lexeme.as_str(), "outcome" | "race")
        || index == 0
        || tokens[index - 1].kind != TokenKind::As
    {
        return false;
    }
    tokens[..index - 1]
        .iter()
        .rev()
        .take(16)
        .find(|token| matches!(token.kind, TokenKind::Await | TokenKind::Import))
        .is_some_and(|token| token.kind == TokenKind::Await)
}

fn is_keyword(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Let
            | TokenKind::Mut
            | TokenKind::If
            | TokenKind::Else
            | TokenKind::While
            | TokenKind::For
            | TokenKind::In
            | TokenKind::Fn
            | TokenKind::Return
            | TokenKind::Break
            | TokenKind::Continue
            | TokenKind::Nil
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Public
            | TokenKind::Witness
            | TokenKind::Prove
            | TokenKind::Circuit
            | TokenKind::Forever
            | TokenKind::Import
            | TokenKind::Export
            | TokenKind::As
    )
}

fn is_operator(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Caret
            | TokenKind::Eq
            | TokenKind::Neq
            | TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge
            | TokenKind::And
            | TokenKind::Or
            | TokenKind::Not
            | TokenKind::Assign
            | TokenKind::Arrow
            | TokenKind::DotDot
            | TokenKind::ColonColon
    )
}

fn is_core_builtin(name: &str) -> bool {
    matches!(
        name,
        "typeof"
            | "assert"
            | "time"
            | "gc_stats"
            | "proof_json"
            | "proof_public"
            | "proof_vkey"
            | "poseidon"
            | "poseidon_many"
            | "verify_proof"
            | "bigint256"
            | "bigint512"
            | "from_bits"
            | "parse_int"
            | "join"
            | "mux"
            | "range_check"
            | "merkle_verify"
            | "assert_eq"
            | "int_div"
            | "int_mod"
    )
}

#[cfg(test)]
mod tests;
