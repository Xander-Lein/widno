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
fn arrow_navigation_reuses_the_preview_then_deferred_full_pipeline() {
    let handle_input = function_body("fn handle_input(", "\n    fn image_size(");
    let request_image = function_body(
        "fn request_image_with_password(",
        "\n    fn request_archive_entry(",
    );

    assert!(
        handle_input.contains("Key::ArrowRight") && handle_input.contains("Key::ArrowLeft"),
        "arrow navigation must remain supported"
    );
    assert!(
        handle_input.contains("self.request_image(path)"),
        "arrow navigation must request the next ordinary image through request_image"
    );
    assert!(
        request_image.contains("self.preview_loading = Some(load_image_preview_async(")
            && request_image.contains("self.pending_full_path = Some(path.clone())"),
        "the image navigation path must enqueue preview and retain deferred full-load state"
    );
    assert!(
        handle_input.contains("maybe_start_deferred_full_load()"),
        "arrow navigation must invoke the deferred full-load seam"
    );
    let navigation_start = handle_input
        .find("if navigation != 0")
        .expect("handle_input must process navigation");
    let deferred_start = handle_input
        .rfind("self.maybe_start_deferred_full_load();")
        .expect("handle_input must defer full loading");
    assert!(
        navigation_start < deferred_start,
        "navigation must cancel stale deferred full loading before starting another decode"
    );
}

#[test]
fn fit_to_window_uses_available_area_without_an_upscale_cap() {
    let image_size = function_body("fn image_size(", "\n    fn save_current_image(");
    let fit_branch = image_size
        .find("if self.fit_to_window")
        .map(|offset| &image_size[offset..])
        .expect("image_size must retain fit-to-window behavior");

    assert!(
        fit_branch.contains("available.x / native.x")
            && fit_branch.contains("available.y / native.y"),
        "fit-to-window must derive scale from both available dimensions"
    );
    assert!(
        !fit_branch.contains(".min(1.0)"),
        "fit-to-window preview must be allowed to scale up to the available area"
    );
}
