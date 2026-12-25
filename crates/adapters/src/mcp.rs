//! M05 MCP adapter. Exposes exactly one read-only tool over stdio so an MCP
//! client (Orca, Codex, Claude, etc.) can look up a catalog price. The server
//! cannot change a price, discount, recipient or delivery state; those actions
//! stay in domain policy and the `Channel` adapter.
use ninebiz_domain::{Fault, Result as DomainResult};
use ninebiz_ports::integrations::Tool;
use rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerConfig},
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

/// Local synthetic catalog for tests and the demo. Real catalogs implement
/// `Tool` with their own read-only adapter.
#[derive(Debug, Clone)]
pub struct CatalogTool {
    id: String,
    prices: BTreeMap<String, u64>,
}

impl Default for CatalogTool {
    fn default() -> Self {
        Self {
            id: "catalog-mcp-v1".into(),
            prices: BTreeMap::from([("GH-01".to_string(), 400_000)]),
        }
    }
}

impl CatalogTool {
    pub fn prices(prices: impl IntoIterator<Item = (String, u64)>) -> Self {
        Self {
            id: "catalog-mcp-v1".into(),
            prices: prices.into_iter().collect(),
        }
    }
}

impl Tool for CatalogTool {
    fn plugin_id(&self) -> &str {
        &self.id
    }

    fn unit_price<'a>(
        &'a self,
        sku: &'a str,
    ) -> Pin<Box<dyn Future<Output = DomainResult<Option<u64>>> + Send + 'a>> {
        Box::pin(async move { Ok(self.prices.get(sku).copied()) })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PriceRequest {
    /// Catalog SKU, for example GH-01.
    pub sku: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PriceResult {
    pub sku: String,
    pub unit_vnd: Option<u64>,
    pub currency: &'static str,
}

#[derive(Clone)]
pub struct CatalogMcp {
    tool: Arc<dyn Tool>,
    tool_router: ToolRouter<Self>,
}

impl CatalogMcp {
    pub fn new(tool: Arc<dyn Tool>) -> Self {
        Self {
            tool,
            tool_router: Self::tool_router(),
        }
    }

    /// Used by unit tests and callers that already work inside the server.
    pub async fn lookup(&self, sku: &str) -> DomainResult<Option<u64>> {
        self.tool.unit_price(sku).await
    }

    pub fn tool_names(&self) -> Vec<String> {
        self.tool_router
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect()
    }
}

#[tool_router]
impl CatalogMcp {
    #[tool(
        name = "catalog_price",
        description = "Read the catalog unit price in integer VND. Read-only; cannot change price, discount, recipient or delivery."
    )]
    pub async fn catalog_price(
        &self,
        Parameters(request): Parameters<PriceRequest>,
    ) -> std::result::Result<Json<PriceResult>, String> {
        if request.sku.is_empty()
            || request.sku.len() > 64
            || !request
                .sku
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("invalid sku".into());
        }
        let unit_vnd = self
            .tool
            .unit_price(&request.sku)
            .await
            .map_err(|_| "catalog unavailable".to_string())?;
        Ok(Json(PriceResult {
            sku: request.sku,
            unit_vnd,
            currency: "VND",
        }))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CatalogMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            "Read-only 9BIZ.AI catalog prices. Policy and sending stay in the workspace service.",
        )
    }
}

/// Run the MCP server on stdin/stdout. Callers must not log on stdout while
/// this runs because stdout is the protocol transport.
pub async fn serve_stdio(tool: Arc<dyn Tool>) -> DomainResult<()> {
    let service = CatalogMcp::new(tool)
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|_| Fault::Unavailable)?;
    service.waiting().await.map_err(|_| Fault::Unavailable)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn exposes_only_read_only_price_lookup() {
        let mcp = CatalogMcp::new(Arc::new(CatalogTool::default()));
        assert_eq!(mcp.lookup("GH-01").await.unwrap(), Some(400_000));
        assert_eq!(mcp.lookup("missing").await.unwrap(), None);
        assert_eq!(mcp.tool_names(), vec!["catalog_price".to_string()]);
        let result = mcp
            .catalog_price(Parameters(PriceRequest {
                sku: "GH-01".into(),
            }))
            .await
            .unwrap();
        assert_eq!(result.0.unit_vnd, Some(400_000));
        assert!(
            mcp.catalog_price(Parameters(PriceRequest {
                sku: "bad sku".into()
            }))
            .await
            .is_err()
        );
    }
}
