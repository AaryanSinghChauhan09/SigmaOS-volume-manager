// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS volume manager CLI

use std::path::PathBuf;
use std::process::exit;
use volume_manager::{Volume, VolumeManager, VolumeType};

fn state_path() -> PathBuf {
    VolumeManager::state_path()
}

fn load() -> VolumeManager {
    let path = state_path();
    if path.exists() {
        if let Ok(m) = VolumeManager::load_from(&path) {
            return m;
        }
    }
    VolumeManager::new()
}

fn save(m: &VolumeManager) -> Result<(), String> {
    m.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-volume-manager <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <id> <name> <type> <device>");
    eprintln!("  remove <id>");
    eprintln!("  list");
    eprintln!("  get <id>");
    eprintln!("  mount <id> <path>");
    eprintln!("  unmount <id>");
    eprintln!("  set-size <id> <bytes>");
    eprintln!("  set-used <id> <bytes>");
    eprintln!("  path");
    exit(2);
}

fn parse_volume_type(s: &str) -> VolumeType {
    match s.to_lowercase().as_str() {
        "physical" => VolumeType::Physical,
        "logical" => VolumeType::Logical,
        "encrypted" => VolumeType::Encrypted,
        "network" => VolumeType::Network,
        "loop" => VolumeType::Loop,
        "snapshot" => VolumeType::Snapshot,
        _ => VolumeType::Physical,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigmaos-volume-manager add <id> <name> <type> <device>".into(),
                    );
                }
                let v = Volume::new(&args[1], &args[2], parse_volume_type(&args[3]), &args[4]);
                mgr.add_volume(v).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added volume '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-volume-manager remove <id>".into());
                }
                mgr.remove_volume(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed volume '{}'", args[1]);
            }
            "list" => {
                for v in mgr.list_volumes() {
                    println!("{} — {} ({:?}) — {}", v.id, v.name, v.kind, v.device);
                }
                println!("count: {}", mgr.volume_count());
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-volume-manager get <id>".into());
                }
                match mgr.get_volume(&args[1]) {
                    Some(v) => {
                        println!("id: {}", v.id);
                        println!("name: {}", v.name);
                        println!("type: {:?}", v.kind);
                        println!("state: {:?}", v.state);
                        println!("device: {}", v.device);
                        println!("mount_point: {:?}", v.mount_point);
                        println!("fs_type: {:?}", v.fs_type);
                        println!("size: {} bytes", v.size_bytes);
                        println!("used: {} bytes ({:.1}%)", v.used_bytes, v.usage_percent());
                    }
                    None => return Err(format!("volume '{}' not found", args[1])),
                }
            }
            "mount" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-volume-manager mount <id> <path>".into());
                }
                mgr.mount(&args[1], PathBuf::from(&args[2]))
                    .map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("mounted '{}' to '{}'", args[1], args[2]);
            }
            "unmount" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-volume-manager unmount <id>".into());
                }
                mgr.unmount(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("unmounted '{}'", args[1]);
            }
            "set-size" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-volume-manager set-size <id> <bytes>".into());
                }
                let bytes: u64 = args[2]
                    .parse()
                    .map_err(|_| "invalid byte count".to_string())?;
                mgr.set_size(&args[1], bytes).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("set size of '{}' to {} bytes", args[1], bytes);
            }
            "set-used" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-volume-manager set-used <id> <bytes>".into());
                }
                let bytes: u64 = args[2]
                    .parse()
                    .map_err(|_| "invalid byte count".to_string())?;
                mgr.set_used(&args[1], bytes).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("set used of '{}' to {} bytes", args[1], bytes);
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-volume-manager: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
