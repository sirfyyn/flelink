//! A system notification ("Model ready", "Download finished") through the tools every system already has: macOS
//! `osascript`, Linux `notify-send`, Windows PowerShell's toast. The texts go in as arguments or environment variables,
//! never into a script, so nothing in them can run. A missing tool means no notification, never an error.
use std::process::{Command, Stdio};

const MAX: usize = 200;

fn clip(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).collect();
    if s.chars().count() > MAX {
        let mut t: String = s.chars().take(MAX - 1).collect();
        t.push('…');
        t
    } else {
        s
    }
}

/// Show one notification; returns at once (the tool runs on its own and is reaped by a small thread).
pub fn show(title: &str, body: &str) {
    let (title, body) = (clip(title), clip(body));
    if title.is_empty() {
        return;
    }
    let Some(mut cmd) = command(&title, &body) else {
        return;
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Ok(mut child) = cmd.spawn() {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

#[cfg(target_os = "macos")]
fn command(title: &str, body: &str) -> Option<Command> {
    let mut c = Command::new("/usr/bin/osascript");
    c.args([
        "-e",
        "on run argv",
        "-e",
        "display notification (item 2 of argv) with title (item 1 of argv)",
        "-e",
        "end run",
        title,
        body,
    ]);
    Some(c)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command(title: &str, body: &str) -> Option<Command> {
    let mut c = Command::new("notify-send");
    c.args(["--app-name=FLE Link", "--", title, body]);
    Some(c)
}

#[cfg(windows)]
fn command(title: &str, body: &str) -> Option<Command> {
    use std::os::windows::process::CommandExt;
    // the toast of Windows PowerShell (5.1, on every Windows 10 and 11); texts from the environment, not the script
    const SCRIPT: &str = "$ErrorActionPreference='Stop';\
[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]>$null;\
$t=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02);\
$x=$t.GetElementsByTagName('text');\
$x.Item(0).AppendChild($t.CreateTextNode($env:FLE_NOTE_TITLE))>$null;\
$x.Item(1).AppendChild($t.CreateTextNode($env:FLE_NOTE_BODY))>$null;\
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe').Show([Windows.UI.Notifications.ToastNotification]::new($t))";
    let mut c = Command::new("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("FLE_NOTE_TITLE", title)
        .env("FLE_NOTE_BODY", body)
        .creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_and_control_texts_are_clipped() {
        assert_eq!(clip("a\nb\u{7}c"), "abc");
        let long = "x".repeat(500);
        assert_eq!(clip(&long).chars().count(), MAX);
        assert!(clip(&long).ends_with('…'));
    }
}
