//! Pins of apps that run in another program: Store apps, whose windows belong to ApplicationFrameHost.exe (#2009), and the web
//! apps Edge installs as packages, which run in msedge.exe. The app is pinned by its app id.

use super::*;
use windows::Win32::{
    Foundation::PROPERTYKEY,
    System::Com::{CoTaskMemFree, StructuredStorage::PROPVARIANT},
    UI::Shell::{IShellItem, PropertiesSystem::IPropertyStore, SHCreateItemFromParsingName, SHGetIDListFromObject, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING},
};

/// The app id (`family!app`) of the Store app in a frame window: the id its button matches pins by.
unsafe fn store_window_id(w: HWND) -> Option<String> {
    Some(win_aumid(w)).filter(|id| !id.is_empty()).or_else(|| store_frame_aumid(w, "")).filter(|id| id.contains('!'))
}

/// The app `id` in the Apps folder.
unsafe fn app_item(id: &str) -> Option<IShellItem> {
    SHCreateItemFromParsingName(PCWSTR(wide(&format!(r"shell:AppsFolder\{id}")).as_ptr()), None).ok()
}

unsafe fn item_text(item: &IShellItem, what: SIGDN) -> String {
    item.GetDisplayName(what).map(|p| {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }).unwrap_or_default()
}

/// The app in the window `w` of `exe` when that is another program than the app: its id as Windows writes it, and its name.
/// A web app Edge installed carries its package's id and, unlike Chrome's, no command that starts it (`relaunch_of`): taken
/// for its program it was one more Edge. None when Windows lists no such app, and for a package's own program.
pub(crate) unsafe fn hosted_app(w: HWND, exe: &str) -> Option<(String, String)> {
    let id = if is_app_frame(exe) { store_window_id(w)? } else { Some(win_aumid(w)).filter(|id| id.contains('!') && !exe.contains(r"\windowsapps\"))? };
    let item = app_item(&id)?;
    let written = item_text(&item, SIGDN_PARENTRELATIVEPARSING);
    Some((if written.eq_ignore_ascii_case(&id) { written } else { id }, item_text(&item, SIGDN_NORMALDISPLAY)))
}

/// An app's display name as a file name.
fn file_name_of(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect();
    s.trim().trim_end_matches('.').to_string()
}

/// Writes the shortcut Explorer makes for a Store app: the app's item in the Apps folder instead of a file, and its app id.
unsafe fn write_link(id: &str, item: &IShellItem, file: &std::path::Path) -> windows::core::Result<()> {
    let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let list = SHGetIDListFromObject(item)?;
    let set = sl.SetIDList(list);
    CoTaskMemFree(Some(list as *const _));
    set?;
    let ps: IPropertyStore = sl.cast()?;
    let key = PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 }; // PKEY_AppUserModel_ID
    ps.SetValue(&key, &PROPVARIANT::from(id))?;
    ps.Commit()?;
    sl.cast::<IPersistFile>()?.Save(PCWSTR(wide(&file.to_string_lossy()).as_ptr()), true)
}

/// Pins the Store app `id` under its own name. Already pinned = nothing.
pub(crate) unsafe fn pin_store_app(id: &str) {
    if PINS.with_borrow(|p| p.iter().any(|p| p.aumid.eq_ignore_ascii_case(id))) {
        return;
    }
    let Some(item) = app_item(id) else { return };
    let name = file_name_of(&item_text(&item, SIGDN_NORMALDISPLAY));
    let _ = std::fs::create_dir_all(pin_dir());
    let Some(file) = free_pin_file(if name.is_empty() { "App" } else { &name }) else { return };
    if write_link(id, &item, &file).is_err() {
        return;
    }
    let lnk = wide(&file.to_string_lossy());
    forget_unpinned(&pin_key(&lnk));
    let pin = new_pin(lnk, "", String::new(), false);
    PINS.with_borrow_mut(|p| p.push(pin));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_name_becomes_a_file_name() {
        assert_eq!(file_name_of("Calculatrice"), "Calculatrice");
        assert_eq!(file_name_of("计算器"), "计算器");
        assert_eq!(file_name_of(r#" A/B: "C"? Inc. "#), "A_B_ _C__ Inc");
    }

    /// What `hosted_app` says of a window of the browser `exe` that carries the app id `id`.
    unsafe fn app_of(id: &str, exe: &str) -> Option<(String, String)> {
        use windows::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let w = CreateWindowExW(0, wide("STATIC").as_ptr(), null(), 0, 0, 0, 0, 0, null_mut(), null_mut(), null_mut(), null());
        assert!(!w.is_null());
        let ps: IPropertyStore = SHGetPropertyStoreForWindow(windows::Win32::Foundation::HWND(w)).unwrap();
        let key = PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 };
        ps.SetValue(&key, &PROPVARIANT::from(id)).unwrap();
        let app = hosted_app(w, exe);
        ps.SetValue(&key, &PROPVARIANT::default()).unwrap();
        drop(ps);
        DestroyWindow(w);
        app
    }

    const EDGE: &str = r"c:\edge\msedge.exe";

    #[test]
    fn a_browsers_own_window_is_no_app_in_it() {
        unsafe {
            assert_eq!(app_of("MSEdge", EDGE), None);
            assert_eq!(app_of("127.0.0.1-00000000_aaaaaaaaaaaaa!App", EDGE), None, "Windows knows no such app: the browser is pinned as before");
        }
    }

    #[test]
    #[ignore = "needs Windows' Calculator"]
    fn a_window_that_carries_an_apps_id_is_that_app() {
        let id = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        unsafe {
            let (found, name) = app_of(id, EDGE).unwrap();
            assert_eq!(found, id, "as Windows writes it, not lower-case: Start compares it so");
            assert!(!name.is_empty() && !name.contains('!'), "{name}");
            assert_eq!(app_of(id, r"c:\program files\windowsapps\x_1.0_x64__y\calc.exe"), None, "a package's own program stays what it was");
        }
    }

    #[test]
    #[ignore = "needs Windows' Calculator"]
    fn a_store_app_is_pinned_by_its_id_not_its_host() {
        let id = "microsoft.windowscalculator_8wekyb3d8bbwe!app"; // as win_aumid gives it: lower-case
        let file = std::env::temp_dir().join(format!("winrust-store-pin-{}.lnk", std::process::id()));
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide(&format!(r"shell:AppsFolder\{id}")).as_ptr()), None).unwrap();
            write_link(id, &item, &file).unwrap();
            let lnk = wide(&file.to_string_lossy());
            assert_eq!(pin_key(&lnk), (format!("aumid:{id}"), String::new()));
            let pins = load_pin_files(vec![file.clone()], None, false);
            assert_eq!((pins.len(), pins[0].aumid.as_str(), pins[0].target.as_str()), (1, id, ""));
            assert!(!pins[0].icon.is_null());
            DestroyIcon(pins[0].icon);
            let now = new_pin(lnk, "", String::new(), false); // the pin made at once is the one a restart reads
            assert_eq!((now.aumid.as_str(), now.icon.is_null()), (id, false));
            DestroyIcon(now.icon);
        }
        std::fs::remove_file(file).unwrap();
    }
}
