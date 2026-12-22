//! Languages of the interface and their texts, from the Fluent files in `assets/i18n/`.

use i18n_embed::fluent::FluentLanguageLoader;
use i18n_embed::{I18nAssets, LanguageLoader};
use rust_embed::RustEmbed;

/// The translation files, built into the program.
#[derive(RustEmbed)]
#[folder = "assets/i18n/"]
struct Files;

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

    /// The tag as a language identifier for Fluent.
    fn id(self) -> i18n_embed::unic_langid::LanguageIdentifier {
        self.tag().parse().expect("tags are valid")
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

/// The texts of one language, English where a text has no translation.
pub struct Texts {
    lang: Lang,
    loader: FluentLanguageLoader,
}

impl Texts {
    /// The built-in texts of a language.
    pub fn new(lang: Lang) -> Result<Self, String> {
        Self::load(lang, &Files)
    }

    /// The English texts. They are checked at build time by `fl!`.
    pub fn english() -> Self {
        Self::new(Lang::En).expect("the English texts are built in")
    }

    fn load(lang: Lang, files: &dyn I18nAssets) -> Result<Self, String> {
        let loader = FluentLanguageLoader::new("syspad", Lang::En.id());
        let path = format!("{}/{}", lang.tag(), loader.language_file_name());
        // i18n-embed panics on a language without a file, so check first.
        if files.get_files(&path).is_empty() {
            return Err(format!("{path} is missing"));
        }
        loader.load_languages(files, &[lang.id()]).map_err(|e| e.to_string())?;
        // Isolation marks are for right-to-left text, which syspad does not show.
        loader.set_use_isolating(false);
        Ok(Self { lang, loader })
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// The loader for `fl!`.
    pub fn loader(&self) -> &FluentLanguageLoader {
        &self.loader
    }
}

thread_local! {
    /// The texts of the window drawn on this thread.
    static CURRENT: std::cell::RefCell<Option<std::rc::Rc<Texts>>> = const { std::cell::RefCell::new(None) };
}

/// Makes `tr!` on this thread use these texts.
pub fn set_current(texts: std::rc::Rc<Texts>) {
    CURRENT.with(|c| *c.borrow_mut() = Some(texts));
}

/// Runs `f` with the loader of this thread's texts, English when none was set.
pub fn with<R>(f: impl FnOnce(&FluentLanguageLoader) -> R) -> R {
    // Cloned out first, so a `tr!` inside `f` can borrow again.
    let texts = CURRENT.with(|c| c.borrow_mut().get_or_insert_with(|| std::rc::Rc::new(Texts::english())).clone());
    f(texts.loader())
}

/// The language of this thread's texts, English when none was set.
pub fn current() -> Lang {
    CURRENT.with(|c| c.borrow().as_ref().map_or(Lang::En, |t| t.lang()))
}

/// A text in the language of this thread's window, checked against the English file at build time.
#[macro_export]
macro_rules! tr {
    ($($arg:tt)*) => {
        $crate::i18n::with(|loader| ::i18n_embed_fl::fl!(loader, $($arg)*))
    };
}

/// The ids of the messages in a language's file.
#[cfg(test)]
pub fn message_ids(lang: Lang) -> Vec<String> {
    let file = Files::get(&format!("{}/syspad.ftl", lang.tag())).expect("built-in file");
    let resource = fluent_syntax::parser::parse(String::from_utf8(file.data.to_vec()).unwrap()).expect("parses");
    resource.body.iter().filter_map(|e| if let fluent_syntax::ast::Entry::Message(m) = e { Some(m.id.name.to_string()) } else { None }).collect()
}

/// Fails, naming the file, if a translation does not parse, has a text English lacks or has an em dash.
#[cfg(test)]
fn check_translations(files: &[(String, String)]) -> Result<(), String> {
    use fluent_syntax::ast::Entry;
    let ids = |path: &str, text: &str| -> Result<Vec<String>, String> {
        let resource = fluent_syntax::parser::parse(text).map_err(|(_, e)| format!("{path} does not parse: {e:?}"))?;
        Ok(resource.body.iter().filter_map(|e| if let Entry::Message(m) = e { Some(m.id.name.to_string()) } else { None }).collect())
    };
    let english = files.iter().find(|(p, _)| p.starts_with("en/")).ok_or("no English file")?;
    let known = ids(&english.0, &english.1)?;
    for (path, text) in files {
        if text.contains('\u{2014}') {
            return Err(format!("{path} has an em dash"));
        }
        if let Some(id) = ids(path, text)?.into_iter().find(|id| !known.contains(id)) {
            return Err(format!("{path} has {id}, which English lacks"));
        }
    }
    Ok(())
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

    /// Translation files held in memory, for tests.
    struct Mem(Vec<(&'static str, &'static str)>);

    impl I18nAssets for Mem {
        fn get_files(&self, file_path: &str) -> Vec<std::borrow::Cow<'_, [u8]>> {
            self.0.iter().filter(|(p, _)| *p == file_path).map(|(_, t)| t.as_bytes().into()).collect()
        }
        fn filenames_iter(&self) -> Box<dyn Iterator<Item = String> + '_> {
            Box::new(self.0.iter().map(|(p, _)| p.to_string()))
        }
    }

    #[test]
    fn missing_text_falls_back_to_english() {
        let files = Mem(vec![("en/syspad.ftl", "a = Apple\nb = Banana\n"), ("es/syspad.ftl", "a = Manzana\n")]);
        let texts = Texts::load(Lang::Es, &files).unwrap();
        assert_eq!(texts.lang(), Lang::Es);
        assert_eq!(texts.loader().get("a"), "Manzana");
        assert_eq!(texts.loader().get("b"), "Banana");
        // A language with no file is an error, not English in disguise.
        let err = Texts::load(Lang::De, &files).err().unwrap();
        assert!(err.contains("de/syspad.ftl"), "{err}");
    }

    #[test]
    fn translations_are_built_in() {
        assert!(Files::get("en/syspad.ftl").is_some());
        assert!(Files::get("es/syspad.ftl").is_some());
        assert_eq!(Texts::new(Lang::Es).unwrap().loader().get("settings-title"), "Ajustes");
        assert_eq!(Texts::english().loader().get("settings-title"), "Settings");
    }

    #[test]
    fn values_have_no_isolation_marks() {
        let files = Mem(vec![("en/syspad.ftl", "saved = Saved in { $path }\n")]);
        let texts = Texts::load(Lang::En, &files).unwrap();
        let args = std::collections::HashMap::from([("path", "/tmp/x")]);
        assert_eq!(texts.loader().get_args("saved", args), "Saved in /tmp/x");
    }

    #[test]
    fn tr_defaults_to_english() {
        std::thread::spawn(|| assert_eq!(crate::tr!("settings-title"), "Settings")).join().unwrap();
    }

    #[test]
    fn tr_follows_the_thread() {
        let spanish = std::thread::spawn(|| {
            set_current(std::rc::Rc::new(Texts::new(Lang::Es).unwrap()));
            // A text inside another one must not lock the first.
            crate::tr!("settings-saved-in", path = crate::tr!("settings-title"))
        });
        let english = std::thread::spawn(|| {
            set_current(std::rc::Rc::new(Texts::english()));
            crate::tr!("settings-title")
        });
        assert_eq!(spanish.join().unwrap(), "Guardado en Ajustes");
        assert_eq!(english.join().unwrap(), "Settings");
    }

    #[test]
    fn counts_use_plural_forms() {
        let (en, es) = (Texts::english(), Texts::new(Lang::Es).unwrap());
        let count = |t: &Texts, n: usize| t.loader().get_args("status-lines", std::collections::HashMap::from([("n", n)]));
        assert_eq!((count(&en, 1), count(&en, 2)), ("1 line".to_string(), "2 lines".to_string()));
        assert_eq!((count(&es, 1), count(&es, 2)), ("1 línea".to_string(), "2 líneas".to_string()));
    }

    #[test]
    fn every_language_has_every_text() {
        let english = message_ids(Lang::En);
        for lang in Lang::ALL {
            let ids = message_ids(lang);
            let missing: Vec<_> = english.iter().filter(|id| !ids.contains(id)).collect();
            assert!(missing.is_empty(), "{} lacks {missing:?}", lang.tag());
        }
    }

    #[test]
    fn translations_match_english() {
        let files: Vec<(String, String)> = Files::iter()
            .map(|p| (p.to_string(), String::from_utf8(Files::get(&p).unwrap().data.to_vec()).unwrap()))
            .collect();
        check_translations(&files).unwrap();
        let en = ("en/syspad.ftl".to_string(), "a = Apple\n".to_string());
        let extra = ("es/syspad.ftl".to_string(), "a = Manzana\nz = Zeta\n".to_string());
        let err = check_translations(&[en.clone(), extra]).unwrap_err();
        assert!(err.contains("es/syspad.ftl") && err.contains('z'), "{err}");
        let dash = ("fr/syspad.ftl".to_string(), "a = Pomme \u{2014} rouge\n".to_string());
        let err = check_translations(&[en.clone(), dash]).unwrap_err();
        assert!(err.contains("fr/syspad.ftl") && err.contains("em dash"), "{err}");
        let broken = ("it/syspad.ftl".to_string(), "a = \n= nothing\n".to_string());
        assert!(check_translations(&[en, broken]).unwrap_err().contains("it/syspad.ftl"));
    }
}
