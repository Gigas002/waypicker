//! The [`PixelSource`] over KWin's ScreenShot2 (`waycapture-kwin`), on KDE.

use waycapture_core::{
    EmbeddedRegion, Frame, LogicalRegion, OutputInfo, Position, Region, Size, Transform,
};
use waycapture_kwin::{KWin, Shot, Target};
use waypicker_core::{Color, PixelSource};

use crate::Error;
use crate::wayland::first_pixel;

#[cfg(test)]
mod tests;

/// Reads pixels through KWin, the outputs listed over Wayland.
#[derive(Debug)]
pub struct KWinSource {
    kwin: KWin,
    outputs: Vec<OutputInfo>,
}

impl KWinSource {
    /// KWin on the session bus, the outputs from the compositor of `WAYLAND_DISPLAY`.
    ///
    /// # Errors
    ///
    /// When either can't be reached.
    pub fn connect() -> Result<Self, Error> {
        let conn = waycapture_wayland::connect(None).map_err(waycapture_wayland::Error::from)?;
        Ok(Self::new(
            KWin::connect()?,
            waycapture_wayland::list_outputs(&conn)?
                .into_iter()
                .map(|output| output.info)
                .collect(),
        ))
    }

    /// Reads through `kwin`, with these outputs (a test KWin's, for one).
    pub fn new(kwin: KWin, outputs: Vec<OutputInfo>) -> Self {
        Self { kwin, outputs }
    }
}

/// The output that has `point`, and what to ask KWin for: that whole output. KWin blurs
/// behind translucent windows from what it captures, so a small area under one comes back
/// in other colors than the screen shows; the output's own image is what is on screen.
pub(crate) fn request(
    point: Position,
    outputs: &[OutputInfo],
) -> Result<(&OutputInfo, Target), Error> {
    let at = LogicalRegion {
        inner: Region {
            position: point,
            size: Size {
                width: 1,
                height: 1,
            },
        },
    };
    let output = outputs
        .iter()
        .find(|output| EmbeddedRegion::new(at, output.logical_region).is_some())
        .ok_or(Error::NoOutputAt(point))?;
    Ok((output, Target::Screen(output.name.clone())))
}

/// The byte offset in `shot` (an image of `output` at its own resolution) of the top-left
/// physical pixel of the logical pixel `point`.
pub(crate) fn offset(point: Position, output: &OutputInfo, shot: &Shot) -> Option<usize> {
    let region = output.logical_region.inner;
    let physical = |at: i32, from: i32, logical: u32, pixels: u32| {
        let at = u64::try_from(i64::from(at) - i64::from(from)).ok()?;
        let pixel = at * u64::from(pixels) / u64::from(logical.max(1));
        (pixel < u64::from(pixels)).then_some(usize::try_from(pixel).ok()?)
    };
    let x = physical(
        point.x,
        region.position.x,
        region.size.width,
        shot.size.width,
    )?;
    let y = physical(
        point.y,
        region.position.y,
        region.size.height,
        shot.size.height,
    )?;
    Some(y * shot.stride + x * 4)
}

impl PixelSource for KWinSource {
    type Error = Error;

    /// The logical pixel at `point`, at the output's resolution: the top-left physical
    /// pixel of it.
    fn pixel(&mut self, point: Position) -> Result<Color, Error> {
        let (output, target) = request(point, &self.outputs)?;
        let shot = self.kwin.capture(&target, false)?;
        let at = offset(point, output, &shot).ok_or(Error::Empty(point))?;
        let bytes = shot.data.get(at..at + 4).ok_or(Error::Empty(point))?;
        // Only this pixel is converted, not the whole output.
        let pixel = Frame {
            format: shot.format,
            size: Size {
                width: 1,
                height: 1,
            },
            stride: 4,
            transform: Transform::Normal,
            logical_region: LogicalRegion::default(),
            crop: None,
            data: bytes.to_vec(),
        }
        .into_pixels()
        .map_err(waycapture_wayland::Error::from)?;
        first_pixel(pixel.color, &pixel.data).ok_or(Error::Empty(point))
    }
}
