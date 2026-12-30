# Troubleshooting / 常见问题与排障

[English](#english) · [简体中文](#简体中文)

## English

### The browser did not open or the terminal closed immediately

Confirm that you extracted the Windows x64 portable archive. Open PowerShell in the extracted directory and run:

```powershell
.\GitHub-Pixel-Studio.exe --check
.\GitHub-Pixel-Studio.exe --no-open
```

Read the diagnostics and open the URL printed by the second command manually. Keep that terminal open. If the server cannot start, the terminal output identifies the startup error. If the page opens but is blank, reload it in an up-to-date browser.

### Port 8090 is busy, or my saved drawing is missing

The default URL is `http://127.0.0.1:8090`. The portable app reuses another running studio on that address or selects a free port when another program is occupying it. The actual address is printed in the terminal. To choose a preferred port explicitly:

```powershell
.\GitHub-Pixel-Studio.exe --addr 127.0.0.1:8091
```

The browser associates saved drawings with the exact origin (scheme, hostname and port). Changing `8090` to `8091`, or `127.0.0.1` to `localhost`, opens a different origin with separate storage. If possible, reopen the previous origin, export the project JSON, and import it at the current address.

### Desktop GitHub sign-in does not start

The desktop app signs in only with GitHub device flow. The built-in app is **Pixel Studio for GitHub**. If sign-in fails, check for an outdated override in `GITHUB_PIXEL_STUDIO_CLIENT_ID` or `oauth.json` as described in [installation](installation.md#desktop-app). The app never ships a client secret. After you start sign-in, enter the displayed code at `https://github.com/login/device`. If the code expires, start sign-in again. Earlier builds may require one more sign-in after upgrading. The desktop app restores saved sessions and attempts renewal. Retry after reconnecting if offline. If authorization has been revoked, sign in again.

### Desktop push is refused

After a network failure, Studio retries Git using the Windows loopback HTTP proxy when configured. If Git still cannot connect, it checks the remote through the GitHub API. The URL and token stay separate. A successful retry shows the transport used. If repository creation succeeded but the push failed, leave **Create a new repository** unchecked and select that same repository.

GitHub [cannot create the first reference of an empty repository through the Git database API](https://docs.github.com/en/rest/git/refs#create-a-reference). Restore Git connectivity for the first push. Do not initialize a README or add a placeholder commit. The API fallback verifies every tree and commit before publishing and can take considerably longer for large plans. Check the remote before retrying a timed-out operation.

Publishing requires a fresh contribution snapshot, a newly generated history, a repository owned by the signed-in account, the `main` branch, and an explicit confirmation of the target shown in the window. The app does not force-push. If the remote already contains unrelated commits, create a new empty repository instead of rewriting history.

### GitHub data is unavailable

The editor works offline. Fetching real contribution data requires internet access and a GitHub credential. If GitHub CLI is installed, check the login and account:

```powershell
gh auth status
```

If necessary, run `gh auth login` and restart the studio. The portable app automatically checks for an existing GitHub CLI credential. Ensure the program was started without `--no-gh` if you want to use that login. Alternatively, use `GITHUB_TOKEN` or `GH_TOKEN` in the environment from which the app is launched. Credentials are processed locally in the backend.

If the browser was opened by `trunk serve` during source development, use the local backend's URL for GitHub operations. If the API reports that the token was rejected, reauthenticate. For rate-limit or temporary network errors, wait and fetch again.

### The commit plan is out of date or exceeds limits

Fetch contributions again and review the recomputed plan if the snapshot is older than 15 minutes or has changed since confirmation. The default budget is 100 commits per day and 5,000 total, with hard maximums of 1,000 per day and 20,000 total. If the plan exceeds these limits, adjust the design or count thresholds and review the dates again.

Future dates cannot be generated. The configured author time and UTC offset must also produce valid historical timestamps. Choose a past date or adjust the author time and confirm the plan again.

### Git bundle generation or download fails

Ensure Git 2.28 or newer is installed and available to the executable:

```powershell
git --version
.\GitHub-Pixel-Studio.exe --check
```

After installing Git, restart the studio from a terminal or launch it again to pick up the updated `PATH`. Confirm the author name, GitHub-linked email, commit message and timezone in the generation dialog. Check the backend terminal for a specific generation or verification error. A verified bundle can be cloned locally with:

```powershell
git clone .\pixel-studio-artwork.bundle pixel-artwork
cd pixel-artwork
git fsck --full
git log --format='%h %aI %an <%ae> %s'
```

### Published commits do not appear as expected on GitHub

Inspect the cloned bundle to make sure the author email and author date match your plan. Your author email must be associated with your GitHub account, the repository must meet GitHub's contribution requirements, and the commits should be reachable from its default branch. Allow time for the contribution calendar to update.

Existing contributions remain in the graph. GitHub's own contribution aggregation and color scaling can change the result from the forecast. [GitHub contribution rules](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile)

### Source build reports missing frontend assets

The default Cargo backend build serves the frontend directory. From the source repository root, build the editor before launching the backend or compiling with the `portable` feature:

```powershell
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

The `--dist <path>` argument can point to a different directory that contains a built `index.html` and associated assets. See [installation](installation.md#english) for full source and portable instructions.

### Stop the studio

Press `Ctrl+C` in the server's terminal or close that terminal window. Closing the browser tab leaves the local server running. If you launched another copy that reused the existing server, stop the original server terminal.

## 简体中文

### 浏览器没有打开，或终端闪退

确认 Windows x64 便携包已经完整解压。在解压后的目录打开 PowerShell，然后运行：

```powershell
.\GitHub-Pixel-Studio.exe --check
.\GitHub-Pixel-Studio.exe --no-open
```

先查看诊断信息，再手动打开第二条命令显示的网址。保持服务终端打开。如果服务无法启动，终端会显示具体问题。如果网页已经打开但画面空白，可以使用新版浏览器重新加载页面。

### 8090 端口被占用，或者之前保存的作品消失了

默认地址为 `http://127.0.0.1:8090`。便携版会复用已在该地址运行的 Studio 实例。如果端口被其他程序占用，便携版会选择空闲端口。实际网址会显示在终端中。也可以手动选择首选端口：

```powershell
.\GitHub-Pixel-Studio.exe --addr 127.0.0.1:8091
```

浏览器的本地存储与当前站点的协议、主机名和端口绑定。将 `8090` 改为 `8091`，或将 `127.0.0.1` 改为 `localhost`，均会访问另一份独立的本地存储。如果可以访问原来的地址，请先导出项目 JSON，再在新地址导入。

### 桌面版无法开始 GitHub 登录

桌面版仅通过 GitHub 设备码流程登录。内置应用名为 **Pixel Studio for GitHub**。登录失败时，请按[安装说明](installation.md#桌面版)检查是否有旧配置覆盖内置值，重点检查  `GITHUB_PIXEL_STUDIO_CLIENT_ID` 或 `oauth.json`。应用不会内置 client secret。开始登录后，请在 `https://github.com/login/device` 输入界面显示的代码。如果设备码过期，请重新开始登录。从旧版升级后可能需要重新登录一次。新版会恢复已保存的会话并尝试自动续期。断网时请恢复网络后重试。授权被撤销后需要重新登录。

### 桌面版拒绝推送

网络连接失败时，应用会重试 Git。Windows 已配置本机 HTTP 代理时，重试会使用该代理。仍无法连接时，应用会通过 GitHub API 核对远端并尝试发布。成功后会显示实际使用的方式。若建仓成功但推送失败，请取消勾选「创建新仓库」，选择同一个已有仓库重试。

GitHub [不允许通过 Git 数据库 API 在空仓库创建首个分支](https://docs.github.com/en/rest/git/refs#create-a-reference)。首次推送需要恢复 Git 网络连接。请勿初始化 README 或额外创建占位提交。API 逐个校验目录树和提交，大型计划耗时较长。若网络中断，请先检查远端再重试。

发布需要未过期的贡献快照、刚刚生成的历史、当前登录账户拥有的仓库、`main` 分支，以及对窗口中所示目标的明确确认。应用不会强制推送。如果远程仓库已有无关提交，请新建空仓库，不要改写历史。

### 无法获取 GitHub 贡献数据

编辑器可以离线使用，读取真实贡献数据需要联网和 GitHub 凭证。如果已经安装 GitHub CLI，可以检查登录状态和账户：

```powershell
gh auth status
```

如果尚未登录，请执行 `gh auth login` 后重启 Studio。便携版会自动检查已有的 GitHub CLI 凭证。需要使用该凭证时，请确认启动参数中没有 `--no-gh`。也可以通过启动程序的环境变量 `GITHUB_TOKEN` 或 `GH_TOKEN` 提供凭证，凭证由本地后端处理。

源代码开发时，如果浏览器通过 `trunk serve` 打开，请切换到本地后端的网址进行 GitHub 操作。若 API 提示凭证被拒绝，请重新登录。遇到 API 限流或临时网络故障时，请稍后再次获取。

### Commit Plan 已过期或超出数量限制

如果贡献快照超过 15 分钟，或自上次确认后发生变化，请重新获取贡献数据并查看重新生成的计划。默认限制为每天 100 次、总计 5,000 次提交，硬性上限为每天 1,000 次、总计 20,000 次。超过限制时，可以调整画面或提交数量阈值，再次核对日期。

未来的提交日期无法生成。设置的 Author 时间和 UTC 偏移量也必须对应合理的历史时间戳，请改用已过去的日期或调整时间后重新确认。

### Git Bundle 生成或下载失败

确保已经安装 Git 2.28 或更高版本，并且程序可以调用 Git：

```powershell
git --version
.\GitHub-Pixel-Studio.exe --check
```

安装 Git 后，请重新启动 Studio，使程序读取更新后的 `PATH`。确认生成窗口中的作者姓名、关联 GitHub 的邮箱、提交信息及时间与时区。后端终端会记录具体的生成或验证错误。下载成功的 Bundle 可以在本地克隆并检查：

```powershell
git clone .\pixel-studio-artwork.bundle pixel-artwork
cd pixel-artwork
git fsck --full
git log --format='%h %aI %an <%ae> %s'
```

### 发布后 GitHub 贡献图效果与预览不同

检查克隆后的仓库，确认作者邮箱和提交日期符合计划。作者邮箱须与当前 GitHub 账户关联，仓库应符合 GitHub 的贡献统计要求，并确保提交历史位于其默认分支。贡献图更新可能需要一定时间。

已有贡献会继续显示在 GitHub 贡献图中，GitHub 的贡献统计和颜色分级也可能使实际效果与预测有所差异。[GitHub 贡献统计规则](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile)

### 源代码构建提示缺少前端资源

默认的 Cargo 后端构建需要提供已构建的前端目录。启动后端或编译 `portable` 特性前，请先在源代码仓库根目录执行：

```powershell
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

`--dist <path>` 参数可以指向另一个包含构建后 `index.html` 和相关资源的前端目录。完整的源码构建和便携版使用方法请查看[安装说明](installation.md#简体中文)。

### 停止 Studio

在服务终端按 `Ctrl+C`，或关闭该终端窗口。只关闭浏览器标签页时，本地服务仍会运行。如果启动时复用了其他实例，请在原始服务终端中停止该实例。
