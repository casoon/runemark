//! The scenes behind the README gallery (`assets/gallery-*.svg`).
//!
//! ```bash
//! cargo run --example gallery --features select -- table
//! cargo run --example gallery --features select -- errors
//! cargo run --example gallery --features select -- menu
//! cargo run --example gallery --features select -- confirm
//! ```
//!
//! `menu` and `confirm` wait for a key, so they need a terminal. `demo/record.sh` records
//! them in a pseudo-terminal, where `GALLERY_EXIT_MS` ends them after that many milliseconds.

use runemark::{
    Align, Badge, Cell, ColorMode, Column, Confirm, Console, DiffBlock, ErrorBlock, FileAction,
    FileChange, Group, Hint, Item, KeyValues, Menu, SelectMode, Table, Tone, Verdict,
};
use std::io::IsTerminal;

fn main() -> std::io::Result<()> {
    let console = Console::stdout(ColorMode::Auto);
    if let Some(ms) = std::env::var("GALLERY_EXIT_MS")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            std::process::exit(0);
        });
    }
    match std::env::args().nth(1).as_deref() {
        Some("table") => table(console),
        Some("errors") => errors(console),
        Some("menu") => menu()?,
        Some("confirm") => {
            Confirm::new("Apply 12 changes?")
                .with_header(Verdict::Warning, "Approve plan 3f2a1c")
                .run(Console::stderr(ColorMode::Auto))?;
        }
        _ => eprintln!("usage: gallery table|errors|menu|confirm"),
    }
    Ok(())
}

fn table(console: Console) {
    print!(
        "{}",
        KeyValues::new()
            .add("Project", "casoon.dev")
            .add("Branch", "main")
            .add_toned("State", Tone::Success, "clean")
            .render(console)
    );
    println!("{}", console.rule(40));
    print!(
        "{}",
        Table::new()
            .add_column(Column::new().with_title("Mails").with_align(Align::Right))
            .add_column(Column::new().with_title("Folder"))
            .add_row([Cell::new("128"), Cell::new("Inbox")])
            .add_row([Cell::new("41"), Cell::new("Projects")])
            .add_row([
                Cell::new("7"),
                Cell::new("Archive").with_badge(Badge::new("locked", Tone::Warning)),
            ])
            .render(console)
    );
}

fn errors(console: Console) {
    print!(
        "{}",
        ErrorBlock::new("Required toolchain is unavailable")
            .with_explanation("The configured version is not installed.")
            .with_remedy("Install the required toolchain:")
            .add_command("toolchain install stable")
            .render(console)
    );
    println!();
    print!(
        "{}",
        DiffBlock::new()
            .add_change(
                FileChange::new(FileAction::Added, "src/components/Footer.astro")
                    .with_delta("+1.2 kB"),
            )
            .add_change(FileChange::new(
                FileAction::Modified,
                "src/layouts/Layout.astro",
            ))
            .add_change(FileChange::new(
                FileAction::Deleted,
                "src/legacy/Footer.jsx",
            ))
            .render(console)
    );
}

fn menu() -> std::io::Result<()> {
    Menu::new()
        .with_heading("casoon.dev")
        .with_note("pnpm")
        .add_group(
            Group::new("Development")
                .add_item(Item::new("dev", "dev").with_description("Start the site"))
                .add_item(
                    Item::new("dev:landings", "dev:landings")
                        .with_description("Start the landing pages"),
                ),
        )
        .add_group(
            Group::new("Build")
                .add_item(Item::new("build", "build").with_description("Production build")),
        )
        .add_hint(Hint::new('U', "Updates"))
        .add_hint(Hint::new('C', "Clean"))
        .run(
            Console::stderr(ColorMode::Auto),
            SelectMode::Auto,
            std::io::stderr().is_terminal(),
        )?;
    Ok(())
}
