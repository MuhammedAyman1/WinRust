//! The memory lists (free / standby) and purging the standby list, as ISLC does: when a game needs memory and the free list is
//! empty, Windows has to repurpose standby pages one by one, which shows as stutter. Needs administrator rights.
//! Not done by itself, ever: emptying working sets. Trimmed pages land on the standby list, which already counts as available
//! memory, and the trimmed program faults them back in: slower, not faster. Only who asks for it gets it (`trim_programs`).
use std::{ffi::c_void, path::PathBuf, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, LUID},
    Security::{
        AdjustTokenPrivileges, EqualSid, GetTokenInformation, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY, TOKEN_USER,
        TokenUser,
    },
    System::{
        ProcessStatus::K32EmptyWorkingSet,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA},
    },
};

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
    fn NtSetSystemInformation(class: u32, info: *const c_void, len: u32) -> i32;
}

const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;
const MEMORY_PURGE_STANDBY_LIST: u32 = 4;
const PAGE: u64 = 4096;

#[repr(C)]
#[derive(Default)]
struct MemoryLists {
    zero: usize,
    free: usize,
    modified: usize,
    modified_no_write: usize,
    bad: usize,
    standby_by_priority: [usize; 8],
    repurposed_by_priority: [usize; 8],
    modified_pagefile: usize,
}

/// Free and standby memory in bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lists {
    pub free: u64,
    pub standby: u64,
}

/// Turns on a privilege this process already holds; false when it does not hold it.
pub fn enable_privilege(name: &str) -> bool {
    unsafe {
        let mut tok: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut tok) == 0 {
            return false;
        }
        let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let mut luid = LUID { LowPart: 0, HighPart: 0 };
        let mut ok = LookupPrivilegeValueW(std::ptr::null(), w.as_ptr(), &mut luid) != 0;
        if ok {
            let tp = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [windows_sys::Win32::Security::LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
            // succeeds without the privilege too; GetLastError would say ERROR_NOT_ALL_ASSIGNED
            ok = AdjustTokenPrivileges(tok, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut()) != 0 && windows_sys::Win32::Foundation::GetLastError() == 0;
        }
        CloseHandle(tok);
        ok
    }
}

/// None without administrator rights (the query needs SeProfileSingleProcessPrivilege).
pub fn lists() -> Option<Lists> {
    if !enable_privilege("SeProfileSingleProcessPrivilege") {
        return None;
    }
    let mut m = MemoryLists::default();
    let st = unsafe { NtQuerySystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &mut m as *mut _ as *mut c_void, size_of::<MemoryLists>() as u32, std::ptr::null_mut()) };
    (st >= 0).then(|| Lists { free: (m.zero + m.free) as u64 * PAGE, standby: m.standby_by_priority.iter().sum::<usize>() as u64 * PAGE })
}

/// Drops the standby list (cached file data nobody holds). Err(NTSTATUS) without administrator rights.
pub fn purge_standby() -> Result<(), i32> {
    if !enable_privilege("SeProfileSingleProcessPrivilege") {
        return Err(0xC000_0061u32 as i32); // STATUS_PRIVILEGE_NOT_HELD
    }
    let cmd = MEMORY_PURGE_STANDBY_LIST;
    let st = unsafe { NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &cmd as *const u32 as *const c_void, 4) };
    if st >= 0 { Ok(()) } else { Err(st) }
}

fn status() -> MEMORYSTATUSEX {
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    unsafe { GlobalMemoryStatusEx(&mut m) };
    m
}

pub fn total_ram() -> u64 {
    status().ullTotalPhys
}

/// Memory a program can have at once, in bytes: free, or cached and droppable.
pub fn available() -> u64 {
    status().ullAvailPhys
}

/// The user a process runs as, as the bytes of a TOKEN_USER; None when it may not be asked.
unsafe fn user_of(process: HANDLE) -> Option<Vec<u64>> {
    unsafe {
        let mut tok: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut tok) == 0 {
            return None;
        }
        let (mut buf, mut n) = (vec![0u64; 16], 0u32); // a TOKEN_USER and the longest SID: 16 + 68 bytes
        let ok = GetTokenInformation(tok, TokenUser, buf.as_mut_ptr() as _, 128, &mut n) != 0;
        CloseHandle(tok);
        ok.then_some(buf)
    }
}

/// Takes from the user's own running programs, but not from `keep`, the memory they hold: what they still need they get
/// back page by page as they touch it, the rest stays available to others. Nothing is closed and nothing is lost. Services
/// and Windows' own processes run as other users and are left alone. Returns how many programs gave some.
pub fn trim_programs(keep: &[u32]) -> usize {
    unsafe {
        let Some(me) = user_of(GetCurrentProcess()) else { return 0 };
        let sid = |u: &[u64]| (*(u.as_ptr() as *const TOKEN_USER)).User.Sid;
        crate::proc::list().into_iter().filter(|(pid, _)| *pid > 4 && !keep.contains(pid)).filter(|&(pid, _)| {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, 0, pid);
            if p.is_null() {
                return false;
            }
            let ok = user_of(p).is_some_and(|u| EqualSid(sid(&u), sid(&me)) != 0) && K32EmptyWorkingSet(p) != 0;
            CloseHandle(p);
            ok
        }).count()
    }
}

/// When the auto purge acts: the free list below max(512 MB, 5% of RAM) while the standby list holds over 1 GB.
pub fn should_purge(l: Lists, total: u64) -> bool {
    l.free < (512 << 20).max(total / 20) && l.standby > 1 << 30
}

/// The switch file of the auto purge (rtaskmgr's Speed page writes it, topbar's thread acts on it).
pub fn auto_file() -> Option<PathBuf> {
    Some(PathBuf::from(crate::launch::program_data_dir()).join(r"WinRust\autopurge.txt"))
}

pub fn auto_on() -> bool {
    auto_file().is_some_and(|f| f.is_file())
}

/// Endless loop for a resident elevated program (topbar): every 10 s, while the switch file exists, purges when `should_purge`,
/// at most once a minute.
pub fn auto_loop() {
    let total = total_ram();
    let mut last: Option<std::time::Instant> = None;
    loop {
        thread::sleep(Duration::from_secs(10));
        if !auto_on() || last.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
            continue;
        }
        if lists().is_some_and(|l| should_purge(l, total)) && purge_standby().is_ok() {
            last = Some(std::time::Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purge_rule() {
        let gb = 1u64 << 30;
        assert!(should_purge(Lists { free: 100 << 20, standby: 4 * gb }, 16 * gb));
        assert!(!should_purge(Lists { free: 2 * gb, standby: 4 * gb }, 16 * gb), "enough free memory");
        assert!(!should_purge(Lists { free: 100 << 20, standby: 500 << 20 }, 16 * gb), "nothing worth dropping");
        assert!(should_purge(Lists { free: gb, standby: 8 * gb }, 64 * gb), "5% of 64 GB is 3.2 GB");
    }

    #[test]
    fn a_trimmed_program_gives_its_memory_and_keeps_its_data() {
        use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
        let held = || unsafe {
            let mut c: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
            c.WorkingSetSize
        };
        let data: Vec<u8> = (0..64 << 20).map(|i: usize| (i / 4096) as u8).collect();
        let full = held();
        assert!(full > 64 << 20);
        // this process alone: every other one is kept
        let me = std::process::id();
        let others: Vec<u32> = crate::proc::list().into_iter().map(|(p, _)| p).filter(|p| *p != me).collect();
        assert!(trim_programs(&others) <= 2, "this one, and one that started just now");
        assert!(held() < full - (32 << 20), "{} of {full} left", held());
        assert!(data.iter().enumerate().all(|(i, v)| *v == (i / 4096) as u8), "the data comes back as it was");
        assert!(available() > 0 && available() < total_ram());
    }

    #[test]
    #[ignore = "takes the memory of the programs that run now"]
    fn live_trim() {
        let used = || (total_ram() - available()) as f64 / (1u64 << 30) as f64;
        println!("before: {:.2} GB in use of {:.2}", used(), total_ram() as f64 / (1u64 << 30) as f64);
        let start = std::time::Instant::now();
        let n = trim_programs(&[std::process::id()]);
        println!("{n} programs in {} ms", start.elapsed().as_millis());
        for at in [0.2, 0.5, 1.0, 2.0, 4.0, 10.0, 25.0, 45.0] {
            thread::sleep(Duration::from_secs_f64(at).saturating_sub(start.elapsed()));
            println!("after {at:>4} s: {:.2} GB", used());
        }
    }

    #[test]
    fn struct_matches_the_kernel_layout() {
        assert_eq!(size_of::<MemoryLists>(), 22 * size_of::<usize>());
        assert!(total_ram() > 0);
    }
}
