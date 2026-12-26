//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use crate::config::Lang;

const LANG_EN: u8 = 0;
const LANG_PL: u8 = 1;
const LANG_ZH: u8 = 2;

static LANG: AtomicU8 = AtomicU8::new(LANG_EN);

pub fn set_lang(l: Lang) {
    let v = match l {
        Lang::Pl => LANG_PL,
        Lang::Zh => LANG_ZH,
        _ => LANG_EN,
    };
    LANG.store(v, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        LANG_PL => Lang::Pl,
        LANG_ZH => Lang::Zh,
        _ => Lang::En,
    }
}

pub fn polish() -> bool {
    lang() == Lang::Pl
}

pub fn chinese() -> bool {
    lang() == Lang::Zh
}

fn load_table(s: &'static str) -> HashMap<&'static str, &'static str> {
    s.split('\n').filter_map(|l| l.split_once(" = ")).collect()
}

fn pl_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| load_table(include_str!("pl.txt")))
}

fn zh_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| load_table(include_str!("zh.txt")))
}

fn tr_in(lang: Lang, en: &'static str) -> &'static str {
    let table = match lang {
        Lang::Pl => Some(pl_table()),
        Lang::Zh => Some(zh_table()),
        _ => None,
    };
    table.and_then(|t| t.get(en).copied()).unwrap_or(en)
}

pub fn tr(en: &'static str) -> &'static str {
    tr_in(lang(), en)
}

/// 英文原文必须同时存在于波兰语与简体中文两张表（界面扫描测试用它检查两表都不漏 key）。
pub fn known(en: &str) -> bool {
    pl_table().contains_key(en) && zh_table().contains_key(en)
}

fn plural_in(lang: Lang, n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    if lang == Lang::Zh {
        return match zh_table().get(many) {
            Some(word) => format!("{n} {word}"),
            None => format!("{n} {many}"),
        };
    }
    let word = if lang == Lang::Pl {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
/// 中文无复数变化，按 `many` 查中文量词并输出 `"{n} {word}"`。
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    plural_in(lang(), n, one, many, pl)
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

fn weekday_in(lang: Lang, w: usize) -> &'static str {
    match lang {
        Lang::Zh => DAYS_ZH[w % 7],
        Lang::Pl => DAYS_PL[w % 7],
        _ => DAYS[w % 7],
    }
}

fn weekday_short_in(lang: Lang, w: usize) -> &'static str {
    match lang {
        Lang::Zh => SHORT_ZH[w % 7],
        Lang::Pl => SHORT_PL[w % 7],
        _ => &DAYS[w % 7][..3],
    }
}

fn month_in(lang: Lang, m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match lang {
        Lang::Zh => MONTHS_ZH[i],
        Lang::Pl => MONTHS_PL_NOM[i],
        _ => MONTHS[i],
    }
}

fn capital_in(lang: Lang, s: &str) -> String {
    if lang == Lang::Zh {
        return s.to_string();
    }
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

fn long_date_in(lang: Lang, d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang {
        Lang::Zh => format!("{}月{}日 {}", d.m, d.d, weekday_in(lang, d.weekday())),
        Lang::Pl => format!("{}, {} {}", weekday_in(lang, d.weekday()), d.d, MONTHS_PL[i]),
        _ => format!("{}, {} {}", weekday_in(lang, d.weekday()), MONTHS[i], d.d),
    }
}

pub fn weekday(w: usize) -> &'static str {
    weekday_in(lang(), w)
}
pub fn weekday_short(w: usize) -> &'static str {
    weekday_short_in(lang(), w)
}
pub fn month(m: u8) -> &'static str {
    month_in(lang(), m)
}
/// Polish names of days are written small, but not at the beginning of a line. 中文无需大写转换。
pub fn capital(s: &str) -> String {
    capital_in(lang(), s)
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日 星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    long_date_in(lang(), d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        assert_eq!((plural_in(Lang::En, 1, "file", "files", p), plural_in(Lang::En, 2, "file", "files", p)), ("1 file".into(), "2 files".into()));
        let f = |n| plural_in(Lang::Pl, n, "file", "files", p);
        let names = (0..7).map(|d| capital_in(Lang::Pl, weekday_in(Lang::Pl, d))).collect::<String>();
        assert_eq!(names, "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date_in(Lang::Pl, crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        assert_eq!(long_date_in(Lang::En, crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }

    #[test]
    fn chinese_plurals_dates_and_fallback() {
        let d = crate::date::Date::new(2026, 12, 24);
        assert_eq!(long_date_in(Lang::Zh, d), "12月24日 星期四");
        assert_eq!(month_in(Lang::Zh, 1), "1月");
        assert_eq!(month_in(Lang::Zh, 12), "12月");
        assert_eq!((0..7).map(|w| weekday_in(Lang::Zh, w)).collect::<Vec<_>>(), ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"]);
        assert_eq!(weekday_short_in(Lang::Zh, 0), "周一");
        assert_eq!(weekday_short_in(Lang::Zh, 6), "周日");
        assert_eq!(capital_in(Lang::Zh, "今天"), "今天");
        assert_eq!(plural_in(Lang::Zh, 5, "app", "apps", ["a", "b", "c"]), "5 个应用");
        assert_eq!(tr_in(Lang::Zh, "Settings"), "设置");
        assert_eq!(tr_in(Lang::Zh, "A key that is not in the table"), "A key that is not in the table");
        assert_eq!(tr_in(Lang::En, "Settings"), "Settings");
    }

    #[test]
    fn zh_and_pl_tables_have_same_keys_placeholders_and_plural_words() {
        let pl = pl_table();
        let zh = zh_table();
        assert_eq!(pl.len(), zh.len());
        for (k, v) in pl {
            assert!(zh.contains_key(*k), "missing zh key: {k}");
            assert_eq!(k.matches("{}").count(), v.matches("{}").count(), "pl placeholder mismatch for {k}");
            assert_eq!(k.matches("{}").count(), zh[*k].matches("{}").count(), "placeholder mismatch for {k}: {v} -> {}", zh[*k]);
        }
        for k in zh.keys() {
            assert!(pl.contains_key(*k), "extra zh key not in pl: {k}");
        }
        for many in ["apps", "days", "items", "characters", "windows", "agents wait for you", "agents at work", "accounts with limits", "resets left to use"] {
            let word = zh.get(many).expect("plural many word in zh");
            assert_eq!(plural_in(Lang::Zh, 5, "one", many, ["a", "b", "c"]), format!("5 {word}"));
        }
    }
}
