//! SigmaOS-theme-y — Mint-Y theme CLI.
//!
//! Commands:
//!   variants                          list variants + accents
//!   show <variant> <light|dark> [--name N] [--radius N] [--opacity F]
//!        [--font F] [--size N]        theme summary
//!   gtk <variant> <light|dark> [...]  emit GTK3 CSS
//!   waybar <variant> <light|dark>     emit waybar "colors" JSON block

use sigmaos_theme_y::{MintYVariant, Mode, ThemeConfig};
use std::process::ExitCode;

fn parse_variant(s: &str) -> Option<MintYVariant> {
    Some(match s.to_lowercase().as_str() {
        "aqua" => MintYVariant::Aqua,
        "blue" => MintYVariant::Blue,
        "green" => MintYVariant::Green,
        "grey" | "gray" => MintYVariant::Grey,
        "orange" => MintYVariant::Orange,
        "pink" => MintYVariant::Pink,
        "red" => MintYVariant::Red,
        "teal" => MintYVariant::Teal,
        _ => return None,
    })
}

fn parse_mode(s: &str) -> Option<Mode> {
    match s.to_lowercase().as_str() {
        "light" => Some(Mode::Light),
        "dark" => Some(Mode::Dark),
        _ => None,
    }
}

fn build(args: &[String]) -> Result<ThemeConfig, String> {
    let variant = args
        .first()
        .and_then(|s| parse_variant(s))
        .ok_or("bad variant")?;
    let mode = args
        .get(1)
        .and_then(|s| parse_mode(s))
        .ok_or("bad mode (light|dark)")?;
    let mut t = ThemeConfig::new("custom", variant, mode).map_err(|e| e.to_string())?;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--name" => {
                if let Some(v) = args.get(i + 1) {
                    t.name = v.clone();
                }
                i += 2;
            }
            "--radius" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t.border_radius = v;
                }
                i += 2;
            }
            "--opacity" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t = t.with_opacity(v).map_err(|e| e.to_string())?;
                }
                i += 2;
            }
            "--font" => {
                if let Some(v) = args.get(i + 1) {
                    t.font_family = v.clone();
                }
                i += 2;
            }
            "--size" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t.font_size = v;
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    Ok(t)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: theme-y variants | show|gtk|waybar <variant> <light|dark> [opts]");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    match args[0].as_str() {
        "variants" => {
            for v in [
                MintYVariant::Aqua,
                MintYVariant::Blue,
                MintYVariant::Green,
                MintYVariant::Grey,
                MintYVariant::Orange,
                MintYVariant::Pink,
                MintYVariant::Red,
                MintYVariant::Teal,
            ] {
                println!(
                    "{:<8} {}  icons={}",
                    v.name(),
                    v.accent().to_hex(),
                    v.icon_theme()
                );
            }
            ExitCode::SUCCESS
        }
        "show" | "gtk" | "waybar" => match build(&args[1..]) {
            Ok(t) => {
                match args[0].as_str() {
                    "show" => {
                        println!(
                            "name={} variant={} mode={:?} radius={} font={}/{}pt opacity={}",
                            t.name,
                            t.variant.name(),
                            t.mode,
                            t.border_radius,
                            t.font_family,
                            t.font_size,
                            t.window_opacity
                        );
                        println!(
                            "bg={} fg={} accent={}",
                            t.bg().to_hex(),
                            t.fg().to_hex(),
                            t.variant.accent().to_hex()
                        );
                        println!("icons={}", t.variant.icon_theme());
                    }
                    "gtk" => print!("{}", t.to_gtk3_css()),
                    _ => print!("{}", t.to_waybar_colors()),
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
