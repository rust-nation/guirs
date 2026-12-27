//! CLI tool for scaffolding and checking GUIRS projects.
//!
//! Zero third-party dependencies so it compiles and installs instantly with Cargo.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Template {
    Counter,
    Desktop,
    HotReload,
}

impl Template {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "counter" | "default" => Some(Self::Counter),
            "desktop" | "titlebar" => Some(Self::Desktop),
            "hot-reload" | "reload" => Some(Self::HotReload),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Desktop => "desktop",
            Self::HotReload => "hot-reload",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NewArgs {
    name: String,
    dir: Option<PathBuf>,
    template: Template,
    gpu: bool,
    svg: bool,
    i18n: bool,
    force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CliCommand {
    New(NewArgs),
    Init(NewArgs),
    Doctor,
    Templates,
    Help,
    Version,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(cmd) => match run(cmd) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("error: {err}\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn parse_args(args: &[String]) -> Result<CliCommand, String> {
    let Some(first) = args.first() else {
        return Ok(CliCommand::Help);
    };
    match first.as_str() {
        "help" | "--help" | "-h" => Ok(CliCommand::Help),
        "version" | "--version" | "-V" => Ok(CliCommand::Version),
        "doctor" => Ok(CliCommand::Doctor),
        "templates" => Ok(CliCommand::Templates),
        "new" => parse_project_args(&args[1..], false).map(CliCommand::New),
        "init" => parse_project_args(&args[1..], true).map(CliCommand::Init),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn parse_project_args(args: &[String], is_init: bool) -> Result<NewArgs, String> {
    let mut name: Option<String> = None;
    let mut dir: Option<PathBuf> = None;
    let mut template = Template::Counter;
    let mut gpu = false;
    let mut svg = false;
    let mut i18n = false;
    let mut force = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--template" | "-t" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --template".to_owned())?;
                template = Template::parse(value).ok_or_else(|| {
                    format!(
                        "unknown template `{value}` (expected: counter, desktop, hot-reload)"
                    )
                })?;
            }
            "--dir" | "-d" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --dir".to_owned())?;
                dir = Some(PathBuf::from(value));
            }
            "--gpu" => gpu = true,
            "--svg" => svg = true,
            "--i18n" => i18n = true,
            "--force" | "-f" => force = true,
            "--help" | "-h" => {
                return Err("run `guirs help` for usage".to_owned());
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown flag `{flag}`"));
            }
            positional => {
                if name.is_none() {
                    name = Some(positional.to_owned());
                } else {
                    return Err(format!("unexpected argument `{positional}`"));
                }
            }
        }
        i += 1;
    }

    let resolved_name = match (name, is_init) {
        (Some(n), _) => n,
        (None, true) => current_dir_name(),
        (None, false) => return Err("missing project name (`guirs new <name>`)".to_owned()),
    };
    validate_package_name(&resolved_name)?;

    Ok(NewArgs {
        name: resolved_name,
        dir,
        template,
        gpu,
        svg,
        i18n,
        force,
    })
}

fn current_dir_name() -> String {
    env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|s| validate_package_name(s).is_ok())
        .unwrap_or_else(|| "guirs-app".to_owned())
}

fn validate_package_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("project name cannot be empty".to_owned());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or('_');
    if !first.is_ascii_alphabetic() && first != '_' {
        return Err(format!(
            "invalid project name `{name}`: must start with a letter or `_`"
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!(
            "invalid project name `{name}`: use only ASCII letters, digits, `-`, or `_`"
        ));
    }
    Ok(())
}

fn run(cmd: CliCommand) -> Result<(), String> {
    match cmd {
        CliCommand::Help => {
            print_help();
            Ok(())
        }
        CliCommand::Version => {
            println!("guirs {VERSION}");
            Ok(())
        }
        CliCommand::Templates => {
            println!("Available templates:");
            println!("  counter     Minimal counter app with text input and progress bar (default)");
            println!("  desktop     Borderless app with custom TitleBar, WindowControls, and sidebar");
            println!("  hot-reload  Split lib + bin setup with hot-lib-reloader and clear_dynamic_state");
            Ok(())
        }
        CliCommand::Doctor => run_doctor(),
        CliCommand::New(args) => {
            let target = args
                .dir
                .clone()
                .unwrap_or_else(|| PathBuf::from(&args.name));
            scaffold_project(&target, &args, true)
        }
        CliCommand::Init(args) => {
            let target = args
                .dir
                .clone()
                .unwrap_or_else(|| PathBuf::from("."));
            scaffold_project(&target, &args, false)
        }
    }
}

fn print_help() {
    println!(
        "\
guirs {VERSION} — project setup CLI for GUIRS

USAGE:
    guirs <COMMAND> [OPTIONS]

COMMANDS:
    new <name>       Create a new GUIRS project in a new directory
    init [name]      Initialize a GUIRS project in the current directory
    templates        List available starter templates
    doctor           Check Rust toolchain and optional dev tools
    version          Print CLI version
    help             Print this help message

OPTIONS (for `new` / `init`):
    -t, --template <name>   Template: counter, desktop, hot-reload (default: counter)
    -d, --dir <path>        Override target directory
        --gpu               Enable optional `gpu` (wgpu) feature
        --svg               Enable optional `svg` (resvg) feature
        --i18n              Enable optional `i18n` (Fluent) feature
    -f, --force             Overwrite existing files if present"
    );
}

fn scaffold_project(target: &Path, args: &NewArgs, create_root: bool) -> Result<(), String> {
    if create_root && target.exists() && !args.force {
        return Err(format!(
            "directory `{}` already exists (use --force to overwrite)",
            target.display()
        ));
    }
    let cargo_path = target.join("Cargo.toml");
    if !args.force && cargo_path.exists() {
        return Err(format!(
            "`{}` already exists (use --force to overwrite)",
            cargo_path.display()
        ));
    }

    let src_dir = target.join("src");
    fs::create_dir_all(&src_dir)
        .map_err(|e| format!("failed to create `{}`: {e}", src_dir.display()))?;

    let features = selected_features(args);
    let cargo_toml = render_cargo_toml(&args.name, args.template, &features);
    write_file(&cargo_path, &cargo_toml)?;
    write_file(&target.join(".gitignore"), "/target\n")?;
    write_file(
        &target.join("README.md"),
        &render_readme(&args.name, args.template),
    )?;

    match args.template {
        Template::Counter => {
            write_file(&src_dir.join("main.rs"), &render_counter_main(&args.name))?;
        }
        Template::Desktop => {
            write_file(&src_dir.join("main.rs"), &render_desktop_main(&args.name))?;
        }
        Template::HotReload => {
            write_file(&src_dir.join("lib.rs"), &render_reload_lib(&args.name))?;
            write_file(&src_dir.join("main.rs"), &render_reload_main(&args.name))?;
        }
    }

    println!(
        "Created `{}` using template `{}` in `{}`.",
        args.name,
        args.template.as_str(),
        target.display()
    );
    if create_root {
        println!("\nNext steps:");
        println!("  cd {}", target.display());
    }
    if args.template == Template::HotReload {
        println!("  cargo run --features reload");
        println!("  # In another terminal, rebuild after editing src/lib.rs:");
        println!("  cargo build --lib");
    } else {
        println!("  cargo run");
    }
    Ok(())
}

fn selected_features(args: &NewArgs) -> Vec<&'static str> {
    let mut features = Vec::new();
    if args.gpu {
        features.push("gpu");
    }
    if args.svg {
        features.push("svg");
    }
    if args.i18n {
        features.push("i18n");
    }
    features
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|e| format!("failed to write `{}`: {e}", path.display()))
}

fn render_cargo_toml(name: &str, template: Template, features: &[&str]) -> String {
    let guirs_dep = if features.is_empty() {
        "guirs = { git = \"https://github.com/rust-nation/guirs.git\" }".to_owned()
    } else {
        let joined = features
            .iter()
            .map(|f| format!("\"{f}\""))
            .collect::<Vec<_>>()
            .join(", ");
        format!("guirs = {{ git = \"https://github.com/rust-nation/guirs.git\", features = [{joined}] }}")
    };

    if template == Template::HotReload {
        let lib_name = format!("{}_ui", name.replace('-', "_"));
        format!(
            "[package]
name = \"{name}\"
version = \"0.1.0\"
edition = \"2024\"
rust-version = \"1.89\"

[lib]
name = \"{lib_name}\"
crate-type = [\"rlib\", \"dylib\"]

[[bin]]
name = \"{name}\"
path = \"src/main.rs\"

[features]
default = []
reload = [\"dep:hot-lib-reloader\"]

[dependencies]
{guirs_dep}
hot-lib-reloader = {{ version = \"0.8\", optional = true }}
"
        )
    } else {
        format!(
            "[package]
name = \"{name}\"
version = \"0.1.0\"
edition = \"2024\"
rust-version = \"1.89\"

[dependencies]
{guirs_dep}
"
        )
    }
}

fn render_readme(name: &str, template: Template) -> String {
    let run_hint = if template == Template::HotReload {
        "```sh\ncargo run --features reload\n```\n\nRebuild the UI library in another terminal after editing `src/lib.rs`:\n\n```sh\ncargo build --lib\n```\n"
    } else {
        "```sh\ncargo run\n```\n"
    };
    format!("# {name}\n\nScaffolded with `guirs-cli` using the `{}` template.\n\n## Run\n\n{run_hint}", template.as_str())
}

fn render_counter_main(name: &str) -> String {
    format!(
        "use guirs::{{App, Options, Ui}};

#[derive(Default)]
struct Counter {{
    count: u32,
    name: String,
}}

impl App for Counter {{
    fn ui(&mut self, ui: &mut Ui<'_>) {{
        ui.column().w_fill().p(24).gap(12).children(|ui| {{
            ui.heading(\"{name}\");
            ui.text(format_args!(\"Clicked {{}} times\", self.count));
            if ui.button(\"Click\").primary().clicked() {{
                self.count += 1;
            }}
            ui.text_input(&mut self.name).placeholder(\"Your name\").w(240);
            ui.progress((f64::from(self.count) / 10.0).min(1.0)).w(240);
        }});
    }}
}}

fn main() -> Result<(), guirs::Error> {{
    guirs::run(Options::new(\"{name}\").size(480, 320), Counter::default())
}}
"
    )
}

fn render_desktop_main(name: &str) -> String {
    format!(
        "use guirs::{{App, Options, Ui}};

struct DesktopApp {{
    page: usize,
    notes: String,
}}

impl Default for DesktopApp {{
    fn default() -> Self {{
        Self {{
            page: 0,
            notes: String::from(\"Welcome to {name}.\"),
        }}
    }}
}}

impl App for DesktopApp {{
    fn ui(&mut self, ui: &mut Ui<'_>) {{
        let theme = ui.theme();
        ui.column().w_fill().h_fill().children(|ui| {{
            ui.title_bar(\"{name}\")
                .menu_button(true)
                .pin_button(true)
                .fullscreen_button(true)
                .show();

            ui.row().w_fill().flex_1().children(|ui| {{
                ui.column()
                    .w(200)
                    .h_fill()
                    .p(12)
                    .gap(4)
                    .bg(theme.surface)
                    .border_r(1.0, theme.border)
                    .children(|ui| {{
                        for (idx, label) in [\"Overview\", \"Editor\", \"Settings\"].into_iter().enumerate() {{
                            if ui.sidebar_item(label, self.page == idx).clicked() {{
                                self.page = idx;
                            }}
                        }}
                    }});

                ui.column().flex_1().h_fill().p(24).gap(12).children(|ui| {{
                    match self.page {{
                        0 => {{
                            ui.heading(\"Overview\");
                            ui.text(\"Custom borderless desktop window with drag, Snap Layouts, pin, and fullscreen.\").muted();
                        }}
                        1 => {{
                            ui.heading(\"Editor\");
                            ui.text_input(&mut self.notes).w_fill();
                        }}
                        _ => {{
                            ui.heading(\"Settings\");
                            if ui
                                .button(if ui.window_resizable() {{ \"Lock Size\" }} else {{ \"Unlock Size\" }})
                                .outline()
                                .clicked()
                            {{
                                ui.set_window_resizable(!ui.window_resizable());
                            }}
                        }}
                    }}
                }});
            }});
        }});
    }}
}}

fn main() -> Result<(), guirs::Error> {{
    let options = Options::new(\"{name}\")
        .size(920, 600)
        .min_size(520, 360)
        .decorations(false);
    guirs::run(options, DesktopApp::default())
}}
"
    )
}

fn render_reload_lib(name: &str) -> String {
    format!(
        "use guirs::Ui;

#[derive(Default)]
pub struct AppState {{
    pub count: u32,
}}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub fn render_ui(ui: &mut Ui<'_>, state: &mut AppState) {{
    ui.column().w_fill().p(24).gap(12).children(|ui| {{
        ui.heading(\"{name} (hot reload)\");
        ui.text(format_args!(\"Count: {{}}\", state.count));
        if ui.button(\"Increment\").primary().clicked() {{
            state.count += 1;
        }}
    }});
}}
"
    )
}

fn render_reload_main(name: &str) -> String {
    let lib_name = format!("{}_ui", name.replace('-', "_"));
    format!(
        "use guirs::{{App, Options, Ui}};
use {lib_name}::AppState;

#[cfg(feature = \"reload\")]
#[allow(unsafe_code)]
#[hot_lib_reloader::hot_module(
    dylib = \"{lib_name}\",
    lib_dir = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/target/debug\")
)]
mod hot_lib {{
    use guirs::Ui;
    pub use {lib_name}::AppState;
    hot_functions_from_file!(\"src/lib.rs\");

    #[lib_change_subscription]
    pub fn subscribe() -> hot_lib_reloader::LibReloadObserver {{}}
}}

struct Host {{
    state: AppState,
    #[cfg(feature = \"reload\")]
    pending: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(feature = \"reload\")]
    cleared_tx: std::sync::mpsc::Sender<()>,
    #[cfg(feature = \"reload\")]
    waker_slot: std::sync::Arc<std::sync::OnceLock<guirs::Waker>>,
}}

impl Host {{
    fn new() -> Self {{
        #[cfg(feature = \"reload\")]
        let (cleared_tx, rx) = std::sync::mpsc::channel();
        #[cfg(feature = \"reload\")]
        let pending = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        #[cfg(feature = \"reload\")]
        let waker_slot: std::sync::Arc<std::sync::OnceLock<guirs::Waker>> =
            std::sync::Arc::new(std::sync::OnceLock::new());

        #[cfg(feature = \"reload\")]
        {{
            let p = pending.clone();
            let w = waker_slot.clone();
            std::thread::spawn(move || {{
                let observer = hot_lib::subscribe();
                loop {{
                    let block = observer.wait_for_about_to_reload();
                    p.store(true, std::sync::atomic::Ordering::Release);
                    if let Some(waker) = w.get() {{
                        waker.wake();
                    }}
                    let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
                    p.store(false, std::sync::atomic::Ordering::Release);
                    drop(block);
                    observer.wait_for_reload();
                    if let Some(waker) = w.get() {{
                        waker.wake();
                    }}
                }}
            }});
        }}

        Self {{
            state: AppState::default(),
            #[cfg(feature = \"reload\")]
            pending,
            #[cfg(feature = \"reload\")]
            cleared_tx,
            #[cfg(feature = \"reload\")]
            waker_slot,
        }}
    }}
}}

impl App for Host {{
    fn ui(&mut self, ui: &mut Ui<'_>) {{
        #[cfg(feature = \"reload\")]
        {{
            let _ = self.waker_slot.get_or_init(|| ui.waker());
            if self.pending.load(std::sync::atomic::Ordering::Acquire) {{
                ui.clear_dynamic_state();
                let _ = self.cleared_tx.send(());
            }}
            hot_lib::render_ui(ui, &mut self.state);
        }}
        #[cfg(not(feature = \"reload\"))]
        {lib_name}::render_ui(ui, &mut self.state);
    }}
}}

fn main() -> Result<(), guirs::Error> {{
    guirs::run(Options::new(\"{name}\").size(640, 400), Host::new())
}}
"
    )
}

fn run_doctor() -> Result<(), String> {
    println!("GUIRS environment check:\n");
    println!("  os:      {}", env::consts::OS);
    println!("  arch:    {}", env::consts::ARCH);
    print_tool("rustc", &["--version"]);
    print_tool("cargo", &["--version"]);
    print_tool("git", &["--version"]);
    print_tool("cargo-watch", &["watch", "--version"]);
    Ok(())
}

fn print_tool(name: &str, args: &[&str]) {
    let bin = if name == "cargo-watch" { "cargo" } else { name };
    match Command::new(bin).args(args).output() {
        Ok(out) if out.status.success() => {
            let line = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("ok")
                .trim()
                .to_owned();
            println!("  {name:12} ok ({line})");
        }
        _ => {
            println!("  {name:12} not found");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn parses_new_with_template_and_features() {
        let cmd = parse_args(&s(&[
            "new",
            "my-app",
            "--template",
            "desktop",
            "--gpu",
            "--svg",
            "--i18n",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            CliCommand::New(NewArgs {
                name: "my-app".to_owned(),
                dir: None,
                template: Template::Desktop,
                gpu: true,
                svg: true,
                i18n: true,
                force: false,
            })
        );
    }

    #[test]
    fn rejects_invalid_package_name() {
        assert!(validate_package_name("").is_err());
        assert!(validate_package_name("123app").is_err());
        assert!(validate_package_name("my app").is_err());
        assert!(validate_package_name("my_app-1").is_ok());
    }

    #[test]
    fn scaffolds_all_templates_and_prevents_overwrite_without_force() {
        let base = env::temp_dir().join(format!("guirs_cli_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        for template in [Template::Counter, Template::Desktop, Template::HotReload] {
            let dir = base.join(template.as_str());
            let args = NewArgs {
                name: "demo-app".to_owned(),
                dir: Some(dir.clone()),
                template,
                gpu: true,
                svg: false,
                i18n: false,
                force: false,
            };
            scaffold_project(&dir, &args, true).unwrap();
            assert!(dir.join("Cargo.toml").exists());
            assert!(dir.join("src/main.rs").exists());
            assert!(dir.join(".gitignore").exists());
            assert!(dir.join("README.md").exists());
            let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
            assert!(cargo.contains("features = [\"gpu\"]"));
            if template == Template::HotReload {
                assert!(dir.join("src/lib.rs").exists());
                assert!(cargo.contains("hot-lib-reloader"));
            }
            // Fails without --force
            assert!(scaffold_project(&dir, &args, true).is_err());
        }

        let _ = fs::remove_dir_all(&base);
    }
}
