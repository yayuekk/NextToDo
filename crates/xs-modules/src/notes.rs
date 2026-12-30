use serde_json::json;
use xs_core::{CommandRequest, CoreError, ModuleContext, ModuleManifest, ModuleOutput, XsModule};
use xs_domain::PermissionLevel;

use crate::{cmd, list_entities, simple_create_draft};

pub struct NotesModule;

impl XsModule for NotesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "notes".into(),
            title: "笔记".into(),
            icon: "notes".into(),
            nav_group: "core".into(),
            entity_types: vec!["notes.page".into()],
            commands: vec![
                cmd(
                    "notes.create",
                    "新建笔记页面（支持 Markdown 与双向链接）",
                    PermissionLevel::Propose,
                    json!({
                        "type": "object",
                        "required": ["title"],
                        "properties": {
                            "title": { "type": "string" },
                            "markdown": { "type": "string" }
                        }
                    }),
                ),
                cmd(
                    "notes.list",
                    "查询笔记列表",
                    PermissionLevel::ReadOnly,
                    json!({ "type": "object", "properties": {} }),
                ),
            ],
        }
    }

    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError> {
        match req.command.as_str() {
            "notes.create" => {
                let title = req.args.get("title").and_then(|v| v.as_str()).unwrap_or("未命名笔记");
                Ok(simple_create_draft("notes.page", format!("新建笔记：{title}"), req.args.clone()))
            }
            "notes.list" => list_entities(req, ctx, "notes.page"),
            _ => Err(CoreError::UnknownCommand(req.command.clone())),
        }
    }
}
