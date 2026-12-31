//! One tray per resident process. A missing host never blocks app startup.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Primary,
    Settings,
    About,
    Quit,
}

struct Item {
    title: &'static str,
    #[cfg(target_os = "linux")]
    id: &'static str,
    primary: &'static str,
    png: &'static [u8],
    send: Box<dyn Fn(Action) + Send + Sync>,
}
impl Item {
    fn labels(&self) -> [String; 6] {
        [
            self.primary.into(),
            String::new(),
            "Settings…".into(),
            format!("About {}", self.title),
            String::new(),
            format!("Quit {}", self.title),
        ]
    }
    fn dispatch(&self, id: i32) {
        let action = match id {
            1 => Action::Primary,
            3 => Action::Settings,
            4 => Action::About,
            6 => Action::Quit,
            _ => return,
        };
        (self.send)(action);
    }
}

pub struct Tray {
    #[cfg(target_os = "linux")]
    stop: Option<std::os::unix::net::UnixStream>,
    #[cfg(windows)]
    thread: Option<std::sync::mpsc::Receiver<u32>>,
}
impl Tray {
    pub fn start(
        title: &'static str,
        _id: &'static str,
        primary: &'static str,
        png: &'static [u8],
        send: impl Fn(Action) + Send + Sync + 'static,
    ) -> Self {
        let item = Item {
            title,
            #[cfg(target_os = "linux")]
            id: _id,
            primary,
            png,
            send: Box::new(send),
        };
        Self {
            #[cfg(target_os = "linux")]
            stop: linux::start(item),
            #[cfg(windows)]
            thread: windows::start(item),
        }
    }
}

/// Start a sibling installed in the same package. The launched executable
/// must be a constant supplied by the application, never a command from D-Bus.
pub fn launch(name: &str, args: &[&str], action: Action) {
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    match launch_command(&current, name, args, action).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => eprintln!("{name}: {e}"),
    }
}

fn launch_command(
    current: &std::path::Path,
    name: &str,
    args: &[&str],
    action: Action,
) -> std::process::Command {
    use std::process::{Command, Stdio};
    let mut path = current.with_file_name(name);
    if cfg!(windows) {
        path.set_extension("exe");
    }
    #[cfg(target_os = "linux")]
    if !path.is_file()
        && let Some(prefix) = current.ancestors().nth(3)
        && current
            .ancestors()
            .nth(2)
            .and_then(|p| p.file_name())
            .is_some_and(|n| n == "libexec")
    {
        path = prefix.join("bin").join(name);
    }
    let mut cmd = Command::new(path);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    if matches!(action, Action::Settings | Action::About) {
        cmd.env("OVENLING_SHOW_SETTINGS", "1");
    }
    if action == Action::About {
        cmd.env("OVENLING_SHOW_ABOUT", "1");
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    #[test]
    fn about_enters_settings_and_opens_the_about_dialog_only_on_request() {
        let current = std::path::Path::new("bin/daemon");
        for editor in ["cookie-cutter-settings", "swirl-editor"] {
            for action in [Action::Settings, Action::About] {
                let command = launch_command(current, editor, &[], action);
                let env = command.get_envs().collect::<Vec<_>>();
                assert!(
                    env.contains(&(OsStr::new("OVENLING_SHOW_SETTINGS"), Some(OsStr::new("1"))))
                );
                assert_eq!(
                    env.contains(&(OsStr::new("OVENLING_SHOW_ABOUT"), Some(OsStr::new("1")))),
                    action == Action::About
                );
                assert_eq!(command.get_args().count(), 0);
            }
        }
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn native_cookie_cutter_finds_settings_outside_libexec() {
        let current = std::path::Path::new("/fixture/libexec/cookie-cutter/cookie-cutterd");
        let command = launch_command(current, "cookie-cutter-settings", &[], Action::About);
        assert_eq!(command.get_program(), "/fixture/bin/cookie-cutter-settings");
    }
}
