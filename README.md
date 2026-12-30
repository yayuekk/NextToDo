# 星枢 XingShu

自主原创、本地优先、全平台（Windows / macOS / iOS / Android）、**Rust 全栈**（Tauri 2 + Leptos + Rust Core + Axum）的个人生活与工作中枢。

所有功能模块（记账与规划、事项管理、待办、精力日历、笔记及后续无限扩展模块）均通过统一 `CommandBus` 与内置 MCP Server 暴露给 **Codex** 调用与编排。

仓库：[yayuekk/NextToDo](https://github.com/yayuekk/NextToDo)

分支与发布规范：[docs/04-Git分支与发布流程.md](docs/04-Git分支与发布流程.md)

---

## 分支模型：一个内核，四条平台分支

公共内核只在 `main` 开发；每个平台一条长期分支，只维护自己的界面、平台壳和发布配置。平台分支必须持续合入 `main`，保证 `crates/` 等公共内核与 `main` 完全一致。

| 分支 | 定位 | 平台专属内容 | 发布标签 |
|---|---|---|---|
| `main` | 公共内核主干 | 共享 crates、设计 Token、服务端、文档与治理脚本 | — |
| `windows` | Windows 11 · Fluent 2 / Mica 界面 | `platforms/windows/` | `windows-v*` |
| `macos` | macOS · Vibrancy 三栏界面 | `platforms/macos/` | `macos-v*` |
| `ios` | iOS · Liquid Glass 移动界面 | `platforms/ios/` | `ios-v*` |
| `android` | Android · Material 3 Expressive 界面 | `platforms/android/` | `android-v*` |

```text
feature/* --PR--> main（公共内核唯一源头）
                     │ merge main
        ┌────────────┼────────────┬────────────┐
        ▼            ▼            ▼            ▼
     windows       macos         ios        android
   platforms/…   platforms/…  platforms/…  platforms/…
```

## 常用命令

```powershell
# 公共内核验证
.\scripts\verify-fast.ps1
cargo run -p xs-server

# 切换分支
git switch main       # 公共内核
git switch windows    # Windows 界面与发布
git switch macos      # macOS 界面与发布
git switch ios        # iOS 界面与发布
git switch android    # Android 界面与发布

# 将已推送到 origin/main 的内核同步到四条平台分支（可加 -Push 推送）
.\scripts\sync-platforms.ps1 -Push
```

CI 会在每次平台分支推送时执行 `core-contract` 校验：任何公共内核文件与 `main` 不一致都会失败。五条长期分支均已启用分支保护：禁止强推与删除，PR 合并前需通过对应 CI 检查；仓库 Owner 保留直接推送内核同步合并提交的能力。详见[分支与发布流程](docs/04-Git分支与发布流程.md)。

---

## 目录结构

```text
Next_Project/
├─ Cargo.toml                   # Workspace 统一依赖 + 快速编译 Profile（第三方 debug=0、快速 release）
├─ .cargo/config.toml           # 增量编译配置
├─ .github/workflows/
│  └─ core-sync.yml             # 公共内核一致性校验 + Rust 测试
├─ scripts/
│  ├─ verify-fast.ps1           # 一键快速 check + test 脚本
│  ├─ sync-platforms.ps1        # main → 四条平台分支的内核同步脚本
│  └─ core-paths.txt            # 公共内核路径契约（CI 与同步脚本共用）
├─ docs/
│  ├─ 01-产品与架构设计.md       # 产品功能、Rust 全栈架构、Codex 接入、局域网→云端、多人预留
│  ├─ 02-界面设计规范.md         # 「清透星轨」视觉语言、四平台适配、4 套官方主题预设与自定义配色
│  ├─ 03-模块扩展与UI把控指南.md  # 如何 3 步新增模块自动接入 Codex + UI 风格验收清单
│  └─ 04-Git分支与发布流程.md    # 分支职责、内核同步、CI 与四平台发布规范
├─ design/
│  ├─ index.html                # 交互式全平台设计图画廊（浏览器直接打开）
│  ├─ tokens.json               # 设计 Token 与 4 套主题预设（编译期嵌入 xs-design，单一数据源）
│  ├─ brand/logo.svg            # 原创品牌标志
│  ├─ src/                      # 界面源码（可随时修改重新渲染）
│  └─ screens/                  # 13 张 2x 高清全平台界面设计图（Win / Mac / iOS / Android）
├─ crates/
│  ├─ xs-domain/                # 统一 Entity / OpLog / Space / Actor / HLC / ChangeSet
│  ├─ xs-design/                # 加载 tokens.json、4 套预设 + 自定义主色 ThemeConfig + CSS 变量生成
│  ├─ xs-store/                 # 存储抽象 EntityStore（当前内存实现，后续无缝切 SQLCipher）
│  ├─ xs-core/                  # XsModule 插件协议、CommandBus、ChangeSet 审批引擎
│  ├─ xs-modules/               # 内置 5 大首发模块（ledger / work / todo / calendar / notes）
│  └─ xs-mcp/                   # 自动将模块命令导出为 Codex MCP Tools 与审批调用桥
└─ apps/
   └─ server/                   # xs-server 同步服务端骨架（先局域网、后云端）
```

在四条平台分支上还会各自拥有 `platforms/<platform>/` 平台工作区与 `.github/workflows/platform-lane.yml` 平台流水线；这些内容不会进入 `main`。

## 当前阶段

- 已完成：Rust 内核骨架（5 个首发模块、CommandBus、MCP 导出、设计 Token）、服务端入口、13 张全平台设计稿。
- 已就绪：五条分支、公共内核同步脚本、内核一致性与各平台 Rust 测试流水线。
- 待实现：Windows / macOS / iOS / Android 的真实 Tauri 客户端壳、各平台打包签名与商店发布流水线。平台分支目前提供平台工作区与发布清单，不代表已可发布安装包。
