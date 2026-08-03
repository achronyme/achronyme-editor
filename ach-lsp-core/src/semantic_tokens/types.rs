#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SemanticTokenKind {
    Namespace = 0,
    Type = 1,
    Parameter = 2,
    Variable = 3,
    Property = 4,
    Function = 5,
    Method = 6,
    Keyword = 7,
    String = 8,
    Number = 9,
    Operator = 10,
}

pub const TOKEN_TYPES: &[&str] = &[
    "namespace",
    "type",
    "parameter",
    "variable",
    "property",
    "function",
    "method",
    "keyword",
    "string",
    "number",
    "operator",
];

pub const MOD_DECLARATION: u32 = 1 << 0;
pub const MOD_READONLY: u32 = 1 << 1;
pub const MOD_ASYNC: u32 = 1 << 2;
pub const MOD_DEFAULT_LIBRARY: u32 = 1 << 3;

pub const TOKEN_MODIFIERS: &[&str] = &["declaration", "readonly", "async", "defaultLibrary"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SemanticToken {
    pub line: u32,
    pub start: u32,
    pub length: u32,
    pub kind: SemanticTokenKind,
    pub modifiers: u32,
}
