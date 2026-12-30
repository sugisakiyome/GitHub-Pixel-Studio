# Installation and startup / 安装与启动

[English](#english) · [简体中文](#简体中文)

## English

### Windows portable app (x64)

Once you have `GitHub-Pixel-Studio-0.1.0-windows-x64.zip`:

1. Extract the archive into a folder of your choice.
2. Double-click `GitHub-Pixel-Studio.exe`.
3. The local server starts and opens the studio in your default browser. Keep the server terminal open while working.

You can also run `GitHub-Pixel-Studio-0.1.0-windows-x64-setup.exe` to install the same portable payload for the current Windows user, with optional Start menu and desktop shortcuts. The ZIP remains the no-install distribution. Release artifacts, checksums and the corresponding source archive are described in the [release process](releasing.md#english).

The executable contains the editor, so Rust, Cargo, Trunk and a separate frontend build are unnecessary. The drawing tools, image conversion and project editing work offline in a modern browser. Internet access is required to fetch your real GitHub contributions and publish a repository manually.

To generate a Git repository bundle, install [Git](https://git-scm.com/downloads) 2.28 or newer and ensure `git --version` works from PowerShell. To fetch contributions, the app can use an existing [GitHub CLI](https://cli.github.com/) login automatically. From PowerShell, you can check or establish that login with:

```powershell
gh auth status
gh auth login
```

If you use a token instead, the app accepts `GITHUB_TOKEN` or `GH_TOKEN` from its environment. Credentials are handled by the local backend.

### Docker demo and self-host

With [Docker](https://docs.docker.com/get-docker/) installed:

```sh
docker compose --profile demo up --build
```

Open http://127.0.0.1:8090 for the no-login browser demo. For self-host (calendar sync and Git bundle export when `GITHUB_TOKEN` is set):

```sh
cp .env.example .env
docker compose --profile selfhost up --build
```

Then open http://127.0.0.1:8091. Full options, volumes and mode differences: [Docker, self-host, and browser demo](docker.md).

### Local address and startup options

The default address is `http://127.0.0.1:8090`. If another instance of GitHub Pixel Studio is already running there, the app reuses it. If a different program occupies the port, the app chooses an available port. Use the URL printed in the terminal.

Open PowerShell in the extracted folder to use startup options:

```powershell
.\GitHub-Pixel-Studio.exe --addr 127.0.0.1:8091 --no-open
.\GitHub-Pixel-Studio.exe --check
.\GitHub-Pixel-Studio.exe --version
```

| Option | Purpose |
| --- | --- |
| `--addr 127.0.0.1:8091` | Set a preferred local address. The server accepts loopback addresses. |
| `--no-open` | Start without automatically opening the browser. |
| `--no-gh` | Skip automatic GitHub CLI credential lookup. Environment tokens remain supported. |
| `--version` | Display the application version and exit. |
| `--check` | Display local dependency and configuration diagnostics and exit. |
| `--dist <path>` | Serve a separate built frontend directory for development or testing. The portable app normally uses its embedded editor. |
| `--self-host` | Allow non-loopback binds (default `0.0.0.0:8090`) for Docker or LAN hosting. Prefer `GITHUB_TOKEN` over `gh`. |
| `--demo` | Same bind rules as self-host; intended for a no-login browser demo. |

Close the server terminal or press `Ctrl+C` in it to stop the running instance. If a launch reused another instance, stop that instance in its original terminal.

Projects autosave in browser local storage for the current origin. Export a project JSON file before changing the address, switching browsers or moving to another computer.

### Build from source

This path is intended for developers building or modifying the application. Install stable Rust with [rustup](https://rustup.rs/) and Git, then use the following commands from PowerShell:

```powershell
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

For editor-only development, run `trunk serve` in the `frontend` directory and open the URL it prints. To locally compile the embedded application after building the frontend, run the following from the repository root:

```powershell
cargo build -p pixel-studio-backend --release --locked --features portable
```

The Cargo-built binary on Windows is `target/release/pixel-studio-backend.exe`. The distribution package uses the product name `GitHub-Pixel-Studio.exe`.

### Desktop app

The Tauri 2 desktop app hosts the same editor in its own window. Install Git 2.28 or newer, stable Rust, and the platform WebView (WebView2 on Windows, WebKitGTK 4.1 on Linux). Then build the release editor and the desktop host:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo build -p github-pixel-studio-desktop --release --locked --features embed
```

On Linux the binary is `target/release/github-pixel-studio-desktop`. On Windows it is `target/release/github-pixel-studio-desktop.exe`. `cargo install tauri-cli --version "^2" --locked` and `cargo tauri build` from `desktop/` can also produce an installer after the frontend release build.

#### GitHub OAuth App

The desktop app includes the public client ID for **Pixel Studio for GitHub**. Select **Sign in with GitHub**, check the application name and permissions, then enter only the code shown in your own editor at [GitHub Device Login](https://github.com/login/device). The app restores your session on restart and refreshes expiring tokens when possible. Sign in again if GitHub revokes access. No client secret is required.

**Optional for maintainers** — To use your own OAuth App, follow these steps. The environment variable overrides the per-user file, then the file beside the executable, then the built-in ID.

1. Open [GitHub Developer settings → OAuth Apps](https://github.com/settings/developers) and create a new OAuth App.
2. Set the homepage URL to `https://github.com/sugisakiyome/GitHub-Pixel-Studio` or another URL you control.
3. Set the authorization callback URL to `http://127.0.0.1:8090/oauth/callback`. Device flow does not redirect to this URL, but GitHub still requires a callback value.
4. Enable **Device Flow** on the OAuth App.
5. Copy the **Client ID**. Do not put the client secret in the app, environment files or the repository.

Provide the client ID in one of these ways:

- Set `GITHUB_PIXEL_STUDIO_CLIENT_ID` before launching the desktop app.
- Copy `desktop/oauth.example.json` to `oauth.json` beside the desktop executable, or to the per-user config directory `github-pixel-studio/oauth.json`, and replace the placeholder with your client ID.

The app requests the `repo` and `read:user` scopes so it can read the signed-in calendar, create a repository and push. After you approve the device code at [https://github.com/login/device](https://github.com/login/device), Windows stores your session in Credential Manager. Other desktop platforms use an owner-only file in the user config directory. Sign out before leaving a shared computer. The token is never written to project JSON, logs or Git remotes.

#### In-app publish path

1. Sign in with GitHub. This is the only desktop sign-in method.
2. Fetch contributions, review the plan and approve generation.
3. Generate the verified history.
4. Create a new repository or choose one you own.
5. Confirm the displayed `https://github.com/<login>/<repo>` target and the `main` branch, then push. The app never force-pushes.

The portable browser workflow remains available and still uses GitHub CLI or `GITHUB_TOKEN` / `GH_TOKEN`.

See the [README](../README.md) for the artwork-to-GitHub workflow and [troubleshooting](troubleshooting.md#english) for startup, authentication and export issues.

## 简体中文

### Windows x64 便携版

拿到 `GitHub-Pixel-Studio-0.1.0-windows-x64.zip` 压缩包后：

1. 将压缩包完整解压到任意文件夹。
2. 双击 `GitHub-Pixel-Studio.exe`。
3. 本地服务启动后，会在默认浏览器中自动打开编辑器。使用期间请保持服务终端窗口处于打开状态。

也可以运行 `GitHub-Pixel-Studio-0.1.0-windows-x64-setup.exe`，为当前 Windows 用户安装同一份便携版内容，并可选择开始菜单和桌面快捷方式。ZIP 仍然是免安装分发方式。发布产物、校验和以及对应源码归档见[发布流程](releasing.md#简体中文)。

程序已经内置网页编辑器，无需安装 Rust、Cargo 或 Trunk，也无需单独编译前端。绘画、图片转换与项目编辑均支持离线使用。获取真实 GitHub 贡献数据或手动发布仓库时需要联网。

生成 Git 仓库 Bundle 需要安装 [Git](https://git-scm.com/downloads) 2.28 或更高版本，并确认 PowerShell 中的 `git --version` 命令可用。程序也可以自动读取已登录的 [GitHub CLI](https://cli.github.com/) 凭证。可以在 PowerShell 中执行以下命令检查或完成登录：

```powershell
gh auth status
gh auth login
```

也可以通过环境变量 `GITHUB_TOKEN` 或 `GH_TOKEN` 提供凭证，凭证由本地后端处理。

### Docker 体验版与自托管

已安装 [Docker](https://docs.docker.com/get-docker/) 时：

```sh
docker compose --profile demo up --build
```

打开 http://127.0.0.1:8090 使用无需登录的浏览器体验版。自托管（配置 `GITHUB_TOKEN` 后可同步贡献日历并导出 Git Bundle）：

```sh
cp .env.example .env
docker compose --profile selfhost up --build
```

然后打开 http://127.0.0.1:8091。完整说明见 [Docker、自托管与在线体验](docker.md)。

### 本地地址与启动参数

默认地址为 `http://127.0.0.1:8090`。如果该端口已经运行了 GitHub Pixel Studio，程序将复用已有实例。如果端口被其他程序占用，则自动选择空闲端口。实际访问地址会显示在终端中。

在解压后的程序目录打开 PowerShell，即可通过参数启动：

```powershell
.\GitHub-Pixel-Studio.exe --addr 127.0.0.1:8091 --no-open
.\GitHub-Pixel-Studio.exe --check
.\GitHub-Pixel-Studio.exe --version
```

| 参数 | 用途 |
| --- | --- |
| `--addr 127.0.0.1:8091` | 指定首选本地地址，服务仅绑定回环地址。 |
| `--no-open` | 启动时省略自动打开浏览器的操作。 |
| `--no-gh` | 跳过 GitHub CLI 凭证自动查询，仍支持环境变量凭证。 |
| `--version` | 显示程序版本并退出。 |
| `--check` | 显示本地依赖与配置诊断信息并退出。 |
| `--dist <path>` | 使用自定义前端构建目录，适用于开发和测试。便携版通常使用内置前端。 |
| `--self-host` | 允许非回环绑定（默认 `0.0.0.0:8090`），用于 Docker 或局域网自托管。优先使用 `GITHUB_TOKEN`。 |
| `--demo` | 与自托管相同的绑定规则，用于无需登录的浏览器体验版。 |

关闭服务终端或在其中按 `Ctrl+C` 即可停止服务。如果启动时复用了已有实例，请在已有实例的终端中停止它。

项目会自动保存到当前浏览器相应站点的本地存储。更换端口、浏览器或电脑前，请先导出项目 JSON 文件。

### 从源代码启动

以下操作适用于需要编译或修改程序的开发者。通过 [rustup](https://rustup.rs/) 安装稳定版 Rust 及 Git，然后在 PowerShell 中执行：

```powershell
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

如果只开发编辑器，可以进入 `frontend` 目录运行 `trunk serve` 并打开其显示的网址。构建完成前端后，也可以在仓库根目录编译内置前端的应用：

```powershell
cargo build -p pixel-studio-backend --release --locked --features portable
```

Windows 平台由 Cargo 生成的二进制文件位于 `target/release/pixel-studio-backend.exe`。便携包中的可执行文件使用产品名称 `GitHub-Pixel-Studio.exe`。

### 桌面版

Tauri 2 桌面版会在独立窗口中打开同一套编辑器。请安装 Git 2.28 或更高版本、稳定版 Rust，以及系统 WebView（Windows 使用 WebView2，Linux 使用 WebKitGTK 4.1）。然后构建发布版编辑器和桌面程序：

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo build -p github-pixel-studio-desktop --release --locked --features embed
```

Linux 生成的程序位于 `target/release/github-pixel-studio-desktop`，Windows 则为 `target/release/github-pixel-studio-desktop.exe`。也可以安装 `cargo install tauri-cli --version "^2" --locked`，在完成前端发布构建后于 `desktop/` 目录运行 `cargo tauri build` 生成安装包。

#### GitHub OAuth App

桌面版已内置 **Pixel Studio for GitHub** 的公开 Client ID。点击「使用 GitHub 登录」，在 [GitHub 设备登录页](https://github.com/login/device) 只输入自己编辑器中显示的设备码，核对应用名称和授权范围后再批准。重启后自动恢复登录，有效的刷新令牌可用于续期。若授权已撤销，请重新登录。无需 Client Secret。

**维护者可选配置** — 如需使用自己的 OAuth App，请按下列步骤配置。读取顺序依次为环境变量、用户配置、程序旁的配置和内置 ID。

1. 打开 [GitHub Developer settings → OAuth Apps](https://github.com/settings/developers) 并创建新的 OAuth App。
2. 主页 URL 可填写 `https://github.com/sugisakiyome/GitHub-Pixel-Studio` 或你控制的其他地址。
3. 授权回调 URL 填写 `http://127.0.0.1:8090/oauth/callback`。设备码流程不会跳转到该地址，但 GitHub 仍要求填写回调值。
4. 为该 OAuth App 启用 **Device Flow**。
5. 复制 **Client ID**。不要把 client secret 写入应用、环境文件或仓库。

可通过以下任一方式提供 client ID：

- 启动桌面版前设置 `GITHUB_PIXEL_STUDIO_CLIENT_ID`。
- 将 `desktop/oauth.example.json` 复制为桌面程序旁的 `oauth.json`，或复制到用户配置目录 `github-pixel-studio/oauth.json`，并把占位符替换为你的 client ID。

应用会请求 `repo` 与 `read:user` 权限，以便读取已登录账户的贡献日历、创建仓库并推送。你在 [https://github.com/login/device](https://github.com/login/device) 批准设备码后，Windows 将会话保存到凭据管理器。其他桌面平台使用用户配置目录中仅所有者可读写的文件。在共享设备上使用完毕后请退出登录。令牌不会写入工程 JSON、日志或 Git 远程地址。

#### 软件内发布流程

1. 使用 GitHub 登录。这是桌面版唯一的登录方式。
2. 获取贡献数据，核对计划并确认生成。
3. 生成已校验的提交历史。
4. 创建新仓库，或选择你拥有的现有仓库。
5. 确认界面显示的 `https://github.com/<login>/<repo>` 目标和 `main` 分支后再推送。应用不会强制推送。

便携版浏览器流程仍然可用，并继续使用 GitHub CLI 或 `GITHUB_TOKEN` / `GH_TOKEN`。

查看[中文 README](../README.zh-CN.md)了解从作品到 GitHub 的完整流程，或通过[常见问题与排障](troubleshooting.md#简体中文)解决启动、认证和导出问题。
