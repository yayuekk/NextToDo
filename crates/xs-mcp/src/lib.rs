use serde::{Deserialize, Serialize};
use serde_json::Value;
use xs_core::{CommandBus, CommandRequest, CommandResult, CoreError};
use xs_domain::Actor;

/// MCP Tool 描述符（直接对应 Codex `tools/list` 协议格式）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolDescriptor {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// 将 CommandBus 中已注册的所有模块命令自动导出为 Codex MCP 工具清单
pub fn export_mcp_tools(bus: &CommandBus) -> Vec<McpToolDescriptor> {
    bus.list_commands()
        .into_iter()
        .map(|spec| McpToolDescriptor {
            name: spec.name,
            description: spec.description,
            input_schema: spec.input_schema,
        })
        .collect()
}

/// 处理来自 Codex 的单次 MCP 工具调用（默认走 Propose 变更预览，绝不绕过审批）
pub fn invoke_from_codex(
    bus: &CommandBus,
    session_id: impl Into<String>,
    space_id: impl Into<String>,
    tool_name: impl Into<String>,
    args: Value,
) -> Result<CommandResult, CoreError> {
    bus.dispatch(CommandRequest {
        space_id: space_id.into(),
        actor: Actor::Codex {
            session_id: session_id.into(),
        },
        command: tool_name.into(),
        args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;
    use xs_modules::register_builtin_modules;
    use xs_store::{MemoryStore, default_personal_space};

    #[test]
    fn modules_auto_export_to_codex_and_require_approval_for_writes() {
        let store = Arc::new(MemoryStore::new());
        let mut bus = CommandBus::new(store);
        register_builtin_modules(&mut bus);

        // 1. 确认 5 大首发模块全部自动导出为 Codex MCP 工具
        let tools = export_mcp_tools(&bus);
        assert!(tools.iter().any(|t| t.name == "ledger.create_transaction"));
        assert!(tools.iter().any(|t| t.name == "work.create_item"));
        assert!(tools.iter().any(|t| t.name == "todo.add"));
        assert!(tools.iter().any(|t| t.name == "calendar.schedule"));
        assert!(tools.iter().any(|t| t.name == "notes.create"));

        // 2. Codex 调用写操作 -> 必须生成变更预览，不直接落库
        let res = invoke_from_codex(
            &bus,
            "codex-sess-1",
            default_personal_space(),
            "ledger.create_transaction",
            json!({ "amount": -38.0, "category": "餐饮", "account": "微信", "note": "和府捞面" }),
        )
        .expect("Codex 调用应成功生成变更预览");

        let cs_id = match res {
            CommandResult::Proposed { changeset } => {
                assert_eq!(changeset.ops.len(), 1);
                changeset.id
            }
            other => panic!("期望 Proposed，实际得到: {other:?}"),
        };

        // 3. 批准前查询应为空
        let before = invoke_from_codex(
            &bus,
            "codex-sess-1",
            default_personal_space(),
            "ledger.list_transactions",
            json!({}),
        )
        .unwrap();
        if let CommandResult::Query { data } = before {
            assert_eq!(data["items"].as_array().unwrap().len(), 0);
        }

        // 4. 用户批准 ChangeSet 后落库可查
        let applied = bus.approve_changeset(&cs_id).expect("批准应成功");
        assert_eq!(applied.len(), 1);

        let after = invoke_from_codex(
            &bus,
            "codex-sess-1",
            default_personal_space(),
            "ledger.list_transactions",
            json!({}),
        )
        .unwrap();
        if let CommandResult::Query { data } = after {
            assert_eq!(data["items"].as_array().unwrap().len(), 1);
        }
    }
}
