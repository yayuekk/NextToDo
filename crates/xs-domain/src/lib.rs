use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static ID_SEQ: AtomicU64 = AtomicU64::new(1);

/// 当前 UTC 毫秒时间戳（零外部依赖，编译快且全端一致）
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 生成按时间有序的全局唯一 ID（离线多端安全，后续可平滑切换标准 ULID）
pub fn new_id(prefix: &str) -> String {
    let ts = now_ms();
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{ts:013x}_{seq:06x}")
}

/// 全局唯一实体 ID
pub type EntityId = String;
/// 空间 ID（首期单人默认 Personal Space，预留未来多人团队/家庭空间）
pub type SpaceId = String;

/// 操作者身份（区分用户、Codex AI、自动化规则，便于审计与撤销）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Actor {
    User { user_id: String, device_id: String },
    Codex { session_id: String },
    Automation { rule_id: String },
}

/// 混合逻辑时钟（HLC）时间戳，用于离线多端无冲突排序
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct HlcTimestamp {
    pub physical_ms: i64,
    pub logical: u32,
    pub node_id: String,
}

impl HlcTimestamp {
    pub fn now(node_id: impl Into<String>) -> Self {
        Self {
            physical_ms: now_ms(),
            logical: 0,
            node_id: node_id.into(),
        }
    }
}

/// 实体之间的双向链接（笔记 ↔ 事项 ↔ 账单 ↔ 日程）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityLink {
    pub relation: String,
    pub target_id: EntityId,
}

/// 统一数据实体：一切模块（记账、事项、待办、日历、笔记、未来扩展模块）共用
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub space_id: SpaceId,
    /// 命名空间化的实体类型，例如 "ledger.transaction"、"work.item"、"reading.book"
    pub entity_type: String,
    pub fields: Value,
    pub tags: Vec<String>,
    pub links: Vec<EntityLink>,
    pub created_by: Actor,
    pub updated_by: Actor,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub hlc: HlcTimestamp,
    pub deleted: bool,
}

/// 操作日志条目（支持局域网/云端同步、时间机器回滚、AI 变更撤销）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpLogEntry {
    pub op_id: String,
    pub space_id: SpaceId,
    pub entity_id: EntityId,
    pub entity_type: String,
    pub patch: Value,
    pub actor: Actor,
    pub hlc: HlcTimestamp,
    pub changeset_id: Option<String>,
}

/// 权限级别（控制 Codex 或自动化对命令的调用方式）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    /// 只读查询，直接执行
    ReadOnly,
    /// 写操作默认生成变更预览，等待用户确认
    Propose,
    /// 用户显式放行，直接落库（事后仍可一键撤销）
    Auto,
    /// 删除或大批量修改，强制二次确认
    StrictConfirm,
}

/// 待确认的变更草稿（由模块返回，总线封装成 ChangeSet）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpDraft {
    pub summary: String,
    pub entity_id: EntityId,
    pub entity_type: String,
    pub patch: Value,
}

/// AI 或批量操作生成的变更预览集（可全部应用、逐条审阅或拒绝）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeSet {
    pub id: String,
    pub space_id: SpaceId,
    pub actor: Actor,
    pub title: String,
    pub ops: Vec<OpDraft>,
    pub created_at_ms: i64,
    pub applied: bool,
}
