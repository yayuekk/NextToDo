use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;
use xs_domain::{Actor, ChangeSet, OpDraft, OpLogEntry, PermissionLevel, SpaceId, new_id, now_ms};
use xs_store::{EntityStore, StoreError};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("未知命令: {0}")]
    UnknownCommand(String),
    #[error("未知模块: {0}")]
    UnknownModule(String),
    #[error("参数无效: {0}")]
    InvalidArgs(String),
    #[error("未找到变更集: {0}")]
    ChangeSetNotFound(String),
    #[error("存储错误: {0}")]
    Store(#[from] StoreError),
}

/// 单个命令的元数据 —— 同时用于 UI 快捷键、自动化与 Codex MCP Tool 导出
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSpec {
    pub name: String,
    pub description: String,
    pub permission: PermissionLevel,
    pub input_schema: Value,
}

/// 模块清单 —— 以后添加新模块只需声明清单并注册，即可自动出现在导航和 Codex 工具中
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleManifest {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub nav_group: String,
    pub entity_types: Vec<String>,
    pub commands: Vec<CommandSpec>,
}

/// 统一命令请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandRequest {
    pub space_id: SpaceId,
    pub actor: Actor,
    pub command: String,
    pub args: Value,
}

/// 模块执行后的原始输出
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModuleOutput {
    Query(Value),
    Write { title: String, ops: Vec<OpDraft> },
}

/// 总线返回给 UI / Codex 的统一结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandResult {
    Query { data: Value },
    Proposed { changeset: ChangeSet },
    Applied { ops: Vec<OpLogEntry> },
}

pub struct ModuleContext<'a> {
    pub store: &'a dyn EntityStore,
}

/// 核心模块插拔协议：所有内置模块与未来扩展模块均实现此 Trait
pub trait XsModule: Send + Sync {
    fn manifest(&self) -> ModuleManifest;
    fn execute(&self, req: &CommandRequest, ctx: &ModuleContext<'_>) -> Result<ModuleOutput, CoreError>;
}

/// 命令总线 + 模块注册表 + 变更预览审批引擎
pub struct CommandBus {
    store: Arc<dyn EntityStore>,
    modules: BTreeMap<String, Arc<dyn XsModule>>,
    command_index: BTreeMap<String, (String, CommandSpec)>,
    pending_changesets: RwLock<BTreeMap<String, ChangeSet>>,
}

impl CommandBus {
    pub fn new(store: Arc<dyn EntityStore>) -> Self {
        Self {
            store,
            modules: BTreeMap::new(),
            command_index: BTreeMap::new(),
            pending_changesets: RwLock::new(BTreeMap::new()),
        }
    }

    pub fn register_module(&mut self, module: Arc<dyn XsModule>) {
        let manifest = module.manifest();
        for cmd in &manifest.commands {
            self.command_index
                .insert(cmd.name.clone(), (manifest.id.clone(), cmd.clone()));
        }
        self.modules.insert(manifest.id.clone(), module);
    }

    pub fn list_manifests(&self) -> Vec<ModuleManifest> {
        self.modules.values().map(|m| m.manifest()).collect()
    }

    pub fn list_commands(&self) -> Vec<CommandSpec> {
        self.command_index.values().map(|(_, s)| s.clone()).collect()
    }

    pub fn dispatch(&self, req: CommandRequest) -> Result<CommandResult, CoreError> {
        let (module_id, spec) = self
            .command_index
            .get(&req.command)
            .ok_or_else(|| CoreError::UnknownCommand(req.command.clone()))?;
        let module = self
            .modules
            .get(module_id)
            .ok_or_else(|| CoreError::UnknownModule(module_id.clone()))?;

        let ctx = ModuleContext {
            store: self.store.as_ref(),
        };
        let output = module.execute(&req, &ctx)?;

        match output {
            ModuleOutput::Query(data) => Ok(CommandResult::Query { data }),
            ModuleOutput::Write { title, ops } => {
                let need_approval =
                    matches!(req.actor, Actor::Codex { .. } | Actor::Automation { .. })
                        && matches!(
                            spec.permission,
                            PermissionLevel::Propose | PermissionLevel::StrictConfirm
                        );

                if need_approval {
                    let cs = ChangeSet {
                        id: new_id("cs"),
                        space_id: req.space_id,
                        actor: req.actor,
                        title,
                        ops,
                        created_at_ms: now_ms(),
                        applied: false,
                    };
                    if let Ok(mut map) = self.pending_changesets.write() {
                        map.insert(cs.id.clone(), cs.clone());
                    }
                    Ok(CommandResult::Proposed { changeset: cs })
                } else {
                    let written = self
                        .store
                        .apply_ops(&req.space_id, &req.actor, None, &ops)?;
                    Ok(CommandResult::Applied { ops: written })
                }
            }
        }
    }

    pub fn approve_changeset(&self, changeset_id: &str) -> Result<Vec<OpLogEntry>, CoreError> {
        let mut cs = {
            let mut map = self
                .pending_changesets
                .write()
                .map_err(|_| StoreError::LockPoisoned)?;
            map.remove(changeset_id)
                .ok_or_else(|| CoreError::ChangeSetNotFound(changeset_id.to_string()))?
        };
        let written = self
            .store
            .apply_ops(&cs.space_id, &cs.actor, Some(&cs.id), &cs.ops)?;
        cs.applied = true;
        Ok(written)
    }
}
