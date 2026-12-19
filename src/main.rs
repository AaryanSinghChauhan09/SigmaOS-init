// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-init — swappable init-system detector and unified service command adapter.

use std::env;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-init <command> [args]\n\
commands:\n\
  detect                                    detect active init backend\n\
  list-backends                             list supported swappable init backends\n\
  service-cmd <backend> <action> <service>  print backend-specific service command";

const BACKENDS: &[&str] = &["systemd", "openrc", "runit", "s6"];

fn detect_init_from(
    proc1_comm: &str,
    run_systemd: bool,
    run_openrc: bool,
    run_runit: bool,
    run_s6: bool,
) -> &'static str {
    let comm = proc1_comm.trim();
    if comm == "systemd" || run_systemd {
        "systemd"
    } else if comm == "openrc-init" || run_openrc {
        "openrc"
    } else if comm == "runit" || comm == "runsvdir" || run_runit {
        "runit"
    } else if comm.starts_with("s6-svscan") || run_s6 {
        "s6"
    } else {
        "unknown"
    }
}

fn service_command(backend: &str, action: &str, service: &str) -> Result<String, String> {
    if service.trim().is_empty() || service.contains([' ', '/', '\n']) {
        return Err(format!("invalid service name '{service}'"));
    }
    match (backend, action) {
        ("systemd", "start" | "stop" | "restart" | "status" | "enable" | "disable") => {
            Ok(format!("systemctl {action} {service}"))
        }
        ("openrc", "start" | "stop" | "restart" | "status") => {
            Ok(format!("rc-service {service} {action}"))
        }
        ("openrc", "enable") => Ok(format!("rc-update add {service} default")),
        ("openrc", "disable") => Ok(format!("rc-update del {service} default")),
        ("runit", "start") => Ok(format!("sv up {service}")),
        ("runit", "stop") => Ok(format!("sv down {service}")),
        ("runit", "restart") => Ok(format!("sv restart {service}")),
        ("runit", "status") => Ok(format!("sv status {service}")),
        ("runit", "enable") => Ok(format!("ln -sf /etc/sv/{service} /var/service/{service}")),
        ("runit", "disable") => Ok(format!("rm -f /var/service/{service}")),
        ("s6", "start") => Ok(format!("s6-svc -u /run/service/{service}")),
        ("s6", "stop") => Ok(format!("s6-svc -d /run/service/{service}")),
        ("s6", "restart") => Ok(format!("s6-svc -r /run/service/{service}")),
        ("s6", "status") => Ok(format!("s6-svstat /run/service/{service}")),
        ("s6", "enable") => Ok(format!("s6-rc-update enable {service}")),
        ("s6", "disable") => Ok(format!("s6-rc-update disable {service}")),
        (b, _) if !BACKENDS.contains(&b) => Err(format!("unsupported backend '{b}'")),
        (_, a) => Err(format!("unsupported action '{a}'")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "list-backends" => {
            for b in BACKENDS {
                println!("{b}");
            }
            ExitCode::SUCCESS
        }
        "detect" => {
            let comm = std::fs::read_to_string("/proc/1/comm").unwrap_or_default();
            let backend = detect_init_from(
                &comm,
                Path::new("/run/systemd/system").exists(),
                Path::new("/run/openrc").exists(),
                Path::new("/run/runit").exists(),
                Path::new("/run/service").exists(),
            );
            println!("{backend}");
            ExitCode::SUCCESS
        }
        "service-cmd" => {
            if args.len() != 4 {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            match service_command(&args[1], &args[2], &args[3]) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-init: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("sigmaos-init: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
