//! Client and types for **Bytebury Images** (`https://api.bytebury.com/images/v1`).
//!
//! Inspect, transform, remove backgrounds, vectorize, analyze palettes/blurhash,
//! prepare images for vision LLMs, generate favicon sets, diff two images, and
//! read or generate QR codes.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::client::Bibby;
use crate::error::Result;

const PRODUCT: &str = "images";

/// Client for **Bytebury Images**.
///
/// Obtained via [`Bibby::images`].
#[derive(Debug, Clone, Copy)]
pub struct ImagesClient<'a> {
    client: &'a Bibby,
}

impl<'a> ImagesClient<'a> {
    pub(crate) fn new(client: &'a Bibby) -> Self {
        Self { client }
    }

    /// Reads format, dimensions, color type, and alpha metadata from an image header.
    ///
    /// Calls `POST /images/v1/images/info`.
    pub async fn info(&self, image: ImageSource) -> Result<ImageInfo> {
        #[derive(Serialize)]
        struct Body {
            image: ImageSource,
        }
        self.client
            .post_json(PRODUCT, "images/info", &Body { image })
            .await
    }

    /// Runs a sequential pipeline of up to 20 operations on an image and encodes the result.
    ///
    /// Use [`crate::image_ops!`] to build [`TransformRequest::operations`] concisely.
    ///
    /// Calls `POST /images/v1/images/transform`.
    pub async fn transform(&self, request: &TransformRequest) -> Result<EncodedImage> {
        self.client
            .post_json(PRODUCT, "images/transform", request)
            .await
    }

    /// Removes the background from an image (paid plans only; counts as 20 requests).
    ///
    /// Calls `POST /images/v1/images/remove-background`.
    pub async fn remove_background(
        &self,
        request: &RemoveBackgroundRequest,
    ) -> Result<EncodedImage> {
        self.client
            .post_json(PRODUCT, "images/remove-background", request)
            .await
    }

    /// Traces a raster image (up to 4 MP) into an SVG vector illustration.
    ///
    /// Calls `POST /images/v1/images/vectorize`.
    pub async fn vectorize(&self, request: &VectorizeRequest) -> Result<VectorImage> {
        self.client
            .post_json(PRODUCT, "images/vectorize", request)
            .await
    }

    /// Extracts dominant color palette, average color, transparency, BlurHash, and ThumbHash.
    ///
    /// Calls `POST /images/v1/images/analyze`.
    pub async fn analyze(&self, request: &AnalyzeRequest) -> Result<ImageAnalysis> {
        self.client
            .post_json(PRODUCT, "images/analyze", request)
            .await
    }

    /// Downscales and compresses an image to fit vision-model / bandwidth limits
    /// without ever upscaling.
    ///
    /// Calls `POST /images/v1/images/prepare`.
    pub async fn prepare(&self, request: &PrepareRequest) -> Result<EncodedImage> {
        self.client
            .post_json(PRODUCT, "images/prepare", request)
            .await
    }

    /// Generates a full favicon & web app icon pack (`favicon.ico`, PNG sizes,
    /// `apple-touch-icon.png`, `site.webmanifest`, and `<head>` HTML tags).
    ///
    /// Calls `POST /images/v1/images/icons`.
    pub async fn icons(&self, request: &IconsRequest) -> Result<IconSet> {
        self.client
            .post_json(PRODUCT, "images/icons", request)
            .await
    }

    /// Compares two images perceptually and (when dimensions match) pixel-by-pixel.
    ///
    /// Calls `POST /images/v1/images/compare`.
    pub async fn compare(&self, request: &CompareRequest) -> Result<Comparison> {
        self.client
            .post_json(PRODUCT, "images/compare", request)
            .await
    }

    /// Detects and decodes all QR codes in an image.
    ///
    /// Calls `POST /images/v1/qr-codes/read`.
    pub async fn read_qr_codes(&self, image: ImageSource) -> Result<QrCodes> {
        #[derive(Serialize)]
        struct Body {
            image: ImageSource,
        }
        self.client
            .post_json(PRODUCT, "qr-codes/read", &Body { image })
            .await
    }

    /// Generates a QR code image for the given text payload.
    ///
    /// Calls `POST /images/v1/qr-codes/generate`.
    pub async fn generate_qr_code(&self, request: &GenerateQrCodeRequest) -> Result<EncodedImage> {
        self.client
            .post_json(PRODUCT, "qr-codes/generate", request)
            .await
    }
}

/// Source image supplied to Bytebury Images endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ImageSource {
    /// Raw base64 or `data:<mime>;base64,...` data URL.
    Base64 {
        /// Base64-encoded image bytes.
        base64: String,
    },
    /// Public `http://` or `https://` image URL.
    Url {
        /// Public URL to fetch the image from.
        url: String,
    },
}

impl ImageSource {
    /// Encodes raw image bytes as base64.
    pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Self {
        Self::Base64 {
            base64: STANDARD.encode(bytes.as_ref()),
        }
    }

    /// Uses an already base64-encoded string (or `data:` URL).
    pub fn from_base64(base64: impl Into<String>) -> Self {
        Self::Base64 {
            base64: base64.into(),
        }
    }

    /// References an image by public HTTP(S) URL.
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::Url { url: url.into() }
    }
}

/// Supported image output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    /// PNG (lossless).
    Png,
    /// JPEG (lossy; supports `quality`).
    #[serde(alias = "jpg")]
    Jpeg,
    /// WebP.
    Webp,
    /// GIF.
    Gif,
    /// BMP.
    Bmp,
    /// TIFF.
    Tiff,
    /// SVG (vectorized output).
    Svg,
}

/// Resize fit mode for [`Operation::Resize`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    /// Preserve aspect ratio inside the bounding box (default).
    Contain,
    /// Preserve aspect ratio and crop to fill the exact box (requires both `width` and `height`).
    Cover,
    /// Stretch to exact dimensions (requires both `width` and `height`).
    Fill,
}

/// Flip axis for [`Operation::Flip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FlipDirection {
    /// Mirror left-to-right.
    Horizontal,
    /// Mirror top-to-bottom.
    Vertical,
}

/// A single image transformation step for [`TransformRequest`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    /// Resize the image.
    Resize {
        /// Target width in pixels (`1..=10000`).
        #[serde(skip_serializing_if = "Option::is_none")]
        width: Option<u32>,
        /// Target height in pixels (`1..=10000`).
        #[serde(skip_serializing_if = "Option::is_none")]
        height: Option<u32>,
        /// Fit mode (`contain`, `cover`, or `fill`).
        #[serde(skip_serializing_if = "Option::is_none")]
        fit: Option<Fit>,
    },
    /// Crop a rectangular region.
    Crop {
        /// Left offset in pixels.
        x: u32,
        /// Top offset in pixels.
        y: u32,
        /// Crop width (`1..=10000`).
        width: u32,
        /// Crop height (`1..=10000`).
        height: u32,
    },
    /// Rotate by `90`, `180`, `270`, or `-90` degrees.
    Rotate {
        /// Clockwise rotation angle (`90`, `180`, `270`, or `-90`).
        degrees: i32,
    },
    /// Flip horizontally or vertically.
    Flip {
        /// Flip axis.
        direction: FlipDirection,
    },
    /// Convert to grayscale.
    Grayscale,
    /// Invert all color channels.
    Invert,
    /// Apply Gaussian blur (`sigma` in `0.1..=50.0`).
    Blur {
        /// Blur radius sigma.
        sigma: f64,
    },
    /// Apply unsharp-mask sharpening.
    Sharpen {
        /// Sharpen sigma (`0.1..=50.0`, default `1.0`).
        #[serde(skip_serializing_if = "Option::is_none")]
        sigma: Option<f64>,
        /// Minimum brightness delta (`0..=255`, default `0`).
        #[serde(skip_serializing_if = "Option::is_none")]
        threshold: Option<u8>,
    },
    /// Adjust brightness (`-255..=255`).
    Brightness {
        /// Brightness delta.
        amount: i32,
    },
    /// Adjust contrast (`-100.0..=100.0`).
    Contrast {
        /// Contrast adjustment.
        amount: f64,
    },
    /// Rotate hue (`-360..=360`).
    Hue {
        /// Hue shift in degrees.
        degrees: i32,
    },
    /// Trim uniform border pixels.
    Trim {
        /// Per-channel color tolerance (`0..=254`, default `16`).
        #[serde(skip_serializing_if = "Option::is_none")]
        tolerance: Option<u8>,
    },
    /// Add padding around the image.
    Pad {
        /// Top padding in pixels.
        #[serde(skip_serializing_if = "Option::is_none")]
        top: Option<u32>,
        /// Right padding in pixels.
        #[serde(skip_serializing_if = "Option::is_none")]
        right: Option<u32>,
        /// Bottom padding in pixels.
        #[serde(skip_serializing_if = "Option::is_none")]
        bottom: Option<u32>,
        /// Left padding in pixels.
        #[serde(skip_serializing_if = "Option::is_none")]
        left: Option<u32>,
        /// Hex fill color (`#rrggbb` or `#rrggbbaa`).
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    /// Flatten transparency onto a solid hex background color.
    Background {
        /// Hex color (`#rrggbb` or `#rrggbbaa`).
        color: String,
    },
    /// Pixelate the whole image or a rectangular sub-region.
    Pixelate {
        /// Pixel block size (`2..=500`).
        block: u32,
        /// Optional region left offset.
        #[serde(skip_serializing_if = "Option::is_none")]
        x: Option<u32>,
        /// Optional region top offset.
        #[serde(skip_serializing_if = "Option::is_none")]
        y: Option<u32>,
        /// Optional region width.
        #[serde(skip_serializing_if = "Option::is_none")]
        width: Option<u32>,
        /// Optional region height.
        #[serde(skip_serializing_if = "Option::is_none")]
        height: Option<u32>,
    },
}

/// Request body for [`ImagesClient::transform`].
#[derive(Debug, Clone, Serialize)]
pub struct TransformRequest {
    /// Input image.
    pub image: ImageSource,
    /// Sequential list of up to 20 operations.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<Operation>,
    /// Output format (defaults to input format, or PNG for SVG inputs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ImageFormat>,
    /// JPEG quality (`1..=100`, default `85`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<u8>,
    /// Optional target maximum output size in bytes (`1024..=20_971_520`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<usize>,
}

impl TransformRequest {
    /// Creates a new transform request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            operations: Vec::new(),
            format: None,
            quality: None,
            max_bytes: None,
        }
    }

    /// Sets the list of operations (works great with [`crate::image_ops!`]).
    pub fn operations(mut self, operations: Vec<Operation>) -> Self {
        self.operations = operations;
        self
    }

    /// Appends a single operation to the pipeline.
    pub fn op(mut self, operation: Operation) -> Self {
        self.operations.push(operation);
        self
    }

    /// Sets the output format.
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Sets JPEG output quality (`1..=100`).
    pub fn quality(mut self, quality: u8) -> Self {
        self.quality = Some(quality);
        self
    }

    /// Caps the output byte size (`1024..=20_971_520`).
    pub fn max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = Some(max_bytes);
        self
    }
}

/// Request body for [`ImagesClient::remove_background`].
#[derive(Debug, Clone, Serialize)]
pub struct RemoveBackgroundRequest {
    /// Input image.
    pub image: ImageSource,
    /// Optional replacement background color (`#rrggbb` or `#rrggbbaa`); transparent if omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// Output format (`png`, `webp`, or `jpeg`; default `png`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ImageFormat>,
}

impl RemoveBackgroundRequest {
    /// Creates a background-removal request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            background: None,
            format: None,
        }
    }

    /// Sets a replacement background hex color.
    pub fn background(mut self, hex: impl Into<String>) -> Self {
        self.background = Some(hex.into());
        self
    }

    /// Sets the output format (`Png`, `Webp`, or `Jpeg`).
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = Some(format);
        self
    }
}

/// Tracing style for [`VectorizeRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorStyle {
    /// Flat posterized regions (default).
    Poster,
    /// Detailed photographic color layers.
    Photo,
    /// High-contrast line art.
    LineArt,
}

/// Curve fitting mode for [`VectorizeRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorCurves {
    /// Smooth cubic Bezier curves (default).
    Smooth,
    /// Straight-edged polygons.
    Polygon,
    /// Pixel-aligned staircase paths.
    Pixel,
}

/// Request body for [`ImagesClient::vectorize`].
#[derive(Debug, Clone, Serialize)]
pub struct VectorizeRequest {
    /// Input image (up to 4 megapixels).
    pub image: ImageSource,
    /// Tracing style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<VectorStyle>,
    /// Curve fitting mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curves: Option<VectorCurves>,
    /// Maximum palette colors (`2..=64`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_colors: Option<u32>,
}

impl VectorizeRequest {
    /// Creates a vectorization request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            style: None,
            curves: None,
            max_colors: None,
        }
    }

    /// Sets the tracing style.
    pub fn style(mut self, style: VectorStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Sets the curve fitting mode.
    pub fn curves(mut self, curves: VectorCurves) -> Self {
        self.curves = Some(curves);
        self
    }

    /// Sets the maximum number of colors (`2..=64`).
    pub fn max_colors(mut self, max_colors: u32) -> Self {
        self.max_colors = Some(max_colors);
        self
    }
}

/// Request body for [`ImagesClient::analyze`].
#[derive(Debug, Clone, Serialize)]
pub struct AnalyzeRequest {
    /// Input image.
    pub image: ImageSource,
    /// Number of palette colors to extract (`1..=12`, default `5`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<u32>,
}

impl AnalyzeRequest {
    /// Creates an analysis request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            colors: None,
        }
    }

    /// Sets the number of dominant palette colors (`1..=12`).
    pub fn colors(mut self, colors: u32) -> Self {
        self.colors = Some(colors);
        self
    }
}

/// Request body for [`ImagesClient::prepare`].
#[derive(Debug, Clone, Serialize)]
pub struct PrepareRequest {
    /// Input image.
    pub image: ImageSource,
    /// Maximum side length in pixels (`64..=10000`, default `1568`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_side: Option<u32>,
    /// Maximum total pixel count (default `1_150_000`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pixels: Option<u64>,
    /// Output format (default `jpeg`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ImageFormat>,
    /// Maximum output bytes (default `3_932_160`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<usize>,
}

impl PrepareRequest {
    /// Creates an image preparation request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            max_side: None,
            max_pixels: None,
            format: None,
            max_bytes: None,
        }
    }
}

/// Request body for [`ImagesClient::icons`].
#[derive(Debug, Clone, Serialize)]
pub struct IconsRequest {
    /// Source square/logo image.
    pub image: ImageSource,
    /// Optional hex background color (`#rrggbb` or `#rrggbbaa`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

impl IconsRequest {
    /// Creates an icon-pack request for `image`.
    pub fn new(image: ImageSource) -> Self {
        Self {
            image,
            background: None,
        }
    }

    /// Sets a background hex color.
    pub fn background(mut self, hex: impl Into<String>) -> Self {
        self.background = Some(hex.into());
        self
    }
}

/// Request body for [`ImagesClient::compare`].
#[derive(Debug, Clone, Serialize)]
pub struct CompareRequest {
    /// First image.
    pub first: ImageSource,
    /// Second image.
    pub second: ImageSource,
    /// Per-channel pixel diff tolerance (`0..=254`, default `16`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<u8>,
}

impl CompareRequest {
    /// Creates a comparison request between two images.
    pub fn new(first: ImageSource, second: ImageSource) -> Self {
        Self {
            first,
            second,
            tolerance: None,
        }
    }

    /// Sets the per-channel difference tolerance (`0..=254`).
    pub fn tolerance(mut self, tolerance: u8) -> Self {
        self.tolerance = Some(tolerance);
        self
    }
}

/// QR code error correction level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCorrection {
    /// 7% recovery capacity.
    Low,
    /// 15% recovery capacity (default).
    Medium,
    /// 25% recovery capacity.
    Quartile,
    /// 30% recovery capacity.
    High,
}

/// Request body for [`ImagesClient::generate_qr_code`].
#[derive(Debug, Clone, Serialize)]
pub struct GenerateQrCodeRequest {
    /// Text or URL encoded in the QR code.
    pub text: String,
    /// Output width/height in pixels (`21..=4096`, default `512`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    /// Quiet-zone margin in modules (`0..=20`, default `4`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<u32>,
    /// Error correction level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_correction: Option<ErrorCorrection>,
    /// Foreground hex color (`#rrggbb` or `#rrggbbaa`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark: Option<String>,
    /// Background hex color (`#rrggbb` or `#rrggbbaa`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// Output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ImageFormat>,
}

impl GenerateQrCodeRequest {
    /// Creates a QR code generation request for `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: None,
            margin: None,
            error_correction: None,
            dark: None,
            light: None,
            format: None,
        }
    }

    /// Sets the pixel size (`21..=4096`).
    pub fn size(mut self, size: u32) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the quiet-zone margin in modules (`0..=20`).
    pub fn margin(mut self, margin: u32) -> Self {
        self.margin = Some(margin);
        self
    }

    /// Sets the error correction level.
    pub fn error_correction(mut self, level: ErrorCorrection) -> Self {
        self.error_correction = Some(level);
        self
    }

    /// Sets the dark module hex color.
    pub fn dark(mut self, hex: impl Into<String>) -> Self {
        self.dark = Some(hex.into());
        self
    }

    /// Sets the light background hex color.
    pub fn light(mut self, hex: impl Into<String>) -> Self {
        self.light = Some(hex.into());
        self
    }

    /// Sets the output image format.
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = Some(format);
        self
    }
}

/// Encoded image returned by transform, prepare, background removal, and QR generation endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodedImage {
    /// Output format (e.g. `"webp"`).
    pub format: String,
    /// MIME type (e.g. `"image/webp"`).
    pub mime_type: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Decoded byte size.
    pub size_bytes: u64,
    /// Base64-encoded image bytes.
    pub data: String,
}

impl EncodedImage {
    /// Decodes [`Self::data`] from base64 into raw image bytes.
    pub fn decode_bytes(&self) -> Result<Vec<u8>> {
        Ok(STANDARD.decode(&self.data)?)
    }
}

/// Header metadata returned by [`ImagesClient::info`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageInfo {
    /// Image format name.
    pub format: String,
    /// MIME type.
    pub mime_type: String,
    /// Width in pixels (after EXIF orientation).
    pub width: u32,
    /// Height in pixels (after EXIF orientation).
    pub height: u32,
    /// Whether the image has an alpha channel.
    pub has_alpha: bool,
    /// Color representation (e.g. `"rgb8"`, `"rgba8"`).
    pub color: String,
    /// Input size in bytes.
    pub size_bytes: u64,
}

/// Vectorized SVG response from [`ImagesClient::vectorize`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorImage {
    /// Always `"image/svg+xml"`.
    pub mime_type: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Number of SVG paths generated.
    pub paths: u64,
    /// Size of the SVG text in bytes.
    pub size_bytes: u64,
    /// Raw SVG markup (not base64-encoded).
    pub svg: String,
}

/// A dominant color entry in [`ImageAnalysis::palette`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaletteColor {
    /// Hex color string (e.g. `"#0b0a0d"`).
    pub hex: String,
    /// Fraction of pixels in `0.0..=1.0`.
    pub share: f64,
}

/// Analysis result returned by [`ImagesClient::analyze`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageAnalysis {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Whether any pixel is actually transparent.
    pub transparent: bool,
    /// Average hex color across opaque pixels, if any.
    pub average_color: Option<String>,
    /// Dominant palette colors.
    #[serde(default)]
    pub palette: Vec<PaletteColor>,
    /// Compact BlurHash placeholder string.
    pub blurhash: String,
    /// Base64-encoded ThumbHash placeholder.
    pub thumbhash: String,
}

/// A single generated file inside [`IconSet`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconFile {
    /// Filename (e.g. `"favicon.ico"`, `"apple-touch-icon.png"`, `"site.webmanifest"`).
    pub name: String,
    /// MIME type.
    pub mime_type: String,
    /// Square pixel size (`0` for `site.webmanifest`).
    pub size: u32,
    /// Decoded byte size.
    pub size_bytes: u64,
    /// Base64-encoded file contents.
    pub data: String,
}

impl IconFile {
    /// Decodes [`Self::data`] from base64 into raw bytes.
    pub fn decode_bytes(&self) -> Result<Vec<u8>> {
        Ok(STANDARD.decode(&self.data)?)
    }
}

/// Favicon and icon bundle returned by [`ImagesClient::icons`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconSet {
    /// Generated icon and manifest files.
    pub files: Vec<IconFile>,
    /// Ready-to-paste HTML `<link>` tags for `<head>`.
    pub html: String,
}

/// Pixel dimensions of a compared image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dimensions {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Bounding box of changed pixels in a [`PixelDiff`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedArea {
    /// Left offset in pixels.
    pub x: u32,
    /// Top offset in pixels.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Pixel-level diff included in [`Comparison`] when both images have the same dimensions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PixelDiff {
    /// Number of pixels exceeding the tolerance.
    pub changed_pixels: u64,
    /// Fraction of pixels changed (`0.0..=1.0`).
    pub changed_share: f64,
    /// Tight bounding box of changed pixels (`None` if zero pixels changed).
    pub changed_area: Option<ChangedArea>,
    /// PNG diff image highlighting changed pixels in red.
    pub diff: EncodedImage,
}

/// Comparison result returned by [`ImagesClient::compare`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comparison {
    /// `true` if the images are byte/pixel identical.
    pub identical: bool,
    /// Perceptual similarity score in `0.0..=1.0`.
    pub similarity: f64,
    /// `true` when `similarity >= 0.85`.
    pub same_picture: bool,
    /// Dimensions of the first image.
    pub first: Dimensions,
    /// Dimensions of the second image.
    pub second: Dimensions,
    /// Pixel diff (present only when dimensions match).
    pub pixels: Option<PixelDiff>,
}

/// Pixel coordinates of a QR code corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrCorner {
    /// X coordinate in pixels.
    pub x: i32,
    /// Y coordinate in pixels.
    pub y: i32,
}

/// A single decoded QR code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrCode {
    /// Decoded UTF-8 payload.
    pub text: String,
    /// Four corner points in image pixel coordinates.
    #[serde(default)]
    pub corners: Vec<QrCorner>,
}

/// Response from [`ImagesClient::read_qr_codes`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrCodes {
    /// All QR codes found in the image.
    #[serde(default)]
    pub codes: Vec<QrCode>,
}
