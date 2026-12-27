//! The words of the day panel: the greeting, the date, the days of the week, and how long something lasts.

use winrust_common::Lang;
use crate::wide;

/// The Windows locale of the interface's language: the user's own when it speaks it, so the date is in the usual order.
fn locale() -> Vec<u16> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    let name = match winrust_common::lang!() {
        Lang::En => "en-US", Lang::Ru => "ru-RU", Lang::Ja => "ja-JP", Lang::Pt => "pt-BR", Lang::Zh => "zh-CN", Lang::Cs => "cs-CZ",
        Lang::Es => "es-ES", Lang::De => "de-DE", Lang::Fr => "fr-FR", Lang::Tr => "tr-TR", Lang::ZhTw => "zh-TW", Lang::Ko => "ko-KR",
        Lang::Uk => "uk-UA", Lang::Ar => return wide("ar-EG"), // others of its locales count the years from the Hijra
    };
    let mut b = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(b.as_mut_ptr(), 85) }.max(1) as usize - 1;
    let own = String::from_utf16_lossy(&b[..n]);
    wide(if own.get(..2) == name.get(..2) && !name.starts_with("zh") { &own } else { name })
}

fn info(locale: &[u16], what: u32) -> String {
    let mut b = [0u16; 80];
    let n = unsafe { windows_sys::Win32::Globalization::GetLocaleInfoEx(locale.as_ptr(), what, b.as_mut_ptr(), 80) }.max(1) as usize - 1;
    String::from_utf16_lossy(&b[..n])
}

/// "Thursday, May 14".
pub(in crate::fly) fn date() -> String {
    let (at, now) = (locale(), unsafe { crate::display_now() });
    let format = wide(&format!("dddd, {}", info(&at, 0x78))); // LOCALE_SMONTHDAY
    let mut b = [0u16; 120];
    let n = unsafe { windows_sys::Win32::Globalization::GetDateFormatEx(at.as_ptr(), 0, &now, format.as_ptr(), b.as_mut_ptr(), 120, std::ptr::null()) }.max(1) as usize - 1;
    let s = String::from_utf16_lossy(&b[..n]);
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) // some languages have the days in small letters
}

/// "Mon" to "Sun".
pub(in crate::fly) fn weekdays() -> [String; 7] {
    let at = locale();
    std::array::from_fn(|i| Some(info(&at, 0x31 + i as u32)).filter(|s| !s.is_empty()).unwrap_or_else(|| super::weekday_initials()[i].into())) // LOCALE_SABBREVDAYNAME1
}

/// "Good afternoon, Ada".
pub(in crate::fly) fn greeting(hour: u16, name: &str) -> String {
    let hello = match hour {
        5..12 => t!("Доброе утро", "Good morning", ar: "صباح الخير", ja: "おはようございます", pt: "Bom dia", zh: "早上好", cs: "Dobré ráno", es: "Buenos días", de: "Guten Morgen", fr: "Bonjour", tr: "Günaydın", tw: "早安", ko: "좋은 아침입니다", uk: "Доброго ранку"),
        12..18 => t!("Добрый день", "Good afternoon", ar: "مساء الخير", ja: "こんにちは", pt: "Boa tarde", zh: "下午好", cs: "Dobré odpoledne", es: "Buenas tardes", de: "Guten Tag", fr: "Bon après-midi", tr: "İyi günler", tw: "午安", ko: "안녕하세요", uk: "Доброго дня"),
        _ => t!("Добрый вечер", "Good evening", ar: "مساء الخير", ja: "こんばんは", pt: "Boa noite", zh: "晚上好", cs: "Dobrý večer", es: "Buenas noches", de: "Guten Abend", fr: "Bonsoir", tr: "İyi akşamlar", tw: "晚安", ko: "좋은 저녁입니다", uk: "Доброго вечора"),
    };
    match name.split_whitespace().next() {
        Some(name) => match winrust_common::lang!() {
            Lang::Ja => format!("{name}さん、{hello}"),
            Lang::Zh | Lang::ZhTw => format!("{name}，{hello}"),
            Lang::Ar => format!("{hello}، {name}"),
            _ => format!("{hello}, {name}"),
        },
        None => hello.into(),
    }
}

/// "1:23", "1:02:03".
pub(in crate::fly) fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

#[test]
fn words_of_the_day() {
    assert_eq!(greeting(9, "Ada Lovelace"), "Доброе утро, Ada");
    assert_eq!(greeting(23, ""), greeting(3, ""));
    assert_eq!([clock(83), clock(3723)], ["1:23", "1:02:03"]);
    assert!(weekdays().iter().all(|d| !d.is_empty()) && date().len() > 8);
}
