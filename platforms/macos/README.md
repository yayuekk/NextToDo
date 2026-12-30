# macOS 平台工作区

> 分支：`macos` ｜ 界面体系：macOS · Vibrancy 三栏检查器 ｜ 发布标签：`macos-v*`

本分支 = `main` 公共内核 + macOS 专属界面与发布层。只修改 `platforms/macos/`、macOS 专属发布流水线与平台资产；公共内核必须与 `main` 一致，详见 [Git 分支与多平台发布流程](../../docs/04-Git分支与发布流程.md)。

## 设计稿范围

| 设计稿 | 内容 |
|---|---|
| [mac-01-ledger.png](../../design/screens/mac-01-ledger.png) | 记账流水与预算：复式记账内核、支出构成环图、预算信封与 Codex 建议 |
| [mac-02-ledger-plan.png](../../design/screens/mac-02-ledger-plan.png) | 净资产与现金流预测、What-if 情景模拟、年度零基预算规划 |
| [mac-03-todo.png](../../design/screens/mac-03-todo.png) | 自然语言快速捕获、按精力时段分组的待办、升级事项 / 排入日历 |
| [mac-04-notes.png](../../design/screens/mac-04-notes.png) | 块编辑器、`[[双向链接]]`、嵌入记账查询、关系图谱与反向链接 |

视觉与 Token 规范见 [界面设计规范](../../docs/02-界面设计规范.md) 与 [`design/tokens.json`](../../design/tokens.json)。

## 界面要点

- 淡薰衣草 Vibrancy 侧栏（`#F1EEF8`）+ 干净纯白内容区，适配浅色 / 深色与「星夜极光」等预设。
- 左上红绿灯 + 三栏检查器布局，符合 macOS 窗口与键盘习惯（`⌘` 快捷键、菜单栏、触控板手势）。
- 首发重点界面：记账与规划、待办、笔记；后续在相同壳内复用公共模块视图。
- 颜色与圆角只来自 Token / CSS 变量，不写死颜色。

## 平台约束

| 项 | 约定 |
|---|---|
| Rust 目标 | `aarch64-apple-darwin`（Apple Silicon）、`x86_64-apple-darwin`（Intel），发布前验证双架构或 Universal 包 |
| 客户端方案 | Tauri 2 + Leptos UI（规划） |
| 规划产物 | DMG 安装镜像 / `.app` 应用包 |
| 代码签名 | Apple Developer ID Application 签名 + Hardened Runtime + Notarization / stapling |
| CI runner | `macos-latest` |
| 发布标签 | `macos-vMAJOR.MINOR.PATCH` |

## 目录约定

```text
platforms/macos/
├─ README.md
├─ platform.json        # 平台元数据（CI 校验）
├─ ui/                  # 待创建：Leptos 页面、三栏布局与 macOS 交互层
├─ src-tauri/           # 待创建：Tauri 2 macOS 壳、标题栏/菜单栏/托盘、Info.plist 与权限
└─ packaging/           # 待创建：DMG 布局、公证与 stapling 配置
```

## 待实现

- [ ] 在 `platforms/macos/ui/` 落地 Vibrancy 三栏界面，并接入公共 `xs-core` 命令总线。
- [ ] 在 `platforms/macos/src-tauri/` 落地 Tauri 2 壳、原生菜单、快捷键与通知。
- [ ] 增加 `macos-v*` 标签触发的 DMG 构建、Developer ID 签名、公证与发布流水线。
- [ ] 在 Apple Silicon 与 Intel 环境（或 Universal 包）验证 Gatekeeper 首次启动、升级与卸载。

## 当前状态

平台工作区、元数据和 macOS CI 已就绪；真实客户端 UI、签名公证与安装包流水线尚未实现，暂不应创建正式发布标签。
