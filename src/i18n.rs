//! Internationalisation: all display texts are in `locales/app.yml`, each key
//! in German and English. [`tr!`](crate::tr) fetches a text in the current
//! language; placeholders are called `%{name}`:
//!
//! ```ignore
//! tr!("results.summary", rois = 3)
//! ```
//!
//! The language comes from the settings ([`Language`]); "like the operating
//! system" is the default.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

/// Language in which texts are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    #[serde(rename = "de")]
    German,
    #[serde(rename = "en")]
    English,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::German, Locale::English];

    /// Code in `locales/app.yml`.
    pub fn code(self) -> &'static str {
        match self {
            Locale::German => "de",
            Locale::English => "en",
        }
    }

    /// Name of the language in itself (for the choice).
    pub fn native_name(self) -> &'static str {
        match self {
            Locale::German => "Deutsch",
            Locale::English => "English",
        }
    }

    /// Language for a locale like "de-DE" or "en_US.UTF-8"; everything except
    /// German becomes English.
    pub fn from_tag(tag: &str) -> Locale {
        let language = tag.split(['-', '_', '.']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case(Locale::German.code()) {
            Locale::German
        } else {
            Locale::English
        }
    }

    /// Language of the operating system (English if unknown).
    pub fn system() -> Locale {
        sys_locale::get_locale().map_or(Locale::English, |tag| Locale::from_tag(&tag))
    }
}

/// Language setting: like the operating system or chosen explicitly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    Fixed(Locale),
}

impl Language {
    pub fn resolve(self) -> Locale {
        match self {
            Language::System => Locale::system(),
            Language::Fixed(locale) => locale,
        }
    }
}

/// Current language (index in [`Locale::ALL`]). German until the app applies
/// the setting – tests therefore run in German.
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Switches the language for all following texts.
pub fn set(locale: Locale) {
    let index = Locale::ALL.iter().position(|l| *l == locale).unwrap_or(0);
    CURRENT.store(index as u8, Ordering::Relaxed);
}

pub fn current() -> Locale {
    Locale::ALL[usize::from(CURRENT.load(Ordering::Relaxed)) % Locale::ALL.len()]
}

/// Text in the current language, see the module docs.
#[macro_export]
macro_rules! tr {
    ($key:literal $(, $($args:tt)*)?) => {
        rust_i18n::t!($key, locale = $crate::i18n::current().code() $(, $($args)*)?).into_owned()
    };
}

#[cfg(test)]
#[path = "tests/i18n.rs"]
mod tests;
