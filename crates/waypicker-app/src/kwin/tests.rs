use super::*;

fn output(x: i32, y: i32, width: u32, height: u32) -> OutputInfo {
    OutputInfo {
        logical_region: LogicalRegion {
            inner: Region {
                position: Position { x, y },
                size: Size { width, height },
            },
        },
        ..OutputInfo::default()
    }
}

/// Regression: a point off every output read KWin's transparent black (`#000000`, exit 0)
/// where the Wayland path fails with "no output has the point".
#[test]
fn a_point_off_every_output_has_no_output() {
    let outputs = [output(0, 0, 1920, 1080)];
    let err = area(Position { x: 5000, y: 5000 }, &outputs).unwrap_err();
    assert_eq!(err.to_string(), "no output has the point (5000, 5000)");
    assert!(area(Position { x: -1, y: 0 }, &outputs).is_err());
    assert!(area(Position { x: 1919, y: 1079 }, &outputs).is_ok());
}
