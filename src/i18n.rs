//! Languages of the interface.

/// A language syspad can show its interface in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    De,
    Fr,
    PtBr,
    It,
}

impl Lang {
    /// Every language, in the order of the Language list.
    pub const ALL: [Lang; 6] = [Lang::En, Lang::Es, Lang::De, Lang::Fr, Lang::PtBr, Lang::It];

    /// The tag saved in the settings and used for the translation folder.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::PtBr => "pt-BR",
            Lang::It => "it",
        }
    }

    /// The language with this exact tag.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.tag() == tag)
    }

    /// The name of the language in that language.
    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::PtBr => "Português (Brasil)",
            Lang::It => "Italiano",
        }
    }

    /// True for translations no native speaker has reviewed yet.
    pub fn beta(self) -> bool {
        matches!(self, Lang::De | Lang::Fr | Lang::PtBr | Lang::It)
    }
}

/// The language to show: the chosen one, or the system's when it is one of ours, else English.
pub fn resolve(language: crate::settings::Language, system: Option<&str>) -> Lang {
    use crate::settings::Language;
    match language {
        Language::Fixed(lang) => lang,
        Language::System => {
            // `es-MX`, `es_ES.UTF-8` and `es` all start with the primary subtag.
            let primary = system.and_then(|s| s.split(['-', '_', '.', '@']).next()).unwrap_or("").to_lowercase();
            Lang::ALL.into_iter().find(|l| l.tag().split('-').next() == Some(primary.as_str())).unwrap_or(Lang::En)
        }
    }
}

/// The language the operating system reports, such as `es-MX`.
pub fn system_locale() -> Option<String> {
    // Tests must not depend on the language of the computer that runs them.
    if cfg!(test) { None } else { sys_locale::get_locale() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;

    #[test]
    fn system_spanish_variant_picks_spanish() {
        for locale in ["es-MX", "es_ES.UTF-8", "es"] {
            assert_eq!(resolve(Language::System, Some(locale)), Lang::Es, "{locale}");
        }
    }

    #[test]
    fn system_portuguese_picks_brazil() {
        for locale in ["pt-PT", "pt-BR", "pt_BR.UTF-8"] {
            assert_eq!(resolve(Language::System, Some(locale)), Lang::PtBr, "{locale}");
        }
    }

    #[test]
    fn unsupported_system_language_gives_english() {
        for locale in ["ja-JP", "C", "POSIX", "", "zz"] {
            assert_eq!(resolve(Language::System, Some(locale)), Lang::En, "{locale}");
        }
        assert_eq!(resolve(Language::System, Some("de-AT")), Lang::De);
        assert_eq!(resolve(Language::Fixed(Lang::It), Some("es-MX")), Lang::It);
    }

    #[test]
    fn unreadable_system_language_gives_english() {
        assert_eq!(resolve(Language::System, None), Lang::En);
        // Tests always run in English, whatever the computer is set to.
        assert_eq!(system_locale(), None);
    }
}
