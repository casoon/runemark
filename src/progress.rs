//! TTY-aware progress sinks with an optional `indicatif` backend.

use crate::color::sanitize_visible_text;
use crate::{Console, Tone, Verdict};
use std::io::Write;
use std::sync::Mutex;

/// Controls whether a progress sink renders an interactive progress bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProgressMode {
    /// Use an interactive bar only for a terminal; use plain lifecycle lines otherwise.
    #[default]
    Auto,
    /// Prefer an interactive bar even if the output stream is not a terminal.
    ///
    /// Falls back to plain lifecycle lines where `indicatif` cannot draw.
    Always,
    /// Suppress all progress output.
    Never,
}

impl ProgressMode {
    /// Returns whether this mode should use an interactive progress renderer.
    pub const fn is_interactive(self, is_terminal: bool) -> bool {
        match self {
            Self::Auto => is_terminal,
            Self::Always => true,
            Self::Never => false,
        }
    }
}

/// A thread-safe lifecycle sink for a long-running operation.
///
/// Progress updates are best-effort display events. A sink intentionally does
/// not propagate I/O failures into the application's primary operation.
///
/// The trait is sealed: the sinks in this crate are its only implementations, which lets a
/// later release add a method without breaking anyone. Take `&dyn ProgressSink` or a generic
/// bound to accept any of them, and wrap one to add behaviour.
///
/// ```compile_fail
/// use runemark::{ProgressSink, Tone, Verdict};
///
/// struct Mine;
/// impl ProgressSink for Mine {
///     fn start(&self, _: u64, _: &str) {}
///     fn advance(&self, _: u64, _: &str) {}
///     fn notice(&self, _: Tone, _: &str) {}
///     fn finish(&self, _: Verdict, _: &str) {}
/// }
/// ```
pub trait ProgressSink: crate::internal::sealed::Sealed + Send + Sync {
    /// Announces the start of an operation with its expected total work units.
    fn start(&self, total: u64, message: &str);

    /// Records the current completed work-unit count and an optional status message.
    fn advance(&self, position: u64, message: &str);

    /// Writes a notice without corrupting an active interactive progress bar.
    fn notice(&self, tone: Tone, message: &str);

    /// Closes the operation with its semantic outcome.
    fn finish(&self, verdict: Verdict, message: &str);
}

/// A progress sink that deliberately emits no output.
#[derive(Debug, Default)]
pub struct SilentProgress;

impl crate::internal::sealed::Sealed for SilentProgress {}

impl ProgressSink for SilentProgress {
    fn start(&self, _: u64, _: &str) {}

    fn advance(&self, _: u64, _: &str) {}

    fn notice(&self, _: Tone, _: &str) {}

    fn finish(&self, _: Verdict, _: &str) {}
}

/// A line-oriented progress sink for logs, pipes, and deterministic tests.
pub struct PlainProgress<W> {
    console: Console,
    writer: Mutex<W>,
}

impl<W> PlainProgress<W> {
    /// Creates a line-oriented progress sink using the supplied writer.
    pub fn new(console: Console, writer: W) -> Self {
        Self {
            console,
            writer: Mutex::new(writer),
        }
    }

    /// Returns the underlying writer after all progress output has completed.
    ///
    /// This is primarily useful for deterministic tests with an in-memory buffer.
    pub fn into_inner(self) -> W {
        self.writer
            .into_inner()
            .expect("progress writer mutex must not be poisoned")
    }
}

impl<W: Write + Send> crate::internal::sealed::Sealed for PlainProgress<W> {}

impl<W: Write + Send> ProgressSink for PlainProgress<W> {
    fn start(&self, total: u64, message: &str) {
        let Ok(mut writer) = self.writer.lock() else {
            return;
        };
        let _ = writeln!(writer, "{} (0/{total})", sanitize_visible_text(message));
    }

    fn advance(&self, _: u64, _: &str) {
        // Plain output deliberately avoids one line per unit of work.
    }

    fn notice(&self, tone: Tone, message: &str) {
        let Ok(mut writer) = self.writer.lock() else {
            return;
        };
        let _ = self.console.write_paint(tone, message, &mut *writer);
        let _ = writeln!(writer);
    }

    fn finish(&self, verdict: Verdict, message: &str) {
        let Ok(mut writer) = self.writer.lock() else {
            return;
        };
        let _ = verdict.write_to(self.console, message, &mut *writer);
        let _ = writeln!(writer);
    }
}

/// A standard-error progress sink that selects an interactive bar when available.
///
/// The variant in use depends on the mode, the terminal and the `progress` feature, so the
/// type is opaque: use [`TerminalProgress::is_interactive`] to ask which one you got.
pub struct TerminalProgress(Inner);

enum Inner {
    /// No visible progress output.
    Silent(SilentProgress),
    /// Line-oriented progress for a pipe or when the optional backend is disabled.
    Plain(PlainProgress<std::io::Stderr>),
    /// Interactive progress backed by `indicatif`.
    #[cfg(feature = "progress")]
    Indicatif(IndicatifProgress),
}

impl TerminalProgress {
    /// Creates a progress sink on standard error.
    ///
    /// With the `progress` feature enabled, `Auto` selects an interactive bar
    /// only for a terminal. Otherwise, the sink writes a compact start/notice/
    /// finish lifecycle suitable for redirected logs.
    ///
    /// The interactive bar is only chosen if `indicatif` would actually draw
    /// it: it hides its output when `TERM` is unset or `dumb`, which would
    /// silently drop every notice. Such terminals get the plain lifecycle.
    pub fn stderr(mode: ProgressMode, console: Console, _is_terminal: bool) -> Self {
        if mode == ProgressMode::Never {
            return Self(Inner::Silent(SilentProgress));
        }

        #[cfg(feature = "progress")]
        if mode.is_interactive(_is_terminal) && !indicatif::ProgressDrawTarget::stderr().is_hidden()
        {
            return Self(Inner::Indicatif(IndicatifProgress::new(console)));
        }

        Self(Inner::Plain(PlainProgress::new(console, std::io::stderr())))
    }

    /// Returns whether this sink renders an interactive progress bar.
    pub fn is_interactive(&self) -> bool {
        match &self.0 {
            Inner::Silent(_) | Inner::Plain(_) => false,
            #[cfg(feature = "progress")]
            Inner::Indicatif(_) => true,
        }
    }
}

impl crate::internal::sealed::Sealed for TerminalProgress {}

impl ProgressSink for TerminalProgress {
    fn start(&self, total: u64, message: &str) {
        match &self.0 {
            Inner::Silent(progress) => progress.start(total, message),
            Inner::Plain(progress) => progress.start(total, message),
            #[cfg(feature = "progress")]
            Inner::Indicatif(progress) => progress.start(total, message),
        }
    }

    fn advance(&self, position: u64, message: &str) {
        match &self.0 {
            Inner::Silent(progress) => progress.advance(position, message),
            Inner::Plain(progress) => progress.advance(position, message),
            #[cfg(feature = "progress")]
            Inner::Indicatif(progress) => progress.advance(position, message),
        }
    }

    fn notice(&self, tone: Tone, message: &str) {
        match &self.0 {
            Inner::Silent(progress) => progress.notice(tone, message),
            Inner::Plain(progress) => progress.notice(tone, message),
            #[cfg(feature = "progress")]
            Inner::Indicatif(progress) => progress.notice(tone, message),
        }
    }

    fn finish(&self, verdict: Verdict, message: &str) {
        match &self.0 {
            Inner::Silent(progress) => progress.finish(verdict, message),
            Inner::Plain(progress) => progress.finish(verdict, message),
            #[cfg(feature = "progress")]
            Inner::Indicatif(progress) => progress.finish(verdict, message),
        }
    }
}

/// An interactive `indicatif` progress-bar implementation.
#[cfg(feature = "progress")]
pub struct IndicatifProgress {
    console: Console,
    bar: indicatif::ProgressBar,
}

#[cfg(feature = "progress")]
impl IndicatifProgress {
    /// Creates an initially hidden progress bar.
    pub fn new(console: Console) -> Self {
        Self {
            console,
            bar: indicatif::ProgressBar::new(0),
        }
    }
}

#[cfg(feature = "progress")]
impl crate::internal::sealed::Sealed for IndicatifProgress {}

#[cfg(feature = "progress")]
impl ProgressSink for IndicatifProgress {
    fn start(&self, total: u64, message: &str) {
        self.bar.set_style(
            indicatif::ProgressStyle::with_template(
                "{spinner:.cyan} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}",
            )
            .expect("the built-in progress template is valid")
            .progress_chars("#>-"),
        );
        // Style first: set_length draws, and would render the default style once
        self.bar.set_length(total);
        self.bar
            .set_message(sanitize_visible_text(message).into_owned());
    }

    fn advance(&self, position: u64, message: &str) {
        self.bar.set_position(position);
        self.bar
            .set_message(sanitize_visible_text(message).into_owned());
    }

    fn notice(&self, tone: Tone, message: &str) {
        self.bar.println(self.console.paint(tone, message));
    }

    fn finish(&self, verdict: Verdict, message: &str) {
        self.bar
            .finish_with_message(verdict.render(self.console, message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ColorMode;

    #[test]
    fn plain_progress_emits_bounded_lifecycle_lines() {
        let progress = PlainProgress::new(Console::new(ColorMode::Never, false), Vec::new());

        progress.start(4, "Auditing URLs");
        progress.advance(1, "https://example.com");
        progress.notice(Tone::Warning, "One URL failed");
        progress.finish(Verdict::Warning, "Audit complete");

        assert_eq!(
            String::from_utf8(progress.into_inner()).unwrap(),
            "Auditing URLs (0/4)\nOne URL failed\n[WARN] Audit complete\n"
        );
    }

    #[test]
    fn terminal_progress_is_interactive_only_where_a_bar_can_be_drawn() {
        let console = Console::new(ColorMode::Never, false);
        assert!(!TerminalProgress::stderr(ProgressMode::Auto, console, false).is_interactive());
        assert!(!TerminalProgress::stderr(ProgressMode::Never, console, true).is_interactive());

        #[cfg(feature = "progress")]
        {
            let drawable = !indicatif::ProgressDrawTarget::stderr().is_hidden();
            let progress = TerminalProgress::stderr(ProgressMode::Always, console, true);
            assert_eq!(progress.is_interactive(), drawable);
        }
    }

    #[test]
    fn auto_mode_is_interactive_only_for_terminals() {
        assert!(ProgressMode::Auto.is_interactive(true));
        assert!(!ProgressMode::Auto.is_interactive(false));
        assert!(ProgressMode::Always.is_interactive(false));
    }

    #[test]
    fn plain_progress_neutralizes_control_characters() {
        let progress = PlainProgress::new(Console::new(ColorMode::Never, false), Vec::new());

        progress.start(1, "Scan\x1b[31m\rspoof");
        progress.finish(Verdict::Passed, "Done\x07");

        assert_eq!(
            String::from_utf8(progress.into_inner()).unwrap(),
            "Scan^[[31m^Mspoof (0/1)\n[OK] Done^G\n"
        );
    }
}
