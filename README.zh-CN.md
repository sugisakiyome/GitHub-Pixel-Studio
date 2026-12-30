<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/logo-lockup-dark.svg">
    <img src="assets/logo/logo-lockup-light.svg" width="640" alt="GitHub Pixel Studio — Make Your GitHub Contributions Art.">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/sugisakiyome/GitHub-Pixel-Studio/actions/workflows/ci.yml"><img src="https://github.com/sugisakiyome/GitHub-Pixel-Studio/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-stable-ce6b37?logo=rust&amp;logoColor=white" alt="Rust stable">
  <img src="https://img.shields.io/badge/WebAssembly-wasm32-654ff0?logo=webassembly&amp;logoColor=white" alt="WebAssembly wasm32">
  <img src="https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&amp;logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Leptos-0.8-e05238" alt="Leptos 0.8">
  <img src="https://img.shields.io/badge/Axum-0.8-45556c" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/Git-bundle-238636?logo=git&amp;logoColor=white" alt="Git bundle">
  <img src="https://img.shields.io/badge/workspace-0.1.0-3269b3" alt="workspace 0.1.0">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-3da639" alt="AGPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/status-active%20development-3da639" alt="Active development">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="#start">快速开始</a> · <a href="#publish">发布作品</a> · <a href="#develop">参与开发</a></p>

**把 GitHub 贡献日历变成画布。** 一列是一周，一格是一天。画一幅像素画，导入图片，或用 5×7 字体排一行字。桌面版可以对照真实贡献预览效果，逐日核对提交数量，再由你决定是否推送。

无需登录也能绘图。界面支持简体中文、英语、日语、法语和俄语。[查看手机界面](docs/media/mobile-zh.png)

![编辑器和实时贡献图中，PIXEL 文字两侧各有一颗爱心](docs/media/editor-zh.png)

想直接试用？下载 [分层示例工程](examples/pixel-hearts.json) 的原始 JSON 文件，在编辑器里点击 **Open**，再切换 **Hearts** 图层。

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/draw.gif" alt="逐日绘制" width="100%">
      <br><strong>逐日绘制</strong><br>用铅笔、直线、形状和填充绘制五级贡献色，悬停即可查看日期。
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/image-import.gif" alt="导入图片" width="100%">
      <br><strong>导入图片</strong><br>将 PNG、JPEG 或 WebP 映射到七行画布，调整明暗、阈值、有序抖动或 Floyd–Steinberg 误差扩散。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/text-patterns.gif" alt="文字与图案" width="100%">
      <br><strong>文字与图案</strong><br>用 5×7 点阵字体排版英文字母、数字和标点。文字可居中，11 个模板支持重复排列。
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/layers.gif" alt="分层编辑" width="100%">
      <br><strong>分层编辑</strong><br>切换图层可见性、重命名或调整顺序。一次撤销即可还原一笔绘制或整次导入。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/save-restore.gif" alt="保存与恢复" width="100%">
      <br><strong>保存与恢复</strong><br>在同一浏览器恢复本地草稿，也可用 JSON 将完整图层带到另一台设备。
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/github-plan.gif" alt="预览提交计划" width="100%">
      <br><strong>预览提交计划</strong><br>对比现有贡献、目标作品和预测结果，导出前核对逐日增量。演示使用样本数据。
    </td>
  </tr>
</table>

<a id="start"></a>

## 快速开始

**首次发布准备中。** 目前可从源码启动，或在仓库根目录运行 Docker 体验版。正式安装包请以 [GitHub Releases](https://github.com/sugisakiyome/GitHub-Pixel-Studio/releases) 为准。

| 使用方式 | 适合的场景 | 如何发布作品 |
| --- | --- | --- |
| [Tauri 2 桌面版](docs/installation.md#桌面版) | 在独立窗口中完成绘制、登录和推送 | 在软件内生成历史，确认后推送到自己的仓库 |
| [Windows x64 便携版](docs/installation.md#简体中文) | 双击 `GitHub-Pixel-Studio.exe`，在浏览器使用 | 连接 GitHub 后导出 Git Bundle，手动推送 |
| [Docker 体验版](docs/docker.md#browser-demo) | 无需登录，直接试用编辑器 | 可保存工程，默认不连接 GitHub |
| [Docker 自托管](docs/docker.md#self-host) | 在可信环境中读取指定账号的贡献日历 | 配置服务端凭据后可导出 Git Bundle |

### 在桌面上运行

先安装 [Rust 稳定版](https://rustup.rs/)、Git 2.28 或更新版本，以及 [Tauri 构建依赖](https://v2.tauri.app/start/prerequisites/)。Windows 需要 WebView2，Linux 需要 WebKitGTK 4.1。

```sh
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo run -p github-pixel-studio-desktop --release --locked --features embed
```

### 在浏览器试画

```sh
docker compose --profile demo up --build
```

打开 [本地体验版](http://127.0.0.1:8090)。如果已安装 Rust 和 Trunk，也可直接在 `frontend` 目录运行 `trunk serve`，打开终端显示的网址。切换应用、浏览器或端口前，请先导出 JSON 工程，保留分层作品。原图在本地处理。

<a id="publish"></a>

## 从画布到 GitHub 主页

### 桌面版首次发布作品

1. **登录。** 打开 GitHub 面板，点击 **使用 GitHub 登录**。仅在 [GitHub 设备验证页](https://github.com/login/device) 输入本机软件显示的设备码，核对应用名称 **Pixel Studio for GitHub** 和请求的权限后再授权。Windows 版使用凭据管理器保存会话。可从 **快速上手** 重新打开教程。
2. **读取日历。** 选择年份或最近 52 周，画好图案后点击 **获取贡献**。对照实际贡献、目标设计和预测图。模拟画布没有日期，需先切换到带日期的画布。
3. **选择合成方式。** 假设某天已有 3 次贡献，画出的像素按当前模型折算为 6 次。**覆盖（补齐目标）** 会补 3 次，预计共 6 次。**叠加到原有贡献** 会再加 6 次，预计共 9 次。两种方式都保留已有贡献，空白格不新增提交。
4. **核对计划并生成。** 检查每日分布和总数，填写作者名、与 GitHub 关联的邮箱、提交消息、时间和时区。确认后在本地生成并校验 Git 历史，作者信息会写入提交。默认预算为每日 100 次、总计 5,000 次，硬上限为每日 1,000 次、总计 20,000 次。超过 15 分钟请刷新快照并重新核对。
5. **确认推送。** 创建自己的仓库，或选择自己已有的空仓库。核对可见性、仓库地址和 `main` 分支后再确认。应用不会强制推送。

连接失败时，应用会重试 Git。在 Windows 上，已启用的本机 HTTP 代理可用于重试。若仍无法连接，应用会通过 GitHub API 核对远端，在条件允许时继续上传。空仓库的首次推送仍需 Git 连通。建仓成功但推送失败时，请选同一个已有仓库重试。[推送排查](docs/troubleshooting.md#桌面版拒绝推送)

### 便携版或浏览器手动发布

已构建前端时，可在仓库根目录通过已登录的 [GitHub CLI](https://cli.github.com/) 启动本地服务。便携版也支持启动参数 `--use-gh`。自托管请参阅 [Docker 指南](docs/docker.md)。

```sh
gh auth status
cargo run -p pixel-studio-backend --locked -- --use-gh
```

在 [本地编辑器](http://127.0.0.1:8090) 导入作品、获取贡献、核对计划并确认下载 Git Bundle。将以下地址替换为自己新建的空仓库，在下载目录运行。

```sh
git clone pixel-studio-artwork.bundle pixel-artwork
cd pixel-artwork
git log --stat
git remote set-url origin https://github.com/YOU/NEW-REPO.git
git push -u origin main
```

添加提交无法降低已有贡献。GitHub 决定哪些提交计入贡献以及最终颜色，预览是估算值，主页更新也可能延迟。[GitHub 贡献统计规则](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile)

## 快捷键

| 操作 | 快捷键 |
| --- | --- |
| 铅笔 / 橡皮 / 填充 / 取色 | P / E / F / I |
| 直线 / 矩形 / 圆形 / 平移 | L / R / C / H |
| 贡献等级 | 0–4 |
| 撤销 / 重做 | Ctrl 或 Cmd + Z / Ctrl 或 Cmd + Shift + Z |
| 保存到本地 | Ctrl 或 Cmd + S |
| 平移 / 缩放 / 取消笔画 | 空格加拖动 / 滚轮 / Esc |

<a id="develop"></a>

## 参与开发

请参阅 [提交、PR 和测试规范](CONTRIBUTING.md) 以及 [发布流程](docs/releasing.md#简体中文)。项目使用 [AGPL-3.0-only](LICENSE) 许可证。

Leptos 编辑器在 WebAssembly 中渲染 SVG。独立 Rust crate 负责像素画、图像转换、日历规划和本地 Git 生成。Axum 提供静态应用和已登录用户的日历读取接口。

行为变更请附回归测试，界面变更请附截图。测试请使用样本账号和本地 Git Bundle。构建编辑器发布版本后，从仓库根目录运行下列检查。浏览器测试需要 Node 22.4+ 和 Chrome，必要时用 `CHROME_BIN` 指定浏览器路径。

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p pixel-studio-backend --locked browser_export -- --ignored --nocapture
```

[技术架构](docs/architecture.md) · [测试和进度](docs/progress.md) · [灵感来源 GitGreen](https://github.com/aklo360/gitgreen)

## 项目状态

**发布准备中 · workspace 版本 0.1.0** · [更新日志](CHANGELOG.md) · [发布流程](docs/releasing.md#简体中文) · [常见问题](docs/troubleshooting.md#简体中文)

## 许可证与联系

项目仅按 **GNU Affero General Public License v3.0 (AGPL-3.0-only)** 授权，详见 [LICENSE](LICENSE)。

- GitHub：[sugisakiyome](https://github.com/sugisakiyome)
- X：[@sugisaki_yome](https://x.com/sugisaki_yome)
