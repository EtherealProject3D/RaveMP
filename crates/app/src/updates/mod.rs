mod feed;
mod package;

use crate::{MainWindow, Settings, Updates, state::State};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, SharedString};
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub automatic: bool,
    pub previews: bool,
    pub last_check: u64,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            automatic: true,
            previews: false,
            last_check: 0,
        }
    }
}
impl Preferences {
    fn due(&self, now: u64) -> bool {
        self.automatic && (self.last_check > now || now.saturating_sub(self.last_check) >= 86400)
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn root() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()?
        .parent()
        .map(PathBuf::from)
}
fn portable() -> Option<PathBuf> {
    root().filter(|dir| dir.join("portable.txt").is_file())
}

enum Job {
    Check(bool),
    Fetch(feed::Package),
    Install(package::Download),
}
enum Done {
    Releases(Option<feed::Package>),
    Verified(package::Download),
    Started(package::Outcome),
}
impl Job {
    fn run(self) -> Result<Done, String> {
        match self {
            Self::Check(previews) => {
                feed::check(previews, portable().is_some()).map(Done::Releases)
            }
            Self::Fetch(info) => package::download(info).map(Done::Verified),
            Self::Install(download) => download
                .install(portable())
                .map(Done::Started)
                .map_err(|e| e.to_string()),
        }
    }
}

#[derive(Default)]
struct Manager {
    next: Option<Job>,
    tag: Option<String>,
    previews: bool,
}
type Handle = Rc<RefCell<Manager>>;

fn launch(target: &str) -> bool {
    use std::ptr::null;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let wide: Vec<_> = target.encode_utf16().chain([0]).collect();
    // SAFETY: only app-owned URLs and paths are passed as a single terminated
    // filename. No command line, verb or shell interpreter is involved.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            null(),
            wide.as_ptr(),
            null(),
            null(),
            1,
        )
    };
    result as isize > 32
}

fn link(manager: &Manager, cmd: &str) -> bool {
    match cmd {
        "github" => launch(feed::REPO),
        "licenses" => root().is_some_and(|p| launch(&p.join("Notices").to_string_lossy())),
        "notes" => match &manager.tag {
            Some(tag) => launch(&format!("{}/releases/tag/{tag}", feed::REPO)),
            None => {
                root().is_some_and(|p| {
                    let notes = p.join("CHANGELOG.md");
                    notes.is_file()
                        && std::env::var_os("SystemRoot").is_some_and(|dir| {
                            std::process::Command::new(
                                PathBuf::from(dir).join(r"System32\notepad.exe"),
                            )
                            .arg(notes)
                            .spawn()
                            .is_ok()
                        })
                }) || launch(&format!("{}/releases", feed::REPO))
            }
        },
        _ => false,
    }
}

fn complete(ui: &MainWindow, manager: &Handle, result: Result<Done, String>) {
    let view = ui.global::<Updates>();
    let mut m = manager.borrow_mut();
    view.set_busy(false);
    view.set_action(SharedString::default());
    view.set_failed(result.is_err());
    let message = match result {
        Err(e) => e,
        Ok(Done::Releases(None)) => "You’re up to date.".into(),
        Ok(Done::Releases(Some(info))) => {
            let message = format!(
                "{} is available ({:.1} MB). See What’s new for release notes.",
                info.tag,
                info.size as f64 / 1e6
            );
            m.tag = Some(info.tag.clone());
            m.next = Some(Job::Fetch(info));
            view.set_action("Download update".into());
            view.set_available(true);
            message
        }
        Ok(Done::Verified(file)) => {
            m.next = Some(Job::Install(file));
            view.set_action(
                if portable().is_some() {
                    "Prepare new copy"
                } else {
                    "Install update"
                }
                .into(),
            );
            format!(
                "{} downloaded. SHA-256 verified.",
                m.tag.as_deref().unwrap_or("Update")
            )
        }
        Ok(Done::Started(package::Outcome::Installer)) => {
            let _ = slint::quit_event_loop();
            "Windows Installer is starting.".into()
        }
        Ok(Done::Started(package::Outcome::Portable(path))) => {
            view.set_available(false);
            launch(&path.to_string_lossy());
            format!(
                "New copy ready in {}. Close this copy before using it.",
                path.display()
            )
        }
    };
    view.set_status(message.into());
}

fn run(ui: &MainWindow, manager: Handle, job: Job) {
    let view = ui.global::<Updates>();
    let weak = ui.as_weak();
    view.set_busy(true);
    view.set_failed(false);
    let prompt = match &job {
        Job::Check(previews) => {
            let mut m = manager.borrow_mut();
            m.tag = None;
            m.next = None;
            m.previews = *previews;
            view.set_available(false);
            view.set_action("".into());
            view.set_status("Checking GitHub Releases…".into());
            None
        }
        Job::Fetch(_) => {
            view.set_status("Downloading and verifying the update…".into());
            None
        }
        Job::Install(_) => Some(if portable().is_some() {
            "Prepare a new portable folder alongside this copy? Saved settings and playlists will be copied. Apply any pending options first."
        } else {
            "Close RAVE MP and start Windows Installer? Playback will stop. Apply any pending options first."
        }),
    };
    let _task = slint::spawn_local(async move {
        if let Some(prompt) = prompt {
            let answer = rfd::AsyncMessageDialog::new()
                .set_title("Update RAVE MP")
                .set_description(prompt)
                .set_buttons(rfd::MessageButtons::OkCancel)
                .show()
                .await;
            let Some(ui) = weak.upgrade() else { return };
            let view = ui.global::<Updates>();
            if answer != rfd::MessageDialogResult::Ok {
                manager.borrow_mut().next = Some(job);
                view.set_busy(false);
                return;
            }
            view.set_status("Verifying and preparing the update…".into());
        }
        let (send, recv) = futures_channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = send.send(job.run());
        });
        let result = recv
            .await
            .unwrap_or_else(|_| Err("The update check was interrupted.".into()));
        if let Some(ui) = weak.upgrade() {
            complete(&ui, &manager, result);
        }
    });
}

fn check(ui: &MainWindow, state: &State, manager: Handle, previews: bool) {
    let mut s = state.borrow_mut();
    s.prefs.updates.last_check = now();
    s.save();
    drop(s);
    run(ui, manager, Job::Check(previews));
}

pub fn bind(ui: &MainWindow, state: State) {
    let v = ui.global::<Updates>();
    v.set_version(feed::VERSION.into());
    v.set_build(env!("RAVE_BUILD_ID").into());
    v.set_installation(
        if portable().is_some() {
            "Portable"
        } else {
            "Installer"
        }
        .into(),
    );
    let manager = Handle::default();
    let prefs = state.borrow().prefs.updates.clone();
    if !cfg!(feature = "review") && prefs.due(now()) {
        check(ui, &state, manager.clone(), prefs.previews);
    }
    let weak = ui.as_weak();
    v.on_command(move |cmd| {
        let Some(ui) = weak.upgrade() else { return };
        let view = ui.global::<Updates>();
        let previews = ui.global::<Settings>().get_previews();
        match cmd.as_str() {
            "check" if !view.get_busy() => check(&ui, &state, manager.clone(), previews),
            "next" if !view.get_busy() => {
                if manager.borrow().previews != previews {
                    check(&ui, &state, manager.clone(), previews);
                } else if let Some(job) = manager.borrow_mut().next.take() {
                    run(&ui, manager.clone(), job);
                }
            }
            "notes" | "licenses" | "github" if !link(&manager.borrow(), &cmd) => {
                view.set_status("Could not open this link.".into());
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_check_respects_interval_and_opt_out() {
        let mut p = Preferences {
            last_check: 1000,
            ..Default::default()
        };
        assert!(!p.due(87399));
        assert!(p.due(87400));
        p.automatic = false;
        assert!(!p.due(999999));
    }
}
