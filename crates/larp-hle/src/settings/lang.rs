//! Overlay language for the in-game menu: English, Simplified Chinese, or French.
//!
//! [`current`] is fixed the first time the menu asks, in this order:
//! 1. `LARP_OVERLAY_LANG`, when it is set, non-empty and not `auto`
//!    (`fr*` → French, `zh*` → Chinese, any other tag → English, and it does not
//!    fall through);
//! 2. the game language (`LARP_GAME_LANGUAGE`), with the same prefixes;
//! 3. the Windows user locale (`fr-FR` → French, `zh*` → Chinese);
//! 4. English.

use std::sync::OnceLock;

/// Language of the F4 menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lang {
    En,
    Zh,
    Fr,
}

/// The language chosen for this process.
pub(super) fn current() -> Lang {
    static LANG: OnceLock<Lang> = OnceLock::new();
    *LANG.get_or_init(resolve)
}

fn resolve() -> Lang {
    let overlay = std::env::var("LARP_OVERLAY_LANG").ok();
    let game = crate::modules::kernel::game_language_override();
    pick(overlay.as_deref(), game, host_locale().as_deref())
}

/// Picks a language from the three sources, without reading the process environment.
/// An explicit overlay tag other than `auto` wins, including `en`.
pub(super) fn pick(overlay: Option<&str>, game: Option<&str>, host: Option<&str>) -> Lang {
    if let Some(val) = overlay {
        let trimmed = val.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
            return from_tag(trimmed);
        }
    }
    if let Some(game) = game {
        let trimmed = game.trim();
        if !trimmed.is_empty() {
            return from_tag(trimmed);
        }
    }
    host.map(from_tag).unwrap_or(Lang::En)
}

/// `fr*` → French, `zh*` → Chinese, anything else → English.
pub(super) fn from_tag(tag: &str) -> Lang {
    let t = tag.trim();
    if t.len() >= 2 && t[..2].eq_ignore_ascii_case("fr") {
        Lang::Fr
    } else if t.len() >= 2 && t[..2].eq_ignore_ascii_case("zh") {
        Lang::Zh
    } else {
        Lang::En
    }
}

fn host_locale() -> Option<String> {
    #[cfg(windows)]
    {
        let mut buf = [0u16; 85];
        // SAFETY: `buf` is a writable UTF-16 buffer of `buf.len()` code units.
        let len = crate::modules::kernel::GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32);
        if len > 1 {
            return Some(String::from_utf16_lossy(&buf[..(len as usize - 1)]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_map_fr_before_zh_and_explicit_overlay_wins() {
        assert_eq!(from_tag("fr-FR"), Lang::Fr);
        assert_eq!(from_tag("FR"), Lang::Fr);
        assert_eq!(from_tag("french"), Lang::Fr);
        assert_eq!(from_tag("zh-CN"), Lang::Zh);
        assert_eq!(from_tag("zh-Hans"), Lang::Zh);
        assert_eq!(from_tag("en-US"), Lang::En);
        assert_eq!(from_tag("de-DE"), Lang::En);
        assert_eq!(pick(Some("fr"), Some("zh-CN"), Some("en-US")), Lang::Fr);
        assert_eq!(pick(Some("zh-CN"), Some("fr-FR"), Some("en-US")), Lang::Zh);
        assert_eq!(pick(Some("en"), Some("fr-FR"), Some("zh-CN")), Lang::En);
        assert_eq!(pick(Some("de"), Some("fr-FR"), Some("zh-CN")), Lang::En);
        assert_eq!(pick(Some("auto"), Some("fr-FR"), Some("zh-CN")), Lang::Fr);
        assert_eq!(pick(Some("  "), Some("zh-CN"), Some("fr-FR")), Lang::Zh);
        assert_eq!(pick(None, Some("fr-FR"), Some("en-US")), Lang::Fr);
        assert_eq!(pick(None, Some("en-US"), Some("fr-FR")), Lang::En);
        assert_eq!(pick(None, Some(""), Some("fr-FR")), Lang::Fr);
        assert_eq!(pick(None, None, Some("fr-FR")), Lang::Fr);
        assert_eq!(pick(None, None, Some("zh-CN")), Lang::Zh);
        assert_eq!(pick(None, None, Some("en-US")), Lang::En);
        assert_eq!(pick(None, None, None), Lang::En);
        assert_eq!(pick(Some("  fr-CA  "), None, None), Lang::Fr);
    }
}
