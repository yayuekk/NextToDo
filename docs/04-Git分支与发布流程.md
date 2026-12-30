# 星枢 XingShu · Git 分支与多平台发布流程

> 目标：Windows、macOS、iOS、Android 的**界面可以各自演进，公共内核始终只有一份事实来源**。

> 仓库：<https://github.com/yayuekk/NextToDo>

## 1. 分支职责

| 分支 | 类型 | 负责内容 | 发布标签 |
|---|---|---|---|
| `main` | 公共主干 | 公共内核 `crates/`、`apps/server/`、工作区清单、设计 Token、公共文档、同步脚本 | 不打产品发布标签 |
| `windows` | 长期平台分支 | Windows 11 · Fluent 2 / Mica 界面、Tauri Windows 壳、Windows 安装包配置 | `windows-vX.Y.Z` |
| `macos` | 长期平台分支 | macOS · Vibrancy 三栏界面、Tauri macOS 壳、签名公证配置 | `macos-vX.Y.Z` |
| `ios` | 长期平台分支 | iOS · Liquid Glass 移动界面、Tauri iOS 壳、Xcode 工程与签名配置 | `ios-vX.Y.Z` |
| `android` | 长期平台分支 | Android · Material 3 Expressive 界面、Tauri Android 壳、Gradle 打包与签名配置 | `android-vX.Y.Z` |

```text
feature/* ──PR──▶ main（公共内核唯一源头，受保护）
                    │
                    ├─ merge main ──▶ windows  ──▶ windows-vX.Y.Z
                    ├─ merge main ──▶ macos    ──▶ macos-vX.Y.Z
                    ├─ merge main ──▶ ios      ──▶ ios-vX.Y.Z
                    └─ merge main ──▶ android  ──▶ android-vX.Y.Z
```

平台界面不同是**预期差异**；公共内核不同是**缺陷**。

## 2. 公共内核契约

公共内核路径清单由 [`scripts/core-paths.txt`](../scripts/core-paths.txt) 唯一定义，当前包括：

- `crates/`：`xs-domain`、`xs-design`、`xs-store`、`xs-core`、`xs-modules`、`xs-mcp`
- `apps/server/`：共享同步服务端
- `Cargo.toml`、`Cargo.lock`、`.cargo/config.toml`
- `design/tokens.json`：被 `xs-design` 编译期嵌入，属于内核的一部分
- 公共校验脚本与 `core-sync.yml`

四条平台分支上的以上路径必须与 `origin/main` **完全一致**。

平台分支可以自由迭代的路径：

- `platforms/<platform>/`：平台界面源码、Tauri 壳、平台清单、图标与打包配置（后续补充）
- `.github/workflows/platform-lane.yml`：该平台的 CI 流水线
- 后续新增的平台专属发布流水线、商店元数据与截图

约定：

1. **内核改动只进 `main`**：先在 `main` 落地（推荐通过 `feat/*` 分支 + PR），再同步到四条平台分支。
2. **平台分支不互相合并**：Windows 不能直接 merge macOS；可复用逻辑应上移到公共 crates。
3. **平台分支不回并 `main`**：平台界面提交只留在对应平台分支。
4. **不改写公共历史**：禁止对五条长期分支 force push；发布靠标签，不靠改历史。

## 3. 日常开发流程

### 3.1 修改公共内核

```powershell
git switch main
git pull --ff-only
git switch -c feat/todo-xxx
# 修改 crates/ 或 apps/server/ 并验证
.\scripts\verify-fast.ps1
git add -A
git commit -m "feat(core): ..."
git push -u origin feat/todo-xxx
# 在 GitHub 上 PR -> main，通过 core-contract 后合并
```

内核 PR 合并到 `main` 后同步平台分支：

```powershell
git switch main
git pull --ff-only
.\scripts\sync-platforms.ps1 -Push
```

脚本行为：要求工作区干净、`main` 不领先于 `origin/main`；依次把 `main` 合入 `windows`、`macos`、`ios`、`android`；遇到冲突会 `merge --abort` 并停止。也可以手工执行：

```powershell
git switch windows
git merge main
git push origin windows
```

> `-Push` 会推送四条平台分支。GitHub 分支保护会拒绝 force push 与删除；仓库 Owner 可以直接推送正常的合并提交，非管理员协作者应通过 PR 合入。

### 3.2 开发某个平台的界面

```powershell
git switch windows
git pull --ff-only
git switch -c win/today-panel
# 只修改 platforms/windows/ 等平台专属路径
git add -A
git commit -m "feat(windows): ..."
git push -u origin win/today-panel
# 在 GitHub 上 PR -> windows，通过 core-contract 与 platform-lane 后合并
```

macOS / iOS / Android 同理，只在各自分支开发；平台分支落后于 `main` 时先同步，再开平台特性分支。

## 4. 自动化校验

### 4.1 `Core Sync Guard`（所有长期分支）

工作流：[`core-sync.yml`](../.github/workflows/core-sync.yml)，job：`core-contract`。

- `main` 的推送 / PR：执行 `cargo test --workspace`。
- 平台分支的推送 / PR：先比较 `origin/main` 与当前提交在 `scripts/core-paths.txt` 所列路径上的差异，任何差异直接失败；通过后再执行 `cargo test --workspace`。

失败信息中会列出漂移文件。常见原因：直接在平台分支改了 `crates/`，或 `main` 已更新但平台分支还没同步。

### 4.2 `Platform Lane`（各平台分支）

每条平台分支拥有一个平台专属的 `.github/workflows/platform-lane.yml`（文件内容随平台不同）：

- 校验 `platforms/<platform>/platform.json` 的平台 ID、分支名、发布标签前缀与设计稿引用均有效；
- 在对应 runner 上运行公共 Rust 测试：Windows → `windows-latest`，macOS / iOS → `macos-latest`，Android → `ubuntu-latest`。

### 4.3 分支保护

五条长期分支均已启用分支保护：

- 关闭 force push 与分支删除；
- PR 合并前必须通过 `core-contract`（`main`）或 `core-contract` + `platform-lane`（四条平台分支）；
- PR 分支需与目标分支保持最新；
- 为让仓库 Owner 能直接推送 `main → 平台分支` 的同步合并提交，未强制管理员同样受规则约束（`enforce_admins = false`）。Owner 直接推送后 GitHub 仍会自动运行 CI；日常开发与外部贡献应优先通过 PR。

仓库管理员可在 GitHub 的 Settings → Branches / Rules 中调整评审人数等策略；如需强制 Owner 也走 PR，可将 `enforce_admins` 设为 `true`，并改用 PR 进行内核同步。

## 5. 版本与发布

### 5.1 标签规则

| 平台 | 标签格式 | 示例 |
|---|---|---|
| Windows | `windows-vMAJOR.MINOR.PATCH` | `windows-v0.1.0` |
| macOS | `macos-vMAJOR.MINOR.PATCH` | `macos-v0.1.0` |
| iOS | `ios-vMAJOR.MINOR.PATCH` | `ios-v0.1.0` |
| Android | `android-vMAJOR.MINOR.PATCH` | `android-v0.1.0` |

标签使用附注标签，打在对应平台分支通过 CI 的提交上：

```powershell
git switch windows
git pull --ff-only
.\scripts\sync-platforms.ps1      # 先确保内核与 main 一致（脚本会切回原分支）
git tag -a windows-v0.1.0 -m "XingShu Windows v0.1.0"
git push origin windows-v0.1.0
```

`main` 不使用产品发布标签；平台标签前缀互不重叠，便于以后按标签触发各自的发布工作流。

### 5.2 产物规划

| 平台 | 规划产物 | 发布前必须补齐 |
|---|---|---|
| Windows | MSI / NSIS 安装包 | Tauri 2 客户端壳、图标与版本资源、Authenticode 代码签名、安装/升级/卸载验证 |
| macOS | DMG / `.app` | Tauri 2 客户端壳、Apple Developer ID 签名、公证与 stapling、Intel/Apple Silicon 目标验证 |
| iOS | IPA | Tauri iOS 工程、Xcode 签名与 Provisioning Profile、TestFlight / App Store 元数据与隐私说明 |
| Android | AAB（商店）/ APK（侧载） | Tauri Android 工程、Gradle 签名与上传密钥、Play App Signing、权限与隐私说明 |

签名证书、私钥、Provisioning Profile、商店 API Key 一律放在 CI Secrets 或本机安全存储，**不得提交到仓库**（`.gitignore` 已忽略常见签名文件）。发布流水线尚未实现；在客户端壳、签名与安装包验证完成前不要创建正式发布标签。

### 5.3 平台发布前检查清单

- [ ] 已在平台分支完成 `main` 同步，`core-contract` 与 `platform-lane` 均通过
- [ ] 平台目录中的版本号、应用标识、图标、权限声明已核对
- [ ] 公共内核测试与平台人工冒烟测试通过
- [ ] 安装包/归档产物已签名，并在目标设备或模拟器验证安装、启动、升级
- [ ] 商店元数据、隐私政策、截图、许可与开源声明已准备
- [ ] 仅推送对应平台的发布标签，由该平台工作流派生产物

## 6. 当前状态（v0.1 基线）

- `main` 已包含完整现有 Rust 内核骨架、服务端入口、设计 Token 与全部设计稿；
- `windows`、`macos`、`ios`、`android` 已从 `main` 建立，各自包含平台工作区说明、`platform.json`、设计稿索引与平台 CI；
- **尚未实现**：各平台真实 Tauri 客户端 UI、安装包配置、签名与自动发布流水线。平台分支当前是后续开发的落点与发布约束，不是可发布版本。
