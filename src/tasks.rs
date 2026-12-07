//! A step-by-step task list for staged CLI workflows, such as build, test and deploy.
//!
//! [`ProgressSink`](crate::ProgressSink) counts units of work towards a total; a
//! [`TaskSink`] names the stages instead. The two share their conventions: a
//! [`ProgressMode`], a [`Console`] and a [`Verdict`] per outcome, output on standard
//! error, and a bounded, ANSI-free lifecycle wherever a live display cannot be drawn.
//!
//! ```
//! use runemark::{ColorMode, Console, PlainTasks, TaskSink, Verdict};
//!
//! let tasks = PlainTasks::new(Console::new(ColorMode::Never, false), Vec::new());
//! tasks.begin("Build");
//! tasks.finish(Verdict::Passed, "");
//! tasks.begin("Test");
//! tasks.finish(Verdict::Failed, "2 failed");
//!
//! assert_eq!(
//!     String::from_utf8(tasks.into_inner()).unwrap(),
//!     "Build...\n[OK] Build\nTest...\n[FAIL] Test (2 failed)\n",
//! );
//! ```

use crate::color::SymbolTheme;
use crate::internal::single_line;
use crate::progress::ProgressMode;
use crate::{Console, Tone, Verdict};
use std::io::Write;
use std::sync::Mutex;

/// A thread-safe lifecycle sink for a sequence of named steps, one at a time.
///
/// Updates are best-effort display events. A sink intentionally does not propagate
/// I/O failures into the application's primary operation.
///
/// The trait is sealed, like [`ProgressSink`](crate::ProgressSink): the sinks in this crate are
/// its only implementations, which lets a later release add a method without breaking anyone.
///
/// ```compile_fail
/// use runemark::{TaskSink, Tone, Verdict};
///
/// struct Mine;
/// impl TaskSink for Mine {
///     fn begin(&self, _: &str) {}
///     fn notice(&self, _: Tone, _: &str) {}
///     fn finish(&self, _: Verdict, _: &str) {}
/// }
/// ```
pub trait TaskSink: crate::internal::sealed::Sealed + Send + Sync {
    /// Starts a step named `label`.
    ///
    /// Call [`TaskSink::finish`] before the next `begin`. A step that is never
    /// finished disappears from a live display; plain output keeps its start line.
    fn begin(&self, label: &str);

    /// Closes the current step with its outcome. A non-empty `detail` follows the
    /// label in parentheses, such as `Test (2 failed)`.
    fn finish(&self, verdict: Verdict, detail: &str);

    /// Writes a notice without corrupting a live step.
    fn notice(&self, tone: Tone, message: &str);
}

/// The text of a finished step: the label, then the detail in parentheses.
fn step_text(label: &str, detail: &str) -> String {
    let label = single_line(label);
    let detail = single_line(detail);
    match (label.is_empty(), detail.is_empty()) {
        (_, true) => label,
        (true, false) => detail,
        (false, false) => format!("{label} ({detail})"),
    }
}

/// A task sink that deliberately emits no output.
#[derive(Debug, Default)]
pub struct SilentTasks;

impl crate::internal::sealed::Sealed for SilentTasks {}

impl TaskSink for SilentTasks {
    fn begin(&self, _: &str) {}

    fn finish(&self, _: Verdict, _: &str) {}

    fn notice(&self, _: Tone, _: &str) {}
}

struct PlainState<W> {
    writer: W,
    label: Option<String>,
}

/// A line-oriented task sink for logs, pipes, and deterministic tests.
///
/// Every step writes two lines, `Label...` when it begins and the verdict line when
/// it finishes, so a CI log shows what is running as well as how it ended.
pub struct PlainTasks<W> {
    console: Console,
    state: Mutex<PlainState<W>>,
}

impl<W> PlainTasks<W> {
    /// Creates a line-oriented task sink using the supplied writer.
    pub fn new(console: Console, writer: W) -> Self {
        Self {
            console,
            state: Mutex::new(PlainState {
                writer,
                label: None,
            }),
        }
    }

    /// Returns the underlying writer after all output has completed.
    ///
    /// This is primarily useful for deterministic tests with an in-memory buffer.
    pub fn into_inner(self) -> W {
        self.state
            .into_inner()
            .expect("task writer mutex must not be poisoned")
            .writer
    }
}

fn ellipsis(console: Console) -> &'static str {
    match console.symbol_theme() {
        SymbolTheme::Unicode => "\u{2026}",
        SymbolTheme::Ascii => "...",
    }
}

impl<W: Write + Send> crate::internal::sealed::Sealed for PlainTasks<W> {}

impl<W: Write + Send> TaskSink for PlainTasks<W> {
    fn begin(&self, label: &str) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        let label = single_line(label);
        let _ = writeln!(state.writer, "{label}{}", ellipsis(self.console));
        state.label = Some(label);
    }

    fn finish(&self, verdict: Verdict, detail: &str) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        let label = state.label.take().unwrap_or_default();
        let _ = verdict.write_to(self.console, &step_text(&label, detail), &mut state.writer);
        let _ = writeln!(state.writer);
    }

    fn notice(&self, tone: Tone, message: &str) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        let _ = self
            .console
            .write_paint(tone, single_line(message), &mut state.writer);
        let _ = writeln!(state.writer);
    }
}

/// A standard-error task sink that shows a live step when a terminal can draw one.
///
/// The variant in use depends on the mode, the terminal and the `progress` feature, so the
/// type is opaque: use [`TerminalTasks::is_interactive`] to ask which one you got.
pub struct TerminalTasks(Inner);

enum Inner {
    /// No visible output.
    Silent(SilentTasks),
    /// Line-oriented output for a pipe or when the optional backend is disabled.
    Plain(PlainTasks<std::io::Stderr>),
    /// A live spinner for the active step, backed by `indicatif`.
    #[cfg(feature = "progress")]
    Indicatif(IndicatifTasks),
}

impl TerminalTasks {
    /// Creates a task sink on standard error.
    ///
    /// With the `progress` feature, `Auto` shows a spinner for the active step only
    /// for a terminal that `indicatif` can draw on (it hides its output where `TERM`
    /// is unset or `dumb`); finished steps stay on screen as verdict lines. Everything
    /// else gets the plain lifecycle, and [`ProgressMode::Never`] gets nothing.
    pub fn stderr(mode: ProgressMode, console: Console, _is_terminal: bool) -> Self {
        if mode == ProgressMode::Never {
            return Self(Inner::Silent(SilentTasks));
        }

        #[cfg(feature = "progress")]
        if mode.is_interactive(_is_terminal) && !indicatif::ProgressDrawTarget::stderr().is_hidden()
        {
            return Self(Inner::Indicatif(IndicatifTasks::new(console)));
        }

        Self(Inner::Plain(PlainTasks::new(console, std::io::stderr())))
    }

    /// Returns whether this sink shows a live step.
    pub fn is_interactive(&self) -> bool {
        match &self.0 {
            Inner::Silent(_) | Inner::Plain(_) => false,
            #[cfg(feature = "progress")]
            Inner::Indicatif(_) => true,
        }
    }
}

impl crate::internal::sealed::Sealed for TerminalTasks {}

impl TaskSink for TerminalTasks {
    fn begin(&self, label: &str) {
        match &self.0 {
            Inner::Silent(tasks) => tasks.begin(label),
            Inner::Plain(tasks) => tasks.begin(label),
            #[cfg(feature = "progress")]
            Inner::Indicatif(tasks) => tasks.begin(label),
        }
    }

    fn finish(&self, verdict: Verdict, detail: &str) {
        match &self.0 {
            Inner::Silent(tasks) => tasks.finish(verdict, detail),
            Inner::Plain(tasks) => tasks.finish(verdict, detail),
            #[cfg(feature = "progress")]
            Inner::Indicatif(tasks) => tasks.finish(verdict, detail),
        }
    }

    fn notice(&self, tone: Tone, message: &str) {
        match &self.0 {
            Inner::Silent(tasks) => tasks.notice(tone, message),
            Inner::Plain(tasks) => tasks.notice(tone, message),
            #[cfg(feature = "progress")]
            Inner::Indicatif(tasks) => tasks.notice(tone, message),
        }
    }
}

/// An interactive task list: a spinner on the active step, verdict lines for the
/// finished ones.
#[cfg(feature = "progress")]
pub struct IndicatifTasks {
    console: Console,
    // Lines are written while the group has the spinner suspended, so each ends in a
    // real newline instead of relying on the terminal wrapping a padded bar.
    group: indicatif::MultiProgress,
    active: Mutex<Option<(indicatif::ProgressBar, String)>>,
}

#[cfg(feature = "progress")]
impl IndicatifTasks {
    /// Creates a task list with no active step.
    pub fn new(console: Console) -> Self {
        Self {
            console,
            group: indicatif::MultiProgress::new(),
            active: Mutex::new(None),
        }
    }
}

#[cfg(feature = "progress")]
impl IndicatifTasks {
    fn write_line(&self, line: &str) {
        self.group.suspend(|| {
            let _ = writeln!(std::io::stderr(), "{line}");
        });
    }
}

#[cfg(feature = "progress")]
impl crate::internal::sealed::Sealed for IndicatifTasks {}

#[cfg(feature = "progress")]
impl TaskSink for IndicatifTasks {
    fn begin(&self, label: &str) {
        let Ok(mut active) = self.active.lock() else {
            return;
        };
        if let Some((bar, _)) = active.take() {
            bar.finish_and_clear();
        }
        let label = single_line(label);
        let ticks: &[&str] = match self.console.symbol_theme() {
            SymbolTheme::Unicode => &[
                "\u{280b}", "\u{2819}", "\u{2839}", "\u{2838}", "\u{283c}", "\u{2834}", "\u{2826}",
                "\u{2827}", "\u{2807}", "\u{280f}", " ",
            ],
            SymbolTheme::Ascii => &["|", "/", "-", "\\", " "],
        };
        let bar = self.group.add(
            indicatif::ProgressBar::new_spinner().with_style(
                indicatif::ProgressStyle::with_template("{spinner:.cyan} {msg}")
                    .expect("the built-in task template is valid")
                    .tick_strings(ticks),
            ),
        );
        bar.set_message(label.clone());
        bar.enable_steady_tick(std::time::Duration::from_millis(80));
        *active = Some((bar, label));
    }

    fn finish(&self, verdict: Verdict, detail: &str) {
        let Ok(mut active) = self.active.lock() else {
            return;
        };
        let label = match active.take() {
            Some((bar, label)) => {
                bar.finish_and_clear();
                label
            }
            None => String::new(),
        };
        self.write_line(&verdict.render(self.console, &step_text(&label, detail)));
    }

    fn notice(&self, tone: Tone, message: &str) {
        self.write_line(&self.console.paint(tone, single_line(message)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ColorMode;

    fn plain() -> PlainTasks<Vec<u8>> {
        PlainTasks::new(Console::new(ColorMode::Never, false), Vec::new())
    }

    fn output(tasks: PlainTasks<Vec<u8>>) -> String {
        String::from_utf8(tasks.into_inner()).unwrap()
    }

    #[test]
    fn plain_tasks_write_a_start_and_a_verdict_line_per_step() {
        let tasks = plain();
        tasks.begin("Build");
        tasks.notice(Tone::Warning, "cache is cold");
        tasks.finish(Verdict::Passed, "");
        tasks.begin("Test");
        tasks.finish(Verdict::Failed, "2 failed");
        tasks.begin("Deploy");
        tasks.finish(Verdict::Skipped, "tests failed");

        assert_eq!(
            output(tasks),
            "Build...\ncache is cold\n[OK] Build\nTest...\n[FAIL] Test (2 failed)\n\
             Deploy...\n[SKIP] Deploy (tests failed)\n"
        );
    }

    #[test]
    fn the_unicode_theme_uses_an_ellipsis_character() {
        let console = Console::new(ColorMode::Never, false).with_theme(SymbolTheme::Unicode);
        let tasks = PlainTasks::new(console, Vec::new());
        tasks.begin("Build");
        tasks.finish(Verdict::Passed, "");
        assert_eq!(output(tasks), "Build\u{2026}\n\u{2714} Build\n");
    }

    #[test]
    fn text_is_single_line_and_control_characters_are_neutralised() {
        let tasks = plain();
        tasks.begin("Scan\x1b[31m\nspoof");
        tasks.finish(Verdict::Passed, "ok\x07\r");
        tasks.notice(Tone::Info, "a\nb");
        assert_eq!(
            output(tasks),
            "Scan^[[31m spoof...\n[OK] Scan^[[31m spoof (ok^G^M)\na b\n"
        );
    }

    #[test]
    fn finishing_without_a_step_writes_just_the_detail() {
        let tasks = plain();
        tasks.finish(Verdict::Info, "nothing to do");
        tasks.finish(Verdict::Info, "");
        assert_eq!(output(tasks), "[INFO] nothing to do\n[INFO] \n");
    }

    #[test]
    fn a_step_is_labelled_once() {
        let tasks = plain();
        tasks.begin("Build");
        tasks.finish(Verdict::Passed, "");
        tasks.finish(Verdict::Passed, "again");
        assert_eq!(output(tasks), "Build...\n[OK] Build\n[OK] again\n");
    }

    #[test]
    fn colour_wraps_only_the_verdict_not_the_label_line() {
        let console = Console::new(ColorMode::Always, true).with_theme(SymbolTheme::Ascii);
        let tasks = PlainTasks::new(console, Vec::new());
        tasks.begin("Build");
        tasks.finish(Verdict::Passed, "");
        let out = String::from_utf8(tasks.into_inner()).unwrap();
        assert!(out.starts_with("Build...\n"));
        assert!(out.contains("\x1b["));
        assert_eq!(crate::testing::strip_ansi(&out), "Build...\n[OK] Build\n");
    }

    #[test]
    fn terminal_tasks_are_interactive_only_where_a_spinner_can_be_drawn() {
        let console = Console::new(ColorMode::Never, false);
        assert!(!TerminalTasks::stderr(ProgressMode::Auto, console, false).is_interactive());
        assert!(!TerminalTasks::stderr(ProgressMode::Never, console, true).is_interactive());
        assert!(matches!(
            TerminalTasks::stderr(ProgressMode::Never, console, true),
            TerminalTasks(Inner::Silent(_))
        ));

        #[cfg(feature = "progress")]
        {
            let drawable = !indicatif::ProgressDrawTarget::stderr().is_hidden();
            let tasks = TerminalTasks::stderr(ProgressMode::Always, console, true);
            assert_eq!(tasks.is_interactive(), drawable);
        }
    }

    #[cfg(feature = "progress")]
    #[test]
    fn an_interactive_run_survives_a_full_lifecycle() {
        // Not a terminal here, so nothing is drawn; this checks the state machine.
        let tasks = IndicatifTasks::new(Console::new(ColorMode::Never, false));
        tasks.finish(Verdict::Info, "no step yet");
        tasks.begin("Build");
        tasks.notice(Tone::Info, "note");
        tasks.begin("Restarted");
        tasks.finish(Verdict::Passed, "done");
    }
}
