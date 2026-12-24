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

const BACKENDS: &[&str] = &["systemd", "sysvinit", "openrc", "runit", "s6"];

fn detect_init_from(
    proc1_comm: &str,
    run_systemd: bool,
    run_sysvinit: bool,
    run_openrc: bool,
    run_runit: bool,
    run_s6: bool,
) -> &'static str {
    let comm = proc1_comm.trim();
    if comm == "systemd" || run_systemd {
        "systemd"
    } else if comm == "init" || run_sysvinit {
        "sysvinit"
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
        ("systemd", "start" | "stop" | "restart" | "reload" | "status" | "enable" | "disable") => {
            Ok(format!("systemctl {action} {service}"))
        }
        ("sysvinit", "start" | "stop" | "restart" | "reload" | "status") => {
            Ok(format!("service {service} {action}"))
        }
        ("sysvinit", "enable") => Ok(format!("update-rc.d {service} enable")),
        ("sysvinit", "disable") => Ok(format!("update-rc.d {service} disable")),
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
                Path::new("/etc/init.d").is_dir(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_systemd_comm_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            detect_init_from("systemd", false, false, false, false, false),
            "systemd"
        );
    }

    #[test]
    fn detect_sysvinit_comm_and_marker_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            detect_init_from("init", false, false, false, false, false),
            "sysvinit"
        );
        assert_eq!(
            detect_init_from("custom", false, true, false, false, false),
            "sysvinit"
        );
    }

    #[test]
    fn detect_openrc_runit_s6_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            detect_init_from("openrc-init", false, false, false, false, false),
            "openrc"
        );
        assert_eq!(
            detect_init_from("runsvdir", false, false, false, false, false),
            "runit"
        );
        assert_eq!(
            detect_init_from("s6-svscan", false, false, false, false, false),
            "s6"
        );
    }

    #[test]
    fn detect_unknown_fallback_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            detect_init_from("myinit", false, false, false, false, false),
            "unknown"
        );
    }

    #[test]
    fn service_cmd_sysvinit_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            service_command("sysvinit", "start", "cron").unwrap(),
            "service cron start"
        );
        assert_eq!(
            service_command("sysvinit", "restart", "cron").unwrap(),
            "service cron restart"
        );
        assert_eq!(
            service_command("sysvinit", "enable", "cron").unwrap(),
            "update-rc.d cron enable"
        );
        assert_eq!(
            service_command("sysvinit", "disable", "cron").unwrap(),
            "update-rc.d cron disable"
        );
    }

    #[test]
    fn service_cmd_existing_backends_unchanged_aaa() {
        // Arrange / Act / Assert
        assert_eq!(
            service_command("systemd", "enable", "cron").unwrap(),
            "systemctl enable cron"
        );
        assert_eq!(
            service_command("runit", "stop", "cron").unwrap(),
            "sv down cron"
        );
    }

    #[test]
    fn service_cmd_rejects_bad_input_aaa() {
        // Arrange / Act / Assert
        assert!(service_command("sysvinit", "start", "bad name").is_err());
        assert!(service_command("sysvinit", "frobnicate", "cron").is_err());
        assert!(service_command("upstart", "start", "cron").is_err());
    }

    #[test]
    fn list_backends_includes_sysvinit_aaa() {
        // Arrange / Act / Assert
        assert!(BACKENDS.contains(&"sysvinit"));
        assert_eq!(BACKENDS.len(), 5);
    }
}
