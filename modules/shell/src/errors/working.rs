//! What a program computes (D268): one that says nothing and computes is slow, as its computer may be, and never frozen.

use std::sync::atomic::{AtomicU64, Ordering};

use super::frozen::SHORTER;

/// The seconds of processor time `pid` used, whole; one more at each call when the system does not say, so that what
/// cannot be measured is never taken for a silence. A test that makes the times shorter makes this second as much
/// shorter: a program that computes on a busy computer has the same share of a processor to show.
pub fn computed(pid: u32) -> u64 {
    static UNSAID: AtomicU64 = AtomicU64::new(0);
    worked(pid).map_or_else(
        || UNSAID.fetch_add(1, Ordering::Relaxed),
        |used| used * u64::from(SHORTER.load(Ordering::Relaxed)) / 1000,
    )
}

/// Its processor time in milliseconds; none when the system does not say, a program that is gone included.
#[cfg(target_os = "linux")]
pub fn worked(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // After the program's name, in parentheses that may hold anything: its state, the 3rd field, then the 14th and 15th.
    let mut fields = stat.get(stat.rfind(')')? + 1..)?.split_whitespace().skip(11);
    let ticks = fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?;
    // SAFETY: it reads one of the system's constants.
    let second = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) }).ok()?;
    (ticks * 1000).checked_div(second)
}

#[cfg(target_os = "macos")]
pub fn worked(pid: u32) -> Option<u64> {
    use mach2::mach_time::{mach_timebase_info, mach_timebase_info as Timebase};
    let size = i32::try_from(size_of::<libc::proc_taskinfo>()).ok()?;
    // SAFETY: plain numbers, for which zero is a value.
    let mut task: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
    // SAFETY: the system writes at most `size` bytes into `task`, which holds as many.
    let written = unsafe { libc::proc_pidinfo(pid.try_into().ok()?, libc::PROC_PIDTASKINFO, 0, (&raw mut task).cast(), size) };
    let mut base = Timebase { numer: 0, denom: 0 };
    // SAFETY: `base` is ours.
    if written != size || unsafe { mach_timebase_info(&raw mut base) } != 0 || base.denom == 0 {
        return None;
    }
    // In the clock's own ticks, a nanosecond on Intel and some forty on Apple's processors.
    let ticks = u128::from(task.pti_total_user) + u128::from(task.pti_total_system);
    u64::try_from(ticks * u128::from(base.numer) / u128::from(base.denom) / 1_000_000).ok()
}

#[cfg(windows)]
pub fn worked(pid: u32) -> Option<u64> {
    use windows::Win32::{
        Foundation::{CloseHandle, FILETIME},
        System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    let [mut started, mut ended, mut system, mut user] = [FILETIME::default(); 4];
    // SAFETY: the handle is opened and closed here, and the four times are ours.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let read = GetProcessTimes(process, &mut started, &mut ended, &mut system, &mut user);
        let _ = CloseHandle(process);
        read.ok()?;
    }
    // In tenths of a microsecond.
    let of = |time: FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
    Some((of(system) + of(user)) / 10_000)
}
