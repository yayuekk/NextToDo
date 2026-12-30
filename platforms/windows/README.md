# Windows 平台工作区

> 分支：`windows` ｜ 界面体系：Windows 11 · Fluent 2 / Mica ｜ 发布标签：`windows-v*`

本分支 = `main` 公共内核 + Windows 专属界面与发布层。只修改 `platforms/windows/`、Windows 专属发布流水线与平台资产；公共内核必须与 `main` 一致，详见 [Git 分支与多平台发布流程](../../docs/04-Git分支与发布流程.md)。

## 设计稿范围

| 设计稿 | 内容 |
|---|---|
| [win-01-today-codex.png](../../design/screens/win-01-today-codex.png) | 今日中枢 + 右侧 Codex 面板、精力曲线、账本、迭代 14 |
| [win-02-work-board.png](../../design/screens/win-02-work-board.png) | 事项看板与 WSJF 权重详情 |
| [win-03-calendar-energy.png](../../design/screens/win-03-calendar-energy.png) | 周日历、每日精力油量条、账单/截止聚合 |
| [win-04-codex-studio.png](../../design/screens/win-04-codex-studio.png) | Codex 工作台、MCP 工具权限与审计日志 |
| [win-05-sync-storage.png](../../design/screens/win-05-sync-storage.png) | 本地加密存储、局域网服务器、云服务器与时间机器 |

视觉与 Token 规范见 [界面设计规范](../../docs/02-界面设计规范.md) 与 [`design/tokens.json`](../../design/tokens.json)。

## 界面要点

- Fluent 2 清透浅色 + 淡紫青柔光 Mica，桌面卡片使用 16px 圆角。
- 顶部居中胶囊搜索 + 淡薰衣草左侧栏 + 右侧通透 Codex 面板。
- 主窗口覆盖今日中枢、事项看板、精力日历、Codex 工作台、同步与存储。
- 颜色只能来自 Token / CSS 变量，支持 4 套预设与自定义主色。

## 平台约束

| 项 | 约定 |
|---|---|
| Rust 目标 | `x86_64-pc-windows-msvc` |
| 客户端方案 | Tauri 2（WebView2）+ Leptos UI（规划） |
| 规划产物 | MSI / NSIS 安装包 |
| 代码签名 | Authenticode 证书，经 CI Secrets 注入，禁止入库 |
| CI runner | `windows-latest` |
| 发布标签 | `windows-vMAJOR.MINOR.PATCH` |

## 目录约定

```text
platforms/windows/
├─ README.md
├─ platform.json        # 平台元数据（CI 校验）
├─ ui/                  # 待创建：Leptos 页面与 Windows 专属布局
└─ src-tauri/           # 待创建：Tauri 2 Windows 壳、权限、图标与安装包配置
```

## 待实现

- [ ] 在 `platforms/windows/ui/` 落地 Fluent 2 界面，并接入公共 `xs-core` 命令总线。
- [ ] 在 `platforms/windows/src-tauri/` 落地 Tauri 2 壳、托盘、全局快捷键与通知。
- [ ] 增加 `windows-v*` 标签触发的 MSI / NSIS 构建、签名与发布流水线。
- [ ] 在干净 Windows 环境验证安装、启动、升级、卸载与签名。

## 当前状态

平台工作区、元数据和 Windows CI 已就绪；真实客户端 UI、安装包与签名流水线尚未实现，暂不应创建正式发布标签。
