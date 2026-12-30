use serde_json::json;
use xs_core::{CommandRequest, CoreError, ModuleContext, ModuleManifest, ModuleOutput, XsModule};
use xs_domain::PermissionLevel;

use crate::{cmd, list_entities, simple_create_draft};

pub struct CalendarModule;

impl XsModule for CalendarModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "calendar".into(),
            title: "日历".into(),
            icon: "calendar".into(),
            nav_group: "core".into(),
            entity_types: vec!["calendar.event".into()],
            commands: vec![
                cmd(
                    "calendar.schedule",
                    "安排日程并评估精力消耗与是否有精力完成",
                    PermissionLevel::Propose,
                    json!({
                        "type": "object",
                        "required": ["title", "start"],
                        "properties": {
                            "title": { "type": "string" },
                            "start": { "type": "string" },
                            "energy_cost": { "type": "integer", "minimum": 1, "maximum": 3 },
                            "energy_readiness": { "type": "string", "enum": ["high", "medium", "low"] }
                        }
                    }),
                ),
                cmd(
                    "calendar.list",
                    "查询日历安排列表",
                    PermissionLevel::ReadOnly,
                    json!({ "type": "object", "properties": {} }),
                ),
            ],
        }
    }

    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError> {
        match req.command.as_str() {
            "calendar.schedule" => {
                let title = req.args.get("title").and_then(|v| v.as_str()).unwrap_or("新日程");
                Ok(simple_create_draft("calendar.event", format!("安排日程：{title}"), req.args.clone()))
            }
            "calendar.list" => list_entities(req, ctx, "calendar.event"),
            _ => Err(CoreError::UnknownCommand(req.command.clone())),
        }
    }
}
