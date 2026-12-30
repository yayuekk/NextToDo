use serde_json::json;
use xs_core::{CommandRequest, CoreError, ModuleContext, ModuleManifest, ModuleOutput, XsModule};
use xs_domain::PermissionLevel;

use crate::{cmd, list_entities, simple_create_draft};

pub struct TodoModule;

impl XsModule for TodoModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "todo".into(),
            title: "待办".into(),
            icon: "todo".into(),
            nav_group: "core".into(),
            entity_types: vec!["todo.task".into()],
            commands: vec![
                cmd(
                    "todo.add",
                    "添加轻量待办（支持精力消耗标签）",
                    PermissionLevel::Propose,
                    json!({
                        "type": "object",
                        "required": ["title"],
                        "properties": {
                            "title": { "type": "string" },
                            "energy_cost": { "type": "integer", "minimum": 1, "maximum": 3 }
                        }
                    }),
                ),
                cmd(
                    "todo.list",
                    "查询待办列表",
                    PermissionLevel::ReadOnly,
                    json!({ "type": "object", "properties": {} }),
                ),
            ],
        }
    }

    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError> {
        match req.command.as_str() {
            "todo.add" => {
                let title = req.args.get("title").and_then(|v| v.as_str()).unwrap_or("新待办");
                Ok(simple_create_draft("todo.task", format!("添加待办：{title}"), req.args.clone()))
            }
            "todo.list" => list_entities(req, ctx, "todo.task"),
            _ => Err(CoreError::UnknownCommand(req.command.clone())),
        }
    }
}
