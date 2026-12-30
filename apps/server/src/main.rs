use std::sync::Arc;
use xs_core::CommandBus;
use xs_design::load_tokens;
use xs_mcp::export_mcp_tools;
use xs_modules::register_builtin_modules;
use xs_store::MemoryStore;

/// 星枢同步服务端入口（阶段 A 局域网单二进制 -> 阶段 B 云端 Docker + Postgres）
/// 当前骨架用于验证模块注册、设计 Token 加载与 MCP 工具导出，后续接入 Axum HTTP/WS 与 mDNS。
fn main() {
    let store = Arc::new(MemoryStore::new());
    let mut bus = CommandBus::new(store);
    register_builtin_modules(&mut bus);

    let manifests = bus.list_manifests();
    let tools = export_mcp_tools(&bus);
    let tokens = load_tokens().expect("design/tokens.json 应有效");

    println!("星枢 XingShu Server 骨架就绪");
    println!("  已注册模块 ({}) : {:?}", manifests.len(), manifests.iter().map(|m| &m.id).collect::<Vec<_>>());
    println!("  已导出 Codex MCP 工具: {} 个", tools.len());
    println!("  默认视觉主题: {}（共 {} 套预设）", tokens.default_preset, tokens.presets.len());
}
