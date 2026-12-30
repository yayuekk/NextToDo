# iOS 平台工作区

> 分支：`ios` ｜ 界面体系：iOS · Liquid Glass 原生大标题 ｜ 发布标签：`ios-v*`

本分支 = `main` 公共内核 + iOS 专属界面与发布层。只修改 `platforms/ios/`、iOS 专属发布流水线与平台资产；公共内核必须与 `main` 一致，详见 [Git 分支与多平台发布流程](../../docs/04-Git分支与发布流程.md)。

## 设计稿范围

| 设计稿 | 内容 |
|---|---|
| [ios-01-calendar-energy-codex.png](../../design/screens/ios-01-calendar-energy-codex.png) | 日历 / 精力评估 / Codex 语音：Liquid Glass 悬浮标签栏、新建安排的精力匹配提醒、语音快速记账与待办 |
| [ios-02-today-ledger-notes.png](../../design/screens/ios-02-today-ledger-notes.png) | 今日中枢 / 账本 / 笔记：iOS 原生大标题、卡片层次与跨模块联动 |

视觉与 Token 规范见 [界面设计规范](../../docs/02-界面设计规范.md) 与 [`design/tokens.json`](../../design/tokens.json)。

## 界面要点

- 云雾白底 + 淡薰衣草层 + 纯白大圆角卡片；深色主题切换为「星夜极光」等预设。
- iOS 原生大标题与卡片层次；Liquid Glass 悬浮毛玻璃标签栏，底部安全区避让。
- 独立的紫青极光悬浮球作为 Codex 入口，语音沉浸态切换为星空极光背景。
- 移动端优先的快速捕获、小组件、分享扩展与离线优先体验；颜色只来自 Token。

## 平台约束

| 项 | 约定 |
|---|---|
| Rust 目标 | `aarch64-apple-ios`（真机）、`aarch64-apple-ios-simulator`（模拟器）；发布需真机归档 |
| 客户端方案 | Tauri 2 iOS + Leptos UI（规划） |
| 规划产物 | 签名归档 / IPA，经 TestFlight 或 App Store 分发 |
| 代码签名 | Apple Distribution 证书 + Provisioning Profile，Xcode 自动签名或 CI 手动签名 |
| CI runner | `macos-latest`（含 Xcode） |
| 发布标签 | `ios-vMAJOR.MINOR.PATCH` |

## 目录约定

```text
platforms/ios/
├─ README.md
├─ platform.json        # 平台元数据（CI 校验）
├─ ui/                  # 待创建：Leptos 移动页面、悬浮标签栏与语音沉浸态
├─ src-tauri/           # 待创建：Tauri 2 移动壳、权限声明、图标与能力配置
└─ extensions/          # 待创建：iOS 主屏/锁屏小组件、快捷指令与分享扩展（Swift）
```

## 待实现

- [ ] 初始化 Tauri 2 iOS 工程与 Xcode 工作区，生成并验证 `platforms/ios/src-tauri/gen/apple/`。
- [ ] 在 `platforms/ios/ui/` 落地 Liquid Glass 移动界面并接入公共 `xs-core` 命令总线。
- [ ] 实现小组件 / 快捷指令 / 分享扩展与通知权限、生物识别解锁。
- [ ] 增加 `ios-v*` 标签触发的 Archive、签名、IPA 导出与 TestFlight 上传流水线。
- [ ] 在真机与模拟器验证首次启动、后台恢复、同步与升级。

## 当前状态

平台工作区、元数据和 macOS 上的 iOS CI 已就绪；真实 Tauri iOS 工程、签名与 TestFlight 发布流水线尚未实现，暂不应创建正式发布标签。
