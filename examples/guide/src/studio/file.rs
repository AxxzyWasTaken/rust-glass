//! Saving and opening theme files with the dialogs of the system.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use rust_glass::prelude::*;
use rust_glass::winit::raw_window_handle as handle;
use rust_glass::winit::window::Window;

use super::export::{self, Loaded};

/// The name the save dialog suggests.
const NAME: &str = "glass_theme.rs";
/// Largest file that is read. A theme takes a few kilobytes.
const MAX_BYTES: u64 = 1024 * 1024;

/// What the user chose in a dialog.
#[derive(Debug)]
pub enum Chosen {
    /// Save this source to the path.
    Save(PathBuf, String),
    Open(PathBuf),
}

/// The open and save dialogs. They run beside the window, which goes on
/// drawing, one at a time.
#[derive(Default)]
pub struct Dialogs {
    parent: Option<Parent>,
    waiting: Option<Receiver<Option<Chosen>>>,
}

/// The window a dialog belongs to: the system keeps the dialog above it and
/// centers it there.
#[derive(Clone, Copy)]
struct Parent {
    window: handle::RawWindowHandle,
    display: handle::RawDisplayHandle,
}

impl handle::HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<handle::WindowHandle<'_>, handle::HandleError> {
        // SAFETY: the handle comes from the window of this app, which stays
        // open for as long as the app draws and can ask for a dialog.
        Ok(unsafe { handle::WindowHandle::borrow_raw(self.window) })
    }
}

impl handle::HasDisplayHandle for Parent {
    fn display_handle(&self) -> Result<handle::DisplayHandle<'_>, handle::HandleError> {
        // SAFETY: as for the window.
        Ok(unsafe { handle::DisplayHandle::borrow_raw(self.display) })
    }
}

impl Dialogs {
    /// Makes `window` the owner of the dialogs.
    pub fn attach(&mut self, window: &Window) {
        use handle::{HasDisplayHandle, HasWindowHandle};
        self.parent = match (window.window_handle(), window.display_handle()) {
            (Ok(w), Ok(d)) => Some(Parent { window: w.as_raw(), display: d.as_raw() }),
            _ => None,
        };
    }

    /// A dialog is open.
    pub fn is_open(&self) -> bool {
        self.waiting.is_some()
    }

    fn dialog(&self, title: &str) -> rfd::AsyncFileDialog {
        let dialog = rfd::AsyncFileDialog::new().set_title(title).add_filter("Rust source", &["rs"]);
        match &self.parent {
            Some(parent) => dialog.set_parent(parent),
            None => dialog,
        }
    }

    /// Asks where to save `source`.
    pub fn save(&mut self, ctx: &Context, source: String) {
        if !self.is_open() {
            let dialog = self.dialog("Export as Rust").set_file_name(NAME).save_file();
            self.wait(ctx, dialog, |path| Chosen::Save(path, source));
        }
    }

    /// Asks which file to open.
    pub fn open(&mut self, ctx: &Context) {
        if !self.is_open() {
            let dialog = self.dialog("Load a theme").pick_file();
            self.wait(ctx, dialog, Chosen::Open);
        }
    }

    /// Waits for `dialog` on a thread of its own and wakes the window when it
    /// closes.
    fn wait(
        &mut self,
        ctx: &Context,
        dialog: impl Future<Output = Option<rfd::FileHandle>> + Send + 'static,
        chosen: impl FnOnce(PathBuf) -> Chosen + Send + 'static,
    ) {
        let (send, receive) = channel();
        let waker = ctx.waker();
        std::thread::spawn(move || {
            let file = pollster::block_on(dialog);
            // The window may be gone by now.
            let _ = send.send(file.map(|f| chosen(f.path().to_path_buf())));
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        self.waiting = Some(receive);
    }

    /// What was chosen, once a dialog closed with a file. Closing it without
    /// one gives nothing.
    pub fn take(&mut self) -> Option<Chosen> {
        let answer = match self.waiting.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Ok(chosen) => chosen,
            // The dialog could not be shown.
            Err(TryRecvError::Disconnected) => None,
        };
        self.waiting = None;
        answer
    }
}

fn is_rust(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("rs"))
}

/// The name of a file for messages.
pub fn name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Writes `source` to `path` and returns where it went. A name without the
/// extension of a Rust file gets it. The dialog asked before replacing the
/// name that was typed and not that other one, so an existing file of that
/// name is left alone.
pub fn write(path: &Path, source: &str) -> Result<PathBuf, String> {
    if is_rust(path) {
        std::fs::write(path, source).map_err(|e| format!("{}: {e}", path.display()))?;
        return Ok(path.to_path_buf());
    }
    let mut with_extension = path.as_os_str().to_owned();
    with_extension.push(".rs");
    let path = PathBuf::from(with_extension);
    let mut file = std::fs::File::create_new(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{} already exists. Choose another name.", name(&path)),
        _ => format!("{}: {e}", path.display()),
    })?;
    std::io::Write::write_all(&mut file, source.as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// Reads the theme in `path`, after checking that it is a Rust file: its
/// extension, its size, that it is text, that it is valid Rust, and that it
/// holds a theme.
pub fn read(path: &Path) -> Result<Loaded, String> {
    if !is_rust(path) {
        return Err("It is not a Rust file. Choose a file that ends in .rs.".into());
    }
    let info = std::fs::metadata(path).map_err(|e| format!("It cannot be opened: {e}."))?;
    if !info.is_file() {
        return Err("It is a folder. Choose a file that ends in .rs.".into());
    }
    if info.len() > MAX_BYTES {
        return Err("It is larger than 1 MB, so it is not a theme from Glass Studio.".into());
    }
    let bytes = std::fs::read(path).map_err(|e| format!("It cannot be opened: {e}."))?;
    let text = String::from_utf8(bytes).map_err(|_| "It is not a text file.".to_string())?;
    export::from_rust(&text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::export::{Settings, to_rust};

    /// An empty folder of its own for a test, removed at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("glass-studio-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn a_saved_theme_loads_from_the_same_file() {
        let folder = Folder::new("round");
        let s = Settings { glass_tint: 0.7, dark: true, ..Settings::default() };
        let path = write(&folder.0.join("my theme.rs"), &to_rust(&s)).unwrap();
        assert_eq!(name(&path), "my theme.rs");
        assert_eq!(read(&path).unwrap().settings, s);
        // The dialog asked before replacing it.
        write(&path, &to_rust(&Settings::default())).unwrap();
        assert_eq!(read(&path).unwrap().settings, Settings::default());
    }

    #[test]
    fn a_name_without_the_extension_gets_it_and_replaces_nothing() {
        let folder = Folder::new("names");
        for (typed, saved) in [("theme", "theme.rs"), ("notes.txt", "notes.txt.rs"), ("v1.2", "v1.2.rs")] {
            assert_eq!(name(&write(&folder.0.join(typed), "// first").unwrap()), saved);
            let error = write(&folder.0.join(typed), "// second").unwrap_err();
            assert!(error.contains("already exists"), "{error}");
            assert_eq!(std::fs::read_to_string(folder.0.join(saved)).unwrap(), "// first");
        }
        assert!(read(&write(&folder.0.join("UPPER.RS"), &to_rust(&Settings::default())).unwrap()).is_ok());
        assert!(write(&folder.0.join("no such folder/theme.rs"), "").is_err());
    }

    #[test]
    fn a_file_that_is_no_rust_theme_is_turned_down() {
        let folder = Folder::new("checks");
        let theme = to_rust(&Settings::default());
        let big = format!("{theme}\n//{}", " ".repeat(MAX_BYTES as usize));
        std::fs::create_dir(folder.0.join("folder.rs")).unwrap();
        for (file, content, wants) in [
            ("theme.txt", theme.as_bytes(), "ends in .rs"),
            ("theme", theme.as_bytes(), "ends in .rs"),
            ("picture.rs", &[0x89, b'P', b'N', b'G', 0xFF, 0xD8, 0x00][..], "not a text file"),
            ("letter.rs", b"Dear reader,", "not valid Rust"),
            ("main.rs", b"fn main() {}", "not a theme"),
            ("empty.rs", b"", "not a theme"),
            ("big.rs", big.as_bytes(), "larger than 1 MB"),
        ] {
            std::fs::write(folder.0.join(file), content).unwrap();
            let error = read(&folder.0.join(file)).unwrap_err();
            assert!(error.contains(wants), "{file} gives {error:?}");
        }
        assert!(read(&folder.0.join("folder.rs")).unwrap_err().contains("folder"));
        assert!(read(&folder.0.join("gone.rs")).unwrap_err().contains("cannot be opened"));
        // A byte order mark, as Notepad writes it, is no error.
        std::fs::write(folder.0.join("mark.rs"), format!("\u{feff}{theme}")).unwrap();
        assert!(read(&folder.0.join("mark.rs")).is_ok());
    }

    #[test]
    fn a_dialog_answers_once_and_leaves_room_for_the_next() {
        let mut dialogs = Dialogs::default();
        assert!(dialogs.take().is_none());
        let (send, receive) = channel();
        dialogs.waiting = Some(receive);
        assert!(dialogs.take().is_none() && dialogs.is_open());
        send.send(Some(Chosen::Open("theme.rs".into()))).unwrap();
        assert!(matches!(dialogs.take(), Some(Chosen::Open(p)) if p.ends_with("theme.rs")));
        assert!(!dialogs.is_open());
        // Closed without a file, and a dialog that never came up.
        let (send, receive) = channel();
        dialogs.waiting = Some(receive);
        send.send(None).unwrap();
        assert!(dialogs.take().is_none() && !dialogs.is_open());
        let (send, receive) = channel::<Option<Chosen>>();
        dialogs.waiting = Some(receive);
        drop(send);
        assert!(dialogs.take().is_none() && !dialogs.is_open());
    }
}
