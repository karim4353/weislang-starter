use tower_lsp::LspService;
use tower_lsp::Server;
struct Backend;
#[tower_lsp::async_trait]
impl tower_lsp::LanguageServer for Backend {
    async fn initialize(&self, _: tower_lsp::lsp_types::InitializeParams) -> tower_lsp::jsonrpc::Result<tower_lsp::lsp_types::InitializeResult> {
        Ok(tower_lsp::lsp_types::InitializeResult::default())
    }
    async fn shutdown(&self) -> tower_lsp::jsonrpc::Result<()> { Ok(()) }
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(|_client| Backend);
    Server::new(stdin, stdout).interleave(socket).await;
    Ok(())
}
