use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;
use xs_domain::{
    Actor, Entity, EntityId, HlcTimestamp, OpDraft, OpLogEntry, SpaceId, new_id, now_ms,
};

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("存储锁异常")]
    LockPoisoned,
    #[error("未找到实体: {0}")]
    NotFound(EntityId),
}

/// 统一存储抽象：当前提供内存实现用于测试，后续无缝切换 SQLite(SQLCipher) + op-log
pub trait EntityStore: Send + Sync {
    fn apply_ops(
        &self,
        space_id: &str,
        actor: &Actor,
        changeset_id: Option<&str>,
        ops: &[OpDraft],
    ) -> Result<Vec<OpLogEntry>, StoreError>;

    fn list_by_type(&self, space_id: &str, entity_type: &str) -> Result<Vec<Entity>, StoreError>;
    fn list_ops(&self, space_id: &str) -> Result<Vec<OpLogEntry>, StoreError>;
}

#[derive(Default, Clone)]
pub struct MemoryStore {
    inner: Arc<RwLock<MemoryState>>,
}

#[derive(Default)]
struct MemoryState {
    entities: HashMap<EntityId, Entity>,
    op_log: Vec<OpLogEntry>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EntityStore for MemoryStore {
    fn apply_ops(
        &self,
        space_id: &str,
        actor: &Actor,
        changeset_id: Option<&str>,
        ops: &[OpDraft],
    ) -> Result<Vec<OpLogEntry>, StoreError> {
        let mut guard = self.inner.write().map_err(|_| StoreError::LockPoisoned)?;
        let now = now_ms();
        let mut written = Vec::with_capacity(ops.len());

        for draft in ops {
            let hlc = HlcTimestamp::now("local-node");
            let entry = OpLogEntry {
                op_id: new_id("op"),
                space_id: space_id.to_string(),
                entity_id: draft.entity_id.clone(),
                entity_type: draft.entity_type.clone(),
                patch: draft.patch.clone(),
                actor: actor.clone(),
                hlc: hlc.clone(),
                changeset_id: changeset_id.map(str::to_string),
            };

            guard
                .entities
                .entry(draft.entity_id.clone())
                .and_modify(|e| {
                    e.fields = draft.patch.clone();
                    e.updated_by = actor.clone();
                    e.updated_at_ms = now;
                    e.hlc = hlc.clone();
                })
                .or_insert_with(|| Entity {
                    id: draft.entity_id.clone(),
                    space_id: space_id.to_string(),
                    entity_type: draft.entity_type.clone(),
                    fields: draft.patch.clone(),
                    tags: vec![],
                    links: vec![],
                    created_by: actor.clone(),
                    updated_by: actor.clone(),
                    created_at_ms: now,
                    updated_at_ms: now,
                    hlc,
                    deleted: false,
                });

            guard.op_log.push(entry.clone());
            written.push(entry);
        }

        Ok(written)
    }

    fn list_by_type(&self, space_id: &str, entity_type: &str) -> Result<Vec<Entity>, StoreError> {
        let guard = self.inner.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(guard
            .entities
            .values()
            .filter(|e| !e.deleted && e.space_id == space_id && e.entity_type == entity_type)
            .cloned()
            .collect())
    }

    fn list_ops(&self, space_id: &str) -> Result<Vec<OpLogEntry>, StoreError> {
        let guard = self.inner.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(guard
            .op_log
            .iter()
            .filter(|o| o.space_id == space_id)
            .cloned()
            .collect())
    }
}

pub fn default_personal_space() -> SpaceId {
    "personal".to_string()
}
