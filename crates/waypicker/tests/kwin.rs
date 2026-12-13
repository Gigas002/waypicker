//! End-to-end tests of the `waypicker` binary built with `kwin` on a private headless KWin
//! (`waycapture_kwin::testing`): it has no ext-image-copy-capture, so waypicker reads
//! through ScreenShot2. Never touches the desktop session.
#![cfg(feature = "kwin")]

use waycapture_kwin::kwin_or_skip;

#[test]
fn prints_the_color_of_kwin_s_empty_screen() {
    let kwin = kwin_or_skip!();
    // A headless KWin with no window shows black.
    let out = kwin
        .command(env!("CARGO_BIN_EXE_waypicker"))
        .args(["-f", "hex", "640,360"])
        .output()
        .expect("run waypicker");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "#000000\n");
}

/// Regression: on KWin a point off every output printed KWin's transparent black
/// (`#000000`) and exited 0, where other compositors fail with exit code 1.
#[test]
fn a_point_off_every_output_fails_with_exit_code_1_on_kwin() {
    let kwin = kwin_or_skip!();
    let out = kwin
        .command(env!("CARGO_BIN_EXE_waypicker"))
        .args(["-f", "hex", "5000,5000"])
        .output()
        .expect("run waypicker");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "no output has the point (5000, 5000)\n"
    );
}
