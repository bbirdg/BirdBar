//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// The languages the interface can speak.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    English,
    Polish,
    Arabic,
}
static NOW: AtomicU8 = AtomicU8::new(0);

pub fn speak(t: Tongue) {
    NOW.store(t as u8, Ordering::Relaxed);
}
pub fn spoken() -> Tongue {
    match NOW.load(Ordering::Relaxed) {
        1 => Tongue::Polish,
        2 => Tongue::Arabic,
        _ => Tongue::English,
    }
}
pub fn polish() -> bool {
    spoken() == Tongue::Polish
}
/// Read from right to left.
pub fn arabic() -> bool {
    spoken() == Tongue::Arabic
}

/// Something like `296 GB` or `C:` that keeps its order inside an Arabic sentence. DirectWrite does not know the newer marks
/// for this (isolates), so these are the older ones.
pub fn whole(s: String) -> String {
    if arabic() {
        format!("\u{202A}{s}\u{202C}")
    } else {
        s
    }
}

type Words = HashMap<&'static str, &'static str>;
fn table(t: Tongue) -> Option<&'static Words> {
    static PL: OnceLock<Words> = OnceLock::new();
    static AR: OnceLock<Words> = OnceLock::new();
    let read = |s: &'static str| s.lines().filter_map(|l| l.split_once(" = ")).collect();
    match t {
        Tongue::English => None,
        Tongue::Polish => Some(PL.get_or_init(|| read(include_str!("pl.txt")))),
        Tongue::Arabic => Some(AR.get_or_init(|| read(include_str!("ar.txt")))),
    }
}

pub fn tr(en: &'static str) -> &'static str {
    table(spoken()).and_then(|t| t.get(en).copied()).unwrap_or(en)
}
/// Whether every language has a word for it.
pub fn known(en: &str) -> bool {
    [Tongue::Polish, Tongue::Arabic].into_iter().filter_map(table).all(|t| t.contains_key(en))
}

/// `n` of something, with the plural forms of the other languages. Polish: `["aplikacja", "aplikacje", "aplikacji"]`. Arabic: one
/// and two, which need no number, then the words for a few and for many: `["تطبيق واحد", "تطبيقان", "تطبيقات", "تطبيقًا"]`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3], ar: [&str; 4]) -> String {
    let word = match spoken() {
        Tongue::Polish => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Tongue::Arabic => match (n, n % 100) {
            (1, _) => return ar[0].into(),
            (2, _) => return ar[1].into(),
            (0, _) | (_, 3..=10) => ar[2],
            _ => ar[3],
        },
        Tongue::English if n == 1 => one,
        Tongue::English => many,
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const MONTHS_AR: [&str; 12] = ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"];
const DAYS_AR: [&str; 7] = ["الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

pub fn weekday(w: usize) -> &'static str {
    match spoken() {
        Tongue::English => DAYS[w % 7],
        Tongue::Polish => DAYS_PL[w % 7],
        Tongue::Arabic => DAYS_AR[w % 7],
    }
}
/// Arabic has no short names for its days that everybody uses.
pub fn weekday_short(w: usize) -> &'static str {
    match spoken() {
        Tongue::English => &DAYS[w % 7][..3],
        Tongue::Polish => SHORT_PL[w % 7],
        Tongue::Arabic => DAYS_AR[w % 7],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match spoken() {
        Tongue::English => MONTHS[i],
        Tongue::Polish => MONTHS_PL_NOM[i],
        Tongue::Arabic => MONTHS_AR[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `الخميس، 24 ديسمبر`.
pub fn long_date(d: crate::date::Date) -> String {
    let comma = if arabic() { "،" } else { "," };
    format!("{}{comma} {}", weekday(d.weekday()), day_month(d))
}
/// `December 24` / `24 grudnia` / `24 ديسمبر`.
pub fn day_month(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match spoken() {
        Tongue::English => format!("{} {}", MONTHS[i], d.d),
        Tongue::Polish => format!("{} {}", d.d, MONTHS_PL[i]),
        Tongue::Arabic => format!("{} {}", d.d, MONTHS_AR[i]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let (p, a) = (["plik", "pliki", "plików"], ["ملف واحد", "ملفان", "ملفات", "ملفًا"]);
        let f = |n| plural(n, "file", "files", p, a);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        speak(Tongue::Polish);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        speak(Tongue::Arabic);
        assert_eq!([f(0), f(1), f(2), f(3), f(10), f(11), f(103)], ["0 ملفات", "ملف واحد", "ملفان", "3 ملفات", "10 ملفات", "11 ملفًا", "103 ملفات"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "الخميس، 24 ديسمبر");
        assert_eq!(whole("296 GB".into()), "\u{202A}296 GB\u{202C}");
        speak(Tongue::English);
        assert_eq!(whole("296 GB".into()), "296 GB");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
