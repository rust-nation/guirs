use std::fmt;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Element, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::{Sizing, Style};

fenced! {
    "A bitmap of non-premultiplied RGBA pixels in rows. Clones share the data.\n\nEach bitmap made counts as a new image and is drawn again, so keep one across frames and make\nanother only when its pixels change. Drawn smaller, a bitmap is averaged once at each size and\nkept while it is shown.\n\n[`Bitmap::from_png`] decodes PNG; `Bitmap::from_jpeg`, `Bitmap::from_webp` and\n`Bitmap::from_svg` need the `jpeg`, `webp` and `svg` features. Decode other formats yourself\nand use [`Bitmap::from_rgba`]."; "use guirs::Bitmap;\n\nlet red = [255_u8, 0, 0, 255].repeat(4);\nlet bitmap = Bitmap::from_rgba(2, 2, red).unwrap();\nassert_eq!(bitmap.size(), (2, 2));\nassert!(Bitmap::from_rgba(2, 2, vec![0_u8; 3]).is_none());";
    #[derive(Clone)]
    pub struct Bitmap {
        width: u32,
        height: u32,
        rgba: Arc<[u8]>,
        key: u64,
    }
}

impl PartialEq for Bitmap {
    fn eq(&self, other: &Self) -> bool {
        self.size() == other.size() && self.rgba == other.rgba
    }
}

impl Bitmap {
    fenced! {
        "Creates a `width` × `height` bitmap. Returns `None` unless `rgba` is `width × height × 4`\nbytes."; "use guirs::Bitmap;\n\n// A 2 × 1 bitmap: a red and a green pixel.\nlet rgba = vec![255, 0, 0, 255, 0, 255, 0, 255];\nlet bitmap = Bitmap::from_rgba(2, 1, rgba).unwrap();\nassert_eq!(bitmap.size(), (2, 1));";
        pub fn from_rgba(width: u32, height: u32, rgba: impl Into<Arc<[u8]>>) -> Option<Bitmap> {
            let rgba = rgba.into();
            let len = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
            static NEXT: AtomicU64 = AtomicU64::new(0);
            (rgba.len() == len).then(|| Bitmap {
                width,
                height,
                rgba,
                key: NEXT.fetch_add(1, Ordering::Relaxed),
            })
        }
    }

    fenced! {
        "Decodes a PNG of any color type and bit depth, interlaced or not, to 8-bit RGBA.\n\n# Errors\n\nReturns an error for an invalid PNG or a decoded image over 256 MB."; "use guirs::Bitmap;\n\n// A 1 × 1 opaque red PNG.\nconst RED: &[u8] = &[\n    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,\n    0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,\n    0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78,\n    0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92,\n    0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,\n];\nlet bitmap = Bitmap::from_png(RED).unwrap();\nassert_eq!(bitmap.size(), (1, 1));\nassert!(Bitmap::from_png(b\"not a png\").is_err());";
        pub fn from_png(bytes: &[u8]) -> Result<Bitmap, ImageError> {
            let (width, height, rgba) = png_rgba(bytes).map_err(|e| ImageError(e.into()))?;
            Bitmap::from_rgba(width, height, rgba)
                .ok_or_else(|| ImageError("the decoded data does not match the image size".into()))
        }
    }

    fenced! {
        doc "Decodes a baseline or progressive JPEG to 8-bit RGBA. Needs the `jpeg` feature.\n\nThe metadata orientation is not applied.\n\n# Errors\n\nReturns an error for an invalid JPEG or a decoded image over 256 MB."; tag "no_run"; ex "# #[cfg(feature = \"jpeg\")]\n# {\nuse guirs::Bitmap;\n\nlet bytes = std::fs::read(\"photo.jpg\").unwrap();\nmatch Bitmap::from_jpeg(&bytes) {\n    Ok(photo) => println!(\"{:?}\", photo.size()),\n    Err(error) => eprintln!(\"photo.jpg: {error}\"),\n}\n# }";
        #[cfg(feature = "jpeg")]
        pub fn from_jpeg(bytes: &[u8]) -> Result<Bitmap, ImageError> {
            use zune_jpeg::JpegDecoder;
            use zune_jpeg::zune_core::bytestream::ZCursor;
            use zune_jpeg::zune_core::colorspace::ColorSpace;
            use zune_jpeg::zune_core::options::DecoderOptions;

            let error = |e: zune_jpeg::errors::DecodeErrors| ImageError(e.to_string());
            let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
            let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
            decoder.decode_headers().map_err(error)?;
            let info = decoder.info().ok_or_else(|| ImageError("the image has no header".into()))?;
            let (width, height) = (u32::from(info.width), u32::from(info.height));
            if u64::from(width) * u64::from(height) * 4 > 256 * 1024 * 1024 {
                return Err(ImageError("the image is too large".into()));
            }
            let rgba = decoder.decode().map_err(error)?;
            Bitmap::from_rgba(width, height, rgba)
                .ok_or_else(|| ImageError("the decoded data does not match the image size".into()))
        }
    }

    fenced! {
        "Decodes a lossy, lossless or animated (first frame) WebP to 8-bit RGBA. Needs the `webp`\nfeature.\n\n# Errors\n\nReturns an error for an invalid WebP or a decoded image over 256 MB."; "# #[cfg(feature = \"webp\")]\n# {\nuse guirs::Bitmap;\n\n// A 1 × 1 lossless opaque red WebP.\nconst RED: &[u8] = &[\n    0x52, 0x49, 0x46, 0x46, 0x1c, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50,\n    0x38, 0x4c, 0x0f, 0x00, 0x00, 0x00, 0x2f, 0x00, 0x00, 0x00, 0x00, 0x07, 0x10, 0xfd,\n    0x8f, 0xfe, 0x07, 0x22, 0xa2, 0xff, 0x01, 0x00,\n];\nlet bitmap = Bitmap::from_webp(RED).unwrap();\nassert_eq!(bitmap.size(), (1, 1));\nassert!(Bitmap::from_webp(b\"not a webp\").is_err());\n# }";
        #[cfg(feature = "webp")]
        pub fn from_webp(bytes: &[u8]) -> Result<Bitmap, ImageError> {
            use image_webp::WebPDecoder;

            const MAX_BYTES: u64 = 256 * 1024 * 1024;
            let error = |e: image_webp::DecodingError| ImageError(e.to_string());
            let mut decoder = WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(error)?;
            decoder.set_memory_limit(MAX_BYTES as usize);
            let (width, height) = decoder.dimensions();
            if u64::from(width) * u64::from(height) * 4 > MAX_BYTES {
                return Err(ImageError("the image is too large".into()));
            }
            let size = decoder
                .output_buffer_size()
                .ok_or_else(|| ImageError("the image is too large".into()))?;
            let mut buffer = vec![0; size];
            decoder.read_image(&mut buffer).map_err(error)?;
            let rgba = match decoder.has_alpha() {
                true => buffer,
                false => (buffer.as_chunks::<3>().0.iter())
                    .flat_map(|&[r, g, b]| [r, g, b, 255])
                    .collect(),
            };
            Bitmap::from_rgba(width, height, rgba)
                .ok_or_else(|| ImageError("the decoded data does not match the image size".into()))
        }
    }

    fenced! {
        "Renders an SVG document to 8-bit RGBA at its natural size. Needs the `svg` feature.\n\nSupports full SVG 1.1 / SVG 2 features via `resvg`: paths, shapes, gradients, patterns,\nclip paths, masks, filters, transforms, `<use>`, `<style>`, `viewBox`, and `<text>`.\n\n# Errors\n\nReturns an error if the SVG is invalid, empty, or exceeds 256 MB decoded."; "# #[cfg(feature = \"svg\")]\n# {\nuse guirs::Bitmap;\n\nlet svg = br#\"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><rect width=\"16\" height=\"16\" fill=\"red\"/></svg>\"#;\nlet bitmap = Bitmap::from_svg(svg).unwrap();\nassert_eq!(bitmap.size(), (16, 16));\nassert!(Bitmap::from_svg(b\"not an svg\").is_err());\n# }";
        #[cfg(feature = "svg")]
        pub fn from_svg(bytes: &[u8]) -> Result<Bitmap, ImageError> {
            render_svg(bytes, None, None)
        }
    }

    fenced! {
        "Renders an SVG string to 8-bit RGBA at its natural size. Needs the `svg` feature.\n\n# Errors\n\nReturns an error if the SVG is invalid, empty, or exceeds 256 MB decoded."; "# #[cfg(feature = \"svg\")]\n# {\nuse guirs::Bitmap;\n\nlet svg = r#\"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"><circle cx=\"4\" cy=\"4\" r=\"4\" fill=\"blue\"/></svg>\"#;\nlet bitmap = Bitmap::from_svg_str(svg).unwrap();\nassert_eq!(bitmap.size(), (8, 8));\n# }";
        #[cfg(feature = "svg")]
        pub fn from_svg_str(svg: &str) -> Result<Bitmap, ImageError> {
            render_svg(svg.as_bytes(), None, None)
        }
    }

    fenced! {
        "Renders an SVG document to 8-bit RGBA scaled to `width` × `height` pixels. Needs the\n`svg` feature.\n\nPreserves the SVG's `viewBox` and `preserveAspectRatio` rules at crisp vector resolution.\n\n# Errors\n\nReturns an error if the target size is zero, the SVG is invalid, or the image exceeds 256 MB."; "# #[cfg(feature = \"svg\")]\n# {\nuse guirs::Bitmap;\n\nlet svg = br#\"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><rect width=\"24\" height=\"24\" fill=\"green\"/></svg>\"#;\nlet bitmap = Bitmap::from_svg_sized(svg, 64, 64).unwrap();\nassert_eq!(bitmap.size(), (64, 64));\n# }";
        #[cfg(feature = "svg")]
        pub fn from_svg_sized(bytes: &[u8], width: u32, height: u32) -> Result<Bitmap, ImageError> {
            if width == 0 || height == 0 {
                return Err(ImageError("the SVG target size must be non-zero".into()));
            }
            render_svg(bytes, Some((width, height)), None)
        }
    }

    fenced! {
        doc "Reads and renders an SVG file from `path` at its natural size. Needs the `svg` feature.\n\nRelative resource references inside the SVG are resolved from the file's parent directory.\n\n# Errors\n\nReturns an error if the file cannot be read, the SVG is invalid, or it exceeds 256 MB."; tag "no_run"; ex "# #[cfg(feature = \"svg\")]\n# {\nuse guirs::Bitmap;\n\nlet icon = Bitmap::from_svg_file(\"assets/logo.svg\").unwrap();\nprintln!(\"{:?}\", icon.size());\n# }";
        #[cfg(feature = "svg")]
        pub fn from_svg_file(path: impl AsRef<std::path::Path>) -> Result<Bitmap, ImageError> {
            let path = path.as_ref();
            let bytes = std::fs::read(path).map_err(|e| ImageError(format!("{}: {e}", path.display())))?;
            render_svg(&bytes, None, path.parent())
        }
    }

    fenced! {
        doc "Reads and renders an SVG file from `path` scaled to `width` × `height` pixels. Needs the\n`svg` feature.\n\nRelative resource references inside the SVG are resolved from the file's parent directory.\n\n# Errors\n\nReturns an error if the target size is zero, the file cannot be read, the SVG is invalid,\nor it exceeds 256 MB."; tag "no_run"; ex "# #[cfg(feature = \"svg\")]\n# {\nuse guirs::Bitmap;\n\nlet icon = Bitmap::from_svg_file_sized(\"assets/logo.svg\", 64, 64).unwrap();\nprintln!(\"{:?}\", icon.size());\n# }";
        #[cfg(feature = "svg")]
        pub fn from_svg_file_sized(
            path: impl AsRef<std::path::Path>,
            width: u32,
            height: u32,
        ) -> Result<Bitmap, ImageError> {
            if width == 0 || height == 0 {
                return Err(ImageError("the SVG target size must be non-zero".into()));
            }
            let path = path.as_ref();
            let bytes = std::fs::read(path).map_err(|e| ImageError(format!("{}: {e}", path.display())))?;
            render_svg(&bytes, Some((width, height)), path.parent())
        }
    }

    fenced! {
        doc "Decodes an image or SVG from raw bytes by sniffing its format.\n\nSupports PNG, JPEG (`jpeg` feature), WebP (`webp` feature), and SVG (`svg` feature).\n\n# Errors\n\nReturns an error if the format is unrecognized, its Cargo feature is disabled, or decoding fails."; tag "no_run"; ex "use guirs::Bitmap;\n\nlet bytes = std::fs::read(\"assets/icon.png\").unwrap();\nlet bitmap = Bitmap::from_bytes(&bytes).unwrap();\nprintln!(\"{:?}\", bitmap.size());";
        pub fn from_bytes(bytes: &[u8]) -> Result<Bitmap, ImageError> {
            decode_auto(bytes, None, None)
        }
    }

    fenced! {
        doc "Loads an image or SVG from a file path.\n\nDispatches by file extension (`.png`, `.jpg`/`.jpeg`, `.webp`, `.svg`/`.svgz`), falling\nback to content sniffing when the extension is missing or unrecognized. JPEG, WebP and SVG\nrequire their matching Cargo features (`jpeg`, `webp`, `svg`).\n\n# Errors\n\nReturns an error if the file cannot be read, its format is unsupported or its feature is\ndisabled, or decoding fails."; tag "no_run"; ex "use guirs::Bitmap;\n\nlet bitmap = Bitmap::from_file(\"assets/photo.png\").unwrap();\nprintln!(\"{:?}\", bitmap.size());";
        pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Bitmap, ImageError> {
            let path = path.as_ref();
            let bytes = std::fs::read(path).map_err(|e| ImageError(format!("{}: {e}", path.display())))?;
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase);
            decode_auto(&bytes, ext.as_deref(), path.parent())
                .map_err(|e| ImageError(format!("{}: {}", path.display(), e.0)))
        }
    }

    documented! {
        "The width and height in pixels."; "# let photo = Bitmap::from_rgba(4, 2, vec![128_u8; 32]).unwrap();"; "let (w, h) = photo.size();\n// Scale to a width of 200, keeping the aspect ratio.\nui.image(&photo).size(200, 200.0 * h as f32 / w as f32);";
        pub fn size(&self) -> (u32, u32) {
            (self.width, self.height)
        }
    }

    fenced! {
        "The pixels, row by row from the top left, four bytes each: red, green, blue and alpha,\nnot premultiplied. It is `width × height × 4` bytes."; "use guirs::Bitmap;\n\nlet rgba = vec![255, 0, 0, 255, 0, 255, 0, 255];\nlet bitmap = Bitmap::from_rgba(2, 1, rgba.clone()).unwrap();\nassert_eq!(bitmap.rgba(), rgba);";
        pub fn rgba(&self) -> &[u8] {
            &self.rgba
        }
    }

    /// Tells images apart: shared by clones, and new for each bitmap made, even from reused pixels.
    pub(crate) fn key(&self) -> u64 {
        self.key
    }

    /// The `width` × `height` pixels at `(x, y)` scaled to `size`; see
    /// `guirs_render::scale_rgba`.
    pub(crate) fn scaled(&self, area: (u32, u32, u32, u32), size: (u32, u32)) -> Bitmap {
        let out = guirs_render::scale_rgba(&self.rgba, self.width, area, size);
        Bitmap::from_rgba(size.0, size.1, out).expect("the size matches the pixels")
    }
}

/// Decodes a PNG to its size and 8-bit RGBA, up to 256 MB decoded.
pub(crate) fn png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), &'static str> {
    guirs_render::png::decode(bytes, 64 * 1024 * 1024)
}

fn decode_auto(
    bytes: &[u8],
    ext: Option<&str>,
    resources_dir: Option<&std::path::Path>,
) -> Result<Bitmap, ImageError> {
    match ext {
        Some("png") => Bitmap::from_png(bytes),
        Some("jpg" | "jpeg") => decode_jpeg(bytes),
        Some("webp") => decode_webp(bytes),
        Some("svg" | "svgz") => decode_svg(bytes, resources_dir),
        _ if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => Bitmap::from_png(bytes),
        _ if bytes.starts_with(&[0xff, 0xd8, 0xff]) => decode_jpeg(bytes),
        _ if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" => {
            decode_webp(bytes)
        }
        _ if looks_like_svg(bytes) => decode_svg(bytes, resources_dir),
        _ => Err(ImageError("unsupported image format".into())),
    }
}

fn decode_jpeg(bytes: &[u8]) -> Result<Bitmap, ImageError> {
    #[cfg(feature = "jpeg")]
    {
        Bitmap::from_jpeg(bytes)
    }
    #[cfg(not(feature = "jpeg"))]
    {
        let _ = bytes;
        Err(ImageError("JPEG support requires the `jpeg` feature".into()))
    }
}

fn decode_webp(bytes: &[u8]) -> Result<Bitmap, ImageError> {
    #[cfg(feature = "webp")]
    {
        Bitmap::from_webp(bytes)
    }
    #[cfg(not(feature = "webp"))]
    {
        let _ = bytes;
        Err(ImageError("WebP support requires the `webp` feature".into()))
    }
}

fn decode_svg(bytes: &[u8], resources_dir: Option<&std::path::Path>) -> Result<Bitmap, ImageError> {
    #[cfg(feature = "svg")]
    {
        render_svg(bytes, None, resources_dir)
    }
    #[cfg(not(feature = "svg"))]
    {
        let _ = (bytes, resources_dir);
        Err(ImageError("SVG support requires the `svg` feature".into()))
    }
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let trimmed = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .map_or(&[][..], |i| &bytes[i..]);
    trimmed.starts_with(b"<svg")
        || trimmed.starts_with(b"<?xml")
        || trimmed.starts_with(&[0xef, 0xbb, 0xbf])
            && trimmed[3..].starts_with(b"<svg")
}

#[cfg(feature = "svg")]
fn render_svg(
    bytes: &[u8],
    target: Option<(u32, u32)>,
    resources_dir: Option<&std::path::Path>,
) -> Result<Bitmap, ImageError> {
    use resvg::{tiny_skia, usvg};

    const MAX_BYTES: u64 = 256 * 1024 * 1024;
    let options = usvg::Options {
        resources_dir: resources_dir.map(std::path::Path::to_path_buf),
        ..usvg::Options::default()
    };
    let resolvers = usvg::Resolvers::default();
    let tree =
        usvg::Tree::from_data(bytes, &options, &resolvers).map_err(|e| ImageError(e.to_string()))?;
    let natural = tree.size();
    let (width, height, sx, sy) = match target {
        Some((w, h)) => {
            let sx = w as f32 / natural.width().max(1.0);
            let sy = h as f32 / natural.height().max(1.0);
            let s = sx.min(sy);
            (w, h, s, s)
        }
        None => {
            let size = natural.to_int_size();
            (size.width(), size.height(), 1.0, 1.0)
        }
    };
    if width == 0 || height == 0 {
        return Err(ImageError("the SVG has zero size".into()));
    }
    if u64::from(width) * u64::from(height) * 4 > MAX_BYTES {
        return Err(ImageError("the image is too large".into()));
    }
    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| ImageError("could not allocate SVG pixel buffer".into()))?;
    let tx = (width as f32 - natural.width() * sx) * 0.5;
    let ty = (height as f32 - natural.height() * sy) * 0.5;
    let transform = tiny_skia::Transform::from_scale(sx, sy).post_translate(tx, ty);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // `resvg` renders premultiplied RGBA; `Bitmap` stores straight (non-premultiplied) RGBA.
    let mut rgba = pixmap.take();
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = u32::from(a);
            px[0] = ((u32::from(px[0]) * 255 + af / 2) / af).min(255) as u8;
            px[1] = ((u32::from(px[1]) * 255 + af / 2) / af).min(255) as u8;
            px[2] = ((u32::from(px[2]) * 255 + af / 2) / af).min(255) as u8;
        }
    }
    Bitmap::from_rgba(width, height, rgba)
        .ok_or_else(|| ImageError("the decoded data does not match the image size".into()))
}

fenced! {
    "An error from `Bitmap::from_png`, `Bitmap::from_jpeg`, `Bitmap::from_webp` or `Bitmap::from_svg`."; "use guirs::Bitmap;\n\nif let Err(error) = Bitmap::from_png(b\"not a png\") {\n    eprintln!(\"cannot show the image: {error}\");\n}";
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ImageError(String);
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot decode the image: {}", self.0)
    }
}

impl std::error::Error for ImageError {}

impl fmt::Debug for Bitmap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bitmap({}×{})", self.width, self.height)
    }
}

documented! {
    "An image made by [`Ui::image`], set up through [`Element`]."; "# let pixels = vec![0x80_u8; 16 * 16 * 4];\n# let photo = Bitmap::from_rgba(16, 16, pixels).unwrap();"; "ui.image(&photo).size(64, 64).tooltip(\"Profile photo\");";
    #[derive(Debug, Clone)]
    pub struct Image {
        bitmap: Bitmap,
        width: Sizing,
        height: Sizing,
        alt: Range<u32>,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "Shows `bitmap`, one logical pixel per pixel unless sized."; "# let pixels = vec![0x80_u8; 32 * 32 * 4];\n# let icon = Bitmap::from_rgba(32, 32, pixels).unwrap();"; "ui.image(&icon);";
        pub fn image(&mut self, bitmap: &Bitmap) -> Element<'_, 'a, Image> {
            let image = Image {
                bitmap: bitmap.clone(),
                width: Sizing::Fit,
                height: Sizing::Fit,
                alt: 0..0,
            };
            Element::new(self, image)
        }
    }
}

impl Element<'_, '_, Image> {
    mut_method! {
        (mut self); doc "The accessible name. Without it the image is decorative and not announced."; setup "# let pixels = vec![0x80_u8; 16 * 16 * 4];\n# let photo = Bitmap::from_rgba(16, 16, pixels).unwrap();"; ex "ui.image(&photo).alt(\"Profile photo of Ada\");";
        alt(text: impl fmt::Display) {
            let range = self.ui.push_text(text);
            self.spec().alt = range;
            self
        }
    }

    self_method! { (self); doc "The width and height; a plain length is a fixed size."; setup "# let pixels = vec![0x80_u8; 16 * 16 * 4];\n# let photo = Bitmap::from_rgba(16, 16, pixels).unwrap();"; ex "ui.image(&photo).size(48, 48);";
        size(width: impl Into<Sizing>, height: impl Into<Sizing>) {
            let (width, height) = (width.into(), height.into());
            self.with(|i| (i.width, i.height) = (width, height))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; setup "# let pixels = vec![0x80_u8; 16 * 16 * 4];\n# let banner = Bitmap::from_rgba(16, 16, pixels).unwrap();"; ex "ui.image(&banner).w(Sizing::FILL).h(80);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|i| i.width = width)
        }
    }

    self_method! { (self); doc "The height; a plain length is a fixed height."; setup "# let pixels = vec![0x80_u8; 16 * 16 * 4];\n# let photo = Bitmap::from_rgba(16, 16, pixels).unwrap();"; ex "ui.image(&photo).h(24);";
        h(height: impl Into<Sizing>) {
            let height = height.into();
            self.with(|i| i.height = height)
        }
    }
}

impl Widget for Image {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Image);
        let response = ui.respond(id);
        let style = Style::default().w(self.width).h(self.height);
        let content = (self.bitmap.width as f32, self.bitmap.height as f32);
        let node = ui.leaf(style, content, Content::Image(self.bitmap));
        ui.decoration(id, node);
        if !self.alt.is_empty() {
            ui.describe(id, node, accesskit::Role::Image).label = self.alt;
        }
        response
    }
}

#[cfg(all(test, feature = "svg"))]
mod svg_tests {
    use super::Bitmap;

    #[test]
    fn renders_svg_at_natural_and_explicit_size() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#ff0000"/></svg>"##;
        let natural = Bitmap::from_svg_str(svg).unwrap();
        assert_eq!(natural.size(), (8, 8));
        assert_eq!(&natural.rgba()[0..4], &[255, 0, 0, 255]);

        let scaled = Bitmap::from_svg_sized(svg.as_bytes(), 32, 32).unwrap();
        assert_eq!(scaled.size(), (32, 32));
        assert_eq!(&scaled.rgba()[0..4], &[255, 0, 0, 255]);
    }

    #[test]
    fn unpremultiplies_semi_transparent_svg_pixels() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4" fill="#ff0000" fill-opacity="0.5"/></svg>"##;
        let bitmap = Bitmap::from_svg_str(svg).unwrap();
        let px = &bitmap.rgba()[0..4];
        assert!(px[0] >= 250 && px[1] <= 5 && px[2] <= 5 && (120..=136).contains(&px[3]), "px={px:?}");
    }

    #[test]
    fn rejects_invalid_and_zero_sized_svg() {
        assert!(Bitmap::from_svg(b"not an svg").is_err());
        assert!(Bitmap::from_svg_sized(b"<svg/>", 0, 10).is_err());
        assert!(Bitmap::from_svg_sized(b"<svg/>", 10, 0).is_err());
    }

    #[test]
    fn loads_png_and_svg_from_file_paths() {
        let dir = std::env::temp_dir().join(format!("guirs-bitmap-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let svg_path = dir.join("box.svg");
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#00ff00"/></svg>"##;
        std::fs::write(&svg_path, svg).unwrap();
        assert_eq!(Bitmap::from_file(&svg_path).unwrap().size(), (8, 8));
        assert_eq!(Bitmap::from_svg_file(&svg_path).unwrap().size(), (8, 8));
        assert_eq!(Bitmap::from_svg_file_sized(&svg_path, 24, 24).unwrap().size(), (24, 24));

        // Magic-byte fallback without an extension.
        let unknown_path = dir.join("vector_no_ext");
        std::fs::write(&unknown_path, svg).unwrap();
        assert_eq!(Bitmap::from_file(&unknown_path).unwrap().size(), (8, 8));

        let png_path = dir.join("pixel.png");
        let png: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92,
            0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        std::fs::write(&png_path, png).unwrap();
        assert_eq!(Bitmap::from_file(&png_path).unwrap().size(), (1, 1));

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
