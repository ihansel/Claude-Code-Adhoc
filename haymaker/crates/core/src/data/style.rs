//! How it is drawn: the numbers behind the picture that hold for the whole
//! game. What differs from street to street (inks, light, weather) is in the
//! stage's `mood`.

use super::*;

/// The hand it is drawn in. These are built into the shaders as constants, so
/// they cost nothing to have; changing one builds the shaders again.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    /// Ink and wash. Without it everything keeps its own colours in soft light:
    /// no blacks, no washes and no outlines.
    pub comic: bool,
    /// What everything black is drawn in, in linear light.
    pub ink: [f32; 3],
    /// How heavy outlines are: round people and things, and round scenery. 0 for none.
    pub line: f32,
    pub wall_line: f32,
    /// The three strokes round a figure, as shares of `line`: the ink inside
    /// it, the light behind it, the ink outside that.
    pub strokes: [f32; 3],
    /// How bright the flats are that people are coloured in, in their shadows
    /// and in the light: steps of a palette ramp, 0 to 5.
    pub flats: [f32; 2],
    /// The four values scenery is painted in: ink, dark wash, wash, paper.
    pub values: [f32; 4],
    /// Under this value a wall is spotted black.
    pub black: f32,
    /// How much pigment gathers along the edge of a wash, how blotchy the
    /// washes are, and how much of the paper's tooth shows through.
    pub gather: f32,
    pub mottle: f32,
    pub tooth: f32,
    /// How much quieter a wall is where people stand in front of it.
    pub quiet: f32,
    /// The border of the page: how wide its paper is, and where the ink along
    /// it ends, in pixels of a page 1080 high. 0 for a picture without one.
    pub frame: [f32; 2],
    /// How bright something has to be to glow, and how much of it.
    pub glow: [f32; 2],
    /// Samples to a pixel along edges; the card may offer fewer.
    pub samples: i32,
}
impl Default for Style {
    fn default() -> Self {
        Style {
            comic: true,
            ink: [0.0060, 0.0052, 0.0090],
            line: 1.0,
            wall_line: 1.0,
            strokes: [0.62, 1.15, 1.75],
            flats: [1.95, 3.15],
            values: [0.0, 0.27, 0.46, 0.86],
            black: 0.205,
            gather: 0.22,
            mottle: 0.16,
            tooth: 0.17,
            quiet: 0.55,
            frame: [10.0, 14.3],
            glow: [1.15, 0.30],
            samples: 4,
        }
    }
}
