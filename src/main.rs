use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lightningcss::bundler::{Bundler, FileProvider};
use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions};
use lightningcss::targets::{Browsers, Targets};

/// Bundles css/ → dist/drizzle.css + dist/drizzle.min.css. Run at release time;
/// the committed dist/ files are what the library embeds (see src/lib.rs), so
/// consumers never run lightningcss themselves.
fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("drizzle-build: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<(), String> {
    let manifest_dir: PathBuf = env!("CARGO_MANIFEST_DIR").into();
    let entry = manifest_dir.join("css").join("drizzle.css");
    let dist = manifest_dir.join("dist");

    // Floor is set by the newest feature the CSS ships unpolyfilled: Lightning
    // down-levels syntax (nesting) but NOT semantics, so :has(), color-mix(),
    // popover, text-wrap: pretty, and :user-invalid pass through untouched.
    // Pin to the first versions that support them all or the baseline is a lie.
    // popover: Chrome 114 / Safari 17 / FF 125. text-wrap: pretty: Safari 17.5.
    // :user-invalid: Chrome/Edge 119.
    let targets = Targets::from(Browsers {
        chrome: Some(119 << 16),
        firefox: Some(125 << 16),
        safari: Some(17 << 16 | 5 << 8),
        edge: Some(119 << 16),
        ..Browsers::default()
    });

    let unmin = bundle(&entry, targets.clone(), false)?;
    let min = bundle(&entry, targets, true)?;

    fs::create_dir_all(&dist).map_err(|e| format!("create dist/ failed: {e}"))?;
    fs::write(dist.join("drizzle.css"), &unmin).map_err(|e| format!("write drizzle.css failed: {e}"))?;
    fs::write(dist.join("drizzle.min.css"), &min)
        .map_err(|e| format!("write drizzle.min.css failed: {e}"))?;

    println!(
        "✓ dist/drizzle.css ({} bytes)\n✓ dist/drizzle.min.css ({} bytes)",
        unmin.len(),
        min.len()
    );
    Ok(())
}

fn bundle(entry: &Path, targets: Targets, minify: bool) -> Result<String, String> {
    let fs_provider = FileProvider::new();
    let mut bundler = Bundler::new(&fs_provider, None, ParserOptions::default());
    let mut stylesheet = bundler
        .bundle(entry)
        .map_err(|e| format!("bundle error: {e}"))?;

    if minify {
        stylesheet
            .minify(MinifyOptions {
                targets: targets.clone(),
                ..MinifyOptions::default()
            })
            .map_err(|e| format!("minify error: {e}"))?;
    }

    stylesheet
        .to_css(PrinterOptions {
            minify,
            targets,
            ..PrinterOptions::default()
        })
        .map(|r| r.code)
        .map_err(|e| format!("print error: {e}"))
}
