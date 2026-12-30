use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// 编译期直接嵌入 design/tokens.json，确保设计图与代码单一数据源
pub const TOKENS_JSON: &str = include_str!("../../../design/tokens.json");

#[derive(Debug, Error)]
pub enum DesignError {
    #[error("无法解析设计 Token JSON: {0}")]
    InvalidTokens(#[from] serde_json::Error),
    #[error("未找到主题预设: {0}")]
    UnknownPreset(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignTokens {
    pub name: String,
    pub version: String,
    pub default_preset: String,
    pub semantic: SemanticColors,
    pub presets: BTreeMap<String, ThemePreset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticColors {
    pub green: String,
    pub amber: String,
    pub rose: String,
    pub sky: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreset {
    pub label: String,
    pub mode: String,
    pub bg: String,
    pub sidebar: String,
    pub card: String,
    pub text: String,
    pub brand: String,
    pub brand2: String,
    pub ai_gradient: Vec<String>,
}

/// 用户可在「设置 → 外观」自由调整的主题配置（可同步到多端，也可由 Codex 修改）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub preset_id: String,
    /// 可选覆盖主色，例如 "#FF6B9D"
    pub custom_brand: Option<String>,
    /// 可选覆盖副色
    pub custom_brand2: Option<String>,
    /// 是否启用紧凑模式（桌面办公高密度）
    pub compact: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset_id: "cloud-orbit".to_string(),
            custom_brand: None,
            custom_brand2: None,
            compact: false,
        }
    }
}

pub fn load_tokens() -> Result<DesignTokens, DesignError> {
    Ok(serde_json::from_str(TOKENS_JSON)?)
}

/// 将用户主题配置渲染为前端可直接注入的 CSS 变量，保证零硬编码颜色
pub fn render_css_vars(config: &ThemeConfig) -> Result<String, DesignError> {
    let tokens = load_tokens()?;
    let preset = tokens
        .presets
        .get(&config.preset_id)
        .ok_or_else(|| DesignError::UnknownPreset(config.preset_id.clone()))?;

    let brand = config.custom_brand.as_deref().unwrap_or(&preset.brand);
    let brand2 = config.custom_brand2.as_deref().unwrap_or(&preset.brand2);
    let card_radius = if config.compact { 10 } else { 16 };

    Ok(format!(
        ":root {{\n  --bg: {bg};\n  --sidebar: {sidebar};\n  --card: {card};\n  --text: {text};\n  --brand: {brand};\n  --brand-2: {brand2};\n  --grad-ai: linear-gradient(135deg, {brand} 0%, {brand2} 100%);\n  --green: {g};\n  --amber: {a};\n  --rose: {r};\n  --sky: {s};\n  --r: {card_radius}px;\n}}\n",
        bg = preset.bg,
        sidebar = preset.sidebar,
        card = preset.card,
        text = preset.text,
        g = tokens.semantic.green,
        a = tokens.semantic.amber,
        r = tokens.semantic.rose,
        s = tokens.semantic.sky,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_default_cloud_orbit_and_supports_custom_color() {
        let tokens = load_tokens().expect("tokens.json 应可正常解析");
        assert_eq!(tokens.default_preset, "cloud-orbit");
        assert!(tokens.presets.contains_key("warm-morning"));
        assert!(tokens.presets.contains_key("starry-night"));
        assert!(tokens.presets.contains_key("warm-dusk"));

        let cfg = ThemeConfig {
            preset_id: "cloud-orbit".into(),
            custom_brand: Some("#FF6B9D".into()),
            custom_brand2: None,
            compact: false,
        };
        let css = render_css_vars(&cfg).expect("应生成 CSS 变量");
        assert!(css.contains("--brand: #FF6B9D;"));
        assert!(css.contains("--bg: #F6F5FA;"));
    }
}
