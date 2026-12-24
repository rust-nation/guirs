//! Built-in text of the framework.

fenced! {
    "The framework's own text, such as alert buttons and the touch edit menu.\n\nStart from a built-in locale ([`Locale::en`], the default, [`Locale::zh_cn`],\n[`Locale::zh_tw`], [`Locale::ja`], [`Locale::ko`], [`Locale::ar`], [`Locale::he`], and the\nEuropean ones [`Locale::fr`], [`Locale::de`], [`Locale::es`], [`Locale::it`], [`Locale::pt`],\n[`Locale::nl`], [`Locale::pl`], [`Locale::ru`]), one chosen by language\n([`Locale::for_language`], [`Locale::system`]), and set it with\n[`Options::locale`](crate::Options::locale) or [`Ui::set_locale`](crate::Ui::set_locale).\nApplication text is not translated."; "use guirs::{Locale, Options};\n\nlet mut locale = Locale::zh_cn();\nlocale.ok = \"好\";\nlet options = Options::new(\"笔记\").locale(locale);\nassert_eq!(options.locale.cancel, \"取消\");";
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub struct Locale {
        /// Alert dialog confirm button.
        pub ok: &'static str,
        /// Alert dialog cancel button.
        pub cancel: &'static str,
        /// Edit menu: cut.
        pub cut: &'static str,
        /// Edit menu: copy.
        pub copy: &'static str,
        /// Edit menu: paste.
        pub paste: &'static str,
        /// Edit menu: select all.
        pub select_all: &'static str,
        /// Number input step-down button.
        pub decrease: &'static str,
        /// Number input step-up button.
        pub increase: &'static str,
        /// Text input clear button.
        pub clear: &'static str,
        /// Toast close button.
        pub close: &'static str,
        /// Password input: the button that shows the password.
        pub show_password: &'static str,
        /// Password input: the button that hides it again.
        pub hide_password: &'static str,
        /// Combobox search placeholder.
        pub search: &'static str,
        /// Combobox without matches.
        pub no_results: &'static str,
        /// Combobox: the row that creates the typed text as a new option, with `{text}`.
        pub create: &'static str,
        /// Month names, January first.
        pub months: [&'static str; 12],
        /// Short weekday names, Monday first.
        pub weekdays: [&'static str; 7],
        /// Calendar heading with `{month}` and `{year}`.
        pub month_heading: &'static str,
        /// Whether calendar weeks start on Sunday, not Monday.
        pub week_starts_on_sunday: bool,
        /// Calendar previous-month button.
        pub previous_month: &'static str,
        /// Calendar next-month button.
        pub next_month: &'static str,
        /// Whether a time input counts to 12 with a morning and afternoon, not to 24.
        pub twelve_hour_clock: bool,
        /// Whether the morning or afternoon comes before the time, not after it.
        pub day_period_first: bool,
        /// Morning on the 12-hour clock.
        pub am: &'static str,
        /// Afternoon on the 12-hour clock.
        pub pm: &'static str,
        /// Name of a time input's hours.
        pub hour: &'static str,
        /// Name of a time input's minutes.
        pub minute: &'static str,
        /// Name of a time input's choice between morning and afternoon.
        pub day_period: &'static str,
        /// Pagination: the group's name.
        pub pagination: &'static str,
        /// Pagination: the previous page button.
        pub previous_page: &'static str,
        /// Pagination: the next page button.
        pub next_page: &'static str,
        /// Pagination: a page button's name, with `{page}`.
        pub page: &'static str,
        /// Pagination: the current page's button name, with `{page}`.
        pub current_page: &'static str,
        /// Breadcrumb: the path's name.
        pub breadcrumb: &'static str,
        /// Steps: the list's name.
        pub steps: &'static str,
        /// Steps: a step that is done, with `{step}` for its name.
        pub step_done: &'static str,
        /// Steps: a step that failed, with `{step}` for its name.
        pub step_failed: &'static str,
        /// Empty date picker placeholder.
        pub pick_date: &'static str,
        /// Empty date range picker placeholder.
        pub pick_date_range: &'static str,
        /// The low thumb of a range slider.
        pub minimum: &'static str,
        /// The high thumb of a range slider.
        pub maximum: &'static str,
        /// Color picker: the saturation and brightness area.
        pub saturation_brightness: &'static str,
        /// Color picker: the hue bar.
        pub hue: &'static str,
        /// Color picker: the opacity bar.
        pub opacity: &'static str,
        /// File dialog title for opening files, where the system gives none (Linux).
        pub open_file: &'static str,
        /// File dialog title for choosing a folder, where the system gives none (Linux).
        pub open_folder: &'static str,
        /// File dialog title for saving, where the system gives none (Linux).
        pub save_file: &'static str,
        /// Whether text in this language runs right to left, as in Arabic and Hebrew.
        pub rtl: bool,
    }
}

impl Locale {
    fenced! {
        "Returns English text (default)."; "use guirs::Locale;\n\nassert_eq!(Locale::en().ok, \"OK\");\nassert_eq!(Locale::default(), Locale::en());";
        pub const fn en() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Cancel",
                cut: "Cut",
                copy: "Copy",
                paste: "Paste",
                select_all: "Select All",
                decrease: "Decrease",
                increase: "Increase",
                clear: "Clear",
                close: "Close",
                show_password: "Show password",
                hide_password: "Hide password",
                search: "Search…",
                no_results: "No results",
                create: "Create “{text}”",
                months: [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December",
                ],
                weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: true,
                previous_month: "Previous month",
                next_month: "Next month",
                twelve_hour_clock: true,
                day_period_first: false,
                am: "AM",
                pm: "PM",
                hour: "Hour",
                minute: "Minute",
                day_period: "AM/PM",
                pagination: "Pagination",
                previous_page: "Previous page",
                next_page: "Next page",
                page: "Page {page}",
                current_page: "Page {page}, current",
                breadcrumb: "Breadcrumb",
                steps: "Steps",
                step_done: "{step}, done",
                step_failed: "{step}, failed",
                pick_date: "Pick a date",
                pick_date_range: "Pick a date range",
                minimum: "Minimum",
                maximum: "Maximum",
                saturation_brightness: "Saturation and brightness",
                hue: "Hue",
                opacity: "Opacity",
                open_file: "Open File",
                open_folder: "Open Folder",
                save_file: "Save File",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Simplified Chinese text."; "use guirs::Locale;\n\nassert_eq!(Locale::zh_cn().select_all, \"全选\");";
        pub const fn zh_cn() -> Locale {
            Locale {
                ok: "确定",
                cancel: "取消",
                cut: "剪切",
                copy: "拷贝",
                paste: "粘贴",
                select_all: "全选",
                decrease: "减少",
                increase: "增加",
                clear: "清除",
                close: "关闭",
                show_password: "显示密码",
                hide_password: "隐藏密码",
                search: "搜索…",
                no_results: "没有匹配的选项",
                create: "创建“{text}”",
                months: [
                    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                    "12月",
                ],
                weekdays: ["一", "二", "三", "四", "五", "六", "日"],
                month_heading: "{year}年{month}",
                week_starts_on_sunday: false,
                previous_month: "上个月",
                next_month: "下个月",
                twelve_hour_clock: false,
                day_period_first: true,
                am: "上午",
                pm: "下午",
                hour: "小时",
                minute: "分钟",
                day_period: "上午/下午",
                pagination: "分页",
                previous_page: "上一页",
                next_page: "下一页",
                page: "第 {page} 页",
                current_page: "第 {page} 页，当前页",
                breadcrumb: "面包屑导航",
                steps: "步骤",
                step_done: "{step}，已完成",
                step_failed: "{step}，失败",
                pick_date: "选择日期",
                pick_date_range: "选择日期范围",
                minimum: "最小值",
                maximum: "最大值",
                saturation_brightness: "饱和度和亮度",
                hue: "色相",
                opacity: "不透明度",
                open_file: "打开文件",
                open_folder: "打开文件夹",
                save_file: "保存文件",
                rtl: false,
            }
        }
    }
}

impl Locale {
    fenced! {
        "Returns Traditional Chinese text."; "use guirs::Locale;\n\nassert_eq!(Locale::zh_tw().select_all, \"全選\");";
        pub const fn zh_tw() -> Locale {
            Locale {
                ok: "確定",
                cancel: "取消",
                cut: "剪下",
                copy: "拷貝",
                paste: "貼上",
                select_all: "全選",
                decrease: "減少",
                increase: "增加",
                clear: "清除",
                close: "關閉",
                show_password: "顯示密碼",
                hide_password: "隱藏密碼",
                search: "搜尋…",
                no_results: "沒有符合的選項",
                create: "建立「{text}」",
                months: [
                    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                    "12月",
                ],
                weekdays: ["一", "二", "三", "四", "五", "六", "日"],
                month_heading: "{year}年{month}",
                week_starts_on_sunday: true,
                previous_month: "上個月",
                next_month: "下個月",
                twelve_hour_clock: true,
                day_period_first: true,
                am: "上午",
                pm: "下午",
                hour: "小時",
                minute: "分鐘",
                day_period: "上午/下午",
                pagination: "分頁",
                previous_page: "上一頁",
                next_page: "下一頁",
                page: "第 {page} 頁",
                current_page: "第 {page} 頁，目前頁",
                breadcrumb: "麵包屑導覽",
                steps: "步驟",
                step_done: "{step}，已完成",
                step_failed: "{step}，失敗",
                pick_date: "選擇日期",
                pick_date_range: "選擇日期範圍",
                minimum: "最小值",
                maximum: "最大值",
                saturation_brightness: "飽和度與亮度",
                hue: "色相",
                opacity: "不透明度",
                open_file: "開啟檔案",
                open_folder: "開啟資料夾",
                save_file: "儲存檔案",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Japanese text."; "use guirs::Locale;\n\nassert_eq!(Locale::ja().cancel, \"キャンセル\");";
        pub const fn ja() -> Locale {
            Locale {
                ok: "OK",
                cancel: "キャンセル",
                cut: "カット",
                copy: "コピー",
                paste: "ペースト",
                select_all: "すべてを選択",
                decrease: "減らす",
                increase: "増やす",
                clear: "消去",
                close: "閉じる",
                show_password: "パスワードを表示",
                hide_password: "パスワードを隠す",
                search: "検索…",
                no_results: "一致する項目はありません",
                create: "「{text}」を作成",
                months: [
                    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                    "12月",
                ],
                weekdays: ["月", "火", "水", "木", "金", "土", "日"],
                month_heading: "{year}年{month}",
                week_starts_on_sunday: true,
                previous_month: "前の月",
                next_month: "次の月",
                twelve_hour_clock: false,
                day_period_first: true,
                am: "午前",
                pm: "午後",
                hour: "時",
                minute: "分",
                day_period: "午前/午後",
                pagination: "ページネーション",
                previous_page: "前のページ",
                next_page: "次のページ",
                page: "{page} ページ",
                current_page: "{page} ページ（現在）",
                breadcrumb: "パンくずリスト",
                steps: "ステップ",
                step_done: "{step}（完了）",
                step_failed: "{step}（失敗）",
                pick_date: "日付を選択",
                pick_date_range: "期間を選択",
                minimum: "最小値",
                maximum: "最大値",
                saturation_brightness: "彩度と明度",
                hue: "色相",
                opacity: "不透明度",
                open_file: "ファイルを開く",
                open_folder: "フォルダを開く",
                save_file: "ファイルを保存",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Korean text."; "use guirs::Locale;\n\nassert_eq!(Locale::ko().cancel, \"취소\");";
        pub const fn ko() -> Locale {
            Locale {
                ok: "확인",
                cancel: "취소",
                cut: "오려두기",
                copy: "복사하기",
                paste: "붙여넣기",
                select_all: "모두 선택",
                decrease: "줄이기",
                increase: "늘리기",
                clear: "지우기",
                close: "닫기",
                show_password: "암호 보기",
                hide_password: "암호 숨기기",
                search: "검색…",
                no_results: "일치하는 항목 없음",
                create: "“{text}” 만들기",
                months: [
                    "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월",
                    "12월",
                ],
                weekdays: ["월", "화", "수", "목", "금", "토", "일"],
                month_heading: "{year}년 {month}",
                week_starts_on_sunday: true,
                previous_month: "이전 달",
                next_month: "다음 달",
                twelve_hour_clock: true,
                day_period_first: true,
                am: "오전",
                pm: "오후",
                hour: "시",
                minute: "분",
                day_period: "오전/오후",
                pagination: "페이지네이션",
                previous_page: "이전 페이지",
                next_page: "다음 페이지",
                page: "{page} 페이지",
                current_page: "{page} 페이지(현재)",
                breadcrumb: "이동 경로",
                steps: "단계",
                step_done: "{step}(완료)",
                step_failed: "{step}(실패)",
                pick_date: "날짜 선택",
                pick_date_range: "기간 선택",
                minimum: "최솟값",
                maximum: "최댓값",
                saturation_brightness: "채도 및 밝기",
                hue: "색상",
                opacity: "불투명도",
                open_file: "파일 열기",
                open_folder: "폴더 열기",
                save_file: "파일 저장",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Arabic text, which runs right to left."; "use guirs::Locale;\n\nassert_eq!(Locale::ar().cancel, \"إلغاء\");\nassert!(Locale::ar().rtl);";
        pub const fn ar() -> Locale {
            Locale {
                ok: "موافق",
                cancel: "إلغاء",
                cut: "قص",
                copy: "نسخ",
                paste: "لصق",
                select_all: "تحديد الكل",
                decrease: "إنقاص",
                increase: "زيادة",
                clear: "مسح",
                close: "إغلاق",
                show_password: "إظهار كلمة السر",
                hide_password: "إخفاء كلمة السر",
                search: "بحث…",
                no_results: "لا توجد نتائج",
                create: "إنشاء «{text}»",
                months: [
                    "يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس",
                    "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر",
                ],
                weekdays: ["إثنين", "ثلاثاء", "أربعاء", "خميس", "جمعة", "سبت", "أحد"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: true,
                previous_month: "الشهر السابق",
                next_month: "الشهر التالي",
                twelve_hour_clock: true,
                day_period_first: false,
                am: "ص",
                pm: "م",
                hour: "الساعة",
                minute: "الدقيقة",
                day_period: "ص/م",
                pagination: "ترقيم الصفحات",
                previous_page: "الصفحة السابقة",
                next_page: "الصفحة التالية",
                page: "صفحة {page}",
                current_page: "صفحة {page}، الحالية",
                breadcrumb: "مسار التنقل",
                steps: "الخطوات",
                step_done: "{step}، تم",
                step_failed: "{step}، فشل",
                pick_date: "اختر تاريخًا",
                pick_date_range: "اختر مدى تاريخي",
                minimum: "الحد الأدنى",
                maximum: "الحد الأعلى",
                saturation_brightness: "الإشباع والسطوع",
                hue: "درجة اللون",
                opacity: "العتامة",
                open_file: "فتح ملف",
                open_folder: "فتح مجلد",
                save_file: "حفظ ملف",
                rtl: true,
            }
        }
    }

    fenced! {
        "Returns Hebrew text, which runs right to left."; "use guirs::Locale;\n\nassert_eq!(Locale::he().cancel, \"ביטול\");\nassert!(Locale::he().rtl);";
        pub const fn he() -> Locale {
            Locale {
                ok: "אישור",
                cancel: "ביטול",
                cut: "גזור",
                copy: "העתק",
                paste: "הדבק",
                select_all: "בחר הכל",
                decrease: "הקטן",
                increase: "הגדל",
                clear: "נקה",
                close: "סגור",
                show_password: "הצג סיסמה",
                hide_password: "הסתר סיסמה",
                search: "חיפוש…",
                no_results: "אין תוצאות",
                create: "צור «{text}»",
                months: [
                    "ינואר", "פברואר", "מרץ", "אפריל", "מאי", "יוני", "יולי", "אוגוסט",
                    "ספטמבר", "אוקטובר", "נובמבר", "דצמבר",
                ],
                weekdays: ["ב'", "ג'", "ד'", "ה'", "ו'", "ש'", "א'"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: true,
                previous_month: "החודש הקודם",
                next_month: "החודש הבא",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "בוקר",
                pm: "ערב",
                hour: "שעה",
                minute: "דקה",
                day_period: "בוקר/ערב",
                pagination: "עימוד",
                previous_page: "העמוד הקודם",
                next_page: "העמוד הבא",
                page: "עמוד {page}",
                current_page: "עמוד {page}, נוכחי",
                breadcrumb: "נתיב ניווט",
                steps: "שלבים",
                step_done: "{step}, הושלם",
                step_failed: "{step}, נכשל",
                pick_date: "בחר תאריך",
                pick_date_range: "בחר טווח תאריכים",
                minimum: "מינימום",
                maximum: "מקסימום",
                saturation_brightness: "רוויה ובהירות",
                hue: "גוון",
                opacity: "אטימות",
                open_file: "פתח קובץ",
                open_folder: "פתח תיקייה",
                save_file: "שמור קובץ",
                rtl: true,
            }
        }
    }

    fenced! {
        "Returns French text."; "use guirs::Locale;\n\nassert_eq!(Locale::fr().cancel, \"Annuler\");";
        pub const fn fr() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Annuler",
                cut: "Couper",
                copy: "Copier",
                paste: "Coller",
                select_all: "Tout sélectionner",
                decrease: "Diminuer",
                increase: "Augmenter",
                clear: "Effacer",
                close: "Fermer",
                show_password: "Afficher le mot de passe",
                hide_password: "Masquer le mot de passe",
                search: "Rechercher…",
                no_results: "Aucun résultat",
                create: "Créer « {text} »",
                months: [
                    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août",
                    "septembre", "octobre", "novembre", "décembre",
                ],
                weekdays: ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Mois précédent",
                next_month: "Mois suivant",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "matin",
                pm: "après-midi",
                hour: "Heure",
                minute: "Minute",
                day_period: "matin/après-midi",
                pagination: "Pagination",
                previous_page: "Page précédente",
                next_page: "Page suivante",
                page: "Page {page}",
                current_page: "Page {page}, actuelle",
                breadcrumb: "Fil d'Ariane",
                steps: "Étapes",
                step_done: "{step}, terminée",
                step_failed: "{step}, échouée",
                pick_date: "Choisir une date",
                pick_date_range: "Choisir une période",
                minimum: "Minimum",
                maximum: "Maximum",
                saturation_brightness: "Saturation et luminosité",
                hue: "Teinte",
                opacity: "Opacité",
                open_file: "Ouvrir un fichier",
                open_folder: "Ouvrir un dossier",
                save_file: "Enregistrer le fichier",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns German text."; "use guirs::Locale;\n\nassert_eq!(Locale::de().cancel, \"Abbrechen\");";
        pub const fn de() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Abbrechen",
                cut: "Ausschneiden",
                copy: "Kopieren",
                paste: "Einfügen",
                select_all: "Alles auswählen",
                decrease: "Verringern",
                increase: "Erhöhen",
                clear: "Leeren",
                close: "Schließen",
                show_password: "Passwort anzeigen",
                hide_password: "Passwort verbergen",
                search: "Suchen…",
                no_results: "Keine Ergebnisse",
                create: "„{text}“ erstellen",
                months: [
                    "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August",
                    "September", "Oktober", "November", "Dezember",
                ],
                weekdays: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Voriger Monat",
                next_month: "Nächster Monat",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "vorm.",
                pm: "nachm.",
                hour: "Stunde",
                minute: "Minute",
                day_period: "vorm./nachm.",
                pagination: "Seitennavigation",
                previous_page: "Vorherige Seite",
                next_page: "Nächste Seite",
                page: "Seite {page}",
                current_page: "Seite {page}, aktuell",
                breadcrumb: "Brotkrumen",
                steps: "Schritte",
                step_done: "{step}, erledigt",
                step_failed: "{step}, fehlgeschlagen",
                pick_date: "Datum wählen",
                pick_date_range: "Zeitraum wählen",
                minimum: "Minimum",
                maximum: "Maximum",
                saturation_brightness: "Sättigung und Helligkeit",
                hue: "Farbton",
                opacity: "Deckkraft",
                open_file: "Datei öffnen",
                open_folder: "Ordner öffnen",
                save_file: "Datei speichern",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Spanish text."; "use guirs::Locale;\n\nassert_eq!(Locale::es().cancel, \"Cancelar\");";
        pub const fn es() -> Locale {
            Locale {
                ok: "Aceptar",
                cancel: "Cancelar",
                cut: "Cortar",
                copy: "Copiar",
                paste: "Pegar",
                select_all: "Seleccionar todo",
                decrease: "Reducir",
                increase: "Aumentar",
                clear: "Borrar",
                close: "Cerrar",
                show_password: "Mostrar la contraseña",
                hide_password: "Ocultar la contraseña",
                search: "Buscar…",
                no_results: "Sin resultados",
                create: "Crear «{text}»",
                months: [
                    "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto",
                    "septiembre", "octubre", "noviembre", "diciembre",
                ],
                weekdays: ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Mes anterior",
                next_month: "Mes siguiente",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "a. m.",
                pm: "p. m.",
                hour: "Hora",
                minute: "Minuto",
                day_period: "a. m./p. m.",
                pagination: "Paginación",
                previous_page: "Página anterior",
                next_page: "Página siguiente",
                page: "Página {page}",
                current_page: "Página {page}, actual",
                breadcrumb: "Migas de pan",
                steps: "Pasos",
                step_done: "{step}, completado",
                step_failed: "{step}, fallido",
                pick_date: "Elegir una fecha",
                pick_date_range: "Elegir un intervalo de fechas",
                minimum: "Mínimo",
                maximum: "Máximo",
                saturation_brightness: "Saturación y brillo",
                hue: "Tono",
                opacity: "Opacidad",
                open_file: "Abrir archivo",
                open_folder: "Abrir carpeta",
                save_file: "Guardar archivo",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Italian text."; "use guirs::Locale;\n\nassert_eq!(Locale::it().cancel, \"Annulla\");";
        pub const fn it() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Annulla",
                cut: "Taglia",
                copy: "Copia",
                paste: "Incolla",
                select_all: "Seleziona tutto",
                decrease: "Riduci",
                increase: "Aumenta",
                clear: "Cancella",
                close: "Chiudi",
                show_password: "Mostra la password",
                hide_password: "Nascondi la password",
                search: "Cerca…",
                no_results: "Nessun risultato",
                create: "Crea «{text}»",
                months: [
                    "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio",
                    "agosto", "settembre", "ottobre", "novembre", "dicembre",
                ],
                weekdays: ["lun", "mar", "mer", "gio", "ven", "sab", "dom"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Mese precedente",
                next_month: "Mese successivo",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "AM",
                pm: "PM",
                hour: "Ora",
                minute: "Minuto",
                day_period: "AM/PM",
                pagination: "Paginazione",
                previous_page: "Pagina precedente",
                next_page: "Pagina successiva",
                page: "Pagina {page}",
                current_page: "Pagina {page}, corrente",
                breadcrumb: "Percorso",
                steps: "Passaggi",
                step_done: "{step}, completato",
                step_failed: "{step}, non riuscito",
                pick_date: "Scegli una data",
                pick_date_range: "Scegli un intervallo di date",
                minimum: "Minimo",
                maximum: "Massimo",
                saturation_brightness: "Saturazione e luminosità",
                hue: "Tonalità",
                opacity: "Opacità",
                open_file: "Apri file",
                open_folder: "Apri cartella",
                save_file: "Salva file",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Portuguese text."; "use guirs::Locale;\n\nassert_eq!(Locale::pt().cancel, \"Cancelar\");";
        pub const fn pt() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Cancelar",
                cut: "Cortar",
                copy: "Copiar",
                paste: "Colar",
                select_all: "Selecionar tudo",
                decrease: "Reduzir",
                increase: "Aumentar",
                clear: "Limpar",
                close: "Fechar",
                show_password: "Mostrar a palavra-passe",
                hide_password: "Ocultar a palavra-passe",
                search: "Pesquisar…",
                no_results: "Sem resultados",
                create: "Criar «{text}»",
                months: [
                    "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto",
                    "setembro", "outubro", "novembro", "dezembro",
                ],
                weekdays: ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Mês anterior",
                next_month: "Mês seguinte",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "manhã",
                pm: "tarde",
                hour: "Hora",
                minute: "Minuto",
                day_period: "manhã/tarde",
                pagination: "Paginação",
                previous_page: "Página anterior",
                next_page: "Página seguinte",
                page: "Página {page}",
                current_page: "Página {page}, atual",
                breadcrumb: "Caminho",
                steps: "Passos",
                step_done: "{step}, concluído",
                step_failed: "{step}, falhou",
                pick_date: "Escolher uma data",
                pick_date_range: "Escolher um intervalo de datas",
                minimum: "Mínimo",
                maximum: "Máximo",
                saturation_brightness: "Saturação e luminosidade",
                hue: "Matiz",
                opacity: "Opacidade",
                open_file: "Abrir ficheiro",
                open_folder: "Abrir pasta",
                save_file: "Guardar ficheiro",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Dutch text."; "use guirs::Locale;\n\nassert_eq!(Locale::nl().cancel, \"Annuleren\");";
        pub const fn nl() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Annuleren",
                cut: "Knippen",
                copy: "Kopiëren",
                paste: "Plakken",
                select_all: "Alles selecteren",
                decrease: "Verlagen",
                increase: "Verhogen",
                clear: "Wissen",
                close: "Sluiten",
                show_password: "Wachtwoord tonen",
                hide_password: "Wachtwoord verbergen",
                search: "Zoeken…",
                no_results: "Geen resultaten",
                create: "„{text}” maken",
                months: [
                    "januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus",
                    "september", "oktober", "november", "december",
                ],
                weekdays: ["ma", "di", "wo", "do", "vr", "za", "zo"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Vorige maand",
                next_month: "Volgende maand",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "AM",
                pm: "PM",
                hour: "Uur",
                minute: "Minuut",
                day_period: "AM/PM",
                pagination: "Paginanavigatie",
                previous_page: "Vorige pagina",
                next_page: "Volgende pagina",
                page: "Pagina {page}",
                current_page: "Pagina {page}, huidige",
                breadcrumb: "Kruimelpad",
                steps: "Stappen",
                step_done: "{step}, voltooid",
                step_failed: "{step}, mislukt",
                pick_date: "Kies een datum",
                pick_date_range: "Kies een periode",
                minimum: "Minimum",
                maximum: "Maximum",
                saturation_brightness: "Verzadiging en helderheid",
                hue: "Tint",
                opacity: "Dekking",
                open_file: "Bestand openen",
                open_folder: "Map openen",
                save_file: "Bestand opslaan",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Polish text."; "use guirs::Locale;\n\nassert_eq!(Locale::pl().cancel, \"Anuluj\");";
        pub const fn pl() -> Locale {
            Locale {
                ok: "OK",
                cancel: "Anuluj",
                cut: "Wytnij",
                copy: "Kopiuj",
                paste: "Wklej",
                select_all: "Zaznacz wszystko",
                decrease: "Zmniejsz",
                increase: "Zwiększ",
                clear: "Wyczyść",
                close: "Zamknij",
                show_password: "Pokaż hasło",
                hide_password: "Ukryj hasło",
                search: "Szukaj…",
                no_results: "Brak wyników",
                create: "Utwórz „{text}”",
                months: [
                    "styczeń", "luty", "marzec", "kwiecień", "maj", "czerwiec", "lipiec",
                    "sierpień", "wrzesień", "październik", "listopad", "grudzień",
                ],
                weekdays: ["pon", "wt", "śr", "czw", "pt", "sob", "ndz"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Poprzedni miesiąc",
                next_month: "Następny miesiąc",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "rano",
                pm: "wieczór",
                hour: "Godzina",
                minute: "Minuta",
                day_period: "rano/wieczór",
                pagination: "Paginacja",
                previous_page: "Poprzednia strona",
                next_page: "Następna strona",
                page: "Strona {page}",
                current_page: "Strona {page}, bieżąca",
                breadcrumb: "Ścieżka nawigacji",
                steps: "Kroki",
                step_done: "{step}, ukończono",
                step_failed: "{step}, niepowodzenie",
                pick_date: "Wybierz datę",
                pick_date_range: "Wybierz zakres dat",
                minimum: "Minimum",
                maximum: "Maksimum",
                saturation_brightness: "Nasycenie i jasność",
                hue: "Odcień",
                opacity: "Krycie",
                open_file: "Otwórz plik",
                open_folder: "Otwórz folder",
                save_file: "Zapisz plik",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns Russian text."; "use guirs::Locale;\n\nassert_eq!(Locale::ru().cancel, \"Отмена\");";
        pub const fn ru() -> Locale {
            Locale {
                ok: "ОК",
                cancel: "Отмена",
                cut: "Вырезать",
                copy: "Копировать",
                paste: "Вставить",
                select_all: "Выбрать всё",
                decrease: "Уменьшить",
                increase: "Увеличить",
                clear: "Очистить",
                close: "Закрыть",
                show_password: "Показать пароль",
                hide_password: "Скрыть пароль",
                search: "Поиск…",
                no_results: "Нет результатов",
                create: "Создать «{text}»",
                months: [
                    "январь", "февраль", "март", "апрель", "май", "июнь", "июль", "август",
                    "сентябрь", "октябрь", "ноябрь", "декабрь",
                ],
                weekdays: ["пн", "вт", "ср", "чт", "пт", "сб", "вс"],
                month_heading: "{month} {year}",
                week_starts_on_sunday: false,
                previous_month: "Прошлый месяц",
                next_month: "Следующий месяц",
                twelve_hour_clock: false,
                day_period_first: false,
                am: "утро",
                pm: "вечер",
                hour: "Часы",
                minute: "Минуты",
                day_period: "утро/вечер",
                pagination: "Нумерация страниц",
                previous_page: "Предыдущая страница",
                next_page: "Следующая страница",
                page: "Страница {page}",
                current_page: "Страница {page}, текущая",
                breadcrumb: "Навигационная цепочка",
                steps: "Шаги",
                step_done: "{step}, готово",
                step_failed: "{step}, ошибка",
                pick_date: "Выберите дату",
                pick_date_range: "Выберите период",
                minimum: "Минимум",
                maximum: "Максимум",
                saturation_brightness: "Насыщенность и яркость",
                hue: "Тон",
                opacity: "Непрозрачность",
                open_file: "Открыть файл",
                open_folder: "Открыть папку",
                save_file: "Сохранить файл",
                rtl: false,
            }
        }
    }

    fenced! {
        "Returns the built-in locale for a language tag such as `\"en-US\"`, `\"zh-Hans-CN\"` or\n`\"ja\"`, or `None` when there is none for that language. Chinese tags with `Hant`, `TW`,\n`HK` or `MO` get Traditional Chinese; other Chinese tags get Simplified Chinese.\n\nCase is ignored, and `_` separates as `-` does, so `\"zh_TW.UTF-8\"` also works."; "use guirs::Locale;\n\nassert_eq!(Locale::for_language(\"zh-Hant-HK\"), Some(Locale::zh_tw()));\nassert_eq!(Locale::for_language(\"ko-KR\"), Some(Locale::ko()));\nassert_eq!(Locale::for_language(\"sv-SE\"), None);";
        pub fn for_language(tag: &str) -> Option<Locale> {
            let tag = tag.split(['.', '@']).next().unwrap_or_default();
            let mut parts = tag.split(['-', '_']).map(str::to_ascii_lowercase);
            let language = parts.next()?;
            match language.as_str() {
                "en" => Some(Locale::en()),
                "ja" => Some(Locale::ja()),
                "ar" => Some(Locale::ar()),
                "he" => Some(Locale::he()),
                "fr" => Some(Locale::fr()),
                "de" => Some(Locale::de()),
                "es" => Some(Locale::es()),
                "it" => Some(Locale::it()),
                "pt" => Some(Locale::pt()),
                "nl" => Some(Locale::nl()),
                "pl" => Some(Locale::pl()),
                "ru" => Some(Locale::ru()),
                "ko" => Some(Locale::ko()),
                "zh" => {
                    let mut traditional = false;
                    for part in parts {
                        match part.as_str() {
                            "hans" => return Some(Locale::zh_cn()),
                            "hant" | "tw" | "hk" | "mo" => traditional = true,
                            _ => {}
                        }
                    }
                    Some(if traditional {
                        Locale::zh_tw()
                    } else {
                        Locale::zh_cn()
                    })
                }
                _ => None,
            }
        }
    }

    fenced! {
        "Returns the built-in locale for the first of the system's\n[preferred languages](crate::preferred_languages) that has one, or English.\n\nUse it when the application's own text also follows the system language. An application\nwritten in one language should pass that language's locale instead, so that its dialogs\ndo not mix two languages."; "use guirs::{Locale, Options};\n\nlet options = Options::new(\"Notes\").locale(Locale::system());";
        pub fn system() -> Locale {
            preferred_languages()
                .iter()
                .find_map(|tag| Locale::for_language(tag))
                .unwrap_or_default()
        }
    }
}

fenced! {
    "Returns the languages the user prefers, most preferred first, as tags such as `\"en-US\"` or\n`\"zh-Hans-CN\"`. Empty when the system does not say.\n\nRead from the system's language settings on the desktop and phones, and from the browser on\nthe web. Use it to choose the application's own translations;\n[`Locale::for_language`] chooses the framework's."; "let chinese = guirs::preferred_languages().first().is_some_and(|tag| tag.starts_with(\"zh\"));\nlet title = if chinese { \"笔记\" } else { \"Notes\" };";
    pub fn preferred_languages() -> Vec<String> {
        sys_locale::get_locales().collect()
    }
}

impl Default for Locale {
    fn default() -> Locale {
        Locale::en()
    }
}

#[cfg(test)]
mod tests {
    use super::Locale;

    #[test]
    fn new_locales_come_from_their_language_tags() {
        let cases = [
            ("ar", Some(Locale::ar())),
            ("ar-EG", Some(Locale::ar())),
            ("AR-EG", Some(Locale::ar())),
            ("he", Some(Locale::he())),
            ("he-IL", Some(Locale::he())),
            ("fr", Some(Locale::fr())),
            ("fr-FR", Some(Locale::fr())),
            ("fr_CA", Some(Locale::fr())),
            ("de", Some(Locale::de())),
            ("de-DE", Some(Locale::de())),
            ("de-AT-1901", Some(Locale::de())),
            ("es", Some(Locale::es())),
            ("es-MX", Some(Locale::es())),
            ("it", Some(Locale::it())),
            ("it-CH", Some(Locale::it())),
            ("pt", Some(Locale::pt())),
            ("pt-BR", Some(Locale::pt())),
            ("nl", Some(Locale::nl())),
            ("nl-BE", Some(Locale::nl())),
            ("pl", Some(Locale::pl())),
            ("pl-PL", Some(Locale::pl())),
            ("ru", Some(Locale::ru())),
            ("ru-RU", Some(Locale::ru())),
            ("sv-SE", None),
            ("", None),
        ];
        for (tag, locale) in cases {
            assert_eq!(Locale::for_language(tag), locale, "{tag}");
        }
    }

    #[test]
    fn right_to_left_locales_are_marked() {
        assert!(Locale::ar().rtl);
        assert!(Locale::he().rtl);
        for locale in [
            Locale::en(),
            Locale::zh_cn(),
            Locale::zh_tw(),
            Locale::ja(),
            Locale::ko(),
            Locale::fr(),
            Locale::de(),
            Locale::es(),
            Locale::it(),
            Locale::pt(),
            Locale::nl(),
            Locale::pl(),
            Locale::ru(),
        ] {
            assert!(!locale.rtl, "{locale:?}");
        }
    }

    #[test]
    fn patterns_keep_their_placeholders() {
        for locale in [
            Locale::en(),
            Locale::zh_cn(),
            Locale::zh_tw(),
            Locale::ja(),
            Locale::ko(),
            Locale::ar(),
            Locale::he(),
            Locale::fr(),
            Locale::de(),
            Locale::es(),
            Locale::it(),
            Locale::pt(),
            Locale::nl(),
            Locale::pl(),
            Locale::ru(),
        ] {
            assert!(
                locale.month_heading.contains("{month}") && locale.month_heading.contains("{year}")
            );
            assert!(locale.create.contains("{text}"), "{locale:?}");
            assert!(locale.page.contains("{page}"), "{locale:?}");
            assert!(locale.current_page.contains("{page}"), "{locale:?}");
            assert!(
                locale.step_done.contains("{step}") && locale.step_failed.contains("{step}"),
                "{locale:?}"
            );
        }
    }

    #[test]
    fn every_built_in_locale_has_a_full_calendar() {
        for locale in [
            Locale::en(),
            Locale::zh_cn(),
            Locale::zh_tw(),
            Locale::ja(),
            Locale::ko(),
            Locale::ar(),
            Locale::he(),
            Locale::fr(),
            Locale::de(),
            Locale::es(),
            Locale::it(),
            Locale::pt(),
            Locale::nl(),
            Locale::pl(),
            Locale::ru(),
        ] {
            assert_eq!(locale.months.len(), 12);
            assert!(locale.months.iter().all(|m| !m.is_empty()), "{locale:?}");
            assert_eq!(locale.weekdays.len(), 7);
            assert!(locale.weekdays.iter().all(|d| !d.is_empty()), "{locale:?}");
            assert!(!locale.ok.is_empty(), "{locale:?}");
        }
    }
}
