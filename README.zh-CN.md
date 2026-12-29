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
  <img src="https://img.shields.io/badge/Leptos-0.8-e05238" alt="Leptos 0.8">
  <img src="https://img.shields.io/badge/Axum-0.8-45556c" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/Git-bundle-238636?logo=git&amp;logoColor=white" alt="Git bundle">
  <img src="https://img.shields.io/badge/workspace-0.1.0-3269b3" alt="workspace 0.1.0">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-3da639" alt="AGPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/status-active%20development-3da639" alt="Active development">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="#start">快速开始</a> · <a href="#publish">发布作品</a> · <a href="#develop">参与开发</a></p>

**把 GitHub 贡献日历变成画布。** 每列是一周，每个像素对应一天。在浏览器里创作，对照自己的真实贡献记录预览效果，再导出独立 Git 仓库，自行决定何时推送。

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

**Windows x64 便携版** · 解压 ZIP，双击 `GitHub-Pixel-Studio.exe`，保持服务窗口打开。浏览器会自动进入编辑器。绘图可离线使用，生成 Git 仓库需要 Git 2.28 或更高版本。[安装与启动选项](docs/installation.md#简体中文) · [常见问题](docs/troubleshooting.md) · [发布流程](docs/releasing.md#简体中文)

**Docker 体验版 / 自托管** · 已安装 Docker 时，执行 `docker compose --profile demo up --build`，打开 http://127.0.0.1:8090 即可在浏览器试用（无需登录，可本地绘制与导出）。自托管可复制 `.env.example` 为 `.env` 并设置 `GITHUB_TOKEN`，再执行 `docker compose --profile selfhost up --build`，访问 http://127.0.0.1:8091，可同步贡献日历并导出 Git Bundle。说明见 [Docker、自托管与在线体验](docs/docker.md)。

**Tauri 2 桌面版** · 桌面版在独立窗口中打开同一套编辑器。在软件内使用 GitHub 登录，然后生成提交、创建或选择仓库并推送，无需离开窗口。桌面版仅支持 GitHub 这一种登录方式。[桌面版构建与 GitHub 登录](docs/installation.md#桌面版)

在顶部语言菜单中可切换简体中文、英语、日语、法语和俄语。浏览器会记住你的选择。[查看手机界面](docs/media/mobile-zh.png)

### 从源码构建

通过 [rustup](https://rustup.rs/) 安装稳定版 Rust，准备好 Git，然后在终端运行下列命令。

```sh
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk serve
```

打开 Trunk 输出的网址。绘制、图片处理和工程存储都在浏览器中完成。可以选择自然年、最近 364 天或无日期模拟画布。首尾的部分周会影响实际列数。

从 **Image**、**Text** 或 **Patterns** 进入生成器，预览后点击 **Add as layer**。图片上限为单文件 10 MiB、单边 8192 像素、总计 16,777,216 像素。工程保存图层和贡献等级，原图留在本机。

<a id="publish"></a>

## 从画布到 GitHub 主页

浏览器按来源保存本地草稿，切换端口前请用 **Export project** 导出工程。停止 Trunk，登录 [GitHub CLI](https://cli.github.com/)，从仓库根目录运行以下命令。

```sh
gh auth status
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

打开 [本地编辑器](http://127.0.0.1:8090) 并导入作品。仅监听本机的服务也可从环境变量 `GITHUB_TOKEN` 或 `GH_TOKEN` 读取凭据。凭据保留在后端。

1. 在有日期的画布上打开 GitHub 面板，点击 **Fetch contributions**。比较实际、目标和预测图，选择观测、固定或相对阈值。
2. **核对日期和数量。** 计划器只补足正差额。默认每日上限 100 次，总计 5,000 次。硬上限为每日 1,000 次，总计 20,000 次。快照超过 15 分钟后需要刷新。
3. **确认本地生成。** 填写 Git 作者名、与 GitHub 账号关联的邮箱、提交消息、本地小时和以分钟计的 UTC 偏移量。核对计划后下载已验证的 Bundle。提交历史会包含作者信息。
4. **发布。** 桌面版可在软件内创建或选择仓库，核对其 `main` 分支后确认推送。便携版和浏览器流程仍会下载已验证的 Bundle，供你手动克隆并推送。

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

**积极开发中 · workspace 版本 0.1.0 · 尚无带标签的 GitHub Release。** 编辑器、图片/文字/模板生成、贡献规划、本地 Git Bundle 生成、Windows 便携版和 Tauri 2 桌面版均已实现。GitHub Actions 已配置；托管 CI 运行仍受仓库账户的账单限制影响。

## 许可证与联系

项目仅按 **GNU Affero General Public License v3.0 (AGPL-3.0-only)** 授权，详见 [LICENSE](LICENSE)。

- GitHub：[sugisakiyome](https://github.com/sugisakiyome)
- X：[@sugisaki_yome](https://x.com/sugisaki_yome)
- 邮箱：_公开前补充对外联系邮箱。_
