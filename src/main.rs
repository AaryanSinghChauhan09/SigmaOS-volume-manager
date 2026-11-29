#![forbid(unsafe_code)]
//! sigmaos-volume-manager — audio volume control for SigmaOS.
//!
//! Volume keys route through `wpctl` (WirePlumber) when available,
//! falling back to `pamix`. `launch` opens a mixer UI.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const MIXERS: &[&str] = &["pavucontrol", "pamix", "alsamixer"];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn wpctl() -> Option<PathBuf> {
    which("wpctl")
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-volume-manager <command> [args]");
    eprintln!("commands:");
    eprintln!("  up [pct]      raise volume (default 5%)");
    eprintln!("  down [pct]    lower volume (default 5%)");
    eprintln!("  mute          toggle mute");
    eprintln!("  set <pct>     set volume 0-100");
    eprintln!("  status        show current volume/mute state");
    eprintln!("  launch        open a mixer UI");
    eprintln!("  list          show available backends");
    exit(2);
}

fn pct_arg(args: &[String], i: usize, default: &str) -> String {
    args.get(i).cloned().unwrap_or_else(|| default.to_string())
}

fn run(cmdline: &[String]) -> i32 {
    let Some(prog) = cmdline.first() else { return 2 };
    let Some(path) = which(prog) else {
        eprintln!("sigmaos-volume-manager: {prog} not found");
        return 1;
    };
    match Command::new(&path).args(&cmdline[1..]).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("sigmaos-volume-manager: failed to run {prog}: {e}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "up" | "down" => {
            let pct = pct_arg(&args, 1, "5");
            if wpctl().is_some() {
                let sign = if args[0] == "up" { "+" } else { "-" };
                run(&["wpctl".into(), "set-volume".into(), format!("{sign}{pct}%")])
            } else {
                eprintln!("sigmaos-volume-manager: wpctl not found");
                1
            }
        }
        "mute" => {
            if wpctl().is_some() {
                run(&["wpctl".into(), "set-mute".into(), "toggle".into()])
            } else {
                eprintln!("sigmaos-volume-manager: wpctl not found");
                1
            }
        }
        "set" => {
            let pct = pct_arg(&args, 1, "50");
            if wpctl().is_some() {
                run(&["wpctl".into(), "set-volume".into(), format!("{pct}%")])
            } else {
                eprintln!("sigmaos-volume-manager: wpctl not found");
                1
            }
        }
        "status" => {
            if wpctl().is_some() {
                run(&["wpctl".into(), "get-volume".into(), "@DEFAULT_AUDIO_SINK@".into()])
            } else {
                println!("wpctl not found; cannot query volume");
                1
            }
        }
        "launch" => {
            let mut launched = false;
            for m in MIXERS {
                if which(m).is_some() {
                    println!("launching {m}");
                    launched = run(&[m.to_string()]) == 0 || launched;
                    break;
                }
            }
            if !launched {
                eprintln!("sigmaos-volume-manager: no mixer UI found (install pavucontrol or pamix)");
                1
            } else {
                0
            }
        }
        "list" => {
            for m in MIXERS {
                match which(m) {
                    Some(p) => println!("  = {m} ({})", p.display()),
                    None => println!("  - {m}"),
                }
            }
            match wpctl() {
                Some(p) => println!("  = wpctl ({})", p.display()),
                None => println!("  - wpctl"),
            }
            0
        }
        other => {
            eprintln!("sigmaos-volume-manager: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
