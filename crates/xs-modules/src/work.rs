use serde_json::json;
use xs_core::{CommandRequest, CoreError, ModuleContext, ModuleManifest, ModuleOutput, XsModule};
use xs_domain::PermissionLevel;

use crate::{cmd, list_entities, simple_create_draft};

pub struct WorkModule;

impl XsModule for WorkModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "work".into(),
            title: "事项".into(),
            icon: "work".into(),
            nav_group: "core".into(),
            entity_types: vec!["work.item".into()],
            commands: vec![
                cmd(
                    "work.create_item",
                    "创建类 Jira/PingCode 事项（支持优先级、权重、状态）",
                    PermissionLevel::Propose,
                    json!({
                        "type": "object",
                        "required": ["title"],
                        "properties": {
                            "title": { "type": "string" },
                            "priority": { "type": "string", "enum": ["P0", "P1", "P2", "P3", "P4"] },
                            "weight": { "type": "number" },
                            "status": { "type": "string" }
                        }
                    }),
                ),
                cmd(
                    "work.list_items",
                    "查询事项列表",
                    PermissionLevel::ReadOnly,
                    json!({ "type": "object", "properties": {} }),
                ),
            ],
        }
    }

    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError> {
        match req.command.as_str() {
            "work.create_item" => {
                let title = req.args.get("title").and_then(|v| v.as_str()).unwrap_or("新事项");
                Ok(simple_create_draft("work.item", format!("创建事项：{title}"), req.args.clone()))
            }
            "work.list_items" => list_entities(req, ctx, "work.item"),
            _ => Err(CoreError::UnknownCommand(req.command.clone())),
        }
    }
}
