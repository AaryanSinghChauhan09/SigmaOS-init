// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_lists_backends_and_translates_service_commands() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-init");

    // Act
    let list = Command::new(bin)
        .arg("list-backends")
        .output()
        .expect("list");
    let sd = Command::new(bin)
        .args(["service-cmd", "systemd", "restart", "sshd"])
        .output()
        .expect("systemd");
    let orc = Command::new(bin)
        .args(["service-cmd", "openrc", "enable", "sshd"])
        .output()
        .expect("openrc");
    let runit = Command::new(bin)
        .args(["service-cmd", "runit", "start", "sshd"])
        .output()
        .expect("runit");
    let s6 = Command::new(bin)
        .args(["service-cmd", "s6", "status", "sshd"])
        .output()
        .expect("s6");
    let bad = Command::new(bin)
        .args(["service-cmd", "bogus", "start", "sshd"])
        .output()
        .expect("bad");
    let bad_svc = Command::new(bin)
        .args(["service-cmd", "systemd", "start", "../evil"])
        .output()
        .expect("bad svc");

    // Assert
    let backends = String::from_utf8_lossy(&list.stdout);
    assert!(
        backends.contains("systemd")
            && backends.contains("openrc")
            && backends.contains("runit")
            && backends.contains("s6")
    );
    assert_eq!(
        String::from_utf8_lossy(&sd.stdout).trim(),
        "systemctl restart sshd"
    );
    assert_eq!(
        String::from_utf8_lossy(&orc.stdout).trim(),
        "rc-update add sshd default"
    );
    assert_eq!(String::from_utf8_lossy(&runit.stdout).trim(), "sv up sshd");
    assert_eq!(
        String::from_utf8_lossy(&s6.stdout).trim(),
        "s6-svstat /run/service/sshd"
    );
    assert!(!bad.status.success());
    assert!(!bad_svc.status.success());
}
