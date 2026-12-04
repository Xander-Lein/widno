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
fn gui_repaint_polling_interval_is_strictly_faster_than_100ms() {
    let interval_marker = "ctx.request_repaint_after(Duration::from_millis(";
    let start = MAIN_SOURCE
        .find(interval_marker)
        .expect("GUI update must schedule a repaint for loading polling");
    let value_start = start + interval_marker.len();
    let value_end = MAIN_SOURCE[value_start..]
        .find(')')
        .map(|offset| value_start + offset)
        .expect("repaint interval must close its millisecond argument");
    let interval_ms: u64 = MAIN_SOURCE[value_start..value_end]
        .trim()
        .parse()
        .expect("repaint interval must be a literal millisecond value");

    assert!(
        interval_ms < 100,
        "loading polling must run more often than every 100ms, got {interval_ms}ms"
    );
}

#[test]
fn preview_publication_defers_full_decode_to_a_later_state_transition() {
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

    assert!(
        poll_image.contains("pending_full_path"),
        "preview completion must retain an explicit pending full-load state"
    );
    assert!(
        poll_image.contains("pending_full_ready_at"),
        "preview success must explicitly schedule the deferred full-load transition"
    );

    let preview_success = poll_image
        .find("Ok(Ok(image))")
        .expect("poll_image must handle successful preview publication");
    let preview_failure = poll_image[preview_success..]
        .find("Ok(Err(_))")
        .map(|offset| preview_success + offset)
        .expect("preview polling must retain an explicit failure branch");
    let preview_success_body = &poll_image[preview_success..preview_failure];
    let preview_install = preview_success_body
        .find("self.install_preview_image(ctx, image)")
        .expect("preview success must install the preview image");
    let deferred_schedule = preview_success_body
        .find("self.pending_full_ready_at = Some(")
        .expect("preview success must schedule the deferred full-load transition");
    assert!(
        preview_install < deferred_schedule,
        "preview image must be installed before deferred full-load scheduling"
    );
    assert!(
        !preview_success_body.contains("start_deferred_full_load()")
            && !preview_success_body.contains("load_image_async_with_prepared_texture_and_cancel("),
        "preview publication must not start full decoding in the same GUI update"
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
}

#[test]
fn preview_contract_keeps_independent_loader_and_fallbacks() {
    let viewer_source = include_str!("../src/viewer.rs");

    assert!(
        viewer_source.contains("pub fn load_image_preview_async("),
        "preview must remain a dedicated async loader"
    );
    assert!(
        viewer_source.contains("const MAX_PREVIEW_DIMENSION: u32"),
        "preview must retain a bounded target dimension"
    );
    assert!(
        viewer_source.contains("load_wic_preview")
            && viewer_source.contains("load_jpeg_preview")
            && viewer_source.contains("load_image(&path)"),
        "WIC, JPEG, and portable preview fallbacks must remain available"
    );
}
