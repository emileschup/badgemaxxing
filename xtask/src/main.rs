//! `cargo xtask web`  builds the browser app (Rust -> WebAssembly) into `dist/`
//! `cargo xtask dev`  does that, then runs the server on http://localhost:8787
//!
//! Needs the wasm target once: `rustup target add wasm32-unknown-unknown`.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const TARGET: &str = "wasm32-unknown-unknown";

const HELP: &str = "usage:
  cargo xtask web [--debug] [--all-trophies] [--dev-readme]   build the browser app into dist/
  cargo xtask dev [--debug] [--all-trophies] [--dev-readme]   build it, then run the server on http://localhost:8787

  --all-trophies   dev build: every trophy unlocked, nothing saved (never ship it)
  --dev-readme     dev build: the README check also takes pasted README text, as if it were a repo";

fn root() -> PathBuf {
    // `cargo run` sets this at run time; prefer it over the compile-time value, so a
    // cached xtask binary from a moved or copied checkout doesn't build the old one
    let manifest_dir =
        env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| env!("CARGO_MANIFEST_DIR").into());
    Path::new(&manifest_dir)
        .parent()
        .expect("xtask lives in the workspace root")
        .to_path_buf()
}

fn cargo() -> Command {
    // inside `cargo xtask`, CARGO is the cargo that started us
    let mut cmd = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.current_dir(root());
    cmd
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let debug = args.iter().any(|a| a == "--debug");
    // dev-only switches, each a feature of the web crate
    let features: Vec<&str> = [
        ("--all-trophies", "all-trophies"),
        ("--dev-readme", "dev-readme"),
    ]
    .into_iter()
    .filter(|(flag, _)| args.iter().any(|a| a == flag))
    .map(|(_, feature)| feature)
    .collect();
    let result = match args.first().map(String::as_str) {
        Some("web") => build_web(debug, &features).map(|_| ()),
        Some("dev") => build_web(debug, &features).and_then(|_| run_server()),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn build_web(debug: bool, features: &[&str]) -> Result<PathBuf, String> {
    let root = root();

    // 1. Rust -> wasm
    let mut build = cargo();
    build.args([
        "build",
        "--package",
        "badgemaxxing-web",
        "--lib",
        "--target",
        TARGET,
    ]);
    if !debug {
        build.arg("--release");
    }
    if !features.is_empty() {
        build.args(["--features", &features.join(",")]);
    }
    let status = build
        .status()
        .map_err(|e| format!("could not run cargo: {e}"))?;
    if !status.success() {
        return Err(format!(
            "building the wasm app failed. If the error mentions a missing target, run:\n  rustup target add {TARGET}"
        ));
    }

    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let wasm = target_dir
        .join(TARGET)
        .join(if debug { "debug" } else { "release" })
        .join("badgemaxxing_web.wasm");

    // 2. wasm -> wasm + the small loader the browser needs
    let out = root.join("dist");
    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| format!("can't clear {}: {e}", out.display()))?;
    }
    fs::create_dir_all(&out).map_err(|e| format!("can't create {}: {e}", out.display()))?;
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(&wasm)
        .web(true)
        .map_err(|e| e.to_string())?
        .typescript(false)
        // the library leaves this out by default (the CLI doesn't); without it
        // `init()` in index.html wouldn't know where the .wasm file is
        .omit_default_module_path(false)
        .out_name("badgemaxxing_web")
        .generate(&out)
        .map_err(|e| format!("wasm-bindgen: {e}"))?;

    // 3. the page itself
    let static_dir = root.join("crates/web/static");
    // everything in static/: the page, its stylesheet and the templates
    let entries =
        fs::read_dir(&static_dir).map_err(|e| format!("reading {}: {e}", static_dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_file() {
            let name = path.file_name().expect("a file has a name");
            fs::copy(&path, out.join(name))
                .map_err(|e| format!("copying {}: {e}", path.display()))?;
        }
    }

    let size = |f: &str| fs::metadata(out.join(f)).map(|m| m.len()).unwrap_or(0);
    println!(
        "built dist/: badgemaxxing_web_bg.wasm {} KB, badgemaxxing_web.js {} KB (generated loader), and the page from crates/web/static",
        size("badgemaxxing_web_bg.wasm") / 1024,
        size("badgemaxxing_web.js") / 1024,
    );
    if !features.is_empty() {
        println!(
            "note: dev build ({}). Don't deploy this dist/.",
            features.join(", ")
        );
    }
    Ok(out)
}

fn run_server() -> Result<(), String> {
    let status = cargo()
        .args(["run", "--release", "--package", "badgemaxxing-server"])
        .env("STATIC_DIR", root().join("dist"))
        .status()
        .map_err(|e| format!("could not run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("the server exited with an error".into())
    }
}
