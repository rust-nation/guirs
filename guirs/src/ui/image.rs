use std::fmt;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Element, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::{Sizing, Style};

fenced! {
    "A bitmap of non-premultiplied RGBA pixels in rows. Clones share the data.\n\nEach bitmap made counts as a new image and is drawn again, so keep one across frames and make\nanother only when its pixels change. Drawn smaller, a bitmap is averaged once at each size and\nkept while it is shown.\n\n[`Bitmap::from_png`] decodes PNG; `Bitmap::from_jpeg` and `Bitmap::from_webp` need the `jpeg`\nand `webp` features. Decode other formats yourself and use [`Bitmap::from_rgba`]."; "use guirs::Bitmap;\n\nlet red = [255_u8, 0, 0, 255].repeat(4);\nlet bitmap = Bitmap::from_rgba(2, 2, red).unwrap();\nassert_eq!(bitmap.size(), (2, 2));\nassert!(Bitmap::from_rgba(2, 2, vec![0_u8; 3]).is_none());";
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

fenced! {
    "An error from `Bitmap::from_png`, `Bitmap::from_jpeg` or `Bitmap::from_webp`."; "use guirs::Bitmap;\n\nif let Err(error) = Bitmap::from_png(b\"not a png\") {\n    eprintln!(\"cannot show the image: {error}\");\n}";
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
