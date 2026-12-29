# Release process / 发布流程

[English](#english) · [简体中文](#简体中文)

## English

GitHub Pixel Studio uses one version for the app, the artifact names and the Git tag. The first tagged release has not been published yet. Workspace version `0.1.0` is the current development version.

### Version source of truth

The single source of truth is `[workspace.package] version` in `Cargo.toml`. Every workspace crate inherits that value. The backend `--version` output, `/api/github/status` and the HTTP user-agent all read `CARGO_PKG_VERSION`.

Release tags use the form `v0.1.0`. Artifact names use the same version without the `v` prefix:

| Artifact | Name |
| --- | --- |
| Portable executable | `GitHub-Pixel-Studio.exe` |
| Portable ZIP | `GitHub-Pixel-Studio-0.1.0-windows-x64.zip` |
| Corresponding source ZIP | `GitHub-Pixel-Studio-0.1.0-source.zip` |
| Portable setup package | `GitHub-Pixel-Studio-0.1.0-windows-x64-setup.exe` |
| Future Tauri desktop installer | `GitHub-Pixel-Studio-0.1.0-windows-x64-desktop-setup.exe` |

`python scripts/check_version.py` fails when the workspace version, `Cargo.lock`, README badges, installation artifact names, changelog, backend user-agent or an optional `--tag` disagree. CI runs this check on every push and pull request. Packaging and the release workflow run it again before building.

### How to bump the version

1. Choose the next Semantic Version.
2. From the repository root run `python scripts/bump_version.py 0.1.1`.
3. Record the user-visible changes under `## [Unreleased]` in `CHANGELOG.md`.
4. Run `python scripts/check_version.py` and the usual tests.
5. Open a pull request with the version bump. Do not create a tag in that pull request.

`python scripts/bump_version.py 0.1.1 --dry-run` shows the change without editing files. The bump script updates `Cargo.toml`, refreshes workspace versions in `Cargo.lock`, and rewrites the README badges, installation ZIP and setup names, and the brand-guide version. It leaves `CHANGELOG.md` on `[Unreleased]`.

### Changelog

`CHANGELOG.md` starts with `## [Unreleased]`. Do not add a dated `## [0.1.0]` section until that version is actually released. When a release commit is ready, run `python scripts/prepare_release.py`. That script moves the Unreleased notes into a dated version section and restores an empty Unreleased heading. It does not create a tag or publish a GitHub Release.

### Dry-run a release build

Use the **Release** workflow’s manual run (`workflow_dispatch`) on the branch you want to package. A manual run:

- checks the workspace version
- builds the Windows x64 portable ZIP, corresponding source ZIP, setup package and SHA-256 files
- uploads those files as workflow artifacts

A manual run does **not** create a git tag and does **not** publish a GitHub Release. Download the workflow artifacts to inspect the dry-run build.

Local packaging still uses a clean Windows x64 checkout:

```powershell
python scripts/check_version.py
./scripts/package-windows.ps1
./scripts/package-windows-installer.ps1
python scripts/check_release_artifacts.py --dir target/portable --require-installer --write-sha256sums
```

`package-windows.ps1` refuses a dirty tree and records the source commit. The setup package installs the same portable payload for the current user and is built with Inno Setup 6. The portable ZIP remains the no-install distribution.

### How a tag would publish

Publishing is gated so it runs only when a version tag is pushed:

1. Land the version bump, changelog notes and passing checks on the release commit.
2. Run `python scripts/prepare_release.py` and commit the stamped changelog.
3. Create annotated tag `v0.1.0` on that commit, matching `[workspace.package] version`.
4. Push the tag. The Release workflow checks that the tag equals `v` plus the workspace version, rebuilds the artifacts, and only then runs the publish job.

The publish job attaches the portable ZIP, setup package, corresponding source ZIP, checksums and `SHA256SUMS`. AGPL-3.0-only requires the corresponding source archive to be released with the binaries.

Do not push a tag until you intend to publish. This repository currently has no tag and no GitHub Release.

### What is still waiting on the desktop app

A Tauri 2 desktop app is being developed separately and is not on this branch. The current release path ships the portable executable, portable ZIP and portable setup package. The Release workflow contains a clearly marked Tauri job that stays skipped unless the repository variable `ENABLE_TAURI_DESKTOP_RELEASE` is set to `true`.

When the desktop app lands:

1. Keep using `[workspace.package] version` and tags of the form `v0.1.0`.
2. Point `src-tauri/tauri.conf.json` or the desktop crate at that same version. Do not introduce a second version number.
3. Fill in the `desktop-tauri` job with the real Tauri build, then collect the desktop executable and native installer.
4. Name those files `GitHub-Pixel-Studio-<version>-windows-x64-desktop-setup.exe` and, if produced, `GitHub-Pixel-Studio-<version>-windows-x64-desktop.msi`.
5. Add the Tauri job to `publish.needs` only after the hook builds real artifacts.
6. Extend `scripts/check_version.py` and `scripts/check_release_artifacts.py` so the desktop artifact names must match the workspace version.

Until those files exist, leave the Tauri hook disabled. The portable installer is not a substitute for the later Tauri desktop installer.

## 简体中文

GitHub Pixel Studio 的应用版本、产物文件名和 Git 标签使用同一个版本号。目前还没有发布过带标签的版本。workspace 版本 `0.1.0` 是当前开发版本。

### 版本的唯一来源

唯一版本来源是 `Cargo.toml` 中的 `[workspace.package] version`。各个 workspace crate 都继承该版本。后端 `--version`、`/api/github/status` 和 HTTP User-Agent 都读取 `CARGO_PKG_VERSION`。

发布标签格式为 `v0.1.0`。产物文件名使用不带 `v` 前缀的同一版本：

| 产物 | 文件名 |
| --- | --- |
| 便携版可执行文件 | `GitHub-Pixel-Studio.exe` |
| 便携版 ZIP | `GitHub-Pixel-Studio-0.1.0-windows-x64.zip` |
| 对应源码 ZIP | `GitHub-Pixel-Studio-0.1.0-source.zip` |
| 便携版安装包 | `GitHub-Pixel-Studio-0.1.0-windows-x64-setup.exe` |
| 今后的 Tauri 桌面安装包 | `GitHub-Pixel-Studio-0.1.0-windows-x64-desktop-setup.exe` |

`python scripts/check_version.py` 会在 workspace 版本、`Cargo.lock`、README 徽章、安装文档中的产物名、更新日志、后端 User-Agent 或可选 `--tag` 不一致时失败。CI 会在每次推送和拉取请求中运行该检查。打包脚本和发布工作流会在构建前再次运行。

### 如何升级版本号

1. 选定下一个语义化版本。
2. 在仓库根目录运行 `python scripts/bump_version.py 0.1.1`。
3. 在 `CHANGELOG.md` 的 `## [Unreleased]` 下记录用户可见的变更。
4. 运行 `python scripts/check_version.py` 以及常规测试。
5. 为这次版本升级打开拉取请求。不要在该拉取请求中创建标签。

`python scripts/bump_version.py 0.1.1 --dry-run` 只显示将要发生的变更，不修改文件。升级脚本会更新 `Cargo.toml`，刷新 `Cargo.lock` 中的 workspace 版本，并改写 README 徽章、安装文档中的 ZIP 与安装包文件名，以及品牌指南中的版本。它不会把 `CHANGELOG.md` 从 `[Unreleased]` 改成已发布章节。

### 更新日志

`CHANGELOG.md` 以 `## [Unreleased]` 开头。在真正发布之前，不要添加带日期的 `## [0.1.0]` 章节。准备发布提交时，运行 `python scripts/prepare_release.py`。该脚本会把 Unreleased 中的说明移动到带日期的版本章节，并恢复空白的 Unreleased 标题。它不会创建标签，也不会发布 GitHub Release。

### 如何做一次不发布的演练构建

在需要打包的分支上手动运行 **Release** 工作流（`workflow_dispatch`）。手动运行会：

- 检查 workspace 版本
- 构建 Windows x64 便携版 ZIP、对应源码 ZIP、安装包和 SHA-256 文件
- 将这些文件上传为工作流产物

手动运行**不会**创建 git 标签，也**不会**发布 GitHub Release。请下载工作流产物来检查演练构建结果。

本地打包仍然需要干净的 Windows x64 检出：

```powershell
python scripts/check_version.py
./scripts/package-windows.ps1
./scripts/package-windows-installer.ps1
python scripts/check_release_artifacts.py --dir target/portable --require-installer --write-sha256sums
```

`package-windows.ps1` 会拒绝脏工作区，并记录源码提交。安装包使用 Inno Setup 6，为当前用户安装同一份便携版内容。便携版 ZIP 仍然是免安装分发方式。

### 标签如何触发正式发布

发布任务被限制为仅在推送版本标签时运行：

1. 将版本升级、更新日志和通过的检查合入发布提交。
2. 运行 `python scripts/prepare_release.py` 并提交已填写日期的更新日志。
3. 在该提交上创建附注标签 `v0.1.0`，必须与 `[workspace.package] version` 一致。
4. 推送该标签。Release 工作流会检查标签等于 `v` 加上 workspace 版本，重新构建产物，然后才运行发布任务。

发布任务会附上便携版 ZIP、安装包、AGPL-3.0-only 要求的对应源码 ZIP、校验和以及 `SHA256SUMS`。

在打算正式发布之前不要推送标签。本仓库目前没有标签，也没有 GitHub Release。

### 仍在等待桌面应用的部分

Tauri 2 桌面应用正在另一条分支上开发，当前分支不包含该应用。现在的发布路径提供便携版可执行文件、便携版 ZIP 和便携版安装包。Release 工作流中有一个明确标记的 Tauri 任务；除非把仓库变量 `ENABLE_TAURI_DESKTOP_RELEASE` 设为 `true`，否则该任务会跳过。

桌面应用落地后：

1. 继续使用 `[workspace.package] version` 和 `v0.1.0` 形式的标签。
2. 让 `src-tauri/tauri.conf.json` 或桌面 crate 使用同一版本，不要引入第二套版本号。
3. 在 `desktop-tauri` 任务中填入真正的 Tauri 构建步骤，并收集桌面可执行文件和原生安装包。
4. 将这些文件命名为 `GitHub-Pixel-Studio-<version>-windows-x64-desktop-setup.exe`，如果生成了 MSI，则命名为 `GitHub-Pixel-Studio-<version>-windows-x64-desktop.msi`。
5. 只有在该任务能够产出真实产物之后，才把它加入 `publish.needs`。
6. 扩展 `scripts/check_version.py` 和 `scripts/check_release_artifacts.py`，要求桌面产物文件名与 workspace 版本一致。

在这些文件出现之前，请保持 Tauri 任务关闭。便携版安装包不能替代之后的 Tauri 桌面安装包。
