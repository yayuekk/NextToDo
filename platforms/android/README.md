# Android 平台工作区

> 分支：`android` ｜ 界面体系：Android · Material 3 Expressive ｜ 发布标签：`android-v*`

本分支 = `main` 公共内核 + Android 专属界面与发布层。只修改 `platforms/android/`、Android 专属发布流水线与平台资产；公共内核必须与 `main` 一致，详见 [Git 分支与多平台发布流程](../../docs/04-Git分支与发布流程.md)。

## 设计稿范围

| 设计稿 | 内容 |
|---|---|
| [android-01-work-notes-widgets.png](../../design/screens/android-01-work-notes-widgets.png) | 事项看板 / 笔记 / 桌面小组件：Material 3 Expressive 清透浅色、看板与 AI 操作栏、精力/记账/日程/Codex 小组件 |
| [android-02-today-ledger-sync.png](../../design/screens/android-02-today-ledger-sync.png) | 今日概览 / 账本流水 / 局域网配对：mDNS 发现与扫码配对桌面 Codex 主机 |

视觉与 Token 规范见 [界面设计规范](../../docs/02-界面设计规范.md) 与 [`design/tokens.json`](../../design/tokens.json)。

## 界面要点

- 云雾白 + 淡薰衣草层 + 纯白圆角卡片的 Material 3 Expressive 清透浅色，支持深色与自定义主题。
- 淡紫药丸底部导航 + 极光胶囊 FAB「问 Codex」，触控目标与系统返回手势遵循 Android 习惯。
- 浅紫 / 薄荷 / 暖杏清新桌面小组件；mDNS 局域网发现与扫码配对桌面 Codex 主机。
- 颜色只来自 Token / CSS 变量，支持 4 套预设与自定义主色。

## 平台约束

| 项 | 约定 |
|---|---|
| Rust 目标 | `aarch64-linux-android`（arm64 真机）、`armv7-linux-androideabi`（旧设备，按需）、`x86_64-linux-android`（模拟器） |
| 客户端方案 | Tauri 2 Android + Leptos UI（规划），需要 Android SDK / NDK 与 JDK |
| 规划产物 | AAB（Google Play 商店）+ APK（侧载 / 内测） |
| 代码签名 | 上传密钥 / keystore + Google Play App Signing，经 CI Secrets 注入，禁止入库 |
| CI runner | `ubuntu-latest` |
| 发布标签 | `android-vMAJOR.MINOR.PATCH` |

## 目录约定

```text
platforms/android/
├─ README.md
├─ platform.json        # 平台元数据（CI 校验）
├─ ui/                  # 待创建：Leptos 移动页面、药丸导航与极光 FAB
├─ src-tauri/           # 待创建：Tauri 2 Android 壳、权限、图标与 Gradle 配置
└─ widgets/             # 待创建：Android 桌面小组件与快捷方式（Kotlin）
```

## 待实现

- [ ] 初始化 Tauri 2 Android 工程，固定 Android SDK / NDK / JDK 版本并生成 Gradle 项目。
- [ ] 在 `platforms/android/ui/` 落地 Material 3 Expressive 移动界面并接入公共 `xs-core` 命令总线。
- [ ] 实现桌面小组件、通知、扫码配对、生物识别与后台同步约束。
- [ ] 增加 `android-v*` 标签触发的 AAB / APK 构建、签名与发布流水线。
- [ ] 在真机与模拟器验证安装、升级、深色模式、低内存恢复与权限流程。

## 当前状态

平台工作区、元数据和 Android CI 已就绪；真实 Tauri Android 工程、签名与商店发布流水线尚未实现，暂不应创建正式发布标签。
