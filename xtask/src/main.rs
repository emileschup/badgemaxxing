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
    if !debug {
        shrink_wasm(&out.join("badgemaxxing_web_bg.wasm"));
    }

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

    // 4. compressed copies, which the server sends to browsers that accept them
    precompress(&out)?;

    let size = |f: &str| fs::metadata(out.join(f)).map(|m| m.len()).unwrap_or(0);
    println!(
        "built dist/: badgemaxxing_web_bg.wasm {} KB ({} KB with brotli), badgemaxxing_web.js {} KB (generated loader), and the page from crates/web/static",
        size("badgemaxxing_web_bg.wasm") / 1024,
        size("badgemaxxing_web_bg.wasm.br") / 1024,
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

/// Optimize the wasm for size with binaryen's `wasm-opt`, if it's installed. It's
/// only a smaller download: without it (or if it fails) the build carries on as is.
fn shrink_wasm(wasm: &Path) {
    let before = fs::metadata(wasm).map(|m| m.len()).unwrap_or(0);
    let shrunk = wasm.with_extension("opt.wasm");
    // the WebAssembly features rustc's wasm target uses, which every current browser has
    let status = Command::new("wasm-opt")
        .args([
            "-Oz",
            "--enable-bulk-memory",
            "--enable-nontrapping-float-to-int",
            "--enable-sign-ext",
            "--enable-mutable-globals",
            "--enable-reference-types",
            "--enable-multivalue",
        ])
        .arg(wasm)
        .arg("-o")
        .arg(&shrunk)
        .status();
    match status {
        Ok(s) if s.success() && fs::rename(&shrunk, wasm).is_ok() => {
            let after = fs::metadata(wasm).map(|m| m.len()).unwrap_or(0);
            println!("wasm-opt: {} KB -> {} KB", before / 1024, after / 1024);
        }
        Ok(_) => {
            let _ = fs::remove_file(&shrunk);
            println!("note: wasm-opt failed, so the wasm isn't size-optimized (it still works)");
        }
        Err(_) => println!(
            "note: wasm-opt isn't installed, so the wasm isn't size-optimized (install binaryen to shrink it)"
        ),
    }
}

/// Write `.gz` and `.br` copies of the page's files next to them, at the strongest
/// settings: it's done once here, and the server just picks the one a browser takes.
fn precompress(out: &Path) -> Result<(), String> {
    use std::io::Write;
    let entries = fs::read_dir(out).map_err(|e| format!("reading {}: {e}", out.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        let wanted = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["wasm", "js", "css", "html", "svg", "json"].contains(&e));
        if !path.is_file() || !wanted {
            continue;
        }
        let data = fs::read(&path).map_err(|e| format!("reading {}: {e}", path.display()))?;
        let with = |ext: &str| {
            let mut name = path.clone().into_os_string();
            name.push(ext);
            PathBuf::from(name)
        };
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        gz.write_all(&data).map_err(|e| e.to_string())?;
        let gz = gz.finish().map_err(|e| e.to_string())?;
        fs::write(with(".gz"), gz).map_err(|e| e.to_string())?;
        let mut br = Vec::new();
        brotli::BrotliCompress(
            &mut &data[..],
            &mut br,
            &brotli::enc::BrotliEncoderParams {
                quality: 11,
                lgwin: 22,
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        fs::write(with(".br"), br).map_err(|e| e.to_string())?;
    }
    Ok(())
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
