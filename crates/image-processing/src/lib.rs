//! Bounded PNG/JPEG/WebP decoding and deterministic contribution-grid conversion.

use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage, metadata::Orientation,
};
use pixel_core::{Level, PixelArt};
use std::{fmt, io::Cursor};

pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 16 * 1024 * 1024;
pub const MAX_IMAGE_DIMENSION: u32 = 8192;
const DECODER_BUDGET: u64 = 128 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversionError {
    UnsupportedFormat,
    FileTooLarge,
    ImageTooLarge,
    InvalidImage,
    Decode(String),
    InvalidCanvas,
    InvalidSettings,
}

impl fmt::Display for ConversionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat => write!(formatter, "Choose a PNG, JPEG or WebP image."),
            Self::FileTooLarge => write!(formatter, "Image file exceeds the 10 MiB limit."),
            Self::ImageTooLarge => write!(
                formatter,
                "Image exceeds the 16-megapixel or 8192-pixel dimension limit."
            ),
            Self::InvalidImage => write!(formatter, "Image data is empty or invalid."),
            Self::Decode(message) => write!(formatter, "Could not decode image: {message}"),
            Self::InvalidCanvas => write!(formatter, "Invalid target canvas or date mask."),
            Self::InvalidSettings => {
                write!(formatter, "Image settings are outside the supported range.")
            }
        }
    }
}

impl std::error::Error for ConversionError {}

fn decode_error(error: image::ImageError) -> ConversionError {
    if matches!(error, image::ImageError::Limits(_)) {
        ConversionError::ImageTooLarge
    } else {
        ConversionError::Decode(error.to_string())
    }
}

fn validate_dimensions(width: u32, height: u32) -> Result<(), ConversionError> {
    if width == 0 || height == 0 {
        return Err(ConversionError::InvalidImage);
    }
    if width > MAX_IMAGE_DIMENSION
        || height > MAX_IMAGE_DIMENSION
        || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS
    {
        return Err(ConversionError::ImageTooLarge);
    }
    Ok(())
}

/// Decoded source pixels are retained for interactive settings changes, so the
/// image is decoded only once and the tiny destination grid is resampled.
#[derive(Clone, Debug)]
pub struct SourceImage {
    rgba: RgbaImage,
}

impl SourceImage {
    pub fn decode(bytes: &[u8]) -> Result<Self, ConversionError> {
        if bytes.is_empty() {
            return Err(ConversionError::InvalidImage);
        }
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ConversionError::FileTooLarge);
        }
        let mut reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|error| ConversionError::Decode(error.to_string()))?;
        if !matches!(
            reader.format(),
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
        ) {
            return Err(ConversionError::UnsupportedFormat);
        }
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
        limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
        limits.max_alloc = Some(DECODER_BUDGET);
        reader.limits(limits);
        let mut decoder = reader.into_decoder().map_err(decode_error)?;
        let (width, height) = decoder.dimensions();
        validate_dimensions(width, height)?;
        if decoder.total_bytes() > DECODER_BUDGET {
            return Err(ConversionError::ImageTooLarge);
        }
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let mut decoded = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
        decoded.apply_orientation(orientation);
        Ok(Self {
            rgba: decoded.into_rgba8(),
        })
    }

    pub fn from_rgba(width: u32, height: u32, bytes: Vec<u8>) -> Result<Self, ConversionError> {
        validate_dimensions(width, height)?;
        let rgba =
            RgbaImage::from_raw(width, height, bytes).ok_or(ConversionError::InvalidImage)?;
        Ok(Self { rgba })
    }

    pub fn width(&self) -> u32 {
        self.rgba.width()
    }
    pub fn height(&self) -> u32 {
        self.rgba.height()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Contain,
    Cover,
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantization {
    Nearest,
    FloydSteinberg,
    Ordered,
    Threshold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub fit: Fit,
    pub scale_percent: u16,
    pub brightness: i16,
    pub contrast: i16,
    pub dark_is_high: bool,
    pub quantization: Quantization,
    pub dither_strength: u8,
    pub threshold: u8,
    /// Output contribution level for each of the five quantized intensity bins.
    pub mapping: [Level; 5],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fit: Fit::Contain,
            scale_percent: 100,
            brightness: 0,
            contrast: 0,
            dark_is_high: false,
            quantization: Quantization::Nearest,
            dither_strength: 100,
            threshold: 50,
            mapping: Level::ALL,
        }
    }
}

impl Settings {
    fn validate(self) -> Result<(), ConversionError> {
        if !(25..=200).contains(&self.scale_percent)
            || !(-100..=100).contains(&self.brightness)
            || !(-100..=100).contains(&self.contrast)
            || self.dither_strength > 100
            || self.threshold > 100
        {
            return Err(ConversionError::InvalidSettings);
        }
        Ok(())
    }
}

/// Resize using nearest-neighbor sampling, then grayscale, adjust tones and
/// quantize to five levels. Padding, fully transparent source pixels and
/// unavailable dates always produce an empty level and stop error diffusion.
pub fn convert(
    source: &SourceImage,
    width: usize,
    height: usize,
    mask: &[bool],
    settings: Settings,
) -> Result<PixelArt, ConversionError> {
    let art = PixelArt::new(width, height).map_err(|_| ConversionError::InvalidCanvas)?;
    if art.pixels().len() != mask.len() {
        return Err(ConversionError::InvalidCanvas);
    }
    settings.validate()?;
    let horizontal = width as f64 / f64::from(source.width());
    let vertical = height as f64 / f64::from(source.height());
    let (scale_x, scale_y) = match settings.fit {
        Fit::Contain => (horizontal.min(vertical), horizontal.min(vertical)),
        Fit::Cover => (horizontal.max(vertical), horizontal.max(vertical)),
        Fit::Stretch => (horizontal, vertical),
    };
    let scale = f64::from(settings.scale_percent) / 100.0;
    let scaled_x = scale_x * scale;
    let scaled_y = scale_y * scale;
    let mut samples = Vec::with_capacity(mask.len());
    for (i, &valid) in mask.iter().enumerate() {
        let x = i % width;
        let y = i / width;
        let sx = (x as f64 + 0.5 - width as f64 / 2.0) / scaled_x + f64::from(source.width()) / 2.0;
        let sy =
            (y as f64 + 0.5 - height as f64 / 2.0) / scaled_y + f64::from(source.height()) / 2.0;
        let sample = if valid
            && sx >= 0.0
            && sy >= 0.0
            && sx < f64::from(source.width())
            && sy < f64::from(source.height())
        {
            let [r, g, b, alpha] = source
                .rgba
                .get_pixel(sx.floor() as u32, sy.floor() as u32)
                .0;
            if alpha == 0 {
                None
            } else {
                let luminance =
                    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0;
                let intensity = if settings.dark_is_high {
                    1.0 - luminance
                } else {
                    luminance
                };
                let adjusted = ((intensity - 0.5) * (1.0 + f32::from(settings.contrast) / 100.0)
                    + 0.5
                    + f32::from(settings.brightness) / 100.0)
                    .clamp(0.0, 1.0);
                Some(adjusted * (f32::from(alpha) / 255.0))
            }
        } else {
            None
        };
        samples.push(sample);
    }
    let pixels = quantize(samples, width, height, settings);
    PixelArt::from_pixels(width, height, pixels).map_err(|_| ConversionError::InvalidCanvas)
}

fn nearest_bin(value: f32) -> usize {
    (value.clamp(0.0, 1.0) * 4.0).round() as usize
}

fn quantize(
    mut samples: Vec<Option<f32>>,
    width: usize,
    height: usize,
    settings: Settings,
) -> Vec<Level> {
    const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let strength = f32::from(settings.dither_strength) / 100.0;
    let mut output = vec![Level::Empty; samples.len()];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let Some(value) = samples[index] else {
                continue;
            };
            let value = value.clamp(0.0, 1.0);
            let bin = match settings.quantization {
                Quantization::Threshold => {
                    if value >= f32::from(settings.threshold) / 100.0 {
                        4
                    } else {
                        0
                    }
                }
                Quantization::Ordered => {
                    let offset =
                        ((f32::from(BAYER[y % 4][x % 4]) + 0.5) / 16.0 - 0.5) * 0.25 * strength;
                    nearest_bin(value + offset)
                }
                Quantization::Nearest | Quantization::FloydSteinberg => nearest_bin(value),
            };
            output[index] = settings.mapping[bin];
            if settings.quantization == Quantization::FloydSteinberg {
                let error = (value - bin as f32 / 4.0) * strength;
                for (dx, dy, numerator) in [
                    (1isize, 0usize, 7.0f32),
                    (-1, 1, 3.0),
                    (0, 1, 5.0),
                    (1, 1, 1.0),
                ] {
                    let Some(nx) = x.checked_add_signed(dx) else {
                        continue;
                    };
                    let ny = y + dy;
                    if nx < width
                        && ny < height
                        && let Some(next) = samples[ny * width + nx].as_mut()
                    {
                        *next += error * numerator / 16.0;
                    }
                }
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gray(width: u32, height: u32, intensities: &[u8]) -> SourceImage {
        SourceImage::from_rgba(
            width,
            height,
            intensities.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        )
        .unwrap()
    }

    fn stretch() -> Settings {
        Settings {
            fit: Fit::Stretch,
            ..Settings::default()
        }
    }

    #[test]
    fn decodes_png_jpeg_and_webp_from_content() {
        let source = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            3,
            2,
            image::Rgb([90, 130, 210]),
        ));
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            let mut encoded = Cursor::new(Vec::new());
            source.write_to(&mut encoded, format).unwrap();
            let decoded = SourceImage::decode(encoded.get_ref()).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (3, 2), "{format:?}");
            assert_eq!(
                convert(&decoded, 3, 2, &[true; 6], stretch())
                    .unwrap()
                    .pixels()
                    .len(),
                6
            );
        }
    }

    #[test]
    fn rejects_invalid_and_oversized_inputs() {
        assert_eq!(
            SourceImage::decode(&[]).unwrap_err(),
            ConversionError::InvalidImage
        );
        assert_eq!(
            SourceImage::decode(b"GIF89a").unwrap_err(),
            ConversionError::UnsupportedFormat
        );
        assert_eq!(
            SourceImage::decode(&vec![0; MAX_IMAGE_BYTES + 1]).unwrap_err(),
            ConversionError::FileTooLarge
        );
        assert_eq!(
            SourceImage::from_rgba(MAX_IMAGE_DIMENSION + 1, 1, Vec::new()).unwrap_err(),
            ConversionError::ImageTooLarge
        );
        assert_eq!(
            SourceImage::from_rgba(4097, 4097, Vec::new()).unwrap_err(),
            ConversionError::ImageTooLarge
        );
        assert_eq!(
            SourceImage::from_rgba(1, 1, vec![0; 3]).unwrap_err(),
            ConversionError::InvalidImage
        );
        let oversized = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            MAX_IMAGE_DIMENSION + 1,
            1,
            image::Rgb([0, 0, 0]),
        ));
        let mut encoded = Cursor::new(Vec::new());
        oversized.write_to(&mut encoded, ImageFormat::Png).unwrap();
        assert_eq!(
            SourceImage::decode(encoded.get_ref()).unwrap_err(),
            ConversionError::ImageTooLarge
        );
        let mut tiny = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(image::RgbImage::new(1, 1))
            .write_to(&mut tiny, ImageFormat::Png)
            .unwrap();
        assert!(SourceImage::decode(&tiny.get_ref()[..20]).is_err());
    }

    #[test]
    fn nearest_levels_and_threshold_are_exact() {
        let source = gray(5, 1, &[0, 64, 128, 191, 255]);
        let art = convert(&source, 5, 1, &[true; 5], stretch()).unwrap();
        assert_eq!(art.pixels(), &Level::ALL);
        let threshold = Settings {
            quantization: Quantization::Threshold,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 5, 1, &[true; 5], threshold)
                .unwrap()
                .pixels(),
            &[
                Level::Empty,
                Level::Empty,
                Level::Max,
                Level::Max,
                Level::Max
            ]
        );
        let reverse = Settings {
            dark_is_high: true,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 5, 1, &[true; 5], reverse)
                .unwrap()
                .pixels(),
            &[
                Level::Max,
                Level::High,
                Level::Medium,
                Level::Low,
                Level::Empty
            ]
        );
        let custom = Settings {
            mapping: [Level::Low; 5],
            ..stretch()
        };
        assert!(
            convert(&source, 5, 1, &[true; 5], custom)
                .unwrap()
                .pixels()
                .iter()
                .all(|&level| level == Level::Low)
        );
    }

    #[test]
    fn nearest_neighbor_fit_and_scale() {
        let source = gray(1, 1, &[255]);
        let art = convert(&source, 5, 3, &[true; 15], Settings::default()).unwrap();
        assert_eq!(
            art.pixels()
                .iter()
                .filter(|&&level| level == Level::Max)
                .count(),
            9
        );
        let cover = Settings {
            fit: Fit::Cover,
            ..Settings::default()
        };
        assert_eq!(
            convert(&source, 5, 3, &[true; 15], cover).unwrap().pixels(),
            &[Level::Max; 15]
        );
        let scaled = Settings {
            scale_percent: 50,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 5, 3, &[true; 15], scaled)
                .unwrap()
                .pixels()
                .iter()
                .filter(|&&level| level == Level::Max)
                .count(),
            3
        );
        let non_square = gray(2, 1, &[0, 255]);
        assert_eq!(
            convert(&non_square, 4, 1, &[true; 4], stretch())
                .unwrap()
                .pixels(),
            &[Level::Empty, Level::Empty, Level::Max, Level::Max]
        );
    }

    #[test]
    fn alpha_and_invalid_dates_never_generate_pixels() {
        let source = SourceImage::from_rgba(
            3,
            1,
            vec![255, 255, 255, 0, 255, 255, 255, 128, 255, 255, 255, 255],
        )
        .unwrap();
        assert_eq!(
            convert(&source, 3, 1, &[true, true, false], stretch())
                .unwrap()
                .pixels(),
            &[Level::Empty, Level::Medium, Level::Empty]
        );
        let options = Settings {
            dark_is_high: true,
            brightness: 100,
            mapping: [Level::Max; 5],
            ..stretch()
        };
        assert_eq!(
            convert(&source, 3, 1, &[true, true, false], options)
                .unwrap()
                .pixels(),
            &[Level::Empty, Level::Max, Level::Empty]
        );
    }

    #[test]
    fn dithering_is_deterministic_strength_zero_matches_nearest() {
        let source = gray(8, 8, &[94; 64]);
        let mask = [true; 64];
        let nearest = convert(&source, 8, 8, &mask, stretch()).unwrap();
        assert!(nearest.pixels().iter().all(|&level| level == Level::Low));
        for mode in [Quantization::FloydSteinberg, Quantization::Ordered] {
            let settings = Settings {
                quantization: mode,
                ..stretch()
            };
            let result = convert(&source, 8, 8, &mask, settings).unwrap();
            assert_eq!(result, convert(&source, 8, 8, &mask, settings).unwrap());
            assert!(result.pixels().contains(&Level::Low));
            assert!(result.pixels().contains(&Level::Medium));
            assert_eq!(
                convert(
                    &source,
                    8,
                    8,
                    &mask,
                    Settings {
                        dither_strength: 0,
                        ..settings
                    }
                )
                .unwrap(),
                nearest
            );
        }
    }

    #[test]
    fn floyd_steinberg_does_not_cross_an_unavailable_column() {
        let source = gray(7, 4, &[94; 28]);
        let mut mask = vec![true; 28];
        for y in 0..4 {
            mask[y * 7 + 3] = false;
        }
        let settings = Settings {
            quantization: Quantization::FloydSteinberg,
            ..stretch()
        };
        let result = convert(&source, 7, 4, &mask, settings).unwrap();
        let isolated = convert(&gray(3, 4, &[94; 12]), 3, 4, &[true; 12], settings).unwrap();
        for y in 0..4 {
            assert_eq!(result.pixels()[y * 7 + 3], Level::Empty);
            assert_eq!(
                &result.pixels()[y * 7 + 4..y * 7 + 7],
                &isolated.pixels()[y * 3..y * 3 + 3]
            );
        }
    }

    #[test]
    fn validates_control_bounds_and_canvas_shape() {
        let source = gray(1, 1, &[100]);
        let invalid = Settings {
            scale_percent: 0,
            ..Settings::default()
        };
        assert_eq!(
            convert(&source, 1, 1, &[true], invalid),
            Err(ConversionError::InvalidSettings)
        );
        assert_eq!(
            convert(&source, 2, 1, &[true], Settings::default()),
            Err(ConversionError::InvalidCanvas)
        );
        assert_eq!(
            convert(&source, 0, 1, &[], Settings::default()),
            Err(ConversionError::InvalidCanvas)
        );
        let brighter = Settings {
            brightness: 100,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 1, 1, &[true], brighter).unwrap().pixels(),
            &[Level::Max]
        );
        let darker = Settings {
            brightness: -100,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 1, 1, &[true], darker).unwrap().pixels(),
            &[Level::Empty]
        );
        let flat = Settings {
            contrast: -100,
            ..stretch()
        };
        assert_eq!(
            convert(&source, 1, 1, &[true], flat).unwrap().pixels(),
            &[Level::Medium]
        );
    }
}
