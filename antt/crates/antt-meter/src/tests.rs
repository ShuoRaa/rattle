// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Tests that stay where a correction is taken out of `lib.rs`, so that they can show its fault.

use super::opened;
use std::time::Duration;

#[test]
fn a_group_still_limits_memory_without_readable_statistics() {
    let root = std::env::temp_dir().join(format!("antt-meter-stat-{}", std::process::id()));
    std::fs::create_dir(&root).expect("a folder");
    std::fs::write(root.join("memory.max"), "1000\n").expect("written");
    std::fs::write(root.join("memory.current"), "900\n").expect("written");
    let left = |least| opened("0::/\n", &root)[0].leaves(least, Duration::ZERO);
    let missing = (left(700), left(50));
    // A directory opens on Linux but cannot be read as a file, even as root.
    std::fs::create_dir(root.join("memory.stat")).expect("a folder");
    let unreadable = left(700);
    std::fs::write(root.join("memory.current"), "1000\n").expect("written");
    let full = left(700);
    std::fs::remove_dir_all(&root).expect("removed");
    assert_eq!(missing, (100, 50));
    assert_eq!(unreadable, 100);
    assert_eq!(full, 0);
}
