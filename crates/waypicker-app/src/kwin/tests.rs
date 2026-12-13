use super::*;
use waycapture_core::PixelFormat;

fn output(name: &str, x: i32, y: i32, width: u32, height: u32) -> OutputInfo {
    OutputInfo {
        name: name.to_string(),
        logical_region: LogicalRegion {
            inner: Region {
                position: Position { x, y },
                size: Size { width, height },
            },
        },
        ..OutputInfo::default()
    }
}

fn shot(width: u32, height: u32, stride: usize) -> Shot {
    Shot {
        format: PixelFormat::Argb8888,
        size: Size { width, height },
        stride,
        scale: 1.0,
        data: Vec::new(),
    }
}

/// Regression: a point off every output read KWin's transparent black (`#000000`, exit 0)
/// where the Wayland path fails with "no output has the point".
#[test]
fn a_point_off_every_output_has_no_output() {
    let outputs = [output("DP-1", 0, 0, 1920, 1080)];
    let err = request(Position { x: 5000, y: 5000 }, &outputs).unwrap_err();
    assert_eq!(err.to_string(), "no output has the point (5000, 5000)");
    assert!(request(Position { x: -1, y: 0 }, &outputs).is_err());
}

/// Regression: a 1x1 area under a translucent window came back in other colors than the
/// screen shows (KWin blurs from what it captures); the whole output is asked for.
#[test]
fn the_whole_output_with_the_point_is_captured() {
    let outputs = [
        output("DP-1", 0, 0, 1920, 1080),
        output("HDMI-A-1", 1920, 0, 1280, 720),
    ];
    let (found, target) = request(Position { x: 2000, y: 10 }, &outputs).unwrap();
    assert_eq!(found.name, "HDMI-A-1");
    assert_eq!(target, Target::Screen("HDMI-A-1".to_string()));
}

#[test]
fn the_offset_is_the_point_s_top_left_physical_pixel() {
    let second = output("HDMI-A-1", 1920, 0, 1280, 720);
    // Scale 1: the logical pixel is the physical one.
    let one = shot(1280, 720, 1280 * 4);
    assert_eq!(
        offset(Position { x: 1920 + 10, y: 2 }, &second, &one),
        Some(2 * 1280 * 4 + 10 * 4)
    );
    // Scale 2 with a padded stride: the logical pixel (10, 2) starts at (20, 4).
    let two = shot(2560, 1440, 2560 * 4 + 64);
    assert_eq!(
        offset(Position { x: 1920 + 10, y: 2 }, &second, &two),
        Some(4 * (2560 * 4 + 64) + 20 * 4)
    );
    // The last logical pixel stays inside the image.
    assert_eq!(
        offset(
            Position {
                x: 1920 + 1279,
                y: 719
            },
            &second,
            &one
        ),
        Some(719 * 1280 * 4 + 1279 * 4)
    );
    assert_eq!(offset(Position { x: 0, y: 0 }, &second, &one), None);
}
