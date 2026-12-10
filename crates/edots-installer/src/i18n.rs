//! Tiny translation table: English source strings, Ukrainian on request (Edots ships EN + UK).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Uk,
}

impl Lang {
    pub fn from_env() -> Lang {
        let v = std::env::var("LC_ALL").or_else(|_| std::env::var("LC_MESSAGES")).or_else(|_| std::env::var("LANG")).unwrap_or_default();
        if v.to_lowercase().starts_with("uk") { Lang::Uk } else { Lang::En }
    }

    pub fn id(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Uk => "uk",
        }
    }
}

pub fn t(lang: Lang, s: &'static str) -> &'static str {
    if lang == Lang::En {
        return s;
    }
    match s {
        "Discover" => "Огляд",
        "Installed" => "Встановлено",
        "Updates" => "Оновлення",
        "Activity" => "Процеси",
        "Settings" => "Налаштування",
        "Search" => "Пошук",
        "Search apps, packages, Flatpaks…" => "Пошук програм, пакетів, Flatpak…",
        "Filter…" => "Фільтр…",
        "Install" => "Встановити",
        "Remove" => "Видалити",
        "Update" => "Оновити",
        "Update all" => "Оновити все",
        "Queued" => "У черзі",
        "Running" => "Виконується",
        "Done" => "Готово",
        "Failed" => "Помилка",
        "All" => "Усі",
        "Featured" => "Рекомендоване",
        "Edots products" => "Продукти Edots",
        "Edots apps" => "Застосунки Edots",
        "Popular apps" => "Популярні програми",
        "Everything is up to date" => "Усе актуальне",
        "Check again" => "Перевірити знову",
        "Checking for updates…" => "Перевірка оновлень…",
        "Searching…" => "Шукаю…",
        "No results" => "Нічого не знайдено",
        "Try another name or source" => "Спробуйте іншу назву чи джерело",
        "Nothing installed yet" => "Поки нічого не встановлено",
        "Appearance" => "Вигляд",
        "Design" => "Дизайн",
        "Follow desktop" => "Як у системі",
        "Mode" => "Режим",
        "Dark" => "Темна",
        "Light" => "Світла",
        "Language" => "Мова",
        "Auto" => "Авто",
        "Ambient effects" => "Фонові ефекти",
        "Animated backdrop and artwork" => "Анімований фон і ілюстрації",
        "Detected tools" => "Знайдені інструменти",
        "Source" => "Джерело",
        "Version" => "Версія",
        "Size" => "Розмір",
        "Website" => "Сайт",
        "Repository" => "Репозиторій",
        "License" => "Ліцензія",
        "Votes" => "Голоси",
        "Review PKGBUILD" => "Переглянути PKGBUILD",
        "View log" => "Журнал",
        "Copy log" => "Копіювати журнал",
        "Browsers" => "Браузери",
        "Develop" => "Розробка",
        "Media" => "Медіа",
        "Chat" => "Спілкування",
        "Games" => "Ігри",
        "Tools" => "Інструменти",
        "No activity yet" => "Ще нічого не відбувалося",
        "Installs and updates show up here" => "Тут з'являтимуться встановлення й оновлення",
        "Select a task to see its log" => "Оберіть завдання, щоб побачити журнал",
        "AUR packages are built from community recipes that this installer does not review." => "Пакети AUR збираються за рецептами спільноти, які інсталлер не перевіряє.",
        "Everything on your system is up to date." => "Усе у вашій системі оновлено.",
        "updates available" => "оновлень доступно",
        "Open website" => "Відкрити сайт",
        "Follow the desktop theme or pick one here" => "Слідувати темі стільниці або обрати тут",
        "Cycle design" => "Змінити дизайн",
        "Close" => "Закрити",
        "Installed " => "Встановлено ",
        "installed" => "встановлено",
        "Removed " => "Видалено ",
        "Updated " => "Оновлено ",
        "failed" => "не вдалося",
        "Demo mode: nothing is really installed" => "Демо-режим: нічого не встановлюється насправді",
        "Reduced motion follows the desktop setting" => "Зменшення анімацій береться з налаштувань стільниці",
        "Missing" => "Немає",
        "Found" => "Є",
        "Remove?" => "Видалити?",
        "Details" => "Докладніше",
        "Sure?" => "Точно?",
        _ => s,
    }
}
