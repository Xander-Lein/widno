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
    let handle_input = function_body("fn handle_input(", "\n    fn image_size(");
    let maybe_start = function_body(
        "fn maybe_start_deferred_full_load(",
        "\n    fn request_image_with_password(",
    );
    let start_deferred = function_body(
        "fn start_deferred_full_load(",
        "\n    fn ensure_original_for_zoom(",
    );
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
    let preview_failure = poll_image[preview_success..]
        .find("Ok(Err(_))")
        .map(|offset| preview_success + offset)
        .expect("preview polling must retain an explicit failure branch");
    let preview_success_body = &poll_image[preview_success..preview_failure];
    let preview_install = preview_success_body
        .find("self.install_preview_image(ctx, image)")
        .map(|offset| preview_success + offset)
        .expect("preview success must install the preview image");
    let deferred_schedule = preview_success_body
        .find("self.pending_full_ready_at = Some(")
        .map(|offset| preview_success + offset)
        .expect("preview success must schedule deferred full loading");
    assert!(
        preview_install < deferred_schedule,
        "preview image must be installed before deferred full-load scheduling"
    );
    assert!(
        !preview_success_body.contains("start_deferred_full_load()"),
        "preview success must not start deferred full decode in the same update"
    );
    assert!(
        !preview_success_body.contains("load_image_async_with_prepared_texture_and_cancel("),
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
        handle_input.contains("self.maybe_start_deferred_full_load();"),
        "handle_input must invoke the deferred full-load seam"
    );
    assert!(
        maybe_start.contains("pending_full_ready_at")
            && maybe_start.contains("self.start_deferred_full_load()"),
        "the deferred seam must consume the readiness schedule"
    );
    assert!(
        start_deferred.contains("self.start_full_load(path, password)"),
        "the deferred helper must start the full loader"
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
