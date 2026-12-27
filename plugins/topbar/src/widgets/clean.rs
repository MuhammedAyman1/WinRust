//! A click on the memory widget takes back what the running programs hold and do not use (`winrust_common::mem::trim_programs`).
//! Only the click: the bar never does it by itself.
use super::*;
use std::sync::atomic::AtomicBool;
use winrust_common::mem;

static CLEANING: AtomicBool = AtomicBool::new(false);
static FREED: Mutex<Option<u64>> = Mutex::new(None); // bytes, from the worker to `done`
const WATCH: usize = 0x5241; // on the bar, with a procedure of its own
static USED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); // bytes of memory in use, for the tip

pub(super) fn set_used(bytes: u64) {
    USED.store(bytes, Relaxed);
}

/// Which of the texts is the built-in memory reading (alone, or under the processor's in the compact pill): the first that
/// looks like it, the mods' come after the built-in ones.
pub(super) fn index(texts: &[String]) -> Option<usize> {
    reading(texts, opt(Opt::MemWidget) != 0)
}

fn reading(texts: &[String], on: bool) -> Option<usize> {
    if !on { return None; }
    texts.iter().position(|t| t.starts_with("RAM ") || t.contains("\nRAM "))
}

/// Where the memory widget is on a bar whose widgets start at `x0`, as (left, right).
fn span(x0: i32) -> Option<(i32, i32)> {
    if vert() { return None; }
    let i = index(&texts())?;
    isle::spans(x0).into_iter().nth(i + usize::from(meter_width() > 0))
}

/// `RAM_METER` when `x` is on it, NONE elsewhere among the widgets.
pub(crate) fn hit(x0: i32, x: i32) -> i32 {
    if span(x0).is_some_and(|(l, r)| x >= l && x < r) { RAM_METER } else { NONE }
}

pub(crate) fn middle(x0: i32) -> i32 {
    span(x0).map_or(x0, |(l, r)| (l + r) / 2)
}

/// Lights the widget under the pointer, and as long as the cleaning runs. The bars of other monitors stay plain.
pub(super) unsafe fn glow(dc: HDC, r: RECT, under: u32, glass: bool) {
    if second::elsewhere() { return; }
    let on = HOT.get() == RAM_METER || CLEANING.load(Relaxed);
    if glass {
        let t = hv(RAM_METER, on).max(press_t(RAM_METER));
        if t > 0.01 { crate::mac::wash(dc, r, 0.1 * t, sc(8)); }
    } else {
        // on an island: the island's own shape, a little smaller
        let (r, round) = if crate::isles::on() {
            let (mid, half) = ((r.top + r.bottom) / 2, bar_h() / 2 - sc(crate::isles::MARGIN) - sc(4));
            (RECT { left: r.left + sc(4), top: mid - half, right: r.right - sc(4), bottom: mid + half }, 2 * half) // `fill` takes the corner's diameter
        } else {
            (r, sc(8))
        };
        crate::glow(dc, RAM_METER, on, r, under, mix(under, pal().text, 0.1), round);
    }
}

/// The tip over the widget.
pub(super) fn tip() -> String {
    if CLEANING.load(Relaxed) {
        t!("Память очищается…", "Cleaning the memory…", ar: "جارٍ تنظيف الذاكرة…", ja: "メモリを解放しています…", pt: "Limpando a memória…", zh: "正在清理内存…", es: "Limpiando la memoria…", de: "Arbeitsspeicher wird bereinigt…", fr: "Nettoyage de la mémoire…", tr: "Bellek temizleniyor…", tw: "正在清理記憶體…", ko: "메모리를 정리하는 중…", uk: "Пам’ять очищується…").into()
    } else {
        in_use(USED.load(Relaxed))
    }
}

/// The widget itself says only how many percent this is.
fn in_use(bytes: u64) -> String {
    size(bytes) + " · " + t!("Занятая память. Щёлкните, чтобы очистить", "Memory in use. Click to clean it", ar: "الذاكرة المستخدمة. اضغط لتنظيفها", ja: "使用中のメモリ。クリックで解放します", pt: "Memória em uso. Clique para limpar", zh: "内存占用。单击即可清理", es: "Memoria en uso. Haz clic para limpiarla", de: "Belegter Arbeitsspeicher. Klicken zum Bereinigen", fr: "Mémoire utilisée. Cliquez pour la nettoyer", tr: "Kullanılan bellek. Temizlemek için tıklayın", tw: "記憶體使用率。按一下即可清理", ko: "사용 중인 메모리. 클릭하면 정리합니다", uk: "Зайнята пам’ять. Клацніть, щоб очистити")
}

fn size(bytes: u64) -> String {
    if bytes >= 1 << 30 { format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64) } else { format!("{} MB", bytes >> 20) }
}

fn result(freed: u64) -> String {
    if freed < 50 << 20 {
        return t!("Освобождать нечего: память уже чистая", "Nothing to free: the memory is clean already", ar: "لا يوجد ما يمكن تحريره: الذاكرة نظيفة بالفعل", ja: "解放できるメモリはありません", pt: "Nada a liberar: a memória já está limpa", zh: "没有可释放的内存：已经很干净了", es: "Nada que liberar: la memoria ya está limpia", de: "Nichts freizugeben: Der Arbeitsspeicher ist schon bereinigt", fr: "Rien à libérer : la mémoire est déjà propre", tr: "Boşaltılacak bir şey yok: bellek zaten temiz", tw: "沒有可釋放的記憶體：已經很乾淨了", ko: "비울 메모리가 없습니다. 이미 정리되어 있습니다", uk: "Звільняти нічого: пам’ять уже чиста").into();
    }
    tf!("Освобождено: {}", "Freed {}", ar: "تم تحرير {}", ja: "{} を解放しました", pt: "{} liberados", zh: "已释放 {}", es: "Se liberaron {}", de: "{} freigegeben", fr: "{} libérés", tr: "{} boşaltıldı", tw: "已釋放 {}", ko: "{} 확보함", uk: "Звільнено: {}", size(freed))
}

/// The click. The window in front keeps its memory, so what the user is doing does not stutter; so does this bar.
pub(crate) unsafe fn start() {
    let bar = BAR.load(Relaxed) as HWND;
    if CLEANING.load(Relaxed) { return; }
    let mut front = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &mut front);
    let keep = [std::process::id(), front];
    FREED.lock().unwrap().take();
    crate::shared::spawn_one(&CLEANING, move || {
        let before = mem::available();
        mem::trim_programs(&keep);
        *FREED.lock().unwrap() = Some(mem::available().saturating_sub(before));
    });
    KillTimer(bar, 2); // the hover's tip would come over this one
    KillTimer(bar, 6);
    say(bar, tip());
    SetTimer(bar, WATCH, 100, Some(done));
}

unsafe fn say(bar: HWND, s: String) {
    show_tip(s, tip_cx(&bar_layout(bar), RAM_METER), false);
}

/// Waits for the worker, then shows the new reading and for a moment what it brought.
unsafe extern "system" fn done(bar: HWND, _: u32, id: usize, _: u32) {
    let over = !CLEANING.load(Relaxed); // before the result, which is there by then
    let freed = FREED.lock().unwrap().take();
    if !over && freed.is_none() { return; }
    KillTimer(bar, id);
    hide_tip(bar);
    poll();
    invalidate_widgets(bar);
    second::invalidate_widgets();
    if let Some(freed) = freed {
        say(bar, result(freed));
        SetTimer(bar, 6, 3000, None);
    }
}

#[test]
fn the_built_in_reading_is_the_one_to_click() {
    let find = |t: &[&str], on| reading(&t.iter().map(|s| s.to_string()).collect::<Vec<_>>(), on);
    assert_eq!(find(&["CPU 4%", "RAM 61%", "GPU 2%", "RAM of a mod"], true), Some(1));
    assert_eq!(find(&["CPU 4%\nRAM 61%", "\u{2193}1K \u{2191}2K"], true), Some(0));
    assert_eq!(find(&["CPU 4%", "PROGRAM 1"], true), None);
    assert_eq!(find(&["RAM of a mod"], false), None, "a mod's own text is no button");
    assert_eq!([size(0), size(430 << 20), size(1288490189)], ["0 MB", "430 MB", "1.2 GB"]);
    assert!(in_use(13 << 30).starts_with("13.0 GB · "));
}
