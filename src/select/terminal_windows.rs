//! Raw console input and the console size over the Windows console API.
//!
//! The counterpart of the termios backend: the same [`RawTerminal`] interface, so
//! the menu loop does not know which one it runs on. Input is read as console
//! events rather than bytes, which makes escape-sequence decoding unnecessary and
//! turns a resize into an event of its own instead of a signal.
//!
//! Like `/dev/tty` on Unix, `CONIN$` and `CONOUT$` name the console itself, so the
//! menu still works when the caller's stdin or stdout is redirected.

use std::fs::File;
use std::io;
use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    ENABLE_WINDOW_INPUT, FlushConsoleInputBuffer, GetConsoleMode, GetConsoleScreenBufferInfo,
    INPUT_RECORD, KEY_EVENT, ReadConsoleInputW, SHIFT_PRESSED, SetConsoleMode,
    WINDOW_BUFFER_SIZE_EVENT,
};

use super::key::{ConsoleKey, console_key};
pub use super::key::{Key, escape};

/// `ERROR_FILE_NOT_FOUND`, `ERROR_ACCESS_DENIED` and `ERROR_INVALID_HANDLE`: how
/// opening the console fails for a process that has none, such as one started
/// detached or as a service.
const NO_CONSOLE: [i32; 3] = [2, 5, 6];

/// Whether failing to open the console with `error` means there is none.
fn means_no_console(error: &io::Error) -> bool {
    error
        .raw_os_error()
        .is_some_and(|code| NO_CONSOLE.contains(&code))
}

fn mode_of(handle: HANDLE) -> io::Result<CONSOLE_MODE> {
    let mut mode: CONSOLE_MODE = 0;
    // SAFETY: `handle` is an open console handle and `mode` is a local we own.
    if unsafe { GetConsoleMode(handle, &raw mut mode) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(mode)
}

fn set_mode(handle: HANDLE, mode: CONSOLE_MODE) -> io::Result<()> {
    // SAFETY: `handle` is an open console handle.
    if unsafe { SetConsoleMode(handle, mode) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The console, in raw input mode for as long as this value lives.
///
/// Restoring is tied to the destructor so it happens on every path out, including
/// an unwinding panic. A process killed outright runs no destructor; that
/// limitation is documented on `Menu::run`.
pub struct RawTerminal {
    input: File,
    output: File,
    input_mode: CONSOLE_MODE,
    output_mode: CONSOLE_MODE,
    /// The high half of a surrogate pair, waiting for its low half.
    pending: std::cell::Cell<Option<u16>>,
}

impl RawTerminal {
    /// Opens the console and switches it to raw input with escape sequences on.
    ///
    /// Returns `Ok(None)` when there is no console to open, and also when it cannot
    /// interpret escape sequences (a console that predates virtual terminal
    /// processing): the menu draws with them, so the caller renders the list
    /// instead. Failures that follow a successful open are reported.
    pub fn acquire() -> io::Result<Option<Self>> {
        let open = |name: &str| File::options().read(true).write(true).open(name);
        let (input, output) = match (open("CONIN$"), open("CONOUT$")) {
            (Ok(input), Ok(output)) => (input, output),
            (Err(error), _) | (_, Err(error)) if means_no_console(&error) => return Ok(None),
            (Err(error), _) | (_, Err(error)) => return Err(error),
        };
        let (in_handle, out_handle) = (input.as_raw_handle(), output.as_raw_handle());

        let input_mode = mode_of(in_handle)?;
        let output_mode = mode_of(out_handle)?;

        // Escape sequences are how the menu moves the cursor and clears; without
        // them there is nothing to draw with.
        if set_mode(out_handle, output_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING).is_err() {
            return Ok(None);
        }
        // No line editing, echo or processed input: `Ctrl-C` arrives as a key like the
        // others, so the console is restored on a normal path. Window events report a
        // resize.
        if let Err(error) = set_mode(in_handle, ENABLE_WINDOW_INPUT) {
            let _ = set_mode(out_handle, output_mode);
            return Err(error);
        }
        // Drop what was typed before the menu opened, so a stray Enter does not select
        // the first entry. As with `TCSAFLUSH` on Unix, only here.
        // SAFETY: `in_handle` is an open console input handle.
        unsafe { FlushConsoleInputBuffer(in_handle) };

        Ok(Some(Self {
            input,
            output,
            input_mode,
            output_mode,
            pending: std::cell::Cell::new(None),
        }))
    }

    /// The console window's size in lines and columns, if it reports one.
    ///
    /// Queried per frame rather than cached; a resize wakes the wait for a key (see
    /// [`Key::Resize`]) and the frame drawn then reads the new size.
    pub fn size(&self) -> Option<(usize, usize)> {
        // SAFETY: the struct is plain data the call fills in completely.
        let info = unsafe {
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
            if GetConsoleScreenBufferInfo(self.output.as_raw_handle(), &raw mut info) == 0 {
                return None;
            }
            info
        };
        let rows = i32::from(info.srWindow.Bottom) - i32::from(info.srWindow.Top) + 1;
        let columns = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
        let (rows, columns) = (usize::try_from(rows).ok()?, usize::try_from(columns).ok()?);
        (rows > 0).then_some((rows, columns))
    }

    /// Blocks until the next key, or until the console is resized.
    pub fn read_key(&self) -> io::Result<Key> {
        loop {
            // SAFETY: an all-zero INPUT_RECORD is a valid value of the plain-data union.
            let mut record: INPUT_RECORD = unsafe { std::mem::zeroed() };
            let mut read = 0u32;
            // SAFETY: one record into a local we own, from an open input handle.
            if unsafe {
                ReadConsoleInputW(
                    self.input.as_raw_handle(),
                    &raw mut record,
                    1,
                    &raw mut read,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            if read == 0 {
                // The console went away: treat it as a cancel rather than spin.
                return Ok(Key::Interrupt);
            }

            match u32::from(record.EventType) {
                WINDOW_BUFFER_SIZE_EVENT => return Ok(Key::Resize),
                KEY_EVENT => {
                    // SAFETY: `EventType` says the key-event member is the active one.
                    let event = unsafe { record.Event.KeyEvent };
                    if event.bKeyDown == 0 {
                        continue;
                    }
                    let shift = event.dwControlKeyState & SHIFT_PRESSED != 0;
                    // SAFETY: reading the character member of the plain-data union.
                    let unit = unsafe { event.uChar.UnicodeChar };
                    match console_key(event.wVirtualKeyCode, unit, shift) {
                        ConsoleKey::Key(key) => {
                            self.pending.set(None);
                            return Ok(key);
                        }
                        ConsoleKey::Ignore => {}
                        ConsoleKey::Unit(unit) => {
                            if let Some(key) = self.assemble(unit) {
                                return Ok(key);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Completes a character from UTF-16 units; `None` while a pair is half typed.
    fn assemble(&self, unit: u16) -> Option<Key> {
        if (0xd800..0xdc00).contains(&unit) {
            self.pending.set(Some(unit));
            return None;
        }
        let units: Vec<u16> = self.pending.take().into_iter().chain([unit]).collect();
        Some(
            char::decode_utf16(units)
                .next()
                .and_then(Result::ok)
                .map_or(Key::Other, Key::Char),
        )
    }
}

impl Drop for RawTerminal {
    fn drop(&mut self) {
        let _ = set_mode(self.input.as_raw_handle(), self.input_mode);
        let _ = set_mode(self.output.as_raw_handle(), self.output_mode);
    }
}
