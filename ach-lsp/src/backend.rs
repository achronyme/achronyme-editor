use crate::convert;
use crate::document::DocumentStore;
use tower_lsp_server::ls_types::*;
use tower_lsp_server::{Client, LanguageServer};

pub struct Backend {
    client: Client,
    documents: DocumentStore,
}

impl Backend {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: DocumentStore::new(),
        }
    }

    async fn publish_diagnostics_for(&self, uri: Uri, text: &str) {
        // Pick the pipeline by file extension. `.circom` goes through the
        // circom parser + constraint analyzer (E100-E102 / W101-W103);
        // everything else flows through the `.ach` parser. Matching on
        // the URI path suffix is cheap and avoids a content-sniffing
        // heuristic that could false-positive on `.ach` code that
        // happens to look circom-ish.
        let is_circom = uri.as_str().ends_with(".circom");

        let core_diags = if is_circom {
            ach_lsp_core::diagnostics_circom::check_circom(text)
        } else {
            let (_program, errors) = achronyme_parser::parse_program(text);
            ach_lsp_core::diagnostics::map_diagnostics(&errors, text)
        };

        let diagnostics: Vec<Diagnostic> =
            core_diags.into_iter().map(convert::diagnostic).collect();

        self.client
            .publish_diagnostics(uri, diagnostics, None)
            .await;
    }
}

fn semantic_tokens_options() -> SemanticTokensOptions {
    SemanticTokensOptions {
        work_done_progress_options: Default::default(),
        legend: SemanticTokensLegend {
            token_types: ach_lsp_core::semantic_tokens::TOKEN_TYPES
                .iter()
                .map(|token_type| SemanticTokenType::new(token_type))
                .collect(),
            token_modifiers: ach_lsp_core::semantic_tokens::TOKEN_MODIFIERS
                .iter()
                .map(|modifier| SemanticTokenModifier::new(modifier))
                .collect(),
        },
        range: Some(false),
        full: Some(SemanticTokensFullOptions::Bool(true)),
    }
}

impl LanguageServer for Backend {
    async fn initialize(
        &self,
        _: InitializeParams,
    ) -> tower_lsp_server::jsonrpc::Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions::default()),
                definition_provider: Some(OneOf::Left(true)),
                references_provider: Some(OneOf::Left(true)),
                rename_provider: Some(OneOf::Right(RenameOptions {
                    prepare_provider: Some(true),
                    work_done_progress_options: Default::default(),
                })),
                document_symbol_provider: Some(OneOf::Left(true)),
                semantic_tokens_provider: Some(semantic_tokens_options().into()),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "ach-lsp".into(),
                version: Some(env!("CARGO_PKG_VERSION").into()),
            }),
            offset_encoding: None,
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "ach-lsp initialized")
            .await;
    }

    async fn shutdown(&self) -> tower_lsp_server::jsonrpc::Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        self.documents.open(&uri.to_string(), text.clone());
        self.publish_diagnostics_for(uri, &text).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.into_iter().last() {
            let uri = params.text_document.uri;
            self.documents.update(&uri.to_string(), change.text.clone());
            self.publish_diagnostics_for(uri, &change.text).await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents.close(&params.text_document.uri.to_string());
        self.client
            .publish_diagnostics(params.text_document.uri, vec![], None)
            .await;
    }

    async fn hover(&self, params: HoverParams) -> tower_lsp_server::jsonrpc::Result<Option<Hover>> {
        let uri = params
            .text_document_position_params
            .text_document
            .uri
            .to_string();
        let pos = params.text_document_position_params.position;
        let is_circom = uri.ends_with(".circom");

        let text = match self.documents.get(&uri) {
            Some(t) => t,
            None => return Ok(None),
        };

        let (word, core_range) =
            match ach_lsp_core::document::word_at_position(&text, pos.line, pos.character) {
                Some(w) => w,
                None => return Ok(None),
            };

        // Token semantics differ across languages — `Poseidon` inside an
        // `.ach` `circuit` block calls the achronyme builtin, while the
        // same identifier in a `.circom` template instantiates a
        // circomlib component with different parameter conventions.
        let doc = if is_circom {
            ach_lsp_core::hover::circom_hover_for(&word)
        } else {
            ach_lsp_core::hover::hover_for(&word)
        };
        let doc = match doc {
            Some(d) => d,
            None => return Ok(None),
        };

        Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: doc.to_string(),
            }),
            range: Some(convert::range(core_range)),
        }))
    }

    async fn completion(
        &self,
        params: CompletionParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri.to_string();
        let is_circom = uri.ends_with(".circom");

        let items: Vec<CompletionItem> = if is_circom {
            let mut out: Vec<CompletionItem> =
                ach_lsp_core::completion::circom_keyword_completions()
                    .into_iter()
                    .map(convert::completion_item)
                    .collect();
            out.extend(
                ach_lsp_core::completion::circom_snippet_completions()
                    .into_iter()
                    .map(convert::completion_item),
            );
            out
        } else {
            let mut out: Vec<CompletionItem> = ach_lsp_core::completion::keyword_completions()
                .into_iter()
                .map(convert::completion_item)
                .collect();
            out.extend(
                ach_lsp_core::completion::snippet_completions()
                    .into_iter()
                    .map(convert::completion_item),
            );
            out
        };
        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<GotoDefinitionResponse>> {
        let uri_str = params
            .text_document_position_params
            .text_document
            .uri
            .to_string();
        let pos = params.text_document_position_params.position;

        let text = match self.documents.get(&uri_str) {
            Some(t) => t,
            None => return Ok(None),
        };

        let byte_offset = match ach_lsp_core::definitions::position_to_byte_offset(
            &text,
            pos.line,
            pos.character,
        ) {
            Some(o) => o,
            None => return Ok(None),
        };

        let r = match ach_lsp_core::definitions::goto_definition(&text, byte_offset) {
            Some(r) => r,
            None => return Ok(None),
        };

        let uri = params.text_document_position_params.text_document.uri;
        Ok(Some(GotoDefinitionResponse::Scalar(Location::new(
            uri,
            convert::range(r),
        ))))
    }

    async fn references(
        &self,
        params: ReferenceParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<Vec<Location>>> {
        let uri = params.text_document_position.text_document.uri;
        let pos = params.text_document_position.position;

        let text = match self.documents.get(&uri.to_string()) {
            Some(t) => t,
            None => return Ok(None),
        };

        let byte_offset = match ach_lsp_core::definitions::position_to_byte_offset(
            &text,
            pos.line,
            pos.character,
        ) {
            Some(o) => o,
            None => return Ok(None),
        };

        let ranges = ach_lsp_core::definitions::find_references(&text, byte_offset);
        if ranges.is_empty() {
            return Ok(None);
        }

        let locations: Vec<Location> = ranges
            .into_iter()
            .map(|r| Location::new(uri.clone(), convert::range(r)))
            .collect();
        Ok(Some(locations))
    }

    async fn prepare_rename(
        &self,
        params: TextDocumentPositionParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<PrepareRenameResponse>> {
        let uri_str = params.text_document.uri.to_string();
        let pos = params.position;

        let text = match self.documents.get(&uri_str) {
            Some(t) => t,
            None => return Ok(None),
        };

        let byte_offset = match ach_lsp_core::definitions::position_to_byte_offset(
            &text,
            pos.line,
            pos.character,
        ) {
            Some(o) => o,
            None => return Ok(None),
        };

        match ach_lsp_core::definitions::prepare_rename(&text, byte_offset) {
            Some((r, _)) => Ok(Some(PrepareRenameResponse::Range(convert::range(r)))),
            None => Ok(None),
        }
    }

    async fn rename(
        &self,
        params: RenameParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<WorkspaceEdit>> {
        let uri = params.text_document_position.text_document.uri;
        let pos = params.text_document_position.position;
        let new_name = params.new_name;

        let text = match self.documents.get(&uri.to_string()) {
            Some(t) => t,
            None => return Ok(None),
        };

        let byte_offset = match ach_lsp_core::definitions::position_to_byte_offset(
            &text,
            pos.line,
            pos.character,
        ) {
            Some(o) => o,
            None => return Ok(None),
        };

        let edits = ach_lsp_core::definitions::rename(&text, byte_offset, &new_name);
        if edits.is_empty() {
            return Ok(None);
        }

        let text_edits: Vec<TextEdit> = edits.into_iter().map(convert::text_edit).collect();

        let mut changes = std::collections::HashMap::new();
        changes.insert(uri, text_edits);

        Ok(Some(WorkspaceEdit {
            changes: Some(changes),
            ..Default::default()
        }))
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<DocumentSymbolResponse>> {
        let uri = params.text_document.uri.to_string();
        let text = match self.documents.get(&uri) {
            Some(t) => t,
            None => return Ok(None),
        };
        let syms: Vec<DocumentSymbol> = ach_lsp_core::symbols::document_symbols(&text)
            .into_iter()
            .map(convert::document_symbol)
            .collect();
        Ok(Some(DocumentSymbolResponse::Nested(syms)))
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> tower_lsp_server::jsonrpc::Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri.to_string();
        if uri.ends_with(".circom") {
            return Ok(None);
        }
        let text = match self.documents.get(&uri) {
            Some(text) => text,
            None => return Ok(None),
        };
        let data = convert::semantic_tokens(ach_lsp_core::semantic_tokens::semantic_tokens(&text));
        Ok(Some(SemanticTokensResult::Tokens(SemanticTokens {
            result_id: None,
            data,
        })))
    }
}

#[cfg(test)]
mod tests;
