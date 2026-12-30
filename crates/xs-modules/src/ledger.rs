use serde_json::json;
use xs_core::{CommandRequest, CoreError, ModuleContext, ModuleManifest, ModuleOutput, XsModule};
use xs_domain::PermissionLevel;

use crate::{cmd, list_entities, simple_create_draft};

pub struct LedgerModule;

impl XsModule for LedgerModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "ledger".into(),
            title: "账本".into(),
            icon: "ledger".into(),
            nav_group: "core".into(),
            entity_types: vec!["ledger.transaction".into(), "ledger.budget".into()],
            commands: vec![
                cmd(
                    "ledger.create_transaction",
                    "记录一笔收入/支出/转账流水",
                    PermissionLevel::Propose,
                    json!({
                        "type": "object",
                        "required": ["amount", "category"],
                        "properties": {
                            "amount": { "type": "number" },
                            "category": { "type": "string" },
                            "account": { "type": "string" },
                            "note": { "type": "string" }
                        }
                    }),
                ),
                cmd(
                    "ledger.list_transactions",
                    "查询账本流水列表",
                    PermissionLevel::ReadOnly,
                    json!({ "type": "object", "properties": {} }),
                ),
            ],
        }
    }

    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError> {
        match req.command.as_str() {
            "ledger.create_transaction" => {
                let category = req.args.get("category").and_then(|v| v.as_str()).unwrap_or("未分类");
                Ok(simple_create_draft(
                    "ledger.transaction",
                    format!("记一笔：{category}"),
                    req.args.clone(),
                ))
            }
            "ledger.list_transactions" => list_entities(req, ctx, "ledger.transaction"),
            _ => Err(CoreError::UnknownCommand(req.command.clone())),
        }
    }
}
