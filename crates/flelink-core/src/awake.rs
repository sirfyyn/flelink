//! Keeps the computer from going to sleep while FLE Link is working for someone: a download, an answer being written.
//! A laptop that sleeps in the middle of a 20 GB download or a long answer loses the connection or the answer, and the
//! person comes back to an error. The display may still turn off; only system sleep is held back.
//!
//! `hold()` returns a guard; while at least one guard lives, the hold is on. Cheap when nothing works: no thread, no
//! process. The hold itself is one small process (macOS `caffeinate`, Linux `systemd-inhibit`) or one parked thread
//! (Windows `SetThreadExecutionState`). The process watches our own pid and ends with us, however we end.
//! `FLE_KEEP_AWAKE=0` turns it off.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Off by the setting "Keep the computer awake" in the Studio (the environment variable wins when it says off).
static WANTED: AtomicBool = AtomicBool::new(true);

pub fn set_wanted(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}

struct State {
    count: usize,
    holder: Option<Holder>,
}

static STATE: Mutex<State> = Mutex::new(State {
    count: 0,
    holder: None,
});

/// While this lives, the computer does not go to sleep on its own.
#[must_use = "the hold ends when the guard is dropped"]
pub struct Guard {
    counted: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if !self.counted {
            return;
        }
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        s.count = s.count.saturating_sub(1);
        if s.count == 0 {
            s.holder = None; // its Drop ends the hold
        }
    }
}

fn enabled() -> bool {
    WANTED.load(Ordering::Relaxed)
        && !matches!(
            std::env::var("FLE_KEEP_AWAKE")
                .ok()
                .as_deref()
                .map(str::trim),
            Some("0" | "off" | "false" | "no")
        )
}

/// Hold the computer awake until the guard is dropped. `why` is shown by the system where it shows such things
/// (`pmset -g assertions`, `systemd-inhibit --list`).
pub fn hold(why: &str) -> Guard {
    if !enabled() {
        return Guard { counted: false };
    }
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.count += 1;
    if s.holder.is_none() {
        s.holder = Holder::start(why);
    }
    Guard { counted: true }
}

/// Whether a hold is on right now (for status pages and tests).
pub fn active() -> bool {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.count > 0 && s.holder.is_some()
}

#[cfg(unix)]
struct Holder(std::process::Child);

#[cfg(unix)]
impl Holder {
    fn start(why: &str) -> Option<Holder> {
        use std::process::{Command, Stdio};
        let pid = std::process::id().to_string();
        let mut cmd;
        if cfg!(target_os = "macos") {
            // -i: no idle sleep; -w: end when our process ends
            cmd = Command::new("/usr/bin/caffeinate");
            cmd.args(["-i", "-w", &pid]);
        } else {
            // blocks idle and sleep while `tail --pid` runs, which ends with our process
            cmd = Command::new("systemd-inhibit");
            cmd.args([
                "--what=idle:sleep",
                "--who=FLE Link",
                &format!("--why={why}"),
                "--mode=block",
                "tail",
                &format!("--pid={pid}"),
                "-f",
                "/dev/null",
            ]);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd.spawn().ok().map(Holder)
    }
}

#[cfg(unix)]
impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(windows)]
struct Holder(
    Option<std::sync::mpsc::Sender<()>>,
    Option<std::thread::JoinHandle<()>>,
);

#[cfg(windows)]
impl Holder {
    fn start(_why: &str) -> Option<Holder> {
        use windows_sys::Win32::System::Power::{
            SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
        };
        // the state belongs to the thread that set it, so one thread holds it and clears it again
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let t = std::thread::Builder::new()
            .name("fle-awake".into())
            .spawn(move || unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
                let _ = rx.recv();
                SetThreadExecutionState(ES_CONTINUOUS);
            })
            .ok()?;
        Some(Holder(Some(tx), Some(t)))
    }
}

#[cfg(windows)]
impl Drop for Holder {
    fn drop(&mut self) {
        drop(self.0.take());
        if let Some(t) = self.1.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_count_and_the_last_one_ends_the_hold() {
        let a = hold("test");
        let b = hold("test");
        {
            let s = STATE.lock().unwrap();
            assert!(s.count >= 2);
        }
        drop(a);
        drop(b);
        // other tests in this binary may hold too; ours are gone
        let s = STATE.lock().unwrap();
        if s.count == 0 {
            assert!(s.holder.is_none());
        }
    }
}
