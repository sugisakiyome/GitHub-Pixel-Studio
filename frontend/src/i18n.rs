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
            "グリッドに描画 · Space を押しながらドラッグで移動"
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
}
