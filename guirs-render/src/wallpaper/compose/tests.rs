//! Tests of the map kept between frames.

use crate::wallpaper::{Compose, Wallpaper, WallpaperFit};

/// A 4 × 2 image: opaque red on the left half, blue on the right.
fn image() -> Wallpaper {
    let rgba: Vec<u8> = (0..8).flat_map(|_| [255, 0, 0, 255]).collect();
    Wallpaper::new(4, 2, &rgba, 1.0, WallpaperFit::Fill).unwrap()
}

#[test]
fn a_map_is_rebuilt_only_when_the_canvas_or_the_scale_changes() {
    let image = image();
    let mut compose = Compose::new();
    compose.ensure(&image, (8, 8), 1.0);
    let (xmap, ymap, span) = compose.maps();
    assert_eq!((xmap.len(), ymap.len()), (8, 8));
    let kept = (xmap.as_ptr(), span);

    // The same canvas and scale: the map stays as it was.
    compose.ensure(&image, (8, 8), 1.0);
    let (xmap, _, span) = compose.maps();
    assert_eq!((xmap.as_ptr(), span), kept);

    // A new size: it is mapped again.
    compose.ensure(&image, (16, 4), 1.0);
    let (xmap, ymap, _) = compose.maps();
    assert_eq!((xmap.len(), ymap.len()), (16, 4));

    // A new scale too.
    compose.ensure(&image, (16, 4), 2.0);
    let (xmap, ymap, _) = compose.maps();
    assert_eq!((xmap.len(), ymap.len()), (16, 4));
}

#[test]
fn clearing_forgets_the_map() {
    let image = image();
    let mut compose = Compose::new();
    compose.ensure(&image, (8, 8), 1.0);
    compose.clear();
    let (xmap, ymap, span) = compose.maps();
    assert!(xmap.is_empty() && ymap.is_empty());
    assert_eq!(span, crate::draw::canvas::IRect::new(0, 0, 0, 0));
}
