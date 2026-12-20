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
