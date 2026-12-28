use std::process::Command;

fn main() {
    // Compile wayland helper C library
    let status = Command::new("gcc")
        .arg("-shared")
        .arg("-fPIC")
        .arg("-o")
        .arg("libwayland_helper.so")
        .arg("wayland_helper.c")
        .arg("-lwayland-client")
        .status()
        .expect("failed to run gcc");
    assert!(status.success(), "gcc failed");
    // Place in output dir
    let out_dir = std::env::var("OUT_DIR").unwrap();
    std::fs::copy(
        "libwayland_helper.so",
        format!("{}/libwayland_helper.so", out_dir),
    )
    .ok();
}
