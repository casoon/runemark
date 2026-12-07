use runemark::{
    AnnotationOptions, Badge, ColorMode, Confidence, Console, DetailLevel, DiffBlock, ErrorBlock,
    FileAction, FileChange, Finding, FindingGroup, Location, Metric, NextStep, RenderOptions,
    Report, SourceExcerpt, SymbolTheme, Tone, Trend, Verdict,
};

#[test]
fn golden_console_verdicts_plain() {
    let console = Console::new(ColorMode::Never, false);
    assert_eq!(
        Verdict::Passed.render(console, "Build passed"),
        "[OK] Build passed"
    );
    assert_eq!(
        Verdict::Warning.render(console, "Check warnings"),
        "[WARN] Check warnings"
    );
    assert_eq!(
        Verdict::Failed.render(console, "Compilation failed"),
        "[FAIL] Compilation failed"
    );
    assert_eq!(
        Verdict::ActionRequired.render(console, "Action required"),
        "[ACT] Action required"
    );
    assert_eq!(
        Verdict::Skipped.render(console, "Tests skipped"),
        "[SKIP] Tests skipped"
    );
    assert_eq!(
        Verdict::Info.render(console, "Info note"),
        "[INFO] Info note"
    );
}

#[test]
fn golden_error_block_plain() {
    let console = Console::new(ColorMode::Never, false);
    let error = ErrorBlock::new("Package build failed")
        .with_explanation("A required build tool was not found in PATH.")
        .with_remedy("Install the required tool using your package manager:")
        .add_command("brew install rust")
        .add_command("rustup update");

    let expected = "\
[FAIL] Package build failed
  A required build tool was not found in PATH.

  Remedy: Install the required tool using your package manager:

  $ brew install rust
  $ rustup update
";
    assert_eq!(error.render(console), expected);
}

#[test]
fn golden_diff_block_plain() {
    let console = Console::new(ColorMode::Never, false);
    let diff = DiffBlock::new()
        .add_change(FileChange::new(FileAction::Added, "src/new_feature.rs"))
        .add_change(FileChange::new(FileAction::Modified, "src/lib.rs").with_delta("+12 -4 lines"))
        .add_change(FileChange::new(FileAction::Deleted, "legacy/old_mod.rs"))
        .add_change(FileChange::new(
            FileAction::Renamed,
            "src/utils.rs -> src/helpers.rs",
        ));

    let expected = "  + CREATE src/new_feature.rs\n  ~ UPDATE src/lib.rs (+12 -4 lines)\n  - DELETE legacy/old_mod.rs\n  -> RENAME src/utils.rs -> src/helpers.rs\n";
    assert_eq!(diff.render(console), expected);
}

#[test]
fn golden_report_compact_plain() {
    let console = Console::new(ColorMode::Never, false);
    let report = Report::new("Security & Quality Audit", Verdict::Warning)
        .add_metric(Metric::new("Issues", "2").with_tone(Tone::Warning))
        .add_metric(
            Metric::new("Coverage", "88%")
                .with_tone(Tone::Success)
                .with_trend(Trend::Positive, "+3%"),
        )
        .add_group(
            FindingGroup::new("Vulnerabilities")
                .add_finding(
                    Finding::new(Tone::Error, "SQL injection vulnerability")
                        .with_rule_id("security/sql-injection")
                        .with_location(Location::file_line("src/db.rs", 42))
                        .with_confidence(Confidence::High)
                        .with_badge(Badge::new("critical", Tone::Error)),
                )
                .add_finding(
                    Finding::new(Tone::Warning, "Hardcoded secret")
                        .with_rule_id("security/secret-leak")
                        .with_location(Location::file_line_col("src/auth.rs", 10, 5)),
                ),
        )
        .add_next_step(
            NextStep::new("Fix critical vulnerabilities").with_command("cargo audit fix"),
        );

    let rendered = report.render(console);

    let expected = "\
[WARN] Security & Quality Audit

  Issues: 2   Coverage: 88% (+3%)

* Vulnerabilities (2)
  - [critical] SQL injection vulnerability [security/sql-injection] (high confidence) at src/db.rs:42
  - Hardcoded secret [security/secret-leak] at src/auth.rs:10:5

Next steps:
  - Fix critical vulnerabilities
    $ cargo audit fix
";
    assert_eq!(rendered, expected);
}

#[test]
fn golden_report_detailed_plain() {
    let console = Console::new(ColorMode::Never, false);
    let report = Report::new("Full Report", Verdict::Passed)
        .with_detail_level(DetailLevel::Detailed)
        .add_metric(Metric::new("Passing", "100%"))
        .add_group(
            FindingGroup::new("Completed Checks")
                .with_advisory(true)
                .add_finding(Finding::new(Tone::Success, "All tests passed")),
        );

    let rendered = report.render(console);
    let expected = "\
[OK] Full Report

  Passing: 100%

* Completed Checks (1) [advisory]
  - All tests passed

";
    assert_eq!(rendered, expected);
}

#[test]
fn location_file_paths_unix_and_windows_formatting() {
    let unix_loc = Location::file_line_col("src/lib.rs", 10, 4);
    assert_eq!(unix_loc.to_plain_string(), "src/lib.rs:10:4");

    let special_loc = Location::file("path with spaces/and#special.rs");
    assert_eq!(
        special_loc.to_plain_string(),
        "path with spaces/and#special.rs"
    );

    let url_loc = Location::Url("https://example.com/path".into());
    assert_eq!(url_loc.to_plain_string(), "https://example.com/path");

    let selector_loc = Location::Selector(".btn-primary".into());
    assert_eq!(selector_loc.to_plain_string(), "`.btn-primary`");

    let artifact_loc = Location::Artifact("dist/bundle.js".into());
    assert_eq!(artifact_loc.to_plain_string(), "dist/bundle.js");
}

#[test]
fn public_renderers_neutralize_terminal_control_characters() {
    let console = Console::new(ColorMode::Never, false);
    let outputs = [
        Verdict::Warning.render(console, "Verdict\x1b[31m\rspoof"),
        ErrorBlock::new("Error\x07")
            .with_remedy("Retry\rnow")
            .render(console),
        DiffBlock::new()
            .add_change(FileChange::new(FileAction::Added, "unsafe\x1b[2J.rs"))
            .render(console),
        Report::new("Report\x1b[31m", Verdict::Info)
            .add_next_step(NextStep::new("Continue\rhidden"))
            .render(console),
    ];

    for output in outputs {
        assert!(
            !output
                .chars()
                .any(|ch| matches!(ch, '\x1b' | '\x07' | '\r'))
        );
    }
}

fn config_error() -> ErrorBlock {
    ErrorBlock::new("Invalid config")
        .with_explanation("runemark.toml could not be parsed.")
        .with_source(
            SourceExcerpt::new(12, "retries = \"three\"")
                .with_span(11, 7)
                .with_note("expected an integer"),
        )
        .with_remedy("Use a number:")
        .add_command("retries = 3")
}

#[test]
fn golden_error_block_source_plain_ascii() {
    let console = Console::new(ColorMode::Never, false);
    assert_eq!(
        config_error().render(console),
        "[FAIL] Invalid config\n\
         \x20 runemark.toml could not be parsed.\n\
         \n\
         \x20 12 | retries = \"three\"\n\
         \x20    |           ^^^^^^^ expected an integer\n\
         \n\
         \x20 Remedy: Use a number:\n\
         \n\
         \x20 $ retries = 3\n"
    );
}

#[test]
fn golden_error_block_source_unicode() {
    let console = Console::new(ColorMode::Never, false).with_theme(SymbolTheme::Unicode);
    let out = config_error().render(console);
    assert!(out.contains("  12 \u{2502} retries = \"three\"\n"));
    assert!(out.contains("     \u{2502}           ^^^^^^^ expected an integer\n"));
}

#[test]
fn golden_error_block_source_colour() {
    let console = Console::new(ColorMode::Always, true).with_theme(SymbolTheme::Ascii);
    let out = config_error().render(console);
    assert!(
        out.contains("  \x1b[2m12 |\x1b[0m retries = \"three\"\n"),
        "{out:?}"
    );
    assert!(out.contains("\x1b[2m   |\x1b[0m           "), "{out:?}");
    assert_eq!(out.matches('^').count(), 7);
    // Colour adds escapes around the same text; stripping them gives the plain output.
    assert_eq!(
        runemark::testing::strip_ansi(&out),
        config_error().render(Console::new(ColorMode::Never, false))
    );
}

#[test]
fn golden_error_block_source_narrow() {
    let block = ErrorBlock::new("Invalid manifest").with_source(
        SourceExcerpt::new(
            1,
            format!("{{\"name\":\"{}\",\"version\":1}}", "x".repeat(60)),
        )
        .with_span(75, 9)
        .with_note("expected a string"),
    );
    let console = Console::new(ColorMode::Never, false);
    let out = block.render_with_options(console, RenderOptions::new().with_width(40));
    assert_eq!(
        out,
        "[FAIL] Invalid manifest\n\
         \n\
         \x20 1 | ...xxx\",\"version\":1}\n\
         \x20   |            ^^^^^^^^^ expected a string\n"
    );
    assert!(out.lines().all(|line| line.chars().count() <= 60));
}
#[test]
fn golden_github_annotations() {
    let report = Report::new("Audit", Verdict::Failed)
        .add_group(
            FindingGroup::new("Security")
                .add_finding(
                    Finding::new(Tone::Error, "SQL injection")
                        .with_rule_id("security/sql-injection")
                        .with_remedy("Use a prepared statement")
                        .with_location(Location::file_line_col("src/db.rs", 42, 7)),
                )
                .add_finding(
                    Finding::new(Tone::Warning, "Secret, 100% sure: rotate\nnow")
                        .with_location(Location::file("C:/repo/a,b.rs")),
                ),
        )
        .add_group(FindingGroup::new("Empty"))
        .add_group(
            FindingGroup::new("Pages").add_finding(
                Finding::new(Tone::Info, "Slow page")
                    .with_location(Location::Url("https://example.com/a".into())),
            ),
        );

    assert_eq!(
        report.render_github_annotations(AnnotationOptions::new()),
        "::error file=src/db.rs,line=42,col=7,title=security/sql-injection::SQL injection%0ARemedy: Use a prepared statement\n\
         ::warning file=C%3A/repo/a%2Cb.rs::Secret, 100%25 sure: rotate%0Anow\n\
         ::notice::Slow page (https://example.com/a)\n"
    );
    assert_eq!(
        report.render_github_annotations(AnnotationOptions::new().with_groups(true)),
        "::group::Security\n\
         ::error file=src/db.rs,line=42,col=7,title=security/sql-injection::SQL injection%0ARemedy: Use a prepared statement\n\
         ::warning file=C%3A/repo/a%2Cb.rs::Secret, 100%25 sure: rotate%0Anow\n\
         ::endgroup::\n\
         ::group::Pages\n\
         ::notice::Slow page (https://example.com/a)\n\
         ::endgroup::\n"
    );
}
