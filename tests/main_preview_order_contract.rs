const MAIN_SOURCE: &str = include_str!("../src/main.rs");

fn function_body(name: &str, next_function: &str) -> &'static str {
    let start = MAIN_SOURCE
        .find(name)
        .unwrap_or_else(|| panic!("main.rs must keep {name}"));
    let end = MAIN_SOURCE[start..]
        .find(next_function)
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("{name} must end before {next_function}"));
    &MAIN_SOURCE[start..end]
}

#[test]
fn ordinary_images_publish_preview_before_starting_full_loader() {
    let request_image = function_body(
        "fn request_image_with_password(",
        "\n    fn request_archive_entry(",
    );
    let poll_image = function_body("fn poll_image(", "\n    fn handle_input(");
    let fallback = function_body(
        "fn start_full_after_preview_failure(",
        "\n    fn request_image_with_password(",
    );

    assert!(
        MAIN_SOURCE.contains("preview_loading: Option<Receiver<Result<LoadedImage, ViewerError>>>"),
        "ordinary-image preview must have a separate pending receiver"
    );
    assert!(
        MAIN_SOURCE.contains("loading: Option<Receiver<Result<LoadedImage, ViewerError>>>"),
        "full-resolution loading must have a separate receiver/state"
    );
    assert!(
        MAIN_SOURCE.contains("pending_path: Option<PathBuf>"),
        "the requested image must remain represented as pending state"
    );
    assert!(
        request_image.contains("self.preview_loading = Some(load_image_preview_async("),
        "ordinary image requests must enqueue the preview"
    );
    assert!(
        !request_image.contains("load_image_async_with_prepared_texture_and_cancel("),
        "ordinary image requests must not start full decoding before preview publication"
    );

    let preview_poll = poll_image
        .find("if let Some(receiver) = &self.preview_loading")
        .expect("poll_image must poll the preview receiver");
    let preview_success = poll_image[preview_poll..]
        .find("Ok(Ok(image))")
        .map(|offset| preview_poll + offset)
        .expect("preview polling must handle successful publication");
    let preview_install = poll_image[preview_success..]
        .find("self.install_preview_image(ctx, image)")
        .map(|offset| preview_success + offset)
        .expect("preview success must install the preview image");
    assert!(
        !poll_image[preview_success..].contains("pending_full_ready_at"),
        "preview success must not schedule an automatic full-load state"
    );
    assert!(
        !poll_image[preview_success..].contains("start_deferred_full_load()"),
        "preview success must not start deferred full decode"
    );
    assert!(
        !poll_image[preview_success..]
            .contains("load_image_async_with_prepared_texture_and_cancel("),
        "preview success must not invoke the full loader"
    );
    assert!(
        preview_install < poll_image.len()
            && poll_image[preview_success..].contains("self.preview_loading = None"),
        "preview success must remain immediately publishable and clear its receiver"
    );
    assert!(
        poll_image.contains("Ok(Err(_))")
            && poll_image.contains("self.start_full_after_preview_failure()"),
        "preview errors must preserve an explicit fallback seam"
    );
    assert!(
        fallback.contains("self.start_deferred_full_load()"),
        "preview fallback must retain the deferred/original loader path"
    );
}

#[test]
fn archive_loader_does_not_use_preview_path() {
    let archive_request = function_body("fn request_archive_entry(", "\n    fn request_pdf_page(");

    assert!(
        archive_request.contains("load_archive_entry_async_with_prepared_texture_and_cancel("),
        "archive images must retain the archive loader"
    );
    assert!(
        !archive_request.contains("preview_loading")
            && !archive_request.contains("load_image_preview_async("),
        "archive loading must not enqueue or publish an ordinary-image preview"
    );
}
