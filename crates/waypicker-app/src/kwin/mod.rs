//! The [`PixelSource`] over KWin's ScreenShot2 (`waycapture-kwin`), on KDE.

use waycapture_core::{EmbeddedRegion, LogicalRegion, OutputInfo, Position, Region, Size};
use waycapture_kwin::{KWin, Target};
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

/// The area of the logical pixel `point`, when an output has it.
pub(crate) fn area(point: Position, outputs: &[OutputInfo]) -> Result<Region, Error> {
    let at = LogicalRegion {
        inner: Region {
            position: point,
            size: Size {
                width: 1,
                height: 1,
            },
        },
    };
    if outputs
        .iter()
        .any(|output| EmbeddedRegion::new(at, output.logical_region).is_some())
    {
        Ok(at.inner)
    } else {
        Err(Error::NoOutputAt(point))
    }
}

impl PixelSource for KWinSource {
    type Error = Error;

    /// The logical pixel at `point`, at the output's resolution: the top-left physical
    /// pixel of it.
    fn pixel(&mut self, point: Position) -> Result<Color, Error> {
        let region = area(point, &self.outputs)?;
        let pixels = self
            .kwin
            .capture(&Target::Area(region), false)?
            .into_frame(LogicalRegion { inner: region })
            .into_pixels()
            .map_err(waycapture_wayland::Error::from)?;
        first_pixel(pixels.color, &pixels.data).ok_or(Error::Empty(point))
    }
}
