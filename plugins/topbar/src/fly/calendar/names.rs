//! The names of the months and of the days of the week.

/// January..December in the UI language; Japanese and Chinese name the month by its number (see `month_title`).
pub(in crate::fly) fn month_name(m: i32) -> &'static str {
    [
        t!("Январь", "January", ar: "يناير", ja: "1月", pt: "Janeiro", zh: "1月", es: "Enero", de: "Januar", fr: "Janvier", tr: "Ocak", tw: "1月", uk: "Січень"),
        t!("Февраль", "February", ar: "فبراير", ja: "2月", pt: "Fevereiro", zh: "2月", es: "Febrero", de: "Februar", fr: "Février", tr: "Şubat", tw: "2月", uk: "Лютий"),
        t!("Март", "March", ar: "مارس", ja: "3月", pt: "Março", zh: "3月", es: "Marzo", de: "März", fr: "Mars", tr: "Mart", tw: "3月", uk: "Березень"),
        t!("Апрель", "April", ar: "أبريل", ja: "4月", pt: "Abril", zh: "4月", es: "Abril", fr: "Avril", tr: "Nisan", tw: "4月", uk: "Квітень"),
        t!("Май", "May", ar: "مايو", ja: "5月", pt: "Maio", zh: "5月", es: "Mayo", de: "Mai", fr: "Mai", tr: "Mayıs", tw: "5月", uk: "Травень"),
        t!("Июнь", "June", ar: "يونيو", ja: "6月", pt: "Junho", zh: "6月", es: "Junio", de: "Juni", fr: "Juin", tr: "Haziran", tw: "6月", uk: "Червень"),
        t!("Июль", "July", ar: "يوليو", ja: "7月", pt: "Julho", zh: "7月", es: "Julio", de: "Juli", fr: "Juillet", tr: "Temmuz", tw: "7月", uk: "Липень"),
        t!("Август", "August", ar: "أغسطس", ja: "8月", pt: "Agosto", zh: "8月", es: "Agosto", fr: "Août", tr: "Ağustos", tw: "8月", uk: "Серпень"),
        t!("Сентябрь", "September", ar: "سبتمبر", ja: "9月", pt: "Setembro", zh: "9月", es: "Septiembre", fr: "Septembre", tr: "Eylül", tw: "9月", uk: "Вересень"),
        t!("Октябрь", "October", ar: "أكتوبر", ja: "10月", pt: "Outubro", zh: "10月", es: "Octubre", de: "Oktober", fr: "Octobre", tr: "Ekim", tw: "10月", uk: "Жовтень"),
        t!("Ноябрь", "November", ar: "نوفمبر", ja: "11月", pt: "Novembro", zh: "11月", es: "Noviembre", fr: "Novembre", tr: "Kasım", tw: "11月", uk: "Листопад"),
        t!("Декабрь", "December", ar: "ديسمبر", ja: "12月", pt: "Dezembro", zh: "12月", es: "Diciembre", de: "Dezember", fr: "Décembre", tr: "Aralık", tw: "12月", uk: "Грудень"),
    ][(m.clamp(1, 12) - 1) as usize]
}

/// The calendar header: "Сентябрь 2026", "2026年9月".
pub(in crate::fly) fn month_title(y: i32, m: i32) -> String {
    match winrust_common::lang!() {
        winrust_common::Lang::Ja | winrust_common::Lang::Zh | winrust_common::Lang::ZhTw => format!("{y}年{m}月"),
        _ => format!("{} {y}", month_name(m)),
    }
}

/// Weekday initials of the calendar's first row, Monday first.
pub(in crate::fly) fn weekday_initials() -> [&'static str; 7] {
    [
        t!("Пн", "Mo", ar: "ا", ja: "月", pt: "seg", zh: "一", es: "Lu", fr: "Lu", tr: "Pt", tw: "一", uk: "Пн"),
        t!("Вт", "Tu", ar: "ث", ja: "火", pt: "ter", zh: "二", es: "Ma", de: "Di", fr: "Ma", tr: "Sa", tw: "二", uk: "Вт"),
        t!("Ср", "We", ar: "ر", ja: "水", pt: "qua", zh: "三", es: "Mi", de: "Mi", fr: "Me", tr: "Ça", tw: "三", uk: "Ср"),
        t!("Чт", "Th", ar: "خ", ja: "木", pt: "qui", zh: "四", es: "Ju", de: "Do", fr: "Je", tr: "Pe", tw: "四", uk: "Чт"),
        t!("Пт", "Fr", ar: "ج", ja: "金", pt: "sex", zh: "五", es: "Vi", fr: "Ve", tr: "Cu", tw: "五", uk: "Пт"),
        t!("Сб", "Sa", ar: "س", ja: "土", pt: "sáb", zh: "六", es: "Sá", tr: "Ct", tw: "六", uk: "Сб"),
        t!("Вс", "Su", ar: "أ", ja: "日", pt: "dom", zh: "日", es: "Do", de: "So", fr: "Di", tr: "Pz", tw: "日", uk: "Нд"),
    ]
}
