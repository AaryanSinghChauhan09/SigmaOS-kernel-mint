// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_exits_zero_and_prints_sigmaos_identity() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-kernel-mint");

    // Act
    let out = Command::new(bin).output().expect("spawn");

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("SigmaOS"), "stdout={stdout}");
}
