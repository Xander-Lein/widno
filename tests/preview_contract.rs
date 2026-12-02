use std::{sync::mpsc::RecvTimeoutError, time::Duration};

use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};
use widno::viewer;

fn large_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("large-preview.png");
    let image = RgbaImage::from_pixel(1600, 1200, Rgba([24, 80, 160, 255]));
    DynamicImage::ImageRgba8(image)
        .save_with_format(&path, ImageFormat::Png)
        .expect("write preview fixture");
    (directory, path)
}

fn large_jpeg_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("large-preview.jpg");
    let image = image::RgbImage::from_pixel(1600, 1200, image::Rgb([24, 80, 160]));
    image
        .save_with_format(&path, ImageFormat::Jpeg)
        .expect("write JPEG preview fixture");
    (directory, path)
}

fn receive<T>(receiver: std::sync::mpsc::Receiver<T>, label: &str) -> T {
    receiver
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_else(|error| match error {
            RecvTimeoutError::Timeout => panic!("{label} was not published in time"),
            RecvTimeoutError::Disconnected => panic!("{label} publisher disconnected"),
        })
}

#[test]
fn preview_is_published_separately_from_full_resolution_image() {
    let (_directory, path) = large_fixture();
    let viewport = (400, 300);

    let preview = receive(
        viewer::load_image_preview_async(path.clone(), viewport),
        "preview",
    )
    .expect("preview must decode");
    let full = receive(viewer::load_image_async(path), "full-resolution image")
        .expect("full-resolution image must decode");

    assert_ne!(
        preview.image.dimensions(),
        full.image.dimensions(),
        "preview publication must not expose the full-resolution image"
    );
    assert!(
        preview.image.width() > 0 && preview.image.height() > 0,
        "preview must contain decoded pixels"
    );
}

#[test]
fn preview_dimensions_are_bounded_by_the_target_viewport() {
    let (_directory, path) = large_fixture();
    let target = (401, 257);

    let preview = receive(viewer::load_image_preview_async(path, target), "preview")
        .expect("preview must decode");
    let (width, height) = preview.image.dimensions();

    assert!(
        width <= target.0 && height <= target.1,
        "preview dimensions {width}x{height} exceed target {}x{}",
        target.0,
        target.1
    );
    assert!(
        width < 1600 || height < 1200,
        "preview must downscale an image larger than the target area"
    );
}

#[test]
fn full_resolution_image_remains_available_for_zoom() {
    let (_directory, path) = large_fixture();
    let preview = receive(
        viewer::load_image_preview_async(path.clone(), (400, 300)),
        "preview",
    )
    .expect("preview must decode");
    let full = viewer::load_image(&path).expect("original must remain loadable");

    assert_eq!(
        full.image.dimensions(),
        (1600, 1200),
        "zoom source must preserve the original dimensions"
    );
    assert!(
        full.image.width() > preview.image.width() || full.image.height() > preview.image.height(),
        "zoom source must be larger than the first preview"
    );
}

#[test]
fn jpeg_preview_is_published_downscaled_to_viewport() {
    let (_directory, path) = large_jpeg_fixture();
    let target = (400, 300);

    let preview = receive(
        viewer::load_image_preview_async(path, target),
        "JPEG preview",
    )
    .expect("JPEG preview must decode");
    let (width, height) = preview.image.dimensions();

    assert!(
        width <= target.0 && height <= target.1,
        "JPEG preview dimensions {width}x{height} exceed target {}x{}",
        target.0,
        target.1
    );
    assert!(
        width < 1600 || height < 1200,
        "JPEG preview must be smaller than the original dimensions"
    );
}
