const MAIN_SOURCE: &str = include_str!("../src/main.rs");

fn source_body(start_marker: &str, end_marker: Option<&str>) -> &'static str {
    let start = MAIN_SOURCE
        .find(start_marker)
        .unwrap_or_else(|| panic!("main.rs must keep {start_marker}"));
    let end = end_marker
        .and_then(|marker| MAIN_SOURCE[start..].find(marker))
        .map(|offset| start + offset)
        .unwrap_or(MAIN_SOURCE.len());
    &MAIN_SOURCE[start..end]
}

#[test]
fn main_prewarms_initial_preview_before_native_start() {
    let main = source_body("fn main()", None);
    let preview_call = main
        .find("load_image_preview_async(")
        .expect("main() must prewarm the initial image preview");
    let run_native = main
        .find("eframe::run_native(")
        .expect("main() must start eframe");

    assert!(
        preview_call < run_native,
        "initial preview must be started before eframe::run_native"
    );

    let receiver_binding = main[..preview_call]
        .rfind("let ")
        .expect("prewarmed preview receiver must be bound before the preview call");
    assert!(
        main[receiver_binding..preview_call].contains("receiver"),
        "main() must keep the prewarmed preview receiver for the app constructor"
    );

    let constructor = main[run_native..]
        .find("WidnoApp::new(cc,")
        .map(|offset| run_native + offset)
        .expect("WidnoApp::new must receive the prewarmed preview receiver");
    assert!(
        constructor > preview_call,
        "the prewarmed receiver must be passed into WidnoApp::new"
    );
}

#[test]
fn constructor_preloads_receiver_and_initial_image_skips_duplicate_preview() {
    let constructor = source_body(
        "fn new(",
        Some("\n    fn request_image(&mut self, path: PathBuf)"),
    );

    assert!(
        constructor.contains("Receiver<Result<LoadedImage, ViewerError>>"),
        "WidnoApp::new must accept the prewarmed preview receiver"
    );
    assert!(
        constructor.contains("preview_loading: Some(")
            || constructor.contains("preview_loading: preview_receiver"),
        "WidnoApp::new must preload preview_loading with the received state"
    );
    assert!(
        constructor.contains("request_image_without_preview("),
        "the ordinary initial image must use the non-preview request path"
    );
    assert!(
        !constructor.contains("app.request_image("),
        "the initial image must not enqueue a duplicate preview"
    );
}
