use rmcp::model::CallToolRequestParams;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;
use rmcp::model::ClientConfig;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let base_url = env::var("SERVER_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let mcp_url = format!("{}/mcp", base_url);
    
    println!("Connecting to Rust Learning MCP Server at: {}", mcp_url);
    
    let transport = StreamableHttpClientTransport::from_uri(mcp_url.as_str());
    let client = ClientConfig::default().serve(transport).await?;

    let tools = client.list_all_tools().await?;
    println!("Available Learning Tools: {:?}", tools);

    println!("Requesting learning path for 'Borrowing'...");
    let result = client.call_tool(CallToolRequestParams::new("get_learning_path")
        .with_arguments(rmcp::object!({ "topic": "Borrowing" })))
        .await?;

    println!("Result: {}", serde_json::to_string_pretty(&result)?);

    Ok(())
}

