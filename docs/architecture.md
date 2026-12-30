# GitHub Pixel Studio — Phase 0 架构设计与调研

状态：Phase 0 架构已确认。Phase 1 核心编辑器与 Phase 2 图片处理、文字生成及模板库已实现并通过原生、WASM、Trunk Release 和浏览器验收。

## 1. 环境与证据

项目目录初始仅包含 work 与 outputs，没有现有业务代码。已克隆 GitGreen 到 work/gitgreen，审查版本 0.5.1、提交 e05839004f0df5b681c00291765e2f502dd45d77，阅读 README、package.json、src/gitgreen.ts、src/patterns.ts。环境已有 Git 2.51、Rust/Cargo 1.100.1、gh 2.106.1；Trunk 和 wasm32-unknown-unknown 目标尚未安装。gh 登录状态检查因 API DNS 不可达而失败，不能据此确定凭据本身无效。此次没有访问真实账户贡献数据或向 GitHub 写入任何内容。

## 2. GitGreen 源码分析

源码是两份 TypeScript 文件，Node >=22.2 运行，Bun 打包为 dist/gitgreen.mjs，调用 gh 和 git 子进程。没有独立 Web 服务、前端框架或数据库。

- patterns.ts: `levels()` 返回 `(x,y) => level` 的纯函数。16 种模式基于公式、5×7 位图或重复 sprite；文字会转为大写，支持 A-Z、数字和空格，按完整周居中，必要时缩小间距；随机模式用固定种子。
- gitgreen.ts: `calendar()` 通过 `gh api graphql` 查询 viewer 的 login、databaseId、weeks.contributionDays.date/count，使用 API 默认时间窗口；`canvasCounts()` fetch origin main，读取 FETCH_HEAD 的作者日期并按 UTC 统计既有画布历史。
- `plan()` 将每周展开为格子，估计原贡献 `other=max(0,count-mine)`，B=max(1,other 的最大值)，max 模式 top=B，其他模式 top=4B+4。目标数组为 [0,1,ceil(.375top),ceil(.625top),top]，新增量为 max(0,target-other)。若任一天画布历史数大于 API 总数便中止。
- `png()` 自己构造 PNG、压缩像素、生成 CRC。当前与预测贡献分别用 busiest 和 top 进行四阶近似着色，提供纵向对照预览。
- `paint()` 重新调用计划，创建或打开指定目录仓库，使用 login/id 构造 noreply 邮箱；按日期排序，用 UTC 中午加秒数生成 author/committer 时间，每个提交修改 canvas.txt。删除 main 引用之后 `git fast-import --force` 并 `reset --hard main`。CLI 不自动 push；README 示例要求用户手动建仓再强推。它依赖相同计划、相同作者和稳定输入来得到相同提交。

### 可借鉴与改进

| 可借鉴 | Studio 设计 |
|---|---|
| 纯图案函数、固定种子 | 独立图案和像素算法，可测试可复现 |
| 计划与实际写入分离 | 不可变计划、预算、确认与执行绑定；不重算后静默执行 |
| 快速导入、显式作者时间 | 流式 fast-import，严格校验输入与输出 |
| 独立画布仓库、手动推送 | 只生成全新临时仓库，产物导出，禁止覆盖用户仓库 |
| 前后预览 | 编辑目标、API 实际值、模型预测三视图 |

已发现的问题：

1. `plan()` 使用 `y=7-w.length+i` 对所有短周定位，仅适合缺少前几天的首周；短末周若只含周日到周二会错误映射为第 4–6 行。应通过真实日期求星期。
2. `top` 是经验缩放，GraphQL 本身没有在其查询中返回实际颜色或等级；预测颜色不能视为 GitHub 保证。尤其高活跃度账号可能需要数万提交。
3. 直接减去远端全部提交数隐含了每个提交都计入贡献、属于当前作者和已更新等假设；仅当 mine>count 时才发现部分异常，其他竞态可能漏检。
4. 现有目录可被删除 main 引用并硬重置；失败可能留下损坏状态。没有强制总量上限，完整导入流占用内存，paint 会重新计划，可能与用户已读预览不同。
5. UTC 中午并不能保证全球所有地方都是同一日（例如 UTC+14）。每秒递增也必须保证不跨日。应显式定义日期与 offset，并验证生成的作者日期。
6. 当前模式几乎只使用 1–4 级；没有可交互编辑、图片转换、图层、任意年份、明确无效格子或自动化测试入口。

源码依据：[GitGreen 固定版本](https://github.com/aklo360/gitgreen/tree/e05839004f0df5b681c00291765e2f502dd45d77)，[gitgreen.ts](https://github.com/aklo360/gitgreen/blob/e05839004f0df5b681c00291765e2f502dd45d77/src/gitgreen.ts)，[patterns.ts](https://github.com/aklo360/gitgreen/blob/e05839004f0df5b681c00291765e2f502dd45d77/src/patterns.ts)。独立实现，保留来源说明；若今后采用任何 MIT 源码或字形，应保留原版权及许可文本。

## 3. 日期与 GitHub 规则

使用公历 NaiveDate 表达日期。画布 7 行，周日为 0。范围含起止日期，令 anchor 为 start 当天或之前最近一个周日。对有效日期 d，n=(d-anchor).num_days，x=n/7，y=n%7；逆映射 d=anchor+7x+y 天，超出范围返回 None。列数为 floor((end-anchor)/7)+1。使用 checked arithmetic；不能写入无效格。普通年可能 53 列，闰年若周六开始则 54 列（例如 2028）。最近 52 周定义为以今天结尾的 364 个自然日，可横跨 53 个周列。当前年编辑含未来日期，但计划将未来日标记不可生成。模拟图使用独立 52×7 网格，无真实日期直到用户绑定范围。范围切换明确选择按日期保留或按坐标迁移，超范围数据提示，作为一次可撤销操作。

GitHub 文档确认贡献与账户关联邮箱、独立仓库、默认分支或项目站点 gh-pages 等资格有关；用户自有独立仓库满足关系条件。作者日期决定个人主页的提交日期，提交时区参与计算。隐私贡献取决于可见性及授权。创建仓库、PR、Issue 等也是贡献事件；不能把全部 contributionCount 等同于 commit 数。已有贡献不能靠新增提交减少。刷新可能延迟至 24 小时；改写历史后旧贡献可能暂时保留。

GraphQL 提供 `contributionCalendar.weeks.contributionDays` 的 date、weekday、contributionCount、contributionLevel、color 字段和 calendar colors/totalContributions。等级取相对值；没有公开承诺的固定阈值。API 读取值用于真实预览，不依据 RGB 反推计数。模型输出必须标为估计。来源：[统计条件](https://docs.github.com/en/account-and-profile/reference/profile-contributions-reference)、[缺失贡献排查](https://docs.github.com/en/account-and-profile/how-tos/contribution-settings/troubleshooting-missing-contributions)、[GraphQL Users schema](https://docs.github.com/en/graphql/reference/users)。

## 4. 最终架构与职责

```text
github-pixel-studio/
  Cargo.toml                 # Workspace, 共享依赖配置
  frontend/                  # Leptos CSR / WASM
  backend/                   # Axum / Tokio，仅 Phase 3+ 接入
  crates/pixel-core/          # PixelArt、编辑事务、字形/模板、图层
  crates/contribution-core/   # 日历、映射、快照、等级模型、计划
  crates/image-processing/    # 解码、采样、量化、抖动
  crates/git-generator/       # 原生 Git 导入与验证
  docs/                      # 架构决策、实验、里程碑
```

依赖方向：frontend → pixel-core、contribution-core、image-processing；backend → contribution-core、git-generator；image-processing → pixel-core；contribution-core → pixel-core；git-generator → contribution-core。核心不依赖浏览器、HTTP 或 GitHub SDK。Git CLI 只存在于原生 crate。日期和计划结构共享 Serde；HTTP DTO 由 backend 使用共享类型包装，初期不另外创建微型 crate。

技术决策：Leptos CSR + Trunk，WASM 内编辑。约 378 个格子，选择 SVG 作为编辑与预览基础（清晰格边、语义化日期提示、低成本 DOM），以浏览器基准决定是否切换 Canvas；通过 SVG 坐标逆变换实现缩放/平移。无需 SSR、水合或 Electron。使用原生 CSS、web-sys Pointer Events；Chrono NaiveDate、Serde/serde_json、thiserror；image 仅开启 PNG/JPEG/WebP 解码；Axum/Tokio + reqwest Rustls 负责 HTTP/GraphQL。使用 GraphQL 固定查询与变量及类型化响应，避免引入大型客户端。Git 通过 std::process/Tokio process + tempfile + git CLI；优先 fast-import、git bundle，依据实际依赖发布状况在各阶段固定版本并提交 Cargo.lock。文档依据：[Leptos CSR](https://book.leptos.dev/csr_wrapping_up.html)、[Git fast-import](https://git-scm.com/docs/git-fast-import)。

### 核心接口草案（待确认）

```rust
#[repr(u8)]
pub enum Level { Empty = 0, Low = 1, Medium = 2, High = 3, Max = 4 }
pub struct PixelArt { width: usize, height: usize, pixels: Vec<Level> }
pub struct DateRange { start: NaiveDate, end: NaiveDate }
pub struct CalendarGrid { /* anchor, range, width */ }
pub struct ContributionDay { date: NaiveDate, count: u32, level: Level, color: String }
pub struct PlanDay { date: NaiveDate, baseline: u32, target: Level, add: u32, predicted: Level }
```

PixelArt 行优先 index=y*width+x；私有字段，构造和反序列化验证宽高、乘法溢出、长度与级别 0–4。序列化采用数值等级；项目格式包含 schemaVersion、范围、图层和活动层。图层用 Option<Level> 表示透明，级别 0 是明确空贡献像素，合成输出独立 PixelArt；单画布默认单层，后续支持新增、删除、排序、显隐、命名。CalendarGrid 使用独立 mask 区分无效单元和 0 级。编辑命令以差量或小画布快照实现，笔划从 down 到 up 为一个 Undo 事务，取消恢复，redo 在新编辑时清除，历史内存限 100 次操作初始值。

## 5. UI 与 Phase 1 工作包

布局采用深色专业编辑器，顶部文档/年月范围/撤销重做/保存，左侧紧凑工具栏，中部放大网格带周次和月标签，右侧五级颜色、工具属性、图层，底部原比例 GitHub 风格预览及图例，状态栏显示日期、坐标、等级。空画布无需登录即可工作。键盘快捷键 P/E/F/I/L/R/C、Ctrl/Cmd+Z、Shift+Ctrl/Cmd+Z、Space+Drag；鼠标滚轮围绕光标缩放；触摸单指绘制、双指缩放/平移并取消未提交笔划。狭窄屏幕以折叠面板和横向画布滚动适配。编辑数据与视图缩放独立，预览使用同一合成画布。

| 工作包 | 验收标准 |
|---|---|
| 1.1 工程底座 | Workspace、pixel-core/contribution-core/frontend、WASM 编译及 Trunk 启动，固定工具链、CI 基础检查 |
| 1.2 类型和日历 | 0–4 不变量检查；普通/闰年/54 列/跨年/滚动范围/逆映射测试；模拟与未来格区分 |
| 1.3 工具内核 | Pencil、Eraser、Flood Fill (4 邻域)、Picker、Bresenham 线、矩形、整数椭圆/圆；边界裁剪；单笔划跨格连线；清空、撤销/重做 |
| 1.4 编辑 UI | Pointer capture、触摸取消、缩放/平移；拖拽形状即时预览、日期悬停、键盘操作，图层管理 |
| 1.5 同步预览 | 所有编辑、撤销、图层显隐和年份切换即时更新；无效格不可绘制；设计预览与编辑像素逐格一致 |
| 1.6 本地持久化 | localStorage 版本化 JSON 自动保存及错误反馈，JSON 导入导出；非法或未知版本安全拒绝；刷新恢复，保存失败保留内存数据 |
| 1.7 测试与验收 | cargo fmt/check/clippy/test、wasm target build、Trunk release build；浏览器验证鼠标/触摸、连续笔划、年份切换、恢复与预览；更新进度 |

Phase 1 不需要后端部署、GitHub token 或 Git 写历史。目标是完整绘制、保存和预览一张贡献图。

## 6. 后续路线图

Phase 2：图片在客户端解码，限制上传字节和解码尺寸（初始 10 MiB、最大 16MP，可基准调整），先按用户选定 contain/cover 和缩放生成目标灰度网格，透明背景映射为 0，亮度/对比度/反相处理，再量化。Nearest Neighbor 是采样方式，Threshold、Ordered Bayer、Floyd–Steinberg 是量化/抖动方式，分两组设置。可调抖动强度、五级映射；错误扩散不越界、不穿越无效格。实时预览，应用时单事务。自制 5×7 大小写字形、数字和常见符号，间距及自动居中，溢出提示；自制心形、星、花、笑脸、动物、角色和几何模板。测试空/透明/纯色、1×1、巨大/损坏图片、奇数尺寸、重复确定性和掩码。

Phase 3：Axum 提供只读 GitHub 接口，使用 GraphQL variables 按登录名、时间范围查询；校验日期和星期字段，归一化缺失格、重复日期、GraphQL partial errors。实际快照包含获取时间、scope/可见性、日期总量及等级。接入方式优先个人 token 或 OAuth 只读最小权限，token 仅服务端短期会话，避免本地存储、日志泄漏，生产部署采用 HTTPS；后端设置超时、限流、错误分类、缓存同一授权用户的查询，任意 username 不得借用其他人授权泄漏私有信息。明确测试 from/to 的时区及最大跨度；默认一日不缺失的闭区间映射通过客户端校验。

计划器：目标设计、API 基线、预测三者分开。LevelModel 初版提供固定可配置 count 目标和基于 observed count/level 的相对阈值拟合，GitGreen 等分模型仅可选参考。每个日期 add=max(0,target_count-baseline)，再用整幅预测计数重新估算相对等级（迭代按预算停止）；目标为 0 且基线>0、不可生成日期、阈值无法拟合、预算不足等均逐日标记，显示预计匹配率、总量及用户可解释的差值。禁止对已有仓库历史做减法式重写。默认总量上限建议 5,000、每日上限 100，部署硬上限建议 20,000；超限则拒绝生成，可调整设计/降低模型强度后重新计划，不静默截断。使用 u64 checked sum。确认对象绑定计划 ID/hash、基线时间、完整作者信息、时区、消息、预算及设计，任何修改使确认失效；空计划不给生成入口。待验证后根据实际数据调整阈值和默认预算。

Phase 4：编辑器将确认绑定至完整计划和作者参数。POST /api/git/generate 接收确认后的请求，后端依据最近一次认证快照重建计划并逐字段比对，快照超过 15 分钟或跨过查询日期边界时要求刷新。服务端通过信号量限制同时仅有一个生成任务。git-generator 在随机临时目录中执行 git init，隔离继承的 Git 配置，以 UTF-8 字节长度流式导入提交，每个日期从所选本地整点开始逐秒递增，单条 Git 命令限时 120 秒。生成后执行 fsck、逐条核对提交数和作者、提交者、偏移时间及消息，验证含 main 和 HEAD 的 Bundle，随后清理临时目录。计划 JSON 可单独下载。用户离线克隆并自行推送到新仓库。作者邮箱归属由用户核对。

Phase 5：响应式及移动端交互、性能 profiling、可访问性、错误恢复、跨平台 CI、完整 README、部署文档、开源许可证（建议 MIT，待确认）、安全与隐私说明、版本发布。CI 增加 fmt/clippy/native tests/wasm build/browser tests/Git generator integration；外部 API 的定期只读实验可选且避免默认需要凭据。

### Phase 5 已落地的设计

编辑器、实时预览和 GitHub 面板共享同一份响应式合成画布与日历。关闭 GitHub 面板时释放三张对比图，并暂停计划计算。重开后使用当前设计重新计算，生成确认随关闭失效。窄屏布局把生成器入口、图层和导出控件换行排列，日期表与长命令在各自容器内滚动。

浏览器回归测试使用仅在 Rust 测试中构建的 Axum 路由，日历由固定的 2024 闰年样本提供。它复用生产导出处理器、临时 Git 仓库和 Trunk 发布包。在一次性 Chrome 配置中完成绘制与确认，离线克隆下载的 Bundle 后逐条验证分支、邮箱和提交时间，最后导入首页示例工程并验证图层。测试服务只监听随机本地端口，无需真实 GitHub 凭据。

### Phase 6 便携启动

默认开发构建由 Axum 读取 `frontend/dist`。启用 `portable` 时，后端构建脚本把 Trunk 生成的 HTML、WASM、脚本、样式和图标嵌入程序。带内容指纹的静态文件可长期缓存，入口文档每次重新验证。两种构建共用同一组本机 API、计划校验和 Git 导出逻辑。

Windows x64 便携版启动后在默认浏览器中打开本机页面。默认端口依次尝试 8090、18090 和系统分配的端口。若已识别到运行中的 Studio，则打开现有实例。显式传入地址时只绑定该回环地址。浏览器按来源存储草稿和偏好，换端口前应导出工程。

`GET /api/github/status` 返回产品名、版本、便携构建标志、Git 版本和凭据配置状态。凭据是否有效由实际日历查询确认。无凭据时可本地编辑，无可用 Git 时可在配置凭据后读取日历和规划提交。生成仓库要求 Git 2.28 或更高版本。

## 7. 待实验与风险控制

| 风险 | 验证方案及阶段 |
|---|---|
| GitHub 等级算法未公开、极端值影响全局颜色 | Phase 3 记录同一范围真实 count/level/color，检验 max、分位数、分段模型，留出样本、报告匹配率，无法确定时标记未知。API 是实际等级真值。 |
| 时区、末周、跨年、未来时间与查询边界 | Phase 1 对 2024/2028/2023、单日、两端短周、年底、364 天做双向测试；Phase 3 在授权后查询范围端点和 weekday；Phase 4 验证 +14/-12、UTC 日边界的本地日志并进行少量真实试验。 |
| 归属和分支、邮箱、私有贡献可见性 | Phase 4 在用户另外授权的小型测试仓库中比较已关联邮件、未关联测试邮件、默认及非默认分支的 1–2 个提交，含 repo create 对当日增量的干扰，轮询前后 API（0/15/60 分钟/24h），记录范围与日期；不需要大规模写入。 |
| 推送后异步统计及历史重写残留 | 仓库始终独立，展示读取时间与刷新状态，避免自动重复执行；实验仅在授权测试仓库执行，记录最终结果。 |
| WASM 编译与浏览器性能 | Phase 1 安装目标/Trunk 并测构建，测试移动端 SVG 指针捕获；Phase 2 测图片内存和交互延迟，必要时 worker。 |
| 超量提交、资源占用、请求伪造 | 总量/单日/并发限制、明确确认、隔离原生生成、阶段 4 验证取消和磁盘/进程失败。 |

Phase 3 已通过授权凭据完成真实 GitHub 只读观测，验证了完整闰年、当前年度及短日期范围的边界、星期、贡献总数和可拟合颜色等级。写入试验需用户事先单独授权并在独立仓库进行。官方规则与 Git 本地实验不能替代服务端颜色模型验证。

## 8. 确认门槛

### 桌面端与托管端的发布边界

Tauri 2 与浏览器共用 Axum 库和同一套 Leptos 编辑器。桌面端固定监听回环地址，通过专用构造器注册账号、仓库、生成预览和推送路由。浏览器、演示和自托管模式仅提供贡献日历和 Git Bundle 导出。Docker 模式允许外部绑定，反向代理需要保留带端口的原始 Host。桌面发布先确认计划，再核对仓库和分支并独立确认推送。

桌面构建通过后端的 `embed` 特性打包一次压缩后的静态资源，Tauri 窗口加载本地服务。桌面配置与各 crate 的版本由工作区版本脚本同步校验。

CSR+SVG、纯 Rust Core、mask 日期映射、显式估算等级、只生成新仓库及预算确认策略已经确认。Phase 0 完成调研和架构设计。Phase 1 实现 Cargo Workspace、pixel-core、contribution-core 与 Leptos 客户端编辑器。Phase 2 增加独立 image-processing crate 和 pixel-core 的位图文字/图案模块，三个生成器通过统一 PixelArt 类型及单次历史事务插入新顶层。图片预览与处理在 WASM 内完成，项目文件沿用版本 1，保存生成后的贡献等级和图层。Phase 3 已实现真实贡献数据与 Commit Plan，并通过真实只读 API 实验。Phase 4 已实现独立 Git 历史生成和仓库导出。实际验证结果记录于 progress.md。

## 桌面版贡献合成和发布重试

计划中的 `blend` 缺省为 `Target`，按日期补齐像素所需的最小数量。`Additive` 将像素对应的数量作为增量，保留原始贡献。相对估算只缩放预测色阶，不循环放大增量。预算、快照、日期和确认校验在两种模式下保持一致。变更计划后必须重新生成并确认。

发布使用同一份已验证的 bundle。网络错误会触发一次 Git 重试，Windows 优先使用系统为 GitHub 选定的本机 HTTP 代理。两次传输都失败后，通过 GitHub REST API 核对 main。若远端已是本地末次提交则直接完成。若远端是本地历史的前缀则补齐其余对象，若仓库已有其他分支但缺少 main 则尝试创建 main。每个 Git 树和提交的 SHA 必须与本地一致，最后才会非强制地更新引用并回读。空仓库、无关历史、权限或校验错误会停止操作。不会通过追加占位提交、关闭证书检查或强推改变结果。
