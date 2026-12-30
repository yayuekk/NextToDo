//! 星枢内置功能模块集（记账、事项、待办、精力日历、笔记）
//! 未来新增任何模块（如读书、习惯、旅行），只需仿照下方实现 XsModule 并在 register_builtin_modules 注册一行即可。

use serde_json::json;
use std::sync::Arc;
use xs_core::{
    CommandBus, CommandRequest, CommandSpec, CoreError, ModuleContext, ModuleOutput,
};
use xs_domain::{OpDraft, PermissionLevel, new_id};

pub mod calendar;
pub mod ledger;
pub mod notes;
pub mod todo;
pub mod work;

/// 一键注册全部首发内置模块（同时自动注册为 Codex MCP 工具）
pub fn register_builtin_modules(bus: &mut CommandBus) {
    bus.register_module(Arc::new(ledger::LedgerModule));
    bus.register_module(Arc::new(work::WorkModule));
    bus.register_module(Arc::new(todo::TodoModule));
    bus.register_module(Arc::new(calendar::CalendarModule));
    bus.register_module(Arc::new(notes::NotesModule));
}

pub(crate) fn simple_create_draft(
    entity_type: &str,
    summary: String,
    patch: serde_json::Value,
) -> ModuleOutput {
    ModuleOutput::Write {
        title: summary.clone(),
        ops: vec![OpDraft {
            summary,
            entity_id: new_id("ent"),
            entity_type: entity_type.to_string(),
            patch,
        }],
    }
}

pub(crate) fn cmd(
    name: &str,
    description: &str,
    permission: PermissionLevel,
    input_schema: serde_json::Value,
) -> CommandSpec {
    CommandSpec {
        name: name.to_string(),
        description: description.to_string(),
        permission,
        input_schema,
    }
}

pub(crate) fn list_entities(
    req: &CommandRequest,
    ctx: &ModuleContext<'_>,
    entity_type: &str,
) -> Result<ModuleOutput, CoreError> {
    let items = ctx.store.list_by_type(&req.space_id, entity_type)?;
    Ok(ModuleOutput::Query(json!({ "items": items })))
}
