const MAIN_SOURCE: &str = include_str!("../src/main.rs");

fn function_body(start_marker: &str, end_marker: &str) -> &'static str {
    let start = MAIN_SOURCE
        .find(start_marker)
        .unwrap_or_else(|| panic!("main.rs must keep {start_marker}"));
    let end = MAIN_SOURCE[start..]
        .find(end_marker)
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("{start_marker} must end before {end_marker}"));
    &MAIN_SOURCE[start..end]
}

#[test]
fn poll_image_publishes_preview_without_starting_full_decode() {
    let poll_image = function_body("fn poll_image(", "\n    fn handle_input(");
    let preview_success = poll_image
        .find("Ok(Ok(image))")
        .expect("poll_image must handle a successful preview");
    let preview_install = poll_image[preview_success..]
        .find("self.install_preview_image(ctx, image)")
        .map(|offset| preview_success + offset)
        .expect("preview must remain immediately publishable");

    assert!(
        !poll_image[preview_success..].contains("start_deferred_full_load()"),
        "poll_image must not automatically start full decode after preview publication"
    );
    assert!(
        !poll_image[preview_success..].contains("load_image_async_with_prepared_texture"),
        "poll_image must not invoke the full image loader after preview publication"
    );
    assert!(
        preview_install < poll_image.len(),
        "preview publication must remain in the successful preview branch"
    );
}

#[test]
fn zoom_above_one_uses_an_explicit_original_loader_seam() {
    let handle_input = function_body("fn handle_input(", "\n    fn image_size(");
    let seam = function_body(
        "fn ensure_original_for_zoom(",
        "\n    fn request_image_with_password(",
    );
    let full_loader = function_body("fn start_full_load(", "\n    fn start_deferred_full_load(");

    assert!(
        handle_input.contains("self.zoom > 1.0")
            && handle_input.contains("self.ensure_original_for_zoom("),
        "zoom interaction above 1.0 must call the explicit original-loader seam"
    );
    assert!(
        seam.contains("start_full_load(") || seam.contains("start_deferred_full_load("),
        "the zoom seam must delegate to the original/full-resolution loader"
    );
    assert!(
        full_loader.contains("load_image_async_with_prepared_texture_and_cancel("),
        "the delegated full-load seam must use the original/full-resolution loader"
    );
    assert!(
        full_loader.contains("self.loading = Some("),
        "the delegated full-load seam must preserve original availability through loading state"
    );
}

#[test]
fn preview_loader_and_publication_contracts_remain_intact() {
    let request_image = function_body(
        "fn request_image_with_password(",
        "\n    fn request_archive_entry(",
    );
    let poll_image = function_body("fn poll_image(", "\n    fn handle_input(");

    assert!(
        MAIN_SOURCE.contains("preview_loading: Option<Receiver<Result<LoadedImage, ViewerError>>>"),
        "preview must retain a dedicated receiver"
    );
    assert!(
        request_image.contains("load_image_preview_async("),
        "ordinary image requests must keep the preview loader"
    );
    assert!(
        poll_image.contains("self.install_preview_image(ctx, image)"),
        "poll_image must keep publishing preview pixels"
    );
    assert!(
        poll_image.contains("self.preview_loading = None"),
        "preview receiver lifecycle must remain explicit"
    );
}
