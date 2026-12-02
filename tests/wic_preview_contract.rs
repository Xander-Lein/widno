const VIEWER_SOURCE: &str = include_str!("../src/viewer.rs");

fn preview_loader_source() -> &'static str {
    let start = VIEWER_SOURCE
        .find("pub fn load_image_preview_async")
        .expect("viewer.rs must define load_image_preview_async");
    let end = VIEWER_SOURCE[start..]
        .find("\nfn load_jpeg_preview")
        .map(|offset| start + offset + 2)
        .expect("load_image_preview_async must precede load_jpeg_preview");
    &VIEWER_SOURCE[start..end]
}

#[test]
fn windows_preview_has_a_wic_gated_implementation() {
    assert!(
        VIEWER_SOURCE.contains("#[cfg(windows)]"),
        "Windows preview implementation must be gated with cfg(windows)"
    );

    let has_wic_api = [
        "Windows Imaging Component",
        "IWIC",
        "WICBitmap",
        "CoInitialize",
        "windows::Win32::Graphics::Imaging",
        "windows_sys::Win32::Graphics::Imaging",
    ]
    .iter()
    .any(|marker| VIEWER_SOURCE.contains(marker));

    assert!(
        has_wic_api,
        "cfg(windows) preview code must use a WIC or Windows Imaging/COM API"
    );
}

#[test]
fn portable_preview_fallback_remains_available() {
    assert!(
        VIEWER_SOURCE.contains("#[cfg(not(windows))]"),
        "portable preview implementation must remain explicitly available"
    );

    let loader = preview_loader_source();
    assert!(
        loader.contains("load_image("),
        "preview loader must retain the portable load_image fallback"
    );
}

#[test]
fn preview_loader_attempts_wic_before_jpeg_fallback() {
    let loader = preview_loader_source();
    let wic_attempt = [
        "load_wic_preview",
        "try_wic_preview",
        "wic_preview",
        "windows_preview",
    ]
    .iter()
    .find_map(|marker| loader.find(marker));
    let jpeg_path = loader
        .find("load_jpeg_preview")
        .expect("current JPEG preview path must remain covered by this contract");
    let fallback_seam = ["unwrap_or_else", "or_else", "if let Some", "match"]
        .iter()
        .any(|marker| loader.contains(marker));

    assert!(
        wic_attempt.is_some(),
        "load_image_preview_async must expose a WIC attempt/fallback seam"
    );
    assert!(
        wic_attempt.expect("checked above") < jpeg_path,
        "WIC must be attempted before the portable JPEG preview path"
    );
    assert!(
        fallback_seam,
        "WIC preview must have an explicit fallback seam"
    );
}
