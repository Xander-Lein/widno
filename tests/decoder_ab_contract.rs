const VIEWER_SOURCE: &str = include_str!("../src/viewer.rs");

fn preview_loader_source() -> &'static str {
    let start = VIEWER_SOURCE
        .find("pub fn load_image_preview_async")
        .expect("viewer.rs must define load_image_preview_async");
    let end = VIEWER_SOURCE[start..]
        .find("\n#[cfg(windows)]")
        .map(|offset| start + offset)
        .expect("preview loader must precede WIC implementation");
    &VIEWER_SOURCE[start..end]
}

#[test]
fn production_preview_keeps_wic_first_without_decoder_override_env() {
    let loader = preview_loader_source();
    assert!(
        !VIEWER_SOURCE.contains("WIDNO_PREVIEW_DECODER"),
        "production preview must not depend on the rejected decoder override env"
    );
    let wic = loader
        .find("load_wic_preview")
        .expect("WIC preview path must remain available");
    let jpeg = loader
        .find("load_jpeg_preview")
        .expect("JPEG fallback path must remain available");
    assert!(
        wic < jpeg,
        "production preview must keep WIC before JPEG fallback"
    );
}

#[test]
fn full_image_loader_uses_wic_before_generic_fallback() {
    let source = VIEWER_SOURCE;
    let start = source
        .find("pub fn load_image(")
        .expect("viewer.rs must define load_image");
    let end = source[start..]
        .find("\npub fn load_image_preview_async(")
        .map(|offset| start + offset)
        .expect("load_image must precede the preview loader");
    let load_image = &source[start..end];

    assert!(
        load_image.contains("load_wic_full(&path)"),
        "full JPEG loads must try WIC before image::ImageReader"
    );
    assert!(
        source.contains("fn load_wic_full("),
        "viewer must expose a dedicated full-resolution WIC decoder seam"
    );
}

#[test]
fn selectable_decoder_order_keeps_wic_jpeg_and_generic_fallbacks() {
    let loader = preview_loader_source();

    for marker in ["load_wic_preview", "load_jpeg_preview", "load_image("] {
        assert!(
            loader.contains(marker),
            "preview loader must retain {marker} as an available path"
        );
    }
    assert!(
        loader.contains("or_else") || loader.contains("match") || loader.contains("if "),
        "preview decoder selection must retain an explicit fallback chain"
    );
    assert!(
        VIEWER_SOURCE.contains("#[cfg(windows)]")
            && VIEWER_SOURCE.contains("Win32::Graphics::Imaging"),
        "the Windows WIC implementation must remain available"
    );
}

#[test]
fn wic_first_order_keeps_jpeg_fallback_after_wic() {
    let loader = preview_loader_source();
    let wic = loader
        .find("load_wic_preview")
        .expect("WIC preview decoder must remain in the loader");
    let jpeg = loader
        .find("load_jpeg_preview")
        .expect("JPEG preview decoder must remain in the loader");

    assert!(
        wic < jpeg,
        "JPEG must remain a fallback after the production WIC-first attempt"
    );
}
