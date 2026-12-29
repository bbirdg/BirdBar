//! A second, tiny process that waits for the first one to end. However that happens, the
//! Windows taskbar comes back. During the first minute it also looks whether the bar and Explorer
//! still answer, and closes the bar if one of them does not.
use crate::{autostart, win};
use smooth_core::config::Config;
use smooth_core::i18n::{self, tr};
use smooth_core::start::{Note, Verdict, Watch};
use smooth_core::store;
use smooth_platform::{taskbar, util};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// What a program that has panicked ends with.
pub const PANIC: u32 = 101;

fn spawn(how: &str, pid: u32) {
    if let Ok(exe) = std::env::current_exe() {
        // Its own process group, so closing a console does not take it along.
        let _ = Command::new(exe).args([how, &pid.to_string()]).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
    }
}
pub fn start() {
    spawn("--guard", std::process::id());
}
/// The guard is started by a process that ends at once. That way it belongs to nobody, and
/// "End process tree" in Task Manager does not reach it.
pub fn detach(pid: u32) {
    spawn("--watch", pid);
}

fn note_file() -> PathBuf {
    util::data_dir().join("start.txt")
}
fn note() -> Option<Note> {
    std::fs::read_to_string(note_file()).ok().map(|s| Note::parse(&s))
}
fn write(n: Option<Note>) {
    let _ = match n {
        Some(n) => store::write_atomic(&note_file(), n.text().as_bytes()),
        None => std::fs::remove_file(note_file()),
    };
}
/// Before anything of Windows is touched. `false`: somebody would rather not open it after what happened last time.
pub fn begin() -> bool {
    let last = note();
    speak();
    // A start that never came to its end may have frozen the whole computer.
    if last.is_some_and(|n| !n.held) && !say(tr("BirdBar did not start properly last time. Open it anyway?"), MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING) {
        hold();
        return false;
    }
    write(Some(Note { held: false, autostart: last.is_some_and(|n| n.autostart) }));
    true
}
/// The program was closed properly.
pub fn closed() {
    if let Some(n) = note() {
        write(n.closed());
    }
}
/// From now on it only starts when somebody opens it.
fn hold() {
    let on = autostart::is_on();
    write(Some(Note { held: true, autostart: on || note().is_some_and(|n| n.autostart) }));
    if on {
        let _ = autostart::set(false);
    }
}
fn went_well() {
    if note().is_some_and(|n| n.autostart) {
        let _ = autostart::set(true);
    }
    write(None);
}
/// The language of the settings, which nobody has read yet.
fn speak() {
    let language = Config::load(&util::data_dir().join("config.toml")).general.language;
    i18n::set_language(i18n::resolve(&language, util::system_look().language));
}
/// Not drawn by us: whatever went wrong may have to do with that.
fn say(text: &str, how: MESSAGEBOX_STYLE) -> bool {
    let how = how | MB_TOPMOST | MB_SETFOREGROUND | if i18n::rtl() { MB_RTLREADING | MB_RIGHT } else { Default::default() };
    // SAFETY: both texts live until the call returns.
    unsafe { MessageBoxW(None, &HSTRING::from(text), win::CLASS, how) != IDNO }
}

/// Look after a start until it is known how it went. `false`: the bar had to be closed.
fn look_after(p: HANDLE, pid: u32) -> bool {
    let mut watch = Watch::default();
    let mut last = Instant::now();
    // SAFETY: `p` is open for as long as `watch` runs.
    while unsafe { WaitForSingleObject(p, 1000) } == WAIT_TIMEOUT {
        let (bar, explorer) = (win::host_of(pid).is_some_and(util::answers), taskbar::explorer_answers());
        let since = std::mem::replace(&mut last, Instant::now()).elapsed();
        match watch.look(bar, explorer, since) {
            Verdict::Wait => {}
            Verdict::Well => {
                went_well();
                return true;
            }
            Verdict::Stuck => {
                close(pid);
                hold();
                return false;
            }
        }
    }
    true
}
/// Ask it to leave, and do not wait long for that.
fn close(pid: u32) {
    if win::call(win::Call::Quit) == Some(pid) && ended(pid, Duration::from_secs(4)) {
        return;
    }
    // SAFETY: `p` is closed right after.
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
            let _ = TerminateProcess(p, 1);
            WaitForSingleObject(p, 5000);
            let _ = CloseHandle(p);
        }
    }
}

fn timeout_ms(time: Duration) -> u32 {
    u32::try_from(time.as_millis()).unwrap_or(INFINITE - 1)
}
fn should_restart(code: u32, lived: Duration) -> bool {
    (code == PANIC || code >= 0xC000_0000) && lived > Duration::from_secs(60)
}

/// The guard itself.
pub fn watch(pid: u32) {
    let mut told = None;
    let exit = (pid != 0)
        .then(|| {
            // SAFETY: `p` is only used while open and is closed before returning.
            unsafe {
                let p = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
                let started = Instant::now();
                if !look_after(p, pid) {
                    speak();
                    // On the side: the taskbar comes first.
                    let text = tr("BirdBar or Windows stopped responding, so BirdBar was closed. It no longer starts with Windows until you open it again.");
                    told = Some(std::thread::spawn(move || say(text, MB_OK | MB_ICONWARNING)));
                }
                // Holds almost nothing in memory while it waits.
                let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                WaitForSingleObject(p, INFINITE);
                let mut code = 0;
                let _ = GetExitCodeProcess(p, &mut code);
                let _ = CloseHandle(p);
                Some((code, started.elapsed()))
            }
        })
        .flatten();
    // The next copy may be there already. It looks after the taskbar itself.
    if !running() {
        taskbar::restore();
    }
    let second = Duration::from_secs(1);
    std::thread::sleep(second * 2);
    if !running() {
        taskbar::settle();
        // Come back after a crash, but not in circles, and not when somebody ended it on purpose.
        if exit.is_some_and(|(code, lived)| should_restart(code, lived)) {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe).spawn();
            }
            return;
        }
    }
    // Explorer itself may be down, or just starting. Wait until there is a taskbar to give back,
    // unless another copy has taken over.
    for _ in 0..600 {
        if !taskbar::owed() || running() {
            break;
        }
        std::thread::sleep(second);
        if running() {
            break;
        }
        taskbar::restore();
        if !taskbar::owed() {
            std::thread::sleep(second * 2);
            if !running() {
                taskbar::settle();
            }
        }
    }
    // The message goes when this process does.
    if let Some(t) = told {
        let _ = t.join();
    }
}

/// Each data folder has its own instance.
fn name() -> HSTRING {
    let id = util::data_dir().to_string_lossy().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    HSTRING::from(format!("Local\\BirdBar-{id:016x}"))
}
fn running() -> bool {
    // SAFETY: `OpenMutexW` returns a valid handle only on `Ok`, which is closed immediately.
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name()).map(|m| CloseHandle(m)).is_ok() }
}
/// `true` when this is the only instance using this data folder.
pub fn alone() -> bool {
    // SAFETY: the handle is kept open until process exit if we created it, or closed immediately otherwise.
    unsafe {
        let Ok(m) = CreateMutexW(None, false, &name()) else { return false };
        // Kept open until the process ends, but not if it belongs to somebody else: it would outlive them.
        let ours = GetLastError() != ERROR_ALREADY_EXISTS;
        if !ours {
            let _ = CloseHandle(m);
        }
        ours
    }
}
/// Wait for a process to end, but not for longer than that.
pub fn ended(pid: u32, time: Duration) -> bool {
    // SAFETY: `p` is valid for the duration of `WaitForSingleObject` and closed right after.
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
        let gone = WaitForSingleObject(p, timeout_ms(time)) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_saturates_instead_of_wrapping() {
        assert_eq!(timeout_ms(Duration::ZERO), 0);
        assert_eq!(timeout_ms(Duration::from_millis(1500)), 1500);
        assert_eq!(timeout_ms(Duration::from_secs(u64::MAX)), INFINITE - 1);
    }

    #[test]
    fn restart_only_after_late_crash() {
        let short = Duration::from_secs(60);
        let long = Duration::from_secs(61);
        assert!(should_restart(PANIC, long));
        assert!(should_restart(0xC000_0005, long));
        assert!(!should_restart(PANIC, short));
        assert!(!should_restart(0xC000_0005, short));
        assert!(!should_restart(0, long));
        assert!(!should_restart(1, long));
    }
}
