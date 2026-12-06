use runemark::{ColorMode, Console, ProgressMode, TaskSink, TerminalTasks, Verdict};
use std::io::IsTerminal;
use std::time::Duration;

fn main() {
    let tasks = TerminalTasks::stderr(
        ProgressMode::Auto,
        Console::stderr(ColorMode::Auto),
        std::io::stderr().is_terminal(),
    );

    tasks.begin("Build");
    std::thread::sleep(Duration::from_millis(900));
    tasks.finish(Verdict::Passed, "3 crates");

    tasks.begin("Test");
    std::thread::sleep(Duration::from_millis(900));
    tasks.finish(Verdict::Failed, "2 failed");

    tasks.begin("Deploy");
    tasks.finish(Verdict::Skipped, "tests failed");
}
