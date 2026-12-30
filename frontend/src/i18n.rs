use chrono::Datelike;
use leptos::prelude::*;

const STORAGE_KEY: &str = "github-pixel-studio.language.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Chinese,
    Japanese,
    French,
    Russian,
}

impl Language {
    pub const ALL: [Self; 5] = [
        Self::Chinese,
        Self::English,
        Self::Japanese,
        Self::French,
        Self::Russian,
    ];
    pub const fn code(self) -> &'static str {
        match self {
            Self::Chinese => "zh-CN",
            Self::English => "en",
            Self::Japanese => "ja",
            Self::French => "fr",
            Self::Russian => "ru",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Chinese => "简体中文",
            Self::English => "English",
            Self::Japanese => "日本語",
            Self::French => "Français",
            Self::Russian => "Русский",
        }
    }
    fn parse(code: &str) -> Self {
        match code {
            "zh-CN" => Self::Chinese,
            "ja" => Self::Japanese,
            "fr" => Self::French,
            "ru" => Self::Russian,
            _ => Self::English,
        }
    }
}

pub fn load() -> Language {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten())
        .map(|code| Language::parse(&code))
        .unwrap_or_default()
}

pub fn save(language: Language) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(STORAGE_KEY, language.code());
    }
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        let _ = document
            .document_element()
            .map(|root| root.set_attribute("lang", language.code()));
    }
}

pub fn tr(language: Language, key: &str) -> String {
    if language == Language::English {
        return key.to_owned();
    }
    if let Some(detail) = key.strip_prefix("Invalid project: ") {
        return format!("{} {detail}", tr(language, "Invalid project:"));
    }
    if let Some(detail) = key.strip_prefix("Saved project could not be loaded: ") {
        return format!(
            "{} {detail}",
            tr(language, "Saved project could not be loaded:")
        );
    }
    if let Some(tool) = key.strip_suffix(" tool") {
        return format!("{} {}", tr(language, tool), tr(language, "tool"));
    }
    if let Some(index) = key.strip_prefix("Layer ")
        && index.parse::<usize>().is_ok()
    {
        return format!("{} {index}", tr(language, "Layer"));
    }
    const EXTRA: &[(&str, &str, &str, &str, &str)] = &[
        (
            "Local environment",
            "本地环境",
            "ローカル環境",
            "Environnement local",
            "Локальная среда",
        ),
        (
            "Check environment again",
            "重新检测环境",
            "環境を再確認",
            "Vérifier à nouveau l’environnement",
            "Повторить проверку среды",
        ),
        ("Check again", "重新检测", "再確認", "Vérifier", "Проверить"),
        (
            "Checking local environment…",
            "正在检测本地环境…",
            "ローカル環境を確認中…",
            "Vérification de l’environnement local…",
            "Проверка локальной среды…",
        ),
        (
            "Local server unavailable. You can continue editing artwork offline.",
            "本地服务不可用。仍可离线编辑作品。",
            "ローカルサーバーに接続できません。オフラインで作品の編集を続けられます。",
            "Serveur local indisponible. Vous pouvez continuer à modifier votre création hors ligne.",
            "Локальный сервер недоступен. Вы можете продолжить редактирование рисунка офлайн.",
        ),
        (
            "Portable app",
            "便携应用",
            "ポータブルアプリ",
            "Application portable",
            "Портативное приложение",
        ),
        (
            "Local server",
            "本地服务",
            "ローカルサーバー",
            "Serveur local",
            "Локальный сервер",
        ),
        (
            "GitHub credential configured",
            "已配置 GitHub 凭据",
            "GitHub 認証情報を設定済み",
            "Identifiants GitHub configurés",
            "Учётные данные GitHub настроены",
        ),
        (
            "GitHub sign-in required",
            "需要登录 GitHub",
            "GitHub へのログインが必要です",
            "Connexion à GitHub requise",
            "Требуется вход в GitHub",
        ),
        (
            "Git 2.28+ required for export",
            "导出需要 Git 2.28 或以上版本",
            "エクスポートには Git 2.28 以降が必要",
            "Git 2.28 ou ultérieur requis pour l’export",
            "Для экспорта нужен Git 2.28 или новее",
        ),
        (
            "Start sign-in, then enter the code shown here at github.com/login/device. Check Pixel Studio for GitHub before approving.",
            "点击登录，在 github.com/login/device 输入本窗口显示的设备码。核对应用为 Pixel Studio for GitHub 后再授权。",
            "ログインを開始し、ここに表示されるコードを github.com/login/device に入力します。承認前に Pixel Studio for GitHub を確認してください。",
            "Connectez-vous et saisissez le code affiché ici sur github.com/login/device. Vérifiez Pixel Studio for GitHub avant d’autoriser.",
            "Введите код из приложения на github.com/login/device. Проверьте название Pixel Studio for GitHub перед подтверждением.",
        ),
        (
            "Choose a year and draw in the editor. Fetch your calendar to compare the drawing with your GitHub activity. This only reads data.",
            "先在编辑器选好年份并绘图，再读取贡献日历。此步骤只读取数据，方便你对照原图。",
            "年を選び、絵を描いてからカレンダーを取得します。読み取りのみです。",
            "Choisissez une année, dessinez et chargez le calendrier en lecture seule.",
            "Выберите год, нарисуйте рисунок и загрузите календарь. Это только чтение.",
        ),
        (
            "Compare the three grids. Fill gaps adds only what is missing. Additive adds every painted pixel. Check the dates and totals below.",
            "对照三张图。覆盖只补差额，叠加会加上像素的全部数量。请核对下方每一天和总提交数。",
            "3つの図を比較します。補完は不足分のみ、加算は全量を追加します。日付と合計を確認してください。",
            "Comparez les trois grilles. Complétez les écarts ou ajoutez la valeur entière des pixels. Vérifiez les dates et le total.",
            "Сравните три графика. Можно добавить разницу или полное значение пикселя. Проверьте даты и сумму.",
        ),
        (
            "Use an email linked to GitHub. Review the time zone and confirm the plan. Generation stays on this device.",
            "填写 GitHub 账号关联的邮箱，核对时区和计划后确认生成。这一步只在本机创建历史。",
            "GitHub に登録したメールとタイムゾーンを確認します。履歴はローカルで生成されます。",
            "Utilisez une adresse liée à GitHub. Vérifiez le fuseau et le plan avant la génération locale.",
            "Укажите почту GitHub. Проверьте часовой пояс и план. История создаётся локально.",
        ),
        (
            "Choose a new or empty repository you own. Check visibility and the main branch, then confirm the push. For a retry, select the existing repository.",
            "选择自己名下的新仓库或空仓库。核对可见性和 main 分支后再确认推送。重试时选已有仓库。",
            "自分の新規または空のリポジトリを選び、公開範囲と main を確認します。再試行は既存のリポジトリで行います。",
            "Choisissez un dépôt neuf ou vide à vous. Vérifiez la visibilité et main avant l’envoi. En cas de reprise, choisissez le dépôt existant.",
            "Выберите свой новый или пустой репозиторий. Проверьте видимость и ветку main. При повторе выберите существующий репозиторий.",
        ),
        (
            "Skip guide",
            "跳过教程",
            "ガイドを閉じる",
            "Fermer le guide",
            "Скрыть гид",
        ),
        (
            "Show me where",
            "定位操作",
            "場所を表示",
            "Voir la commande",
            "Показать",
        ),
        (
            "Back to current step",
            "返回当前步骤",
            "現在の手順に戻る",
            "Étape actuelle",
            "Текущий шаг",
        ),
        (
            "Sign-out failed. Please retry.",
            "退出失败，请重试。",
            "ログアウトできません。再試行してください。",
            "Échec de déconnexion. Réessayez.",
            "Не удалось выйти. Повторите попытку.",
        ),
        (
            "Getting started",
            "快速上手",
            "はじめに",
            "Premiers pas",
            "Начало работы",
        ),
        (
            "Drawing and saving artwork work without Git or a GitHub account.",
            "绘制和保存作品无需 Git 或 GitHub 账户。",
            "Git や GitHub アカウントがなくても作品の描画と保存ができます。",
            "Vous pouvez dessiner et enregistrer vos créations sans Git ni compte GitHub.",
            "Рисовать и сохранять работы можно без Git и учётной записи GitHub.",
        ),
        (
            "To read your contributions, sign in with GitHub CLI (gh auth login) and launch the local app with --use-gh, or set GITHUB_TOKEN before launch.",
            "如需读取贡献数据，请使用 GitHub CLI 登录（gh auth login），然后以 --use-gh 启动本地应用，或在启动前设置 GITHUB_TOKEN。",
            "貢献データを取得するには、GitHub CLI（gh auth login）でログインし、--use-gh でローカルアプリを起動するか、起動前に GITHUB_TOKEN を設定してください。",
            "Pour lire vos contributions, connectez-vous via GitHub CLI (gh auth login), puis démarrez l’application locale avec --use-gh, ou définissez GITHUB_TOKEN avant le lancement.",
            "Для чтения вкладов войдите через GitHub CLI (gh auth login) и запустите локальное приложение с --use-gh либо задайте GITHUB_TOKEN перед запуском.",
        ),
        (
            "For repository export, install Git 2.28 or newer and restart GitHub Pixel Studio.",
            "若要导出仓库，请安装 Git 2.28 或以上版本并重新启动 GitHub Pixel Studio。",
            "リポジトリのエクスポートには Git 2.28 以降をインストールし、GitHub Pixel Studio を再起動してください。",
            "Pour exporter un dépôt, installez Git 2.28 ou une version ultérieure et redémarrez GitHub Pixel Studio.",
            "Для экспорта репозитория установите Git 2.28 или новее и перезапустите GitHub Pixel Studio.",
        ),
        (
            "Get GitHub CLI",
            "获取 GitHub CLI",
            "GitHub CLI を入手",
            "Télécharger GitHub CLI",
            "Скачать GitHub CLI",
        ),
        (
            "Get Git",
            "获取 Git",
            "Git を入手",
            "Télécharger Git",
            "Скачать Git",
        ),
        (
            "Start the local app to generate a repository.",
            "请启动本地应用以生成仓库。",
            "リポジトリを生成するにはローカルアプリを起動してください。",
            "Démarrez l’application locale pour générer un dépôt.",
            "Запустите локальное приложение для создания репозитория.",
        ),
        (
            "Install Git 2.28 or newer and restart GitHub Pixel Studio.",
            "请安装 Git 2.28 或以上版本并重新启动 GitHub Pixel Studio。",
            "Git 2.28 以降をインストールし、GitHub Pixel Studio を再起動してください。",
            "Installez Git 2.28 ou une version ultérieure et redémarrez GitHub Pixel Studio.",
            "Установите Git 2.28 или новее и перезапустите GitHub Pixel Studio.",
        ),
        (
            "Generate Git repository",
            "生成 Git 仓库",
            "Git リポジトリを生成",
            "Générer un dépôt Git",
            "Создать Git-репозиторий",
        ),
        (
            "Review the date distribution above. Generate a verified, standalone Git bundle locally, then clone and push it yourself.",
            "检查上方的日期分布。在本地生成经过验证的独立 Git bundle，然后自行克隆并推送。",
            "上の日付分布を確認してください。検証済みの単独 Git バンドルをローカルで生成し、自分でクローンしてプッシュします。",
            "Vérifiez la répartition des dates ci-dessus. Générez localement un bundle Git autonome vérifié, puis clonez-le et poussez-le vous-même.",
            "Проверьте распределение дат выше. Создайте локальный проверенный автономный Git bundle, затем клонируйте и отправьте его самостоятельно.",
        ),
        (
            "Author name",
            "作者姓名",
            "作成者名",
            "Nom de l’auteur",
            "Имя автора",
        ),
        (
            "Author email (linked to GitHub)",
            "作者邮箱（关联 GitHub）",
            "作成者のメールアドレス（GitHub に関連付け）",
            "E-mail de l’auteur (lié à GitHub)",
            "Электронная почта автора (связана с GitHub)",
        ),
        (
            "Commit message",
            "提交说明",
            "コミットメッセージ",
            "Message de commit",
            "Сообщение коммита",
        ),
        (
            "Local commit hour (0–23)",
            "本地提交时间（0–23 点）",
            "ローカルのコミット時刻（0～23 時）",
            "Heure locale du commit (0–23)",
            "Локальное время коммита (0–23)",
        ),
        (
            "UTC offset in minutes",
            "UTC 时差（分钟）",
            "UTC オフセット（分）",
            "Décalage UTC en minutes",
            "Смещение UTC в минутах",
        ),
        (
            "Use an email verified on your GitHub account, or its GitHub-provided private noreply email. UTC+08:00 is 480 minutes.",
            "请使用已在 GitHub 账户验证的邮箱，或 GitHub 提供的私密 noreply 邮箱。UTC+08:00 为 480 分钟。",
            "GitHub アカウントで認証済みのメールアドレス、または GitHub の非公開 noreply アドレスを使用してください。UTC+08:00 は 480 分です。",
            "Utilisez une adresse vérifiée sur votre compte GitHub ou l’adresse privée noreply fournie par GitHub. UTC+08:00 correspond à 480 minutes.",
            "Используйте адрес, подтверждённый в GitHub, или закрытый адрес noreply от GitHub. UTC+08:00 — это 480 минут.",
        ),
        (
            "I reviewed the plan, identity and commit times, and approve local generation.",
            "我已检查计划、身份信息和提交时间，并批准在本地生成。",
            "計画、本人情報、コミット時刻を確認し、ローカルでの生成を承認します。",
            "J’ai vérifié le plan, l’identité et les heures des commits, et j’autorise la génération locale.",
            "Я проверил план, данные автора и время коммитов и разрешаю локальное создание.",
        ),
        (
            "Generate and download repository",
            "生成并下载仓库",
            "リポジトリを生成してダウンロード",
            "Générer et télécharger le dépôt",
            "Создать и скачать репозиторий",
        ),
        (
            "Generating and verifying Git history…",
            "正在生成并验证 Git 历史…",
            "Git 履歴を生成して検証中…",
            "Génération et vérification de l’historique Git…",
            "Создание и проверка истории Git…",
        ),
        (
            "Could not encode generation request.",
            "无法编码生成请求。",
            "生成リクエストをエンコードできませんでした。",
            "Impossible d’encoder la demande de génération.",
            "Не удалось закодировать запрос на создание.",
        ),
        (
            "Could not reach the local Git backend.",
            "无法连接本地 Git 后端。",
            "ローカル Git バックエンドに接続できません。",
            "Impossible de joindre le backend Git local.",
            "Не удалось подключиться к локальному Git-бэкенду.",
        ),
        (
            "Repository generation failed.",
            "仓库生成失败。",
            "リポジトリの生成に失敗しました。",
            "Échec de la génération du dépôt.",
            "Не удалось создать репозиторий.",
        ),
        (
            "Could not read the Git bundle.",
            "无法读取 Git bundle。",
            "Git バンドルを読み取れませんでした。",
            "Impossible de lire le bundle Git.",
            "Не удалось прочитать Git bundle.",
        ),
        (
            "Could not download the Git bundle.",
            "无法下载 Git bundle。",
            "Git バンドルをダウンロードできませんでした。",
            "Impossible de télécharger le bundle Git.",
            "Не удалось скачать Git bundle.",
        ),
        (
            "Verified Git bundle downloaded.",
            "已下载经过验证的 Git bundle。",
            "検証済みの Git バンドルをダウンロードしました。",
            "Bundle Git vérifié téléchargé.",
            "Проверенный Git bundle скачан.",
        ),
        (
            "Generating…",
            "正在生成…",
            "生成中…",
            "Génération…",
            "Создание…",
        ),
        (
            "Generate & download bundle",
            "生成并下载 bundle",
            "バンドルを生成してダウンロード",
            "Générer et télécharger le bundle",
            "Создать и скачать bundle",
        ),
        (
            "Clone and publish manually",
            "手动克隆并发布",
            "手動でクローンして公開",
            "Cloner et publier manuellement",
            "Клонировать и опубликовать вручную",
        ),
        (
            "Create a new, empty GitHub repository owned by you; replace the remote URL below with its URL. Review the history before pushing to its default branch.",
            "创建一个由你拥有的空 GitHub 仓库，并将下方远程地址替换为它的 URL。推送到默认分支前请检查历史。",
            "自分が所有する空の GitHub リポジトリを作成し、下のリモート URL をその URL に置き換えてください。デフォルトブランチへプッシュする前に履歴を確認してください。",
            "Créez un dépôt GitHub vide qui vous appartient et remplacez l’URL distante ci-dessous. Vérifiez l’historique avant de pousser vers sa branche par défaut.",
            "Создайте новый пустой репозиторий GitHub и замените URL ниже его адресом. Проверьте историю перед отправкой в ветку по умолчанию.",
        ),
        (
            "GitHub can take time to refresh contributions. Existing contributions and GitHub’s color scale affect the final graph.",
            "GitHub 可能需要一段时间刷新贡献数据。已有贡献和 GitHub 的颜色刻度会影响最终图表。",
            "GitHub のコントリビューション更新には時間がかかる場合があります。既存の活動と GitHub の色スケールが最終グラフに影響します。",
            "GitHub peut mettre du temps à actualiser les contributions. Les contributions existantes et l’échelle de couleurs de GitHub influencent le graphique final.",
            "GitHub может обновлять вклад не сразу. Существующая активность и цветовая шкала GitHub влияют на итоговый график.",
        ),
        (
            "Git author name",
            "Git 作者姓名",
            "Git 作成者名",
            "Nom de l’auteur Git",
            "Имя автора Git",
        ),
        (
            "Git author email",
            "Git 作者邮箱",
            "Git 作成者メールアドレス",
            "E-mail de l’auteur Git",
            "Электронная почта автора Git",
        ),
        (
            "Git commit message",
            "Git 提交说明",
            "Git コミットメッセージ",
            "Message de commit Git",
            "Сообщение коммита Git",
        ),
        (
            "Git commit hour",
            "Git 提交时间",
            "Git コミット時刻",
            "Heure du commit Git",
            "Время коммита Git",
        ),
        (
            "Git UTC offset",
            "Git UTC 时差",
            "Git UTC オフセット",
            "Décalage UTC Git",
            "Смещение UTC Git",
        ),
        (
            "Confirm repository generation",
            "确认生成仓库",
            "リポジトリ生成を確認",
            "Confirmer la génération du dépôt",
            "Подтвердить создание репозитория",
        ),
        (
            "Review repository export",
            "查看仓库导出",
            "リポジトリのエクスポートを確認",
            "Examiner l’export du dépôt",
            "Проверить экспорт репозитория",
        ),
        (
            "Export repository ↓",
            "导出仓库 ↓",
            "リポジトリを書き出す ↓",
            "Exporter le dépôt ↓",
            "Экспортировать репозиторий ↓",
        ),
        ("Heart", "爱心", "ハート", "Cœur", "Сердце"),
        ("Star", "星星", "星", "Étoile", "Звезда"),
        ("Flower", "花朵", "花", "Fleur", "Цветок"),
        ("Smiley", "笑脸", "笑顔", "Sourire", "Улыбка"),
        ("Cat", "猫", "猫", "Chat", "Кот"),
        ("Rabbit", "兔子", "うさぎ", "Lapin", "Кролик"),
        ("Robot", "机器人", "ロボット", "Robot", "Робот"),
        (
            "Alien",
            "外星人",
            "宇宙人",
            "Extraterrestre",
            "Инопланетянин",
        ),
        ("Diamond", "菱形", "ひし形", "Losange", "Ромб"),
        (
            "Checkerboard",
            "棋盘格",
            "市松模様",
            "Damier",
            "Шахматная доска",
        ),
        ("Wave", "波浪", "波", "Vague", "Волна"),
        (
            "Nature & symbols",
            "自然与符号",
            "自然と記号",
            "Nature et symboles",
            "Природа и символы",
        ),
        (
            "Characters",
            "角色",
            "キャラクター",
            "Personnages",
            "Персонажи",
        ),
        ("Animals", "动物", "動物", "Animaux", "Животные"),
        ("Geometry", "几何", "図形", "Géométrie", "Геометрия"),
        (
            "Generate artwork",
            "生成图稿",
            "作品を生成",
            "Générer une illustration",
            "Создать изображение",
        ),
        (
            "Retain matching dates when switching dated ranges",
            "切换日期范围时保留匹配的日期",
            "日付範囲を切り替えるとき一致する日付を保持",
            "Conserver les dates correspondantes lors du changement de période",
            "Сохранять совпадающие даты при смене диапазона",
        ),
        (
            "Artwork properties",
            "图稿属性",
            "作品のプロパティ",
            "Propriétés de l’illustration",
            "Свойства изображения",
        ),
        (
            "Design levels · GitHub snapshot for",
            "设计等级 · GitHub 快照：",
            "デザインレベル · GitHub スナップショット：",
            "Niveaux du design · instantané GitHub pour",
            "Уровни дизайна · снимок GitHub для",
        ),
        (
            "Design estimate · no GitHub snapshot",
            "设计估算 · 无 GitHub 快照",
            "デザインの推定 · GitHub スナップショットなし",
            "Estimation du design · aucun instantané GitHub",
            "Оценка дизайна · нет снимка GitHub",
        ),
        (
            "Close GitHub panel",
            "关闭 GitHub 面板",
            "GitHub パネルを閉じる",
            "Fermer le panneau GitHub",
            "Закрыть панель GitHub",
        ),
        (
            "Commit plan downloaded",
            "已下载提交计划",
            "コミット計画をダウンロードしました",
            "Plan de commits téléchargé",
            "План коммитов скачан",
        ),
        (
            "Could not download commit plan",
            "无法下载提交计划",
            "コミット計画をダウンロードできませんでした",
            "Impossible de télécharger le plan de commits",
            "Не удалось скачать план коммитов",
        ),
        (
            "Invalid Git author name or email.",
            "Git 作者姓名或邮箱无效。",
            "Git 作成者名またはメールアドレスが無効です。",
            "Nom ou e-mail de l’auteur Git invalide.",
            "Недопустимое имя или адрес автора Git.",
        ),
        (
            "Invalid commit message, hour or UTC offset.",
            "提交说明、时间或 UTC 时差无效。",
            "コミットメッセージ、時刻、UTC オフセットが無効です。",
            "Message, heure ou décalage UTC du commit invalide.",
            "Недопустимое сообщение, время коммита или смещение UTC.",
        ),
        (
            "Invalid timezone offset.",
            "时区时差无效。",
            "タイムゾーンのオフセットが無効です。",
            "Décalage de fuseau horaire invalide.",
            "Недопустимое смещение часового пояса.",
        ),
        (
            "A dated plan is required.",
            "需要包含日期的计划。",
            "日付付きの計画が必要です。",
            "Un plan avec des dates est requis.",
            "Требуется план с датами.",
        ),
        (
            "Commit plan exceeds generation limits or is invalid.",
            "提交计划超出生成限制或无效。",
            "コミット計画が生成上限を超えているか無効です。",
            "Le plan de commits dépasse les limites ou est invalide.",
            "План коммитов превышает ограничения или недопустим.",
        ),
        (
            "Invalid commit dates or budget.",
            "提交日期或预算无效。",
            "コミット日付または予算が無効です。",
            "Dates de commit ou budget invalides.",
            "Недопустимые даты коммитов или бюджет.",
        ),
        (
            "Invalid date.",
            "日期无效。",
            "日付が無効です。",
            "Date invalide.",
            "Недопустимая дата.",
        ),
        (
            "Commit plan row is inconsistent.",
            "提交计划中的一行数据不一致。",
            "コミット計画の行に不整合があります。",
            "Une ligne du plan de commits est incohérente.",
            "Строка плана коммитов противоречива.",
        ),
        (
            "Missing or invalid baseline contribution count.",
            "缺少基准贡献数或数值无效。",
            "基準となるコントリビューション数がないか無効です。",
            "Nombre de contributions de référence manquant ou invalide.",
            "Отсутствует или недопустимо исходное число вкладов.",
        ),
        (
            "Invalid commit time.",
            "提交时间无效。",
            "コミット時刻が無効です。",
            "Heure de commit invalide.",
            "Недопустимое время коммита.",
        ),
        (
            "Invalid commit timezone.",
            "提交时区无效。",
            "コミットのタイムゾーンが無効です。",
            "Fuseau horaire du commit invalide.",
            "Недопустимый часовой пояс коммита.",
        ),
        (
            "Commit dates must be in the past.",
            "提交日期必须早于当前日期。",
            "コミット日は過去の日付である必要があります。",
            "Les dates de commit doivent être passées.",
            "Даты коммитов должны быть в прошлом.",
        ),
        (
            "Commit plan is empty or total differs.",
            "提交计划为空或总数不一致。",
            "コミット計画が空か合計が一致しません。",
            "Le plan de commits est vide ou le total diffère.",
            "План коммитов пуст или итог не совпадает.",
        ),
        (
            "Git operation timed out.",
            "Git 操作超时。",
            "Git 操作がタイムアウトしました。",
            "L’opération Git a expiré.",
            "Время операции Git истекло.",
        ),
        (
            "Generated commit count differs from plan.",
            "生成的提交数量与计划不符。",
            "生成されたコミット数が計画と一致しません。",
            "Le nombre de commits générés diffère du plan.",
            "Число созданных коммитов отличается от плана.",
        ),
        (
            "Generated commit metadata differs from plan.",
            "生成的提交元数据与计划不符。",
            "生成されたコミットのメタデータが計画と一致しません。",
            "Les métadonnées des commits générés diffèrent du plan.",
            "Метаданные созданных коммитов отличаются от плана.",
        ),
        (
            "Temporary directory allocation failed.",
            "无法分配临时目录。",
            "一時ディレクトリを確保できませんでした。",
            "Échec de l’allocation du dossier temporaire.",
            "Не удалось выделить временную папку.",
        ),
        (
            "Unable to allocate a fresh repository directory.",
            "无法分配新的仓库目录。",
            "新しいリポジトリ用ディレクトリを確保できません。",
            "Impossible d’allouer un nouveau dossier de dépôt.",
            "Не удалось выделить новую папку репозитория.",
        ),
        (
            "The plan or its contribution snapshot is outdated. Refresh GitHub data and review a new plan.",
            "计划或贡献快照已过期。请刷新 GitHub 数据并检查新计划。",
            "計画またはコントリビューションのスナップショットが古くなっています。GitHub データを更新して新しい計画を確認してください。",
            "Le plan ou l’instantané des contributions est obsolète. Actualisez les données GitHub et vérifiez un nouveau plan.",
            "План или снимок вкладов устарел. Обновите данные GitHub и проверьте новый план.",
        ),
        (
            "The plan does not meet the generation limits. Review the plan before generating.",
            "计划不符合生成限制。请在生成前检查计划。",
            "計画が生成上限を満たしていません。生成前に計画を確認してください。",
            "Le plan ne respecte pas les limites de génération. Vérifiez-le avant de continuer.",
            "План не соответствует ограничениям создания. Проверьте его перед запуском.",
        ),
        (
            "Confirm the exact commit plan before generating a repository.",
            "生成仓库前请确认确切的提交计划。",
            "リポジトリ生成前に正確なコミット計画を確認してください。",
            "Confirmez le plan exact de commits avant de générer le dépôt.",
            "Подтвердите точный план коммитов перед созданием репозитория.",
        ),
        (
            "Add layer",
            "添加图层",
            "レイヤーを追加",
            "Ajouter un calque",
            "Добавить слой",
        ),
        (
            "Delete active layer",
            "删除当前图层",
            "選択中のレイヤーを削除",
            "Supprimer le calque actif",
            "Удалить активный слой",
        ),
        ("Zoom", "缩放", "ズーム", "Zoom", "Масштаб"),
        ("Scroll", "滚动", "スクロール", "Défilement", "Прокрутка"),
        ("Space", "空格", "スペース", "Espace", "Пробел"),
        ("pixels", "像素", "ピクセル", "pixels", "пикселей"),
        (
            "GitHub Pixel Studio · Local workspace",
            "GitHub Pixel Studio · 本地工作区",
            "GitHub Pixel Studio · ローカルワークスペース",
            "GitHub Pixel Studio · espace de travail local",
            "GitHub Pixel Studio · локальная рабочая область",
        ),
        ("tool", "工具", "ツール", "outil", "инструмент"),
        ("dates", "个日期", "日付", "dates", "дат"),
        ("Layer", "图层", "レイヤー", "Calque", "Слой"),
        (
            "GitHub Pixel Studio artwork",
            "GitHub Pixel Studio 图稿",
            "GitHub Pixel Studio の作品",
            "Illustration GitHub Pixel Studio",
            "Изображение GitHub Pixel Studio",
        ),
        (
            "Use API colors",
            "使用 API 颜色",
            "API カラーを使用",
            "Utiliser les couleurs de l’API",
            "Использовать цвета API",
        ),
        (
            "Fetch contributions and calculate a plan first.",
            "请先获取贡献数据并计算计划。",
            "先にコントリビューションを取得して計画を計算してください。",
            "Récupérez les contributions et calculez d’abord un plan.",
            "Сначала загрузите данные о вкладах и рассчитайте план.",
        ),
        (
            "Desktop app",
            "桌面应用",
            "デスクトップアプリ",
            "Application de bureau",
            "Настольное приложение",
        ),
        (
            "Signed in as",
            "已登录为",
            "ログイン中",
            "Connecté en tant que",
            "Выполнен вход как",
        ),
        (
            "Sign in with GitHub",
            "使用 GitHub 登录",
            "GitHub でログイン",
            "Se connecter avec GitHub",
            "Войти через GitHub",
        ),
        (
            "Waiting for GitHub…",
            "正在等待 GitHub…",
            "GitHub を待機中…",
            "En attente de GitHub…",
            "Ожидание GitHub…",
        ),
        (
            "Sign out of GitHub",
            "退出 GitHub",
            "GitHub からログアウト",
            "Se déconnecter de GitHub",
            "Выйти из GitHub",
        ),
        (
            "Sign out",
            "退出登录",
            "ログアウト",
            "Se déconnecter",
            "Выйти",
        ),
        (
            "Sign in with GitHub inside this app. GitHub is the only sign-in method.",
            "请在本应用内使用 GitHub 登录。GitHub 是唯一的登录方式。",
            "このアプリ内で GitHub にログインします。ログイン方法は GitHub のみです。",
            "Connectez-vous avec GitHub dans cette application. GitHub est la seule méthode de connexion.",
            "Войдите через GitHub внутри приложения. GitHub — единственный способ входа.",
        ),
        (
            "After you approve the plan, generate the commits, choose or create a repository, then confirm the push.",
            "确认计划后，生成提交，选择或创建仓库，然后确认推送。",
            "計画を承認したら、コミットを生成し、リポジトリを選択または作成してからプッシュを確認します。",
            "Après avoir approuvé le plan, générez les commits, choisissez ou créez un dépôt, puis confirmez l’envoi.",
            "После утверждения плана создайте коммиты, выберите или создайте репозиторий и подтвердите отправку.",
        ),
        (
            "A GitHub OAuth App client ID is required. Set GITHUB_PIXEL_STUDIO_CLIENT_ID or oauth.json before signing in.",
            "需要 GitHub OAuth App 的 client ID。登录前请设置 GITHUB_PIXEL_STUDIO_CLIENT_ID 或 oauth.json。",
            "GitHub OAuth App の client ID が必要です。ログイン前に GITHUB_PIXEL_STUDIO_CLIENT_ID または oauth.json を設定してください。",
            "Un client ID d’OAuth App GitHub est requis. Définissez GITHUB_PIXEL_STUDIO_CLIENT_ID ou oauth.json avant de vous connecter.",
            "Требуется client ID GitHub OAuth App. Перед входом задайте GITHUB_PIXEL_STUDIO_CLIENT_ID или oauth.json.",
        ),
        (
            "Enter this code at",
            "请在以下页面输入此代码",
            "次のページでこのコードを入力",
            "Saisissez ce code sur",
            "Введите этот код на",
        ),
        (
            "Could not start GitHub sign-in.",
            "无法开始 GitHub 登录。",
            "GitHub ログインを開始できません。",
            "Impossible de démarrer la connexion GitHub.",
            "Не удалось начать вход через GitHub.",
        ),
        (
            "Could not poll GitHub sign-in.",
            "无法查询 GitHub 登录状态。",
            "GitHub ログイン状態を確認できません。",
            "Impossible de vérifier la connexion GitHub.",
            "Не удалось проверить вход через GitHub.",
        ),
        (
            "GitHub sign-in failed.",
            "GitHub 登录失败。",
            "GitHub ログインに失敗しました。",
            "Échec de la connexion GitHub.",
            "Не удалось войти через GitHub.",
        ),
        (
            "The local backend returned an invalid login response.",
            "本地后端返回了无效的登录响应。",
            "ローカルバックエンドが無効なログイン応答を返しました。",
            "Le service local a renvoyé une réponse de connexion invalide.",
            "Локальный сервер вернул недопустимый ответ входа.",
        ),
        (
            "Review the date distribution above. Generate a verified history, then publish it to GitHub from this window.",
            "请先核对上方的日期分布。生成并校验历史后，即可在此窗口发布到 GitHub。",
            "上の日付分布を確認してください。検証済みの履歴を生成し、このウィンドウから GitHub に公開できます。",
            "Vérifiez la répartition des dates ci-dessus. Générez un historique vérifié, puis publiez-le sur GitHub depuis cette fenêtre.",
            "Проверьте распределение дат выше. Создайте проверенную историю и опубликуйте её на GitHub из этого окна.",
        ),
        (
            "Generate verified history",
            "生成已校验的历史",
            "検証済み履歴を生成",
            "Générer l’historique vérifié",
            "Создать проверенную историю",
        ),
        (
            "Verified Git history is ready to publish.",
            "已校验的 Git 历史可以发布。",
            "検証済みの Git 履歴を公開できます。",
            "L’historique Git vérifié est prêt à être publié.",
            "Проверенная история Git готова к публикации.",
        ),
        (
            "Could not read the generated history.",
            "无法读取生成的历史。",
            "生成した履歴を読み取れません。",
            "Impossible de lire l’historique généré.",
            "Не удалось прочитать созданную историю.",
        ),
        (
            "Publish to GitHub",
            "发布到 GitHub",
            "GitHub に公開",
            "Publier sur GitHub",
            "Опубликовать на GitHub",
        ),
        (
            "Target branch",
            "目标分支",
            "対象ブランチ",
            "Branche cible",
            "Целевая ветка",
        ),
        (
            "Create a new repository",
            "创建新仓库",
            "新しいリポジトリを作成",
            "Créer un nouveau dépôt",
            "Создать новый репозиторий",
        ),
        (
            "Repository name",
            "仓库名称",
            "リポジトリ名",
            "Nom du dépôt",
            "Имя репозитория",
        ),
        (
            "GitHub repository name",
            "GitHub 仓库名称",
            "GitHub リポジトリ名",
            "Nom du dépôt GitHub",
            "Имя репозитория GitHub",
        ),
        (
            "Private repository",
            "私有仓库",
            "プライベートリポジトリ",
            "Dépôt privé",
            "Закрытый репозиторий",
        ),
        (
            "Load my repositories",
            "加载我的仓库",
            "自分のリポジトリを読み込む",
            "Charger mes dépôts",
            "Загрузить мои репозитории",
        ),
        (
            "Choose a repository",
            "选择仓库",
            "リポジトリを選択",
            "Choisir un dépôt",
            "Выбрать репозиторий",
        ),
        (
            "Push target",
            "推送目标",
            "プッシュ先",
            "Cible de l’envoi",
            "Цель отправки",
        ),
        (
            "Confirm GitHub push",
            "确认推送到 GitHub",
            "GitHub へのプッシュを確認",
            "Confirmer l’envoi vers GitHub",
            "Подтвердить отправку на GitHub",
        ),
        (
            "I confirm this push to the repository and branch shown above. The app will not force-push.",
            "我确认推送到上方显示的仓库和分支。应用不会强制推送。",
            "上記のリポジトリとブランチへのプッシュを確認します。アプリは強制プッシュしません。",
            "Je confirme l’envoi vers le dépôt et la branche indiqués. L’application n’effectuera pas d’envoi forcé.",
            "Я подтверждаю отправку в указанные репозиторий и ветку. Приложение не выполняет принудительную отправку.",
        ),
        (
            "Push to GitHub",
            "推送到 GitHub",
            "GitHub にプッシュ",
            "Pousser vers GitHub",
            "Отправить на GitHub",
        ),
        (
            "Git could not connect. The GitHub API cannot initialize an empty repository. Check your network or system proxy and retry with this existing repository.",
            "Git 连接失败。GitHub API 无法初始化空仓库。请检查网络或系统代理，再选择这个已有仓库重试。",
            "Git 接続に失敗しました。API で空のリポジトリは初期化できません。プロキシを確認し、既存のリポジトリとして再試行してください。",
            "Connexion Git impossible. L’API ne peut pas initialiser un dépôt vide. Vérifiez le proxy et réessayez avec le dépôt existant.",
            "Нет подключения Git. API не может создать первую ветку. Проверьте прокси и повторите с существующим репозиторием.",
        ),
        (
            "Repository created. Retry using this existing repository.",
            "仓库已创建。重试时请使用此已有仓库。",
            "作成済みのリポジトリで再試行してください。",
            "Dépôt créé. Réessayez avec ce dépôt existant.",
            "Репозиторий создан. Повторите с этим существующим репозиторием.",
        ),
        (
            "Git will retry network failures automatically, then check the GitHub API.",
            "网络异常时会自动重试 Git，再尝试 GitHub API。",
            "接続エラー時は Git を再試行し、次に GitHub API を試します。",
            "Si la connexion échoue, nouvel essai Git puis GitHub API.",
            "При сетевом сбое повторим Git, затем попробуем GitHub API.",
        ),
        (
            "System proxy",
            "系统代理",
            "システムプロキシ",
            "Proxy système",
            "Системный прокси",
        ),
        (
            "Pushing verified history to GitHub…",
            "正在将已校验的历史推送到 GitHub…",
            "検証済みの履歴を GitHub にプッシュしています…",
            "Envoi de l’historique vérifié vers GitHub…",
            "Отправка проверенной истории на GitHub…",
        ),
        (
            "Could not encode publish request.",
            "无法编码发布请求。",
            "公開リクエストをエンコードできません。",
            "Impossible d’encoder la demande de publication.",
            "Не удалось закодировать запрос публикации.",
        ),
        (
            "GitHub push failed.",
            "推送到 GitHub 失败。",
            "GitHub へのプッシュに失敗しました。",
            "Échec de l’envoi vers GitHub.",
            "Не удалось отправить на GitHub.",
        ),
        (
            "Verified history pushed to GitHub.",
            "已将校验后的历史推送到 GitHub。",
            "検証済みの履歴を GitHub にプッシュしました。",
            "L’historique vérifié a été poussé vers GitHub.",
            "Проверенная история отправлена на GitHub.",
        ),
    ];
    if language != Language::English
        && let Some((_, zh, ja, fr, ru)) = EXTRA.iter().find(|entry| entry.0 == key)
    {
        return match language {
            Language::Chinese => (*zh).to_owned(),
            Language::Japanese => (*ja).to_owned(),
            Language::French => (*fr).to_owned(),
            Language::Russian => (*ru).to_owned(),
            Language::English => key.to_owned(),
        };
    }
    let translated = match (language, key) {
        (Language::Chinese, "Drawing tools") => "绘图工具",
        (Language::Japanese, "Drawing tools") => "描画ツール",
        (Language::French, "Drawing tools") => "Outils de dessin",
        (Language::Russian, "Drawing tools") => "Инструменты рисования",
        (Language::Chinese, "Open") => "打开",
        (Language::Japanese, "Open") => "開く",
        (Language::French, "Open") => "Ouvrir",
        (Language::Russian, "Open") => "Открыть",
        (Language::Chinese, "Save") => "保存",
        (Language::Japanese, "Save") => "保存",
        (Language::French, "Save") => "Enregistrer",
        (Language::Russian, "Save") => "Сохранить",
        (Language::Chinese, "Export project") => "导出项目",
        (Language::Japanese, "Export project") => "プロジェクトを書き出す",
        (Language::French, "Export project") => "Exporter le projet",
        (Language::Russian, "Export project") => "Экспорт проекта",
        (Language::Chinese, "Clear") => "清空",
        (Language::Japanese, "Clear") => "クリア",
        (Language::French, "Clear") => "Effacer",
        (Language::Russian, "Clear") => "Очистить",
        (Language::Chinese, "Calendar") => "日历",
        (Language::Japanese, "Calendar") => "カレンダー",
        (Language::French, "Calendar") => "Calendrier",
        (Language::Russian, "Calendar") => "Календарь",
        (Language::Chinese, "Year") => "年份",
        (Language::Japanese, "Year") => "年",
        (Language::French, "Year") => "Année",
        (Language::Russian, "Year") => "Год",
        (Language::Chinese, "Last 52 weeks") => "最近 52 周",
        (Language::Japanese, "Last 52 weeks") => "過去 52 週",
        (Language::French, "Last 52 weeks") => "52 dernières semaines",
        (Language::Russian, "Last 52 weeks") => "Последние 52 недели",
        (Language::Chinese, "Simulation") => "模拟",
        (Language::Japanese, "Simulation") => "シミュレーション",
        (Language::French, "Simulation") => "Simulation",
        (Language::Russian, "Simulation") => "Симуляция",
        (Language::Chinese, "This year") => "今年",
        (Language::Japanese, "This year") => "今年",
        (Language::French, "This year") => "Cette année",
        (Language::Russian, "This year") => "Этот год",
        (Language::Chinese, "Keep dates") => "保留日期",
        (Language::Japanese, "Keep dates") => "日付を維持",
        (Language::French, "Keep dates") => "Garder les dates",
        (Language::Russian, "Keep dates") => "Сохранить даты",
        (Language::Chinese, "Fit") => "适应",
        (Language::Japanese, "Fit") => "全体表示",
        (Language::French, "Fit") => "Ajuster",
        (Language::Russian, "Fit") => "По размеру",
        (Language::Chinese, "Canvas") => "画布",
        (Language::Japanese, "Canvas") => "キャンバス",
        (Language::French, "Canvas") => "Toile",
        (Language::Russian, "Canvas") => "Холст",
        (Language::Chinese, "Contribution preview") => "贡献预览",
        (Language::Japanese, "Contribution preview") => "コントリビューションのプレビュー",
        (Language::French, "Contribution preview") => "Aperçu des contributions",
        (Language::Russian, "Contribution preview") => "Предпросмотр вклада",
        (Language::Chinese, "Live") => "实时",
        (Language::Japanese, "Live") => "ライブ",
        (Language::French, "Live") => "En direct",
        (Language::Russian, "Live") => "В реальном времени",
        (Language::Chinese, "Contribution level") => "贡献等级",
        (Language::Japanese, "Contribution level") => "コントリビューションレベル",
        (Language::French, "Contribution level") => "Niveau de contribution",
        (Language::Russian, "Contribution level") => "Уровень вклада",
        (Language::Chinese, "Tool properties") => "工具属性",
        (Language::Japanese, "Tool properties") => "ツール設定",
        (Language::French, "Tool properties") => "Propriétés de l’outil",
        (Language::Russian, "Tool properties") => "Параметры инструмента",
        (Language::Chinese, "Layers") => "图层",
        (Language::Japanese, "Layers") => "レイヤー",
        (Language::French, "Layers") => "Calques",
        (Language::Russian, "Layers") => "Слои",
        (Language::Chinese, "Shortcuts") => "快捷键",
        (Language::Japanese, "Shortcuts") => "ショートカット",
        (Language::French, "Shortcuts") => "Raccourcis",
        (Language::Russian, "Shortcuts") => "Сочетания клавиш",
        (Language::Chinese, "Delete") => "删除",
        (Language::Japanese, "Delete") => "削除",
        (Language::French, "Delete") => "Supprimer",
        (Language::Russian, "Delete") => "Удалить",
        (Language::Chinese, "Less") => "少",
        (Language::Japanese, "Less") => "少",
        (Language::French, "Less") => "Moins",
        (Language::Russian, "Less") => "Меньше",
        (Language::Chinese, "More") => "多",
        (Language::Japanese, "More") => "多",
        (Language::French, "More") => "Plus",
        (Language::Russian, "More") => "Больше",
        (Language::Chinese, "Image") => "图片",
        (Language::Japanese, "Image") => "画像",
        (Language::French, "Image") => "Image",
        (Language::Russian, "Image") => "Изображение",
        (Language::Chinese, "Text") => "文字",
        (Language::Japanese, "Text") => "テキスト",
        (Language::French, "Text") => "Texte",
        (Language::Russian, "Text") => "Текст",
        (Language::Chinese, "Patterns") => "图案",
        (Language::Japanese, "Patterns") => "パターン",
        (Language::French, "Patterns") => "Motifs",
        (Language::Russian, "Patterns") => "Узоры",
        (Language::Chinese, "Preview") => "预览",
        (Language::Japanese, "Preview") => "プレビュー",
        (Language::French, "Preview") => "Aperçu",
        (Language::Russian, "Preview") => "Предпросмотр",
        (Language::Chinese, "Cancel") => "取消",
        (Language::Japanese, "Cancel") => "キャンセル",
        (Language::French, "Cancel") => "Annuler",
        (Language::Russian, "Cancel") => "Отмена",
        (Language::Chinese, "Close") => "关闭",
        (Language::Japanese, "Close") => "閉じる",
        (Language::French, "Close") => "Fermer",
        (Language::Russian, "Close") => "Закрыть",
        (Language::Chinese, "Add as layer") => "添加为图层",
        (Language::Japanese, "Add as layer") => "レイヤーとして追加",
        (Language::French, "Add as layer") => "Ajouter comme calque",
        (Language::Russian, "Add as layer") => "Добавить как слой",
        (Language::Chinese, "GitHub contributions & plan") => "GitHub 贡献与计划",
        (Language::Japanese, "GitHub contributions & plan") => "GitHub コントリビューションと計画",
        (Language::French, "GitHub contributions & plan") => "Contributions et plan GitHub",
        (Language::Russian, "GitHub contributions & plan") => "Вклад и план GitHub",
        (Language::Chinese, "Read-only") => "只读",
        (Language::Japanese, "Read-only") => "読み取り専用",
        (Language::French, "Read-only") => "Lecture seule",
        (Language::Russian, "Read-only") => "Только чтение",
        (Language::Chinese, "Observed contributions") => "已观察贡献",
        (Language::Japanese, "Observed contributions") => "観測されたコントリビューション",
        (Language::French, "Observed contributions") => "Contributions observées",
        (Language::Russian, "Observed contributions") => "Наблюдаемый вклад",
        (Language::Chinese, "Estimated added commits") => "预计新增提交",
        (Language::Japanese, "Estimated added commits") => "追加予定のコミット",
        (Language::French, "Estimated added commits") => "Commits ajoutés estimés",
        (Language::Russian, "Estimated added commits") => "Оценка добавленных коммитов",
        (Language::Chinese, "Target design") => "目标设计",
        (Language::Japanese, "Target design") => "目標デザイン",
        (Language::French, "Target design") => "Design cible",
        (Language::Russian, "Target design") => "Целевой дизайн",
        (Language::Chinese, "Actual GitHub contributions") => "GitHub 实际贡献",
        (Language::Japanese, "Actual GitHub contributions") => "実際の GitHub コントリビューション",
        (Language::French, "Actual GitHub contributions") => "Contributions GitHub réelles",
        (Language::Russian, "Actual GitHub contributions") => "Фактический вклад GitHub",
        (Language::Chinese, "Download plan JSON") => "下载计划 JSON",
        (Language::Japanese, "Download plan JSON") => "計画 JSON をダウンロード",
        (Language::French, "Download plan JSON") => "Télécharger le plan JSON",
        (Language::Russian, "Download plan JSON") => "Скачать план JSON",
        (Language::Chinese, "Language") => "语言",
        (Language::Japanese, "Language") => "言語",
        (Language::French, "Language") => "Langue",
        (Language::Russian, "Language") => "Язык",
        (Language::Chinese, "Pencil") => "铅笔",
        (Language::Japanese, "Pencil") => "鉛筆",
        (Language::French, "Pencil") => "Crayon",
        (Language::Russian, "Pencil") => "Карандаш",
        (Language::Chinese, "Eraser") => "橡皮擦",
        (Language::Japanese, "Eraser") => "消しゴム",
        (Language::French, "Eraser") => "Gomme",
        (Language::Russian, "Eraser") => "Ластик",
        (Language::Chinese, "Fill") => "填充",
        (Language::Japanese, "Fill") => "塗りつぶし",
        (Language::French, "Fill") => "Remplir",
        (Language::Russian, "Fill") => "Заливка",
        (Language::Chinese, "Picker") => "取色器",
        (Language::Japanese, "Picker") => "スポイト",
        (Language::French, "Picker") => "Pipette",
        (Language::Russian, "Picker") => "Пипетка",
        (Language::Chinese, "Line") => "直线",
        (Language::Japanese, "Line") => "直線",
        (Language::French, "Line") => "Ligne",
        (Language::Russian, "Line") => "Линия",
        (Language::Chinese, "Rectangle") => "矩形",
        (Language::Japanese, "Rectangle") => "長方形",
        (Language::French, "Rectangle") => "Rectangle",
        (Language::Russian, "Rectangle") => "Прямоугольник",
        (Language::Chinese, "Circle") => "圆形",
        (Language::Japanese, "Circle") => "円",
        (Language::French, "Circle") => "Cercle",
        (Language::Russian, "Circle") => "Круг",
        (Language::Chinese, "Pan") => "平移",
        (Language::Japanese, "Pan") => "移動",
        (Language::French, "Pan") => "Déplacer",
        (Language::Russian, "Pan") => "Перемещение",
        (Language::Chinese, "Import image") => "导入图片",
        (Language::Japanese, "Import image") => "画像を読み込む",
        (Language::French, "Import image") => "Importer une image",
        (Language::Russian, "Import image") => "Импорт изображения",
        (Language::Chinese, "Generate lettering") => "生成文字图案",
        (Language::Japanese, "Generate lettering") => "文字を生成",
        (Language::French, "Generate lettering") => "Créer un lettrage",
        (Language::Russian, "Generate lettering") => "Создать надпись",
        (Language::Chinese, "Pattern library") => "图案库",
        (Language::Japanese, "Pattern library") => "パターンライブラリ",
        (Language::French, "Pattern library") => "Bibliothèque de motifs",
        (Language::Russian, "Pattern library") => "Библиотека узоров",
        (Language::Chinese, "Saved locally") => "已保存到本地",
        (Language::Japanese, "Saved locally") => "ローカルに保存しました",
        (Language::French, "Saved locally") => "Enregistré localement",
        (Language::Russian, "Saved locally") => "Сохранено локально",
        (Language::Chinese, "Range change cancelled") => "已取消范围更改",
        (Language::Japanese, "Range change cancelled") => "範囲の変更をキャンセルしました",
        (Language::French, "Range change cancelled") => "Changement de plage annulé",
        (Language::Russian, "Range change cancelled") => "Изменение диапазона отменено",
        (Language::Chinese, "Project exported") => "项目已导出",
        (Language::Japanese, "Project exported") => "プロジェクトを書き出しました",
        (Language::French, "Project exported") => "Projet exporté",
        (Language::Russian, "Project exported") => "Проект экспортирован",
        (Language::Chinese, "Could not export project") => "无法导出项目",
        (Language::Japanese, "Could not export project") => "プロジェクトを書き出せませんでした",
        (Language::French, "Could not export project") => "Impossible d’exporter le projet",
        (Language::Russian, "Could not export project") => "Не удалось экспортировать проект",
        (Language::Chinese, "Project file is too large") => "项目文件过大",
        (Language::Japanese, "Project file is too large") => "プロジェクトファイルが大きすぎます",
        (Language::French, "Project file is too large") => {
            "Le fichier du projet est trop volumineux"
        }
        (Language::Russian, "Project file is too large") => "Файл проекта слишком большой",
        (Language::Chinese, "future date") => "未来日期",
        (Language::Japanese, "future date") => "未来の日付",
        (Language::French, "future date") => "date future",
        (Language::Russian, "future date") => "будущая дата",
        (Language::Chinese, "Outside calendar range") => "超出日历范围",
        (Language::Japanese, "Outside calendar range") => "カレンダー範囲外",
        (Language::French, "Outside calendar range") => "Hors de la plage du calendrier",
        (Language::Russian, "Outside calendar range") => "Вне диапазона календаря",
        (Language::Chinese, "Week") => "第",
        (Language::Japanese, "Week") => "第",
        (Language::French, "Week") => "Semaine",
        (Language::Russian, "Week") => "Неделя",
        (Language::Chinese, "Hover a cell to inspect its date") => "将鼠标悬停在单元格上查看日期",
        (Language::Japanese, "Hover a cell to inspect its date") => {
            "セルにカーソルを合わせると日付を確認できます"
        }
        (Language::French, "Hover a cell to inspect its date") => {
            "Survolez une cellule pour afficher sa date"
        }
        (Language::Russian, "Hover a cell to inspect its date") => {
            "Наведите курсор на ячейку, чтобы увидеть дату"
        }
        (Language::Chinese, "Simulation · 52 weeks") => "模拟 · 52 周",
        (Language::Japanese, "Simulation · 52 weeks") => "シミュレーション · 52 週",
        (Language::French, "Simulation · 52 weeks") => "Simulation · 52 semaines",
        (Language::Russian, "Simulation · 52 weeks") => "Симуляция · 52 недели",
        (Language::Chinese, "Level") => "等级",
        (Language::Japanese, "Level") => "レベル",
        (Language::French, "Level") => "Niveau",
        (Language::Russian, "Level") => "Уровень",
        (Language::Chinese, "Empty") => "空",
        (Language::Japanese, "Empty") => "空",
        (Language::French, "Empty") => "Vide",
        (Language::Russian, "Empty") => "Пусто",
        (Language::Chinese, "Low") => "低",
        (Language::Japanese, "Low") => "低",
        (Language::French, "Low") => "Faible",
        (Language::Russian, "Low") => "Низкий",
        (Language::Chinese, "Medium") => "中",
        (Language::Japanese, "Medium") => "中",
        (Language::French, "Medium") => "Moyen",
        (Language::Russian, "Medium") => "Средний",
        (Language::Chinese, "High") => "高",
        (Language::Japanese, "High") => "高",
        (Language::French, "High") => "Élevé",
        (Language::Russian, "High") => "Высокий",
        (Language::Chinese, "Maximum") => "最高",
        (Language::Japanese, "Maximum") => "最大",
        (Language::French, "Maximum") => "Maximum",
        (Language::Russian, "Maximum") => "Максимум",
        (Language::Chinese, "colored days") => "个已着色日期",
        (Language::Japanese, "colored days") => "日分に色を設定",
        (Language::French, "colored days") => "jours colorés",
        (Language::Russian, "colored days") => "окрашенных дней",
        (Language::Chinese, "Draw on the grid · Space + drag to pan") => {
            "在网格上绘制 · 按住空格并拖动以平移"
        }
        (Language::Japanese, "Draw on the grid · Space + drag to pan") => {
            "グリッドに描画 · スペースキーを押しながらドラッグで移動"
        }
        (Language::French, "Draw on the grid · Space + drag to pan") => {
            "Dessinez sur la grille · Espace + glisser pour déplacer"
        }
        (Language::Russian, "Draw on the grid · Space + drag to pan") => {
            "Рисуйте по сетке · Пробел и перетаскивание для перемещения"
        }
        (Language::Chinese, "Five GitHub intensity levels") => "GitHub 的五个强度等级",
        (Language::Japanese, "Five GitHub intensity levels") => "GitHub の 5 段階の強度",
        (Language::French, "Five GitHub intensity levels") => "Cinq niveaux d’intensité GitHub",
        (Language::Russian, "Five GitHub intensity levels") => "Пять уровней интенсивности GitHub",
        (Language::Chinese, "Choose image") => "选择图片",
        (Language::Japanese, "Choose image") => "画像を選択",
        (Language::French, "Choose image") => "Choisir une image",
        (Language::Russian, "Choose image") => "Выбрать изображение",
        (Language::Chinese, "Conversion") => "转换",
        (Language::Japanese, "Conversion") => "変換",
        (Language::French, "Conversion") => "Conversion",
        (Language::Russian, "Conversion") => "Преобразование",
        (Language::Chinese, "Reset") => "重置",
        (Language::Japanese, "Reset") => "リセット",
        (Language::French, "Reset") => "Réinitialiser",
        (Language::Russian, "Reset") => "Сбросить",
        (Language::Chinese, "Dark pixels = higher contributions") => "深色像素 = 更高贡献",
        (Language::Japanese, "Dark pixels = higher contributions") => {
            "暗いピクセル = 高いコントリビューション"
        }
        (Language::French, "Dark pixels = higher contributions") => {
            "Pixels sombres = contributions plus élevées"
        }
        (Language::Russian, "Dark pixels = higher contributions") => {
            "Тёмные пиксели = больший вклад"
        }
        (Language::Chinese, "Quantization / dithering") => "量化 / 抖动",
        (Language::Japanese, "Quantization / dithering") => "量子化 / ディザ",
        (Language::French, "Quantization / dithering") => "Quantification / tramage",
        (Language::Russian, "Quantization / dithering") => "Квантование / дизеринг",
        (Language::Chinese, "Color mapping") => "颜色映射",
        (Language::Japanese, "Color mapping") => "色の割り当て",
        (Language::French, "Color mapping") => "Correspondance des couleurs",
        (Language::Russian, "Color mapping") => "Сопоставление цветов",
        (Language::Chinese, "5 × 7 bitmap · uppercase, lowercase, digits and symbols") => {
            "5 × 7 位图 · 大小写字母、数字和符号"
        }
        (Language::Japanese, "5 × 7 bitmap · uppercase, lowercase, digits and symbols") => {
            "5 × 7 ビットマップ · 大文字、小文字、数字、記号"
        }
        (Language::French, "5 × 7 bitmap · uppercase, lowercase, digits and symbols") => {
            "Bitmap 5 × 7 · majuscules, minuscules, chiffres et symboles"
        }
        (Language::Russian, "5 × 7 bitmap · uppercase, lowercase, digits and symbols") => {
            "Битовая карта 5 × 7 · прописные, строчные, цифры и символы"
        }
        (Language::Chinese, "Center in complete weeks") => "在完整周中居中",
        (Language::Japanese, "Center in complete weeks") => "完全な週の中央に配置",
        (Language::French, "Center in complete weeks") => "Centrer sur des semaines complètes",
        (Language::Russian, "Center in complete weeks") => "По центру полных недель",
        (Language::Chinese, "Transparent empty pixels") => "空像素透明",
        (Language::Japanese, "Transparent empty pixels") => "空のピクセルを透明にする",
        (Language::French, "Transparent empty pixels") => "Pixels vides transparents",
        (Language::Russian, "Transparent empty pixels") => "Прозрачные пустые пиксели",
        (Language::Chinese, "Generated layer") => "生成的图层",
        (Language::Japanese, "Generated layer") => "生成レイヤー",
        (Language::French, "Generated layer") => "Calque généré",
        (Language::Russian, "Generated layer") => "Созданный слой",
        (Language::Chinese, "Select a dated calendar in the editor first.") => {
            "请先在编辑器中选择带日期的日历。"
        }
        (Language::Japanese, "Select a dated calendar in the editor first.") => {
            "先にエディターで日付付きカレンダーを選択してください。"
        }
        (Language::French, "Select a dated calendar in the editor first.") => {
            "Sélectionnez d’abord un calendrier daté dans l’éditeur."
        }
        (Language::Russian, "Select a dated calendar in the editor first.") => {
            "Сначала выберите календарь с датами в редакторе."
        }
        (
            Language::Chinese,
            "The local backend returned an invalid calendar. Start the API server and retry.",
        ) => "本地后端返回了无效日历。请启动 API 服务后重试。",
        (
            Language::Japanese,
            "The local backend returned an invalid calendar. Start the API server and retry.",
        ) => {
            "ローカルバックエンドが無効なカレンダーを返しました。API サーバーを起動して再試行してください。"
        }
        (
            Language::French,
            "The local backend returned an invalid calendar. Start the API server and retry.",
        ) => "Le serveur local a renvoyé un calendrier invalide. Démarrez l’API puis réessayez.",
        (
            Language::Russian,
            "The local backend returned an invalid calendar. Start the API server and retry.",
        ) => "Локальный сервер вернул неверный календарь. Запустите API и повторите попытку.",
        (
            Language::Chinese,
            "The GitHub API backend is unavailable at this address. Start pixel-studio-backend with --use-gh and open its localhost URL.",
        ) => {
            "此地址上的 GitHub API 后端不可用。请使用 --use-gh 启动 pixel-studio-backend，并打开它的 localhost 地址。"
        }
        (
            Language::Japanese,
            "The GitHub API backend is unavailable at this address. Start pixel-studio-backend with --use-gh and open its localhost URL.",
        ) => {
            "このアドレスでは GitHub API バックエンドを利用できません。--use-gh を指定して起動し、localhost の URL を開いてください。"
        }
        (
            Language::French,
            "The GitHub API backend is unavailable at this address. Start pixel-studio-backend with --use-gh and open its localhost URL.",
        ) => {
            "L’API GitHub est indisponible à cette adresse. Démarrez le serveur avec --use-gh et ouvrez son URL localhost."
        }
        (
            Language::Russian,
            "The GitHub API backend is unavailable at this address. Start pixel-studio-backend with --use-gh and open its localhost URL.",
        ) => {
            "API GitHub недоступен по этому адресу. Запустите pixel-studio-backend с --use-gh и откройте его localhost URL."
        }
        (
            Language::Chinese,
            "Could not reach the local GitHub API backend. Check that it is running.",
        ) => "无法连接本地 GitHub API 后端。请确认服务正在运行。",
        (
            Language::Japanese,
            "Could not reach the local GitHub API backend. Check that it is running.",
        ) => "ローカル GitHub API バックエンドに接続できません。起動しているか確認してください。",
        (
            Language::French,
            "Could not reach the local GitHub API backend. Check that it is running.",
        ) => "Impossible de joindre l’API GitHub locale. Vérifiez qu’elle est démarrée.",
        (
            Language::Russian,
            "Could not reach the local GitHub API backend. Check that it is running.",
        ) => "Не удалось подключиться к локальному API GitHub. Проверьте, что он запущен.",
        (Language::Chinese, "The backend returned a different calendar range.") => {
            "后端返回的日历范围不同。"
        }
        (Language::Japanese, "The backend returned a different calendar range.") => {
            "バックエンドが別のカレンダー範囲を返しました。"
        }
        (Language::French, "The backend returned a different calendar range.") => {
            "Le serveur a renvoyé une plage de calendrier différente."
        }
        (Language::Russian, "The backend returned a different calendar range.") => {
            "Сервер вернул другой диапазон календаря."
        }
        (Language::Chinese, "Contribution mode") => "贡献合成方式",
        (Language::Japanese, "Contribution mode") => "合成方法",
        (Language::French, "Contribution mode") => "Mode de combinaison",
        (Language::Russian, "Contribution mode") => "Режим совмещения",
        (Language::Chinese, "Match target (fill gaps)") => "覆盖（补齐目标）",
        (Language::Japanese, "Match target (fill gaps)") => "目標まで補う",
        (Language::French, "Match target (fill gaps)") => "Compléter jusqu’à la cible",
        (Language::Russian, "Match target (fill gaps)") => "Дополнить до цели",
        (Language::Chinese, "Add to existing") => "叠加到原有贡献",
        (Language::Japanese, "Add to existing") => "既存の貢献に加算",
        (Language::French, "Add to existing") => "Ajouter aux contributions",
        (Language::Russian, "Add to existing") => "Добавить к текущим",
        (Language::Chinese, "Add only the shortfall. Darker days stay dark.") => {
            "只补差额。已有贡献较多的格子不会变浅。"
        }
        (Language::Japanese, "Add only the shortfall. Darker days stay dark.") => {
            "不足分のみ追加します。濃いマスは薄くなりません。"
        }
        (Language::French, "Add only the shortfall. Darker days stay dark.") => {
            "Seul le manque est ajouté. Les cases plus foncées le restent."
        }
        (Language::Russian, "Add only the shortfall. Darker days stay dark.") => {
            "Только недостающее количество. Тёмные клетки не станут светлее."
        }
        (
            Language::Chinese,
            "Add the full pixel count, even on dark days. Blank pixels add nothing.",
        ) => "按每个像素的完整数量新增，即使原格已很深。空白格不新增。",
        (
            Language::Japanese,
            "Add the full pixel count, even on dark days. Blank pixels add nothing.",
        ) => "濃い日にもピクセルの全件数を追加します。空白は追加なし。",
        (
            Language::French,
            "Add the full pixel count, even on dark days. Blank pixels add nothing.",
        ) => {
            "Ajoute la valeur entière du pixel, même aux cases foncées. Une case vide ne change rien."
        }
        (
            Language::Russian,
            "Add the full pixel count, even on dark days. Blank pixels add nothing.",
        ) => {
            "Добавляется полное значение пикселя даже для тёмных клеток. Пустые ничего не добавляют."
        }
        (Language::Chinese, "Plan changed. Generate the history again.") => {
            "计划已变更，请重新生成历史。"
        }
        (Language::Japanese, "Plan changed. Generate the history again.") => {
            "計画が変わりました。履歴を再生成してください。"
        }
        (Language::French, "Plan changed. Generate the history again.") => {
            "Plan modifié. Régénérez l’historique."
        }
        (Language::Russian, "Plan changed. Generate the history again.") => {
            "План изменён. Создайте историю заново."
        }
        (Language::Chinese, "Artwork") => "图案",
        (Language::Japanese, "Artwork") => "図案",
        (Language::French, "Artwork") => "Dessin",
        (Language::Russian, "Artwork") => "Рисунок",
        (Language::Chinese, "Planning model") => "计划模型",
        (Language::Japanese, "Planning model") => "計画モデル",
        (Language::French, "Planning model") => "Modèle de planification",
        (Language::Russian, "Planning model") => "Модель планирования",
        (Language::Chinese, "Count estimation") => "数量估算",
        (Language::Japanese, "Count estimation") => "件数の推定",
        (Language::French, "Count estimation") => "Estimation du nombre",
        (Language::Russian, "Count estimation") => "Оценка количества",
        (Language::Chinese, "Contribution count model") => "贡献数量模型",
        (Language::Japanese, "Contribution count model") => "コントリビューション数モデル",
        (Language::French, "Contribution count model") => "Modèle de nombre de contributions",
        (Language::Russian, "Contribution count model") => "Модель количества вкладов",
        (Language::Chinese, "Observed levels") => "观测等级",
        (Language::Japanese, "Observed levels") => "観測レベル",
        (Language::French, "Observed levels") => "Niveaux observés",
        (Language::Russian, "Observed levels") => "Наблюдаемые уровни",
        (Language::Chinese, "Relative estimate") => "相对估算",
        (Language::Japanese, "Relative estimate") => "相対推定",
        (Language::French, "Relative estimate") => "Estimation relative",
        (Language::Russian, "Relative estimate") => "Относительная оценка",
        (Language::Chinese, "Fixed counts") => "固定数量",
        (Language::Japanese, "Fixed counts") => "固定件数",
        (Language::French, "Fixed counts") => "Nombres fixes",
        (Language::Russian, "Fixed counts") => "Фиксированные значения",
        (Language::Chinese, "Fixed minimum counts") => "固定最低数量",
        (Language::Japanese, "Fixed minimum counts") => "固定の最小件数",
        (Language::French, "Fixed minimum counts") => "Nombres minimums fixes",
        (Language::Russian, "Fixed minimum counts") => "Фиксированный минимум",
        (Language::Chinese, "Fitted minimum counts") => "拟合最低数量",
        (Language::Japanese, "Fitted minimum counts") => "適合した最小件数",
        (Language::French, "Fitted minimum counts") => "Nombres minimums ajustés",
        (Language::Russian, "Fitted minimum counts") => "Подобранный минимум",
        (Language::Chinese, "Default estimate · no positive observations") => {
            "默认估算 · 没有正向观测值"
        }
        (Language::Japanese, "Default estimate · no positive observations") => {
            "既定の推定 · 正の観測値なし"
        }
        (Language::French, "Default estimate · no positive observations") => {
            "Estimation par défaut · aucune observation positive"
        }
        (Language::Russian, "Default estimate · no positive observations") => {
            "Оценка по умолчанию · нет положительных наблюдений"
        }
        (Language::Chinese, "Commit budget") => "提交预算",
        (Language::Japanese, "Commit budget") => "コミット予算",
        (Language::French, "Commit budget") => "Budget de commits",
        (Language::Russian, "Commit budget") => "Бюджет коммитов",
        (Language::Chinese, "Maximum total") => "总数上限",
        (Language::Japanese, "Maximum total") => "合計上限",
        (Language::French, "Maximum total") => "Maximum total",
        (Language::Russian, "Maximum total") => "Общий максимум",
        (Language::Chinese, "Maximum total commits") => "提交总数上限",
        (Language::Japanese, "Maximum total commits") => "コミット合計の上限",
        (Language::French, "Maximum total commits") => "Nombre maximal de commits",
        (Language::Russian, "Maximum total commits") => "Максимум коммитов всего",
        (Language::Chinese, "Maximum per day") => "每日上限",
        (Language::Japanese, "Maximum per day") => "1 日あたりの上限",
        (Language::French, "Maximum per day") => "Maximum par jour",
        (Language::Russian, "Maximum per day") => "Максимум в день",
        (Language::Chinese, "Maximum daily commits") => "每日提交上限",
        (Language::Japanese, "Maximum daily commits") => "1 日あたりのコミット上限",
        (Language::French, "Maximum daily commits") => "Nombre maximal de commits par jour",
        (Language::Russian, "Maximum daily commits") => "Максимум коммитов в день",
        (Language::Chinese, "Hard limits (total / per date)") => "硬性上限（总数 / 每日）",
        (Language::Japanese, "Hard limits (total / per date)") => "上限（合計 / 日別）",
        (Language::French, "Hard limits (total / per date)") => {
            "Limites strictes (total / par date)"
        }
        (Language::Russian, "Hard limits (total / per date)") => "Жёсткие лимиты (всего / в день)",
        (Language::Chinese, "GitHub account") => "GitHub 账户",
        (Language::Japanese, "GitHub account") => "GitHub アカウント",
        (Language::French, "GitHub account") => "Compte GitHub",
        (Language::Russian, "GitHub account") => "Аккаунт GitHub",
        (Language::Chinese, "Authenticated viewer") => "已认证的查看者",
        (Language::Japanese, "Authenticated viewer") => "認証済みユーザー",
        (Language::French, "Authenticated viewer") => "Utilisateur authentifié",
        (Language::Russian, "Authenticated viewer") => "Авторизованный пользователь",
        (Language::Chinese, "No snapshot") => "没有快照",
        (Language::Japanese, "No snapshot") => "スナップショットなし",
        (Language::French, "No snapshot") => "Aucun instantané",
        (Language::Russian, "No snapshot") => "Нет снимка",
        (Language::Chinese, "Use your local GitHub credential") => "使用本地 GitHub 凭据",
        (Language::Japanese, "Use your local GitHub credential") => {
            "ローカルの GitHub 認証情報を使用"
        }
        (Language::French, "Use your local GitHub credential") => {
            "Utilisez votre identifiant GitHub local"
        }
        (Language::Russian, "Use your local GitHub credential") => {
            "Используйте локальные учётные данные GitHub"
        }
        (
            Language::Chinese,
            "Read-only access to the signed-in account. Visibility depends on the authorized credential.",
        ) => "仅以只读方式访问已登录账户。可见内容取决于授权凭据。",
        (
            Language::Japanese,
            "Read-only access to the signed-in account. Visibility depends on the authorized credential.",
        ) => {
            "ログイン中のアカウントを読み取り専用で参照します。表示範囲は認証情報によって異なります。"
        }
        (
            Language::French,
            "Read-only access to the signed-in account. Visibility depends on the authorized credential.",
        ) => {
            "Accès en lecture seule au compte connecté. La visibilité dépend des identifiants autorisés."
        }
        (
            Language::Russian,
            "Read-only access to the signed-in account. Visibility depends on the authorized credential.",
        ) => {
            "Доступ к аккаунту только для чтения. Видимость зависит от разрешённых учётных данных."
        }
        (Language::Chinese, "Fetch GitHub contributions") => "获取 GitHub 贡献",
        (Language::Japanese, "Fetch GitHub contributions") => "GitHub コントリビューションを取得",
        (Language::French, "Fetch GitHub contributions") => "Récupérer les contributions GitHub",
        (Language::Russian, "Fetch GitHub contributions") => "Получить вклад GitHub",
        (Language::Chinese, "Fetching…") => "正在获取…",
        (Language::Japanese, "Fetching…") => "取得中…",
        (Language::French, "Fetching…") => "Récupération…",
        (Language::Russian, "Fetching…") => "Загрузка…",
        (Language::Chinese, "Refresh contributions") => "刷新贡献",
        (Language::Japanese, "Refresh contributions") => "コントリビューションを更新",
        (Language::French, "Refresh contributions") => "Actualiser les contributions",
        (Language::Russian, "Refresh contributions") => "Обновить вклад",
        (Language::Chinese, "Fetch contributions") => "获取贡献",
        (Language::Japanese, "Fetch contributions") => "コントリビューションを取得",
        (Language::French, "Fetch contributions") => "Récupérer les contributions",
        (Language::Russian, "Fetch contributions") => "Получить вклад",
        (Language::Chinese, "Calendar changed. Fetch a new snapshot for this range.") => {
            "日历已更改。请为此范围重新获取快照。"
        }
        (Language::Japanese, "Calendar changed. Fetch a new snapshot for this range.") => {
            "カレンダーが変更されました。この範囲のスナップショットを再取得してください。"
        }
        (Language::French, "Calendar changed. Fetch a new snapshot for this range.") => {
            "Le calendrier a changé. Récupérez un nouvel instantané pour cette plage."
        }
        (Language::Russian, "Calendar changed. Fetch a new snapshot for this range.") => {
            "Календарь изменился. Получите новый снимок для этого диапазона."
        }
        (Language::Chinese, "Commit plan by date") => "按日期查看提交计划",
        (Language::Japanese, "Commit plan by date") => "日付別コミット計画",
        (Language::French, "Commit plan by date") => "Plan de commits par date",
        (Language::Russian, "Commit plan by date") => "План коммитов по датам",
        (Language::Chinese, "Show all dates") => "显示所有日期",
        (Language::Japanese, "Show all dates") => "すべての日付を表示",
        (Language::French, "Show all dates") => "Afficher toutes les dates",
        (Language::Russian, "Show all dates") => "Показать все даты",
        (
            Language::Chinese,
            "No additions or conflicts for this design under the selected model.",
        ) => "在所选模型下，此设计没有新增项或冲突。",
        (
            Language::Japanese,
            "No additions or conflicts for this design under the selected model.",
        ) => "選択したモデルでは、このデザインに追加や競合はありません。",
        (
            Language::French,
            "No additions or conflicts for this design under the selected model.",
        ) => "Aucun ajout ni conflit pour ce design avec le modèle choisi.",
        (
            Language::Russian,
            "No additions or conflicts for this design under the selected model.",
        ) => "Для этого дизайна нет добавлений или конфликтов в выбранной модели.",
        (Language::Chinese, "Fetch a contribution snapshot to calculate the plan.") => {
            "获取贡献快照以计算计划。"
        }
        (Language::Japanese, "Fetch a contribution snapshot to calculate the plan.") => {
            "計画を計算するにはコントリビューションのスナップショットを取得してください。"
        }
        (Language::French, "Fetch a contribution snapshot to calculate the plan.") => {
            "Récupérez un instantané des contributions pour calculer le plan."
        }
        (Language::Russian, "Fetch a contribution snapshot to calculate the plan.") => {
            "Получите снимок вклада, чтобы рассчитать план."
        }
        (Language::Chinese, "Predicted matching dates") => "预计匹配日期",
        (Language::Japanese, "Predicted matching dates") => "一致予測の日付",
        (Language::French, "Predicted matching dates") => "Dates correspondantes prévues",
        (Language::Russian, "Predicted matching dates") => "Ожидаемые совпадения по датам",
        (Language::Chinese, "API colors") => "API 颜色",
        (Language::Japanese, "API colors") => "API の色",
        (Language::French, "API colors") => "Couleurs de l’API",
        (Language::Russian, "API colors") => "Цвета API",
        (Language::Chinese, "Your editable artwork") => "可编辑的作品",
        (Language::Japanese, "Your editable artwork") => "編集可能なアートワーク",
        (Language::French, "Your editable artwork") => "Votre création modifiable",
        (Language::Russian, "Your editable artwork") => "Ваш редактируемый рисунок",
        (Language::Chinese, "Estimated after planned commits") => "计划提交后的估算",
        (Language::Japanese, "Estimated after planned commits") => "計画コミット後の推定",
        (Language::French, "Estimated after planned commits") => {
            "Estimation après les commits prévus"
        }
        (Language::Russian, "Estimated after planned commits") => {
            "Оценка после запланированных коммитов"
        }
        (Language::Chinese, "Model prediction") => "模型预测",
        (Language::Japanese, "Model prediction") => "モデル予測",
        (Language::French, "Model prediction") => "Prévision du modèle",
        (Language::Russian, "Model prediction") => "Прогноз модели",
        (Language::Chinese, "Within planning limits") => "在计划限制内",
        (Language::Japanese, "Within planning limits") => "計画上限内",
        (Language::French, "Within planning limits") => "Dans les limites du plan",
        (Language::Russian, "Within planning limits") => "В пределах лимитов плана",
        (Language::Chinese, "No commits requested or eligible") => "没有请求或符合条件的提交",
        (Language::Japanese, "No commits requested or eligible") => {
            "要求または対象となるコミットはありません"
        }
        (Language::French, "No commits requested or eligible") => {
            "Aucun commit demandé ou éligible"
        }
        (Language::Russian, "No commits requested or eligible") => {
            "Нет запрошенных или допустимых коммитов"
        }
        (Language::Chinese, "Plan requires review") => "计划需要检查",
        (Language::Japanese, "Plan requires review") => "計画の確認が必要です",
        (Language::French, "Plan requires review") => "Le plan doit être vérifié",
        (Language::Russian, "Plan requires review") => "План требует проверки",
        (Language::Chinese, "View commit plan dates") => "查看提交计划日期",
        (Language::Japanese, "View commit plan dates") => "コミット計画の日付を表示",
        (Language::French, "View commit plan dates") => "Voir les dates du plan de commits",
        (Language::Russian, "View commit plan dates") => "Показать даты плана коммитов",
        (Language::Chinese, "View dates ↓") => "查看日期 ↓",
        (Language::Japanese, "View dates ↓") => "日付を表示 ↓",
        (Language::French, "View dates ↓") => "Voir les dates ↓",
        (Language::Russian, "View dates ↓") => "Показать даты ↓",
        (
            Language::Chinese,
            "Actual contribution data is required to estimate additions. Future dates and missing observations stay unresolved.",
        ) => "估算新增提交需要实际贡献数据。未来日期和缺失观测仍会保持未解析状态。",
        (
            Language::Japanese,
            "Actual contribution data is required to estimate additions. Future dates and missing observations stay unresolved.",
        ) => {
            "追加分の推定には実際のコントリビューションデータが必要です。未来の日付や観測の欠落は未解決のままです。"
        }
        (
            Language::French,
            "Actual contribution data is required to estimate additions. Future dates and missing observations stay unresolved.",
        ) => {
            "Les données réelles sont nécessaires pour estimer les ajouts. Les dates futures et observations manquantes restent indéterminées."
        }
        (
            Language::Russian,
            "Actual contribution data is required to estimate additions. Future dates and missing observations stay unresolved.",
        ) => {
            "Для оценки добавлений нужны фактические данные. Будущие даты и пропущенные наблюдения остаются неопределёнными."
        }
        (
            Language::Chinese,
            "GitHub assigns contribution levels relative to calendar activity. Forecasts are estimates, not guaranteed colors. Planning does not create or push Git history.",
        ) => {
            "GitHub 会根据日历活动相对分配贡献等级。预测仅为估算，不保证颜色。计划不会创建或推送 Git 历史。"
        }
        (
            Language::Japanese,
            "GitHub assigns contribution levels relative to calendar activity. Forecasts are estimates, not guaranteed colors. Planning does not create or push Git history.",
        ) => {
            "GitHub はカレンダーの活動に応じてレベルを割り当てます。予測は推定であり色を保証しません。計画によって Git 履歴が作成・プッシュされることはありません。"
        }
        (
            Language::French,
            "GitHub assigns contribution levels relative to calendar activity. Forecasts are estimates, not guaranteed colors. Planning does not create or push Git history.",
        ) => {
            "GitHub attribue les niveaux selon l’activité du calendrier. Les prévisions sont des estimations, sans garantie de couleur. Le plan ne crée ni ne pousse d’historique Git."
        }
        (
            Language::Russian,
            "GitHub assigns contribution levels relative to calendar activity. Forecasts are estimates, not guaranteed colors. Planning does not create or push Git history.",
        ) => {
            "GitHub назначает уровни относительно активности календаря. Прогнозы приблизительны и не гарантируют цвета. План не создаёт и не отправляет историю Git."
        }
        (Language::Chinese, "Download commit plan") => "下载提交计划",
        (Language::Japanese, "Download commit plan") => "コミット計画をダウンロード",
        (Language::French, "Download commit plan") => "Télécharger le plan de commits",
        (Language::Russian, "Download commit plan") => "Скачать план коммитов",
        (Language::Chinese, "Preview and download a plan before repository generation.") => {
            "在生成仓库前，请先预览并下载计划。"
        }
        (Language::Japanese, "Preview and download a plan before repository generation.") => {
            "リポジトリ生成の前に計画をプレビューしてダウンロードしてください。"
        }
        (Language::French, "Preview and download a plan before repository generation.") => {
            "Prévisualisez et téléchargez un plan avant de générer le dépôt."
        }
        (Language::Russian, "Preview and download a plan before repository generation.") => {
            "Просмотрите и скачайте план перед созданием репозитория."
        }
        (Language::Chinese, "Active contribution level") => "当前贡献等级",
        (Language::Japanese, "Active contribution level") => "現在のコントリビューションレベル",
        (Language::French, "Active contribution level") => "Niveau de contribution actif",
        (Language::Russian, "Active contribution level") => "Текущий уровень вклада",
        (Language::Chinese, "Open project JSON") => "打开项目 JSON",
        (Language::Japanese, "Open project JSON") => "プロジェクト JSON を開く",
        (Language::French, "Open project JSON") => "Ouvrir un projet JSON",
        (Language::Russian, "Open project JSON") => "Открыть проект JSON",
        (Language::Chinese, "Open project") => "打开项目",
        (Language::Japanese, "Open project") => "プロジェクトを開く",
        (Language::French, "Open project") => "Ouvrir le projet",
        (Language::Russian, "Open project") => "Открыть проект",
        (Language::Chinese, "Save locally (Ctrl+S)") => "保存到本地（Ctrl+S）",
        (Language::Japanese, "Save locally (Ctrl+S)") => "ローカルに保存（Ctrl+S）",
        (Language::French, "Save locally (Ctrl+S)") => "Enregistrer localement (Ctrl+S)",
        (Language::Russian, "Save locally (Ctrl+S)") => "Сохранить локально (Ctrl+S)",
        (Language::Chinese, "Undo") => "撤销",
        (Language::Japanese, "Undo") => "元に戻す",
        (Language::French, "Undo") => "Annuler",
        (Language::Russian, "Undo") => "Отменить",
        (Language::Chinese, "Redo") => "重做",
        (Language::Japanese, "Redo") => "やり直す",
        (Language::French, "Redo") => "Rétablir",
        (Language::Russian, "Redo") => "Повторить",
        (Language::Chinese, "Undo (Ctrl+Z)") => "撤销（Ctrl+Z）",
        (Language::Japanese, "Undo (Ctrl+Z)") => "元に戻す（Ctrl+Z）",
        (Language::French, "Undo (Ctrl+Z)") => "Annuler (Ctrl+Z)",
        (Language::Russian, "Undo (Ctrl+Z)") => "Отменить (Ctrl+Z)",
        (Language::Chinese, "Redo (Ctrl+Shift+Z)") => "重做（Ctrl+Shift+Z）",
        (Language::Japanese, "Redo (Ctrl+Shift+Z)") => "やり直す（Ctrl+Shift+Z）",
        (Language::French, "Redo (Ctrl+Shift+Z)") => "Rétablir (Ctrl+Shift+Z)",
        (Language::Russian, "Redo (Ctrl+Shift+Z)") => "Повторить (Ctrl+Shift+Z)",
        (Language::Chinese, "Clear all artwork (undoable)") => "清空全部作品（可撤销）",
        (Language::Japanese, "Clear all artwork (undoable)") => {
            "すべての作品を消去（元に戻せます）"
        }
        (Language::French, "Clear all artwork (undoable)") => "Effacer toute l’œuvre (annulable)",
        (Language::Russian, "Clear all artwork (undoable)") => "Очистить рисунок (можно отменить)",
        (Language::Chinese, "Calendar range") => "日历范围",
        (Language::Japanese, "Calendar range") => "カレンダー範囲",
        (Language::French, "Calendar range") => "Plage du calendrier",
        (Language::Russian, "Calendar range") => "Диапазон календаря",
        (Language::Chinese, "Calendar year") => "日历年份",
        (Language::Japanese, "Calendar year") => "カレンダーの年",
        (Language::French, "Calendar year") => "Année du calendrier",
        (Language::Russian, "Calendar year") => "Год календаря",
        (Language::Chinese, "Zoom out") => "缩小",
        (Language::Japanese, "Zoom out") => "縮小",
        (Language::French, "Zoom out") => "Dézoomer",
        (Language::Russian, "Zoom out") => "Уменьшить",
        (Language::Chinese, "Zoom in") => "放大",
        (Language::Japanese, "Zoom in") => "拡大",
        (Language::French, "Zoom in") => "Zoomer",
        (Language::Russian, "Zoom in") => "Увеличить",
        (Language::Chinese, "Contribution drawing canvas") => "贡献图绘制画布",
        (Language::Japanese, "Contribution drawing canvas") => "コントリビューション描画キャンバス",
        (Language::French, "Contribution drawing canvas") => "Toile de dessin des contributions",
        (Language::Russian, "Contribution drawing canvas") => "Холст для рисования вклада",
        (Language::Chinese, "Live contribution preview") => "实时贡献预览",
        (Language::Japanese, "Live contribution preview") => {
            "コントリビューションのライブプレビュー"
        }
        (Language::French, "Live contribution preview") => "Aperçu des contributions en direct",
        (Language::Russian, "Live contribution preview") => {
            "Предпросмотр вклада в реальном времени"
        }
        (Language::Chinese, "Brush size") => "画笔大小",
        (Language::Japanese, "Brush size") => "ブラシサイズ",
        (Language::French, "Brush size") => "Taille du pinceau",
        (Language::Russian, "Brush size") => "Размер кисти",
        (Language::Chinese, "1 pixel") => "1 像素",
        (Language::Japanese, "1 pixel") => "1 ピクセル",
        (Language::French, "1 pixel") => "1 pixel",
        (Language::Russian, "1 pixel") => "1 пиксель",
        (Language::Chinese, "Hide") => "隐藏",
        (Language::Japanese, "Hide") => "非表示",
        (Language::French, "Hide") => "Masquer",
        (Language::Russian, "Hide") => "Скрыть",
        (Language::Chinese, "Show") => "显示",
        (Language::Japanese, "Show") => "表示",
        (Language::French, "Show") => "Afficher",
        (Language::Russian, "Show") => "Показать",
        (Language::Chinese, "Select") => "选择",
        (Language::Japanese, "Select") => "選択",
        (Language::French, "Select") => "Sélectionner",
        (Language::Russian, "Select") => "Выбрать",
        (Language::Chinese, "Rename") => "重命名",
        (Language::Japanese, "Rename") => "名前を変更",
        (Language::French, "Rename") => "Renommer",
        (Language::Russian, "Rename") => "Переименовать",
        (Language::Chinese, "Rename layer") => "重命名图层",
        (Language::Japanese, "Rename layer") => "レイヤー名を変更",
        (Language::French, "Rename layer") => "Renommer le calque",
        (Language::Russian, "Rename layer") => "Переименовать слой",
        (Language::Chinese, "Toggle layer visibility") => "切换图层可见性",
        (Language::Japanese, "Toggle layer visibility") => "レイヤーの表示を切り替え",
        (Language::French, "Toggle layer visibility") => "Basculer la visibilité du calque",
        (Language::Russian, "Toggle layer visibility") => "Переключить видимость слоя",
        (Language::Chinese, "Move active layer up") => "上移当前图层",
        (Language::Japanese, "Move active layer up") => "現在のレイヤーを上へ",
        (Language::French, "Move active layer up") => "Monter le calque actif",
        (Language::Russian, "Move active layer up") => "Переместить активный слой выше",
        (Language::Chinese, "Move active layer down") => "下移当前图层",
        (Language::Japanese, "Move active layer down") => "現在のレイヤーを下へ",
        (Language::French, "Move active layer down") => "Descendre le calque actif",
        (Language::Russian, "Move active layer down") => "Переместить активный слой ниже",
        (Language::Chinese, "Move layer up") => "上移图层",
        (Language::Japanese, "Move layer up") => "レイヤーを上へ",
        (Language::French, "Move layer up") => "Monter le calque",
        (Language::Russian, "Move layer up") => "Переместить слой выше",
        (Language::Chinese, "Move layer down") => "下移图层",
        (Language::Japanese, "Move layer down") => "レイヤーを下へ",
        (Language::French, "Move layer down") => "Descendre le calque",
        (Language::Russian, "Move layer down") => "Переместить слой ниже",
        (Language::Chinese, "Undo / Redo") => "撤销 / 重做",
        (Language::Japanese, "Undo / Redo") => "元に戻す / やり直す",
        (Language::French, "Undo / Redo") => "Annuler / Rétablir",
        (Language::Russian, "Undo / Redo") => "Отменить / Повторить",
        (Language::Chinese, "layers") => "个图层",
        (Language::Japanese, "layers") => "レイヤー",
        (Language::French, "layers") => "calques",
        (Language::Russian, "layers") => "слоёв",
        (Language::Chinese, "Canvas after apply") => "应用后的画布",
        (Language::Japanese, "Canvas after apply") => "適用後のキャンバス",
        (Language::French, "Canvas after apply") => "Toile après application",
        (Language::Russian, "Canvas after apply") => "Холст после применения",
        (Language::Chinese, "New top layer") => "新的顶层",
        (Language::Japanese, "New top layer") => "新しい最上位レイヤー",
        (Language::French, "New top layer") => "Nouveau calque supérieur",
        (Language::Russian, "New top layer") => "Новый верхний слой",
        (Language::Chinese, "Apply generated layer") => "应用生成图层",
        (Language::Japanese, "Apply generated layer") => "生成レイヤーを適用",
        (Language::French, "Apply generated layer") => "Appliquer le calque généré",
        (Language::Russian, "Apply generated layer") => "Применить созданный слой",
        (Language::Chinese, "Close generator") => "关闭生成器",
        (Language::Japanese, "Close generator") => "ジェネレーターを閉じる",
        (Language::French, "Close generator") => "Fermer le générateur",
        (Language::Russian, "Close generator") => "Закрыть генератор",
        (Language::Chinese, "Artwork generators") => "作品生成器",
        (Language::Japanese, "Artwork generators") => "アートワークジェネレーター",
        (Language::French, "Artwork generators") => "Générateurs d’œuvre",
        (Language::Russian, "Artwork generators") => "Генераторы изображений",
        (Language::Chinese, "Generator tab") => "生成器标签",
        (Language::Japanese, "Generator tab") => "ジェネレータータブ",
        (Language::French, "Generator tab") => "Onglet du générateur",
        (Language::Russian, "Generator tab") => "Вкладка генератора",
        (Language::Chinese, "Awaiting input") => "等待输入",
        (Language::Japanese, "Awaiting input") => "入力待ち",
        (Language::French, "Awaiting input") => "En attente d’entrée",
        (Language::Russian, "Awaiting input") => "Ожидание ввода",
        (Language::Chinese, "Decoding your image…") => "正在解码图片…",
        (Language::Japanese, "Decoding your image…") => "画像をデコード中…",
        (Language::French, "Decoding your image…") => "Décodage de l’image…",
        (Language::Russian, "Decoding your image…") => "Декодирование изображения…",
        (Language::Chinese, "Choose an image to generate a preview.") => "选择图片以生成预览。",
        (Language::Japanese, "Choose an image to generate a preview.") => {
            "画像を選択してプレビューを生成してください。"
        }
        (Language::French, "Choose an image to generate a preview.") => {
            "Choisissez une image pour créer l’aperçu."
        }
        (Language::Russian, "Choose an image to generate a preview.") => {
            "Выберите изображение для предпросмотра."
        }
        (Language::Chinese, "Template") => "模板",
        (Language::Japanese, "Template") => "テンプレート",
        (Language::French, "Template") => "Modèle",
        (Language::Russian, "Template") => "Шаблон",
        (Language::Chinese, "No estimate") => "无估算",
        (Language::Japanese, "No estimate") => "推定なし",
        (Language::French, "No estimate") => "Aucune estimation",
        (Language::Russian, "No estimate") => "Нет оценки",
        (Language::Chinese, "target level") => "目标等级",
        (Language::Japanese, "target level") => "目標レベル",
        (Language::French, "target level") => "niveau cible",
        (Language::Russian, "target level") => "целевой уровень",
        (Language::Chinese, "contributions") => "项贡献",
        (Language::Japanese, "contributions") => "件のコントリビューション",
        (Language::French, "contributions") => "contributions",
        (Language::Russian, "contributions") => "вкладов",
        (Language::Chinese, "level") => "等级",
        (Language::Japanese, "level") => "レベル",
        (Language::French, "level") => "niveau",
        (Language::Russian, "level") => "уровень",
        (Language::Chinese, "Not queried") => "未查询",
        (Language::Japanese, "Not queried") => "未照会",
        (Language::French, "Not queried") => "Non interrogé",
        (Language::Russian, "Not queried") => "Не запрошено",
        (Language::Chinese, "No observation") => "无观测",
        (Language::Japanese, "No observation") => "観測なし",
        (Language::French, "No observation") => "Aucune observation",
        (Language::Russian, "No observation") => "Нет наблюдений",
        (Language::Chinese, "estimated") => "预计",
        (Language::Japanese, "estimated") => "推定",
        (Language::French, "estimated") => "estimé",
        (Language::Russian, "estimated") => "оценка",
        (Language::Chinese, "commits") => "次提交",
        (Language::Japanese, "commits") => "コミット",
        (Language::French, "commits") => "commits",
        (Language::Russian, "commits") => "коммитов",
        (Language::Chinese, "Estimated contribution graph") => "预计贡献图",
        (Language::Japanese, "Estimated contribution graph") => "推定コントリビューショングラフ",
        (Language::French, "Estimated contribution graph") => "Graphe estimé des contributions",
        (Language::Russian, "Estimated contribution graph") => "Оценка графика вклада",
        (Language::Chinese, "User-defined minimum contribution counts.") => {
            "由用户定义的最低贡献数量。"
        }
        (Language::Japanese, "User-defined minimum contribution counts.") => {
            "ユーザーが定義する最小コントリビューション数。"
        }
        (Language::French, "User-defined minimum contribution counts.") => {
            "Nombre minimal de contributions défini par l’utilisateur."
        }
        (Language::Russian, "User-defined minimum contribution counts.") => {
            "Минимальное число вкладов, заданное пользователем."
        }
        (
            Language::Chinese,
            "Minimum counts consistent with the observed count and level pairs.",
        ) => "与已观测数量和等级组合一致的最低数量。",
        (
            Language::Japanese,
            "Minimum counts consistent with the observed count and level pairs.",
        ) => "観測された件数とレベルの組に合う最小件数。",
        (
            Language::French,
            "Minimum counts consistent with the observed count and level pairs.",
        ) => "Nombres minimaux cohérents avec les couples observés de nombres et niveaux.",
        (
            Language::Russian,
            "Minimum counts consistent with the observed count and level pairs.",
        ) => "Минимальные значения, согласованные с наблюдаемыми парами числа и уровня.",
        (
            Language::Chinese,
            "Observed thresholds rescaled to the projected peak, with bounded recalculation.",
        ) => "将观测阈值按预计峰值缩放，并限制重新计算次数。",
        (
            Language::Japanese,
            "Observed thresholds rescaled to the projected peak, with bounded recalculation.",
        ) => "観測閾値を予測ピークに合わせて再スケールし、再計算回数を制限します。",
        (
            Language::French,
            "Observed thresholds rescaled to the projected peak, with bounded recalculation.",
        ) => "Seuils observés redimensionnés selon le pic prévu, avec recalcul limité.",
        (
            Language::Russian,
            "Observed thresholds rescaled to the projected peak, with bounded recalculation.",
        ) => "Наблюдаемые пороги масштабируются по прогнозируемому пику с ограниченным пересчётом.",
        (Language::Chinese, "Total exceeds the selected budget of") => "总数超过所选预算",
        (Language::Japanese, "Total exceeds the selected budget of") => {
            "合計が選択した予算を超えています："
        }
        (Language::French, "Total exceeds the selected budget of") => {
            "Le total dépasse le budget choisi de"
        }
        (Language::Russian, "Total exceeds the selected budget of") => {
            "Общее число превышает выбранный бюджет"
        }
        (Language::Chinese, "dates exceed the daily budget of") => "个日期超过每日预算",
        (Language::Japanese, "dates exceed the daily budget of") => "日が日別予算を超えています",
        (Language::French, "dates exceed the daily budget of") => {
            "dates dépassent le budget journalier de"
        }
        (Language::Russian, "dates exceed the daily budget of") => "дней превышают дневной бюджет",
        (Language::Chinese, "commits per day") => "次 / 日",
        (Language::Japanese, "commits per day") => "コミット / 日",
        (Language::French, "commits per day") => "commits par jour",
        (Language::Russian, "commits per day") => "коммитов в день",
        (Language::Chinese, "painted dates are after the snapshot date.") => {
            "个格子画在快照日期之后。请擦除这些格子，或等日期到来后刷新贡献。"
        }
        (Language::Japanese, "painted dates are after the snapshot date.") => {
            "件の日付がスナップショット日より後です。"
        }
        (Language::French, "painted dates are after the snapshot date.") => {
            "dates dessinées sont postérieures à la date de l’instantané."
        }
        (Language::Russian, "painted dates are after the snapshot date.") => {
            "нарисованных дат позже даты снимка."
        }
        (Language::Chinese, "past dates have no observation.") => "个过去日期没有观测数据。",
        (Language::Japanese, "past dates have no observation.") => {
            "件の過去の日付に観測がありません。"
        }
        (Language::French, "past dates have no observation.") => {
            "dates passées n’ont aucune observation."
        }
        (Language::Russian, "past dates have no observation.") => {
            "прошлых дат не имеют наблюдений."
        }
        (
            Language::Chinese,
            "Reported GitHub total differs from the observed daily total; refresh before generating.",
        ) => "GitHub 报告总数与每日观测总数不同；生成前请刷新。",
        (
            Language::Japanese,
            "Reported GitHub total differs from the observed daily total; refresh before generating.",
        ) => "GitHub の合計と日別観測合計が異なります。生成前に更新してください。",
        (
            Language::French,
            "Reported GitHub total differs from the observed daily total; refresh before generating.",
        ) => "Le total GitHub diffère du total journalier observé ; actualisez avant de générer.",
        (
            Language::Russian,
            "Reported GitHub total differs from the observed daily total; refresh before generating.",
        ) => {
            "Общий показатель GitHub отличается от суммы по дням; обновите данные перед созданием."
        }
        (
            Language::Chinese,
            "Relative estimate did not converge within the iteration/budget limit.",
        ) => "相对估算未能在迭代 / 预算限制内收敛。",
        (
            Language::Japanese,
            "Relative estimate did not converge within the iteration/budget limit.",
        ) => "相対推定が反復回数または予算の上限内で収束しませんでした。",
        (
            Language::French,
            "Relative estimate did not converge within the iteration/budget limit.",
        ) => "L’estimation relative n’a pas convergé dans les limites d’itération ou de budget.",
        (
            Language::Russian,
            "Relative estimate did not converge within the iteration/budget limit.",
        ) => "Относительная оценка не сошлась в пределах итераций или бюджета.",
        (
            Language::Chinese,
            "dates exceed their desired level under this model. Existing contributions cannot be removed by additions.",
        ) => "天的原有颜色预计比图案更深。补齐模式会保留这些天的贡献，不再新增提交。",
        (
            Language::Japanese,
            "dates exceed their desired level under this model. Existing contributions cannot be removed by additions.",
        ) => {
            "日がこのモデルの目標レベルを超えています。追加コミットで既存のコントリビューションは削除できません。"
        }
        (
            Language::French,
            "dates exceed their desired level under this model. Existing contributions cannot be removed by additions.",
        ) => {
            "dates dépassent le niveau cible de ce modèle. Les ajouts ne peuvent pas supprimer des contributions existantes."
        }
        (
            Language::Russian,
            "dates exceed their desired level under this model. Existing contributions cannot be removed by additions.",
        ) => "дней превышают целевой уровень модели. Добавления не удаляют существующий вклад.",
        (Language::Chinese, "dates are estimated below their target level.") => {
            "个日期预计低于目标等级。"
        }
        (Language::Japanese, "dates are estimated below their target level.") => {
            "日の予測レベルが目標を下回ります。"
        }
        (Language::French, "dates are estimated below their target level.") => {
            "dates sont estimées sous leur niveau cible."
        }
        (Language::Russian, "dates are estimated below their target level.") => {
            "дней предположительно ниже целевого уровня."
        }
        (Language::Chinese, "Matches") => "匹配",
        (Language::Japanese, "Matches") => "一致",
        (Language::French, "Matches") => "Correspond",
        (Language::Russian, "Matches") => "Совпадает",
        (Language::Chinese, "Add commits") => "新增提交",
        (Language::Japanese, "Add commits") => "コミットを追加",
        (Language::French, "Add commits") => "Ajouter des commits",
        (Language::Russian, "Add commits") => "Добавить коммиты",
        (Language::Chinese, "Existing above target") => "已有贡献高于目标",
        (Language::Japanese, "Existing above target") => "既存の貢献が目標を超過",
        (Language::French, "Existing above target") => "Existant au-dessus de la cible",
        (Language::Russian, "Existing above target") => "Существующий вклад выше цели",
        (Language::Chinese, "Estimate below target") => "预计低于目标",
        (Language::Japanese, "Estimate below target") => "目標未満の推定",
        (Language::French, "Estimate below target") => "Estimation sous la cible",
        (Language::Russian, "Estimate below target") => "Оценка ниже цели",
        (Language::Chinese, "Future date") => "未来日期",
        (Language::Japanese, "Future date") => "未来の日付",
        (Language::French, "Future date") => "Date future",
        (Language::Russian, "Future date") => "Будущая дата",
        (Language::Chinese, "Missing data") => "缺少数据",
        (Language::Japanese, "Missing data") => "データなし",
        (Language::French, "Missing data") => "Données manquantes",
        (Language::Russian, "Missing data") => "Нет данных",
        (Language::Chinese, "Over daily limit") => "超过每日上限",
        (Language::Japanese, "Over daily limit") => "日別上限超過",
        (Language::French, "Over daily limit") => "Limite journalière dépassée",
        (Language::Russian, "Over daily limit") => "Превышен дневной лимит",
        (Language::Chinese, "Date") => "日期",
        (Language::Japanese, "Date") => "日付",
        (Language::French, "Date") => "Date",
        (Language::Russian, "Date") => "Дата",
        (Language::Chinese, "Current") => "当前",
        (Language::Japanese, "Current") => "現在",
        (Language::French, "Current") => "Actuel",
        (Language::Russian, "Current") => "Текущий",
        (Language::Chinese, "Target") => "目标",
        (Language::Japanese, "Target") => "目標",
        (Language::French, "Target") => "Cible",
        (Language::Russian, "Target") => "Цель",
        (Language::Chinese, "Add") => "新增",
        (Language::Japanese, "Add") => "追加",
        (Language::French, "Add") => "Ajouter",
        (Language::Russian, "Add") => "Добавить",
        (Language::Chinese, "Estimated") => "预计",
        (Language::Japanese, "Estimated") => "推定",
        (Language::French, "Estimated") => "Estimé",
        (Language::Russian, "Estimated") => "Оценка",
        (Language::Chinese, "Status") => "状态",
        (Language::Japanese, "Status") => "状態",
        (Language::French, "Status") => "Statut",
        (Language::Russian, "Status") => "Статус",
        (Language::Chinese, "Fetched") => "获取时间",
        (Language::Japanese, "Fetched") => "取得日時",
        (Language::French, "Fetched") => "Récupéré",
        (Language::Russian, "Fetched") => "Получено",
        (Language::Chinese, "Observed through") => "观测截至",
        (Language::Japanese, "Observed through") => "観測終了",
        (Language::French, "Observed through") => "Observé jusqu’au",
        (Language::Russian, "Observed through") => "Наблюдения по",
        (Language::Chinese, "API points remaining") => "API 点数剩余",
        (Language::Japanese, "API points remaining") => "API ポイント残り",
        (Language::French, "API points remaining") => "points API restants",
        (Language::Russian, "API points remaining") => "осталось очков API",
        (Language::Chinese, "Restored local project") => "已恢复本地项目",
        (Language::Japanese, "Restored local project") => "ローカルプロジェクトを復元しました",
        (Language::French, "Restored local project") => "Projet local restauré",
        (Language::Russian, "Restored local project") => "Локальный проект восстановлен",
        (Language::Chinese, "Ready to draw") => "可以开始绘制",
        (Language::Japanese, "Ready to draw") => "描画できます",
        (Language::French, "Ready to draw") => "Prêt à dessiner",
        (Language::Russian, "Ready to draw") => "Готово к рисованию",
        (Language::Chinese, "Local storage unavailable") => "本地存储不可用",
        (Language::Japanese, "Local storage unavailable") => "ローカルストレージを利用できません",
        (Language::French, "Local storage unavailable") => "Stockage local indisponible",
        (Language::Russian, "Local storage unavailable") => "Локальное хранилище недоступно",
        (Language::Chinese, "Could not save project locally") => "无法在本地保存项目",
        (Language::Japanese, "Could not save project locally") => {
            "プロジェクトをローカルに保存できませんでした"
        }
        (Language::French, "Could not save project locally") => {
            "Impossible d’enregistrer le projet localement"
        }
        (Language::Russian, "Could not save project locally") => {
            "Не удалось сохранить проект локально"
        }
        (Language::Chinese, "Could not serialize project") => "无法序列化项目",
        (Language::Japanese, "Could not serialize project") => {
            "プロジェクトをシリアル化できませんでした"
        }
        (Language::French, "Could not serialize project") => "Impossible de sérialiser le projet",
        (Language::Russian, "Could not serialize project") => "Не удалось сериализовать проект",
        (Language::Chinese, "Could not read file") => "无法读取文件",
        (Language::Japanese, "Could not read file") => "ファイルを読み取れませんでした",
        (Language::French, "Could not read file") => "Impossible de lire le fichier",
        (Language::Russian, "Could not read file") => "Не удалось прочитать файл",
        (Language::Chinese, "The project layers do not match the calendar.") => {
            "项目图层与日历不匹配。"
        }
        (Language::Japanese, "The project layers do not match the calendar.") => {
            "プロジェクトのレイヤーがカレンダーと一致しません。"
        }
        (Language::French, "The project layers do not match the calendar.") => {
            "Les calques du projet ne correspondent pas au calendrier."
        }
        (Language::Russian, "The project layers do not match the calendar.") => {
            "Слои проекта не соответствуют календарю."
        }
        (Language::Chinese, "Unsupported project version.") => "不支持的项目版本。",
        (Language::Japanese, "Unsupported project version.") => {
            "未対応のプロジェクトバージョンです。"
        }
        (Language::French, "Unsupported project version.") => {
            "Version de projet non prise en charge."
        }
        (Language::Russian, "Unsupported project version.") => "Неподдерживаемая версия проекта.",
        (Language::Chinese, "Show the active layer before drawing") => "绘制前请显示当前图层",
        (Language::Japanese, "Show the active layer before drawing") => {
            "描画する前に現在のレイヤーを表示してください"
        }
        (Language::French, "Show the active layer before drawing") => {
            "Affichez le calque actif avant de dessiner"
        }
        (Language::Russian, "Show the active layer before drawing") => {
            "Перед рисованием включите активный слой"
        }
        (
            Language::Chinese,
            "Changing the range clips some artwork. Continue? You can undo this.",
        ) => "更改范围会裁剪部分作品。继续吗？之后可以撤销。",
        (
            Language::Japanese,
            "Changing the range clips some artwork. Continue? You can undo this.",
        ) => "範囲を変更すると一部の作品が切り取られます。続けますか？元に戻せます。",
        (
            Language::French,
            "Changing the range clips some artwork. Continue? You can undo this.",
        ) => {
            "Le changement de plage rogne une partie de l’œuvre. Continuer ? Vous pourrez annuler."
        }
        (
            Language::Russian,
            "Changing the range clips some artwork. Continue? You can undo this.",
        ) => "Изменение диапазона обрежет часть рисунка. Продолжить? Это можно отменить.",
        (Language::Chinese, "Image file exceeds the 10 MiB limit.") => "图片文件超过 10 MiB 限制。",
        (Language::Japanese, "Image file exceeds the 10 MiB limit.") => {
            "画像ファイルが 10 MiB の上限を超えています。"
        }
        (Language::French, "Image file exceeds the 10 MiB limit.") => {
            "L’image dépasse la limite de 10 Mio."
        }
        (Language::Russian, "Image file exceeds the 10 MiB limit.") => {
            "Файл изображения превышает лимит 10 МиБ."
        }
        (Language::Chinese, "Could not read image file.") => "无法读取图片文件。",
        (Language::Japanese, "Could not read image file.") => {
            "画像ファイルを読み取れませんでした。"
        }
        (Language::French, "Could not read image file.") => "Impossible de lire le fichier image.",
        (Language::Russian, "Could not read image file.") => {
            "Не удалось прочитать файл изображения."
        }
        (Language::Chinese, "Project file is too large.") => "项目文件过大。",
        (Language::Japanese, "Project file is too large.") => {
            "プロジェクトファイルが大きすぎます。"
        }
        (Language::French, "Project file is too large.") => {
            "Le fichier du projet est trop volumineux."
        }
        (Language::Russian, "Project file is too large.") => "Файл проекта слишком большой.",
        (Language::Chinese, "GitHub rate limit reached. Refresh later.") => {
            "已达到 GitHub 速率限制。请稍后刷新。"
        }
        (Language::Japanese, "GitHub rate limit reached. Refresh later.") => {
            "GitHub のレート制限に達しました。後で更新してください。"
        }
        (Language::French, "GitHub rate limit reached. Refresh later.") => {
            "Limite GitHub atteinte. Réessayez plus tard."
        }
        (Language::Russian, "GitHub rate limit reached. Refresh later.") => {
            "Достигнут лимит запросов GitHub. Повторите позже."
        }
        (Language::Chinese, "GitHub API could not be reached. Check the network and retry.") => {
            "无法连接 GitHub API。请检查网络后重试。"
        }
        (Language::Japanese, "GitHub API could not be reached. Check the network and retry.") => {
            "GitHub API に接続できません。ネットワークを確認して再試行してください。"
        }
        (Language::French, "GitHub API could not be reached. Check the network and retry.") => {
            "API GitHub injoignable. Vérifiez le réseau et réessayez."
        }
        (Language::Russian, "GitHub API could not be reached. Check the network and retry.") => {
            "Не удалось подключиться к API GitHub. Проверьте сеть и повторите попытку."
        }
        (
            Language::Chinese,
            "GitHub returned an invalid or inconsistent calendar. Refresh before planning.",
        ) => "GitHub 返回了无效或不一致的日历。请刷新后再计划。",
        (
            Language::Japanese,
            "GitHub returned an invalid or inconsistent calendar. Refresh before planning.",
        ) => "GitHub が無効または不整合なカレンダーを返しました。計画前に更新してください。",
        (
            Language::French,
            "GitHub returned an invalid or inconsistent calendar. Refresh before planning.",
        ) => {
            "GitHub a renvoyé un calendrier invalide ou incohérent. Actualisez avant de planifier."
        }
        (
            Language::Russian,
            "GitHub returned an invalid or inconsistent calendar. Refresh before planning.",
        ) => {
            "GitHub вернул неверный или противоречивый календарь. Обновите данные перед планированием."
        }
        (
            Language::Chinese,
            "GitHub rejected the configured credential. Check gh auth status or GITHUB_TOKEN.",
        ) => "GitHub 拒绝了已配置的凭据。请检查 gh auth status 或 GITHUB_TOKEN。",
        (
            Language::Japanese,
            "GitHub rejected the configured credential. Check gh auth status or GITHUB_TOKEN.",
        ) => {
            "GitHub が設定済みの認証情報を拒否しました。gh auth status または GITHUB_TOKEN を確認してください。"
        }
        (
            Language::French,
            "GitHub rejected the configured credential. Check gh auth status or GITHUB_TOKEN.",
        ) => {
            "GitHub a refusé les identifiants configurés. Vérifiez gh auth status ou GITHUB_TOKEN."
        }
        (
            Language::Russian,
            "GitHub rejected the configured credential. Check gh auth status or GITHUB_TOKEN.",
        ) => {
            "GitHub отклонил настроенные учётные данные. Проверьте gh auth status или GITHUB_TOKEN."
        }
        (
            Language::Chinese,
            "GitHub returned an authorization or GraphQL error. Check the credential's read access.",
        ) => "GitHub 返回了授权或 GraphQL 错误。请检查凭据的读取权限。",
        (
            Language::Japanese,
            "GitHub returned an authorization or GraphQL error. Check the credential's read access.",
        ) => {
            "GitHub が認証または GraphQL エラーを返しました。認証情報の読み取り権限を確認してください。"
        }
        (
            Language::French,
            "GitHub returned an authorization or GraphQL error. Check the credential's read access.",
        ) => "GitHub a renvoyé une erreur d’autorisation ou GraphQL. Vérifiez l’accès en lecture.",
        (
            Language::Russian,
            "GitHub returned an authorization or GraphQL error. Check the credential's read access.",
        ) => "GitHub вернул ошибку авторизации или GraphQL. Проверьте права чтения.",
        (
            Language::Chinese,
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        ) => "启动本地后端时使用 --use-gh，或先设置 GITHUB_TOKEN。",
        (
            Language::Japanese,
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        ) => {
            "ローカルバックエンドを --use-gh で起動するか、起動前に GITHUB_TOKEN を設定してください。"
        }
        (
            Language::French,
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        ) => {
            "Démarrez le serveur local avec --use-gh ou définissez GITHUB_TOKEN avant son lancement."
        }
        (
            Language::Russian,
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        ) => "Запустите локальный сервер с --use-gh или задайте GITHUB_TOKEN перед запуском.",
        (Language::Chinese, "A contribution request is already running. Retry shortly.") => {
            "贡献请求正在处理中。请稍后重试。"
        }
        (Language::Japanese, "A contribution request is already running. Retry shortly.") => {
            "コントリビューションのリクエストを処理中です。少し待って再試行してください。"
        }
        (Language::French, "A contribution request is already running. Retry shortly.") => {
            "Une requête de contribution est déjà en cours. Réessayez bientôt."
        }
        (Language::Russian, "A contribution request is already running. Retry shortly.") => {
            "Запрос вклада уже выполняется. Повторите попытку позже."
        }
        (Language::Chinese, "Invalid project:") => "项目无效：",
        (Language::Japanese, "Invalid project:") => "プロジェクトが無効です：",
        (Language::French, "Invalid project:") => "Projet invalide :",
        (Language::Russian, "Invalid project:") => "Недопустимый проект:",
        (Language::Chinese, "Saved project could not be loaded:") => "无法加载已保存的项目：",
        (Language::Japanese, "Saved project could not be loaded:") => {
            "保存済みプロジェクトを読み込めませんでした："
        }
        (Language::French, "Saved project could not be loaded:") => {
            "Impossible de charger le projet enregistré :"
        }
        (Language::Russian, "Saved project could not be loaded:") => {
            "Не удалось загрузить сохранённый проект:"
        }
        (Language::Chinese, "Paint by clicking or dragging across cells.") => {
            "点击或拖动单元格进行绘制。"
        }
        (Language::Japanese, "Paint by clicking or dragging across cells.") => {
            "セルをクリックまたはドラッグして描画します。"
        }
        (Language::French, "Paint by clicking or dragging across cells.") => {
            "Peignez en cliquant ou en faisant glisser sur les cellules."
        }
        (Language::Russian, "Paint by clicking or dragging across cells.") => {
            "Рисуйте щелчком или перетаскиванием по ячейкам."
        }
        (Language::Chinese, "Erase pixels from the active layer.") => "擦除当前图层中的像素。",
        (Language::Japanese, "Erase pixels from the active layer.") => {
            "現在のレイヤーのピクセルを消去します。"
        }
        (Language::French, "Erase pixels from the active layer.") => {
            "Effacez les pixels du calque actif."
        }
        (Language::Russian, "Erase pixels from the active layer.") => {
            "Стирайте пиксели активного слоя."
        }
        (Language::Chinese, "Fill a connected region of matching color.") => "填充相连的同色区域。",
        (Language::Japanese, "Fill a connected region of matching color.") => {
            "同じ色の連結領域を塗りつぶします。"
        }
        (Language::French, "Fill a connected region of matching color.") => {
            "Remplissez une zone connexe de couleur identique."
        }
        (Language::Russian, "Fill a connected region of matching color.") => {
            "Залейте связанную область одинакового цвета."
        }
        (Language::Chinese, "Select the contribution level of a cell.") => "选取单元格的贡献等级。",
        (Language::Japanese, "Select the contribution level of a cell.") => {
            "セルのコントリビューションレベルを選択します。"
        }
        (Language::French, "Select the contribution level of a cell.") => {
            "Sélectionnez le niveau de contribution d’une cellule."
        }
        (Language::Russian, "Select the contribution level of a cell.") => {
            "Выберите уровень вклада ячейки."
        }
        (Language::Chinese, "Drag between the two endpoints.") => "在两个端点之间拖动。",
        (Language::Japanese, "Drag between the two endpoints.") => "両端点の間をドラッグします。",
        (Language::French, "Drag between the two endpoints.") => {
            "Faites glisser entre les deux extrémités."
        }
        (Language::Russian, "Drag between the two endpoints.") => {
            "Перетащите между двумя конечными точками."
        }
        (Language::Chinese, "Drag to outline a rectangle.") => "拖动以绘制矩形轮廓。",
        (Language::Japanese, "Drag to outline a rectangle.") => {
            "ドラッグして長方形の輪郭を描きます。"
        }
        (Language::French, "Drag to outline a rectangle.") => {
            "Faites glisser pour tracer un rectangle."
        }
        (Language::Russian, "Drag to outline a rectangle.") => {
            "Перетащите, чтобы очертить прямоугольник."
        }
        (Language::Chinese, "Drag to define the ellipse bounds.") => "拖动以确定椭圆边界。",
        (Language::Japanese, "Drag to define the ellipse bounds.") => {
            "ドラッグして楕円の範囲を指定します。"
        }
        (Language::French, "Drag to define the ellipse bounds.") => {
            "Faites glisser pour définir les limites de l’ellipse."
        }
        (Language::Russian, "Drag to define the ellipse bounds.") => {
            "Перетащите, чтобы задать границы эллипса."
        }
        (Language::Chinese, "Drag the canvas to move around.") => "拖动画布以移动视图。",
        (Language::Japanese, "Drag the canvas to move around.") => {
            "キャンバスをドラッグして移動します。"
        }
        (Language::French, "Drag the canvas to move around.") => {
            "Faites glisser la toile pour la déplacer."
        }
        (Language::Russian, "Drag the canvas to move around.") => {
            "Перетаскивайте холст для перемещения."
        }
        (Language::Chinese, "Import image file") => "导入图片文件",
        (Language::Japanese, "Import image file") => "画像ファイルを読み込む",
        (Language::French, "Import image file") => "Importer un fichier image",
        (Language::Russian, "Import image file") => "Импортировать файл изображения",
        (Language::Chinese, "Imported source image") => "已导入的源图片",
        (Language::Japanese, "Imported source image") => "読み込んだ元画像",
        (Language::French, "Imported source image") => "Image source importée",
        (Language::Russian, "Imported source image") => "Импортированное исходное изображение",
        (Language::Chinese, "Replace image") => "替换图片",
        (Language::Japanese, "Replace image") => "画像を置き換える",
        (Language::French, "Replace image") => "Remplacer l’image",
        (Language::Russian, "Replace image") => "Заменить изображение",
        (Language::Chinese, "PNG, JPG or WebP · max 10 MiB") => "PNG、JPG 或 WebP · 最大 10 MiB",
        (Language::Japanese, "PNG, JPG or WebP · max 10 MiB") => "PNG、JPG、WebP · 最大 10 MiB",
        (Language::French, "PNG, JPG or WebP · max 10 MiB") => "PNG, JPG ou WebP · max 10 Mio",
        (Language::Russian, "PNG, JPG or WebP · max 10 MiB") => "PNG, JPG или WebP · до 10 МиБ",
        (Language::Chinese, "Image fit") => "图片适配",
        (Language::Japanese, "Image fit") => "画像の配置",
        (Language::French, "Image fit") => "Ajustement de l’image",
        (Language::Russian, "Image fit") => "Подгонка изображения",
        (Language::Chinese, "Contain · preserve aspect") => "包含 · 保持比例",
        (Language::Japanese, "Contain · preserve aspect") => "全体表示 · 縦横比を保持",
        (Language::French, "Contain · preserve aspect") => "Contenir · conserver les proportions",
        (Language::Russian, "Contain · preserve aspect") => "Вписать · сохранить пропорции",
        (Language::Chinese, "Cover · crop to fill") => "覆盖 · 裁剪填充",
        (Language::Japanese, "Cover · crop to fill") => "カバー · 切り抜いて埋める",
        (Language::French, "Cover · crop to fill") => "Couvrir · recadrer",
        (Language::Russian, "Cover · crop to fill") => "Заполнить · обрезать",
        (Language::Chinese, "Stretch to calendar") => "拉伸至日历",
        (Language::Japanese, "Stretch to calendar") => "カレンダーに合わせて伸縮",
        (Language::French, "Stretch to calendar") => "Étirer au calendrier",
        (Language::Russian, "Stretch to calendar") => "Растянуть по календарю",
        (Language::Chinese, "Scale") => "缩放",
        (Language::Japanese, "Scale") => "拡大率",
        (Language::French, "Scale") => "Échelle",
        (Language::Russian, "Scale") => "Масштаб",
        (Language::Chinese, "Brightness") => "亮度",
        (Language::Japanese, "Brightness") => "明るさ",
        (Language::French, "Brightness") => "Luminosité",
        (Language::Russian, "Brightness") => "Яркость",
        (Language::Chinese, "Contrast") => "对比度",
        (Language::Japanese, "Contrast") => "コントラスト",
        (Language::French, "Contrast") => "Contraste",
        (Language::Russian, "Contrast") => "Контраст",
        (Language::Chinese, "Image algorithm") => "图片算法",
        (Language::Japanese, "Image algorithm") => "画像アルゴリズム",
        (Language::French, "Image algorithm") => "Algorithme d’image",
        (Language::Russian, "Image algorithm") => "Алгоритм изображения",
        (Language::Chinese, "Nearest neighbor · five levels") => "最近邻 · 五个等级",
        (Language::Japanese, "Nearest neighbor · five levels") => "最近傍 · 5 段階",
        (Language::French, "Nearest neighbor · five levels") => {
            "Plus proche voisin · cinq niveaux"
        }
        (Language::Russian, "Nearest neighbor · five levels") => "Ближайший сосед · пять уровней",
        (Language::Chinese, "Ordered · Bayer 4×4") => "有序 · Bayer 4×4",
        (Language::Japanese, "Ordered · Bayer 4×4") => "規則 · Bayer 4×4",
        (Language::French, "Ordered · Bayer 4×4") => "Ordonné · Bayer 4×4",
        (Language::Russian, "Ordered · Bayer 4×4") => "Упорядоченный · Bayer 4×4",
        (Language::Chinese, "Threshold · two levels") => "阈值 · 两个等级",
        (Language::Japanese, "Threshold · two levels") => "しきい値 · 2 段階",
        (Language::French, "Threshold · two levels") => "Seuil · deux niveaux",
        (Language::Russian, "Threshold · two levels") => "Порог · два уровня",
        (Language::Chinese, "Dither strength") => "抖动强度",
        (Language::Japanese, "Dither strength") => "ディザ強度",
        (Language::French, "Dither strength") => "Intensité du tramage",
        (Language::Russian, "Dither strength") => "Интенсивность дизеринга",
        (Language::Chinese, "Threshold") => "阈值",
        (Language::Japanese, "Threshold") => "しきい値",
        (Language::French, "Threshold") => "Seuil",
        (Language::Russian, "Threshold") => "Порог",
        (Language::Chinese, "Bitmap text") => "位图文字",
        (Language::Japanese, "Bitmap text") => "ビットマップ文字",
        (Language::French, "Bitmap text") => "Texte bitmap",
        (Language::Russian, "Bitmap text") => "Растровый текст",
        (Language::Chinese, "Enter text") => "输入文字",
        (Language::Japanese, "Enter text") => "テキストを入力",
        (Language::French, "Enter text") => "Saisir le texte",
        (Language::Russian, "Enter text") => "Введите текст",
        (Language::Chinese, "Letter spacing") => "字间距",
        (Language::Japanese, "Letter spacing") => "文字間隔",
        (Language::French, "Letter spacing") => "Espacement des lettres",
        (Language::Russian, "Letter spacing") => "Межбуквенный интервал",
        (Language::Chinese, "Text intensity") => "文字强度",
        (Language::Japanese, "Text intensity") => "文字の強度",
        (Language::French, "Text intensity") => "Intensité du texte",
        (Language::Russian, "Text intensity") => "Интенсивность текста",
        (
            Language::Chinese,
            "Text never spills into an incomplete week. Reduce letter spacing or shorten the text if needed.",
        ) => "文字不会延伸到不完整周。如有需要，请减小字间距或缩短文字。",
        (
            Language::Japanese,
            "Text never spills into an incomplete week. Reduce letter spacing or shorten the text if needed.",
        ) => {
            "文字は不完全な週にはみ出しません。必要に応じて文字間隔を狭めるか、文字を短くしてください。"
        }
        (
            Language::French,
            "Text never spills into an incomplete week. Reduce letter spacing or shorten the text if needed.",
        ) => {
            "Le texte ne déborde pas sur une semaine incomplète. Réduisez l’espacement ou raccourcissez-le si besoin."
        }
        (
            Language::Russian,
            "Text never spills into an incomplete week. Reduce letter spacing or shorten the text if needed.",
        ) => {
            "Текст не выходит за пределы неполной недели. При необходимости уменьшите интервал или сократите текст."
        }
        (Language::Chinese, "Pattern intensity") => "图案强度",
        (Language::Japanese, "Pattern intensity") => "パターンの強度",
        (Language::French, "Pattern intensity") => "Intensité du motif",
        (Language::Russian, "Pattern intensity") => "Интенсивность узора",
        (Language::Chinese, "Repeat across full weeks") => "在完整周内重复",
        (Language::Japanese, "Repeat across full weeks") => "完全な週に繰り返す",
        (Language::French, "Repeat across full weeks") => "Répéter sur les semaines complètes",
        (Language::Russian, "Repeat across full weeks") => "Повторять на полных неделях",
        (Language::Chinese, "Repeat spacing") => "重复间距",
        (Language::Japanese, "Repeat spacing") => "繰り返し間隔",
        (Language::French, "Repeat spacing") => "Espacement de répétition",
        (Language::Russian, "Repeat spacing") => "Интервал повтора",
        (Language::Chinese, "Generated layer preview") => "生成图层预览",
        (Language::Japanese, "Generated layer preview") => "生成レイヤーのプレビュー",
        (Language::French, "Generated layer preview") => "Aperçu du calque généré",
        (Language::Russian, "Generated layer preview") => "Предпросмотр созданного слоя",
        (Language::Chinese, "Canvas after applying generated layer") => "应用生成图层后的画布",
        (Language::Japanese, "Canvas after applying generated layer") => {
            "生成レイヤー適用後のキャンバス"
        }
        (Language::French, "Canvas after applying generated layer") => {
            "Toile après application du calque généré"
        }
        (Language::Russian, "Canvas after applying generated layer") => {
            "Холст после применения созданного слоя"
        }
        _ => key,
    };
    translated.to_owned()
}

pub fn day_name(language: Language, index: usize) -> &'static str {
    const EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
    const JA: [&str; 7] = ["日", "月", "火", "水", "木", "金", "土"];
    const FR: [&str; 7] = ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."];
    const RU: [&str; 7] = ["Вс", "Пн", "Вт", "Ср", "Чт", "Пт", "Сб"];
    match language {
        Language::English => EN[index % 7],
        Language::Chinese => ZH[index % 7],
        Language::Japanese => JA[index % 7],
        Language::French => FR[index % 7],
        Language::Russian => RU[index % 7],
    }
}

pub fn month_name(language: Language, english_short: &str) -> String {
    let index = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|month| *month == english_short)
    .unwrap_or(0);
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const ZH: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    const JA: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    const FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    const RU: [&str; 12] = [
        "янв.",
        "февр.",
        "март",
        "апр.",
        "май",
        "июнь",
        "июль",
        "авг.",
        "сент.",
        "окт.",
        "нояб.",
        "дек.",
    ];
    match language {
        Language::English => EN[index],
        Language::Chinese => ZH[index],
        Language::Japanese => JA[index],
        Language::French => FR[index],
        Language::Russian => RU[index],
    }
    .to_owned()
}

pub fn date_label(language: Language, date: chrono::NaiveDate) -> String {
    let month = month_name(language, &date.format("%b").to_string());
    match language {
        Language::English => format!(
            "{} {}, {}",
            day_name(language, date.weekday().num_days_from_sunday() as usize),
            month,
            date.format("%d, %Y")
        ),
        Language::Chinese => format!(
            "{}年{}月{}日（{}）",
            date.year(),
            date.month(),
            date.day(),
            day_name(language, date.weekday().num_days_from_sunday() as usize)
        ),
        Language::Japanese => format!(
            "{}年{}月{}日（{}）",
            date.year(),
            date.month(),
            date.day(),
            day_name(language, date.weekday().num_days_from_sunday() as usize)
        ),
        Language::French => format!(
            "{} {} {}, {}",
            day_name(language, date.weekday().num_days_from_sunday() as usize),
            date.day(),
            month,
            date.year()
        ),
        Language::Russian => format!("{} {}, {} г.", date.day(), month, date.year()),
    }
}

#[component]
pub fn T(text: &'static str) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    move || tr(language.get(), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_languages_have_native_labels_and_default_is_english() {
        assert_eq!(Language::default(), Language::English);
        assert_eq!(
            Language::ALL.map(Language::code),
            ["zh-CN", "en", "ja", "fr", "ru"]
        );
        for language in Language::ALL {
            assert!(!language.label().is_empty());
        }
    }
    #[test]
    fn translation_falls_back_to_source_and_translates_interface_terms() {
        assert_eq!(tr(Language::Chinese, "Canvas"), "画布");
        assert_eq!(tr(Language::French, "Canvas"), "Toile");
        assert_eq!(tr(Language::English, "Canvas"), "Canvas");
        assert_eq!(
            tr(Language::Russian, "Untranslated future feature"),
            "Untranslated future feature"
        );
    }
    #[test]
    fn calendar_labels_follow_selected_language() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        assert!(date_label(Language::Chinese, date).contains("2026年3月2日"));
        assert!(date_label(Language::French, date).contains("mars"));
        assert_eq!(day_name(Language::Russian, 1), "Пн");
        assert_eq!(month_name(Language::Japanese, "Jan"), "1月");
    }
    #[test]
    fn repository_export_and_generator_templates_are_localized() {
        for language in [
            Language::Chinese,
            Language::Japanese,
            Language::French,
            Language::Russian,
        ] {
            for key in [
                "Generate Git repository",
                "Confirm repository generation",
                "Generating and verifying Git history…",
                "Verified Git bundle downloaded.",
                "Could not reach the local Git backend.",
                "Heart",
                "Nature & symbols",
                "Layer 1",
                "GitHub Pixel Studio artwork",
                "Local environment",
                "Check environment again",
                "Checking local environment…",
                "GitHub credential configured",
                "GitHub sign-in required",
                "Git 2.28+ required for export",
                "Getting started",
                "Drawing and saving artwork work without Git or a GitHub account.",
                "Install Git 2.28 or newer and restart GitHub Pixel Studio.",
                "Sign in with GitHub",
                "Publish to GitHub",
                "Push to GitHub",
            ] {
                assert_ne!(tr(language, key), key, "{language:?}: {key}");
            }
        }
    }
}
