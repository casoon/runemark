//! What the menu asks of a terminal that does not depend on the platform: the
//! escape sequences it writes and the keys it acts on.

/// Escape sequences the menu writes. Kept together so they are easy to audit.
pub mod escape {
    pub const HIDE_CURSOR: &str = "\x1b[?25l";
    pub const SHOW_CURSOR: &str = "\x1b[?25h";
    pub const CLEAR_TO_END: &str = "\x1b[J";

    /// Moves the cursor to the start of the line `lines` above.
    pub fn move_up(lines: u16) -> String {
        format!("\x1b[{lines}F")
    }
}

/// A key the menu acts on. Anything else is deliberately not modelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    /// Tab, and Shift-Tab as [`Key::BackTab`].
    Tab,
    BackTab,
    Enter,
    Escape,
    Interrupt,
    Backspace,
    Char(char),
    /// The terminal changed size. Carries nothing: the next frame reads the
    /// size afresh.
    Resize,
    /// A recognised but unused key, or an escape sequence we skip.
    Other,
}

/// A decoded Windows console key event.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleKey {
    /// A key the menu acts on.
    Key(Key),
    /// One UTF-16 unit of a typed character; a surrogate pair arrives as two.
    Unit(u16),
    /// A key press that carries nothing: a modifier on its own, or a key without a character.
    Ignore,
}

/// Maps one key-down console event to what the menu does with it.
///
/// The console reports a virtual key and, when the key types a character, the UTF-16
/// unit it produced. Navigation keys are told apart by the virtual key first, since an
/// arrow carries no character at all. `Ctrl-C` arrives as the unit `0x03` because the
/// menu turns processed input off, so it is an ordinary key to decode, as on Unix.
#[cfg(any(windows, test))]
pub fn console_key(virtual_key: u16, unit: u16, shift: bool) -> ConsoleKey {
    const BACK: u16 = 0x08;
    const TAB: u16 = 0x09;
    const RETURN: u16 = 0x0d;
    const ESCAPE: u16 = 0x1b;
    const PRIOR: u16 = 0x21;
    const NEXT: u16 = 0x22;
    const END: u16 = 0x23;
    const HOME: u16 = 0x24;
    const LEFT: u16 = 0x25;
    const UP: u16 = 0x26;
    const RIGHT: u16 = 0x27;
    const DOWN: u16 = 0x28;

    match virtual_key {
        UP => ConsoleKey::Key(Key::Up),
        DOWN => ConsoleKey::Key(Key::Down),
        LEFT => ConsoleKey::Key(Key::Left),
        RIGHT => ConsoleKey::Key(Key::Right),
        HOME => ConsoleKey::Key(Key::Home),
        END => ConsoleKey::Key(Key::End),
        PRIOR => ConsoleKey::Key(Key::PageUp),
        NEXT => ConsoleKey::Key(Key::PageDown),
        TAB if shift => ConsoleKey::Key(Key::BackTab),
        TAB => ConsoleKey::Key(Key::Tab),
        RETURN => ConsoleKey::Key(Key::Enter),
        ESCAPE => ConsoleKey::Key(Key::Escape),
        BACK => ConsoleKey::Key(Key::Backspace),
        _ => match unit {
            0 => ConsoleKey::Ignore,
            0x03 => ConsoleKey::Key(Key::Interrupt),
            // Other C0 controls carry no meaning here, as on Unix.
            0x01..=0x1f | 0x7f => ConsoleKey::Key(Key::Other),
            unit => ConsoleKey::Unit(unit),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_keys_are_told_apart_by_the_virtual_key() {
        for (vk, expected) in [
            (0x26, Key::Up),
            (0x28, Key::Down),
            (0x25, Key::Left),
            (0x27, Key::Right),
            (0x24, Key::Home),
            (0x23, Key::End),
            (0x21, Key::PageUp),
            (0x22, Key::PageDown),
            (0x0d, Key::Enter),
            (0x1b, Key::Escape),
            (0x08, Key::Backspace),
            (0x09, Key::Tab),
        ] {
            assert_eq!(console_key(vk, 0, false), ConsoleKey::Key(expected));
        }
    }

    #[test]
    fn enter_and_escape_win_over_the_character_they_also_carry() {
        assert_eq!(console_key(0x0d, 0x0d, false), ConsoleKey::Key(Key::Enter));
        assert_eq!(console_key(0x1b, 0x1b, false), ConsoleKey::Key(Key::Escape));
        assert_eq!(
            console_key(0x08, 0x08, false),
            ConsoleKey::Key(Key::Backspace)
        );
    }

    #[test]
    fn shift_tab_is_back_tab() {
        assert_eq!(console_key(0x09, 0x09, true), ConsoleKey::Key(Key::BackTab));
        assert_eq!(console_key(0x09, 0x09, false), ConsoleKey::Key(Key::Tab));
    }

    #[test]
    fn ctrl_c_is_an_interrupt() {
        assert_eq!(
            console_key(0x43, 0x03, false),
            ConsoleKey::Key(Key::Interrupt)
        );
    }

    #[test]
    fn typed_characters_come_through_as_utf16_units() {
        assert_eq!(
            console_key(0x41, u16::from(b'a'), false),
            ConsoleKey::Unit(97)
        );
        assert_eq!(console_key(0, 0xd83d, false), ConsoleKey::Unit(0xd83d));
        assert_eq!(console_key(0, 0x00e4, false), ConsoleKey::Unit(0xe4));
    }

    #[test]
    fn keys_without_a_character_and_other_controls_do_nothing() {
        // A bare Shift, Ctrl or Delete press has no character.
        assert_eq!(console_key(0x10, 0, true), ConsoleKey::Ignore);
        assert_eq!(console_key(0x2e, 0, false), ConsoleKey::Ignore);
        // Ctrl-A types the unit 1.
        assert_eq!(console_key(0x41, 0x01, false), ConsoleKey::Key(Key::Other));
        assert_eq!(console_key(0x20, 0x20, false), ConsoleKey::Unit(0x20));
    }
}
