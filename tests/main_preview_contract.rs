const MAIN_SOURCE: &str = include_str!("../src/main.rs");

fn request_image_body() -> &'static str {
    let start = MAIN_SOURCE
        .find("fn request_image_with_password(")
        .expect("main.rs must keep request_image_with_password");
    let end = MAIN_SOURCE[start..]
        .find("\n    fn request_archive_entry(")
        .map(|offset| start + offset)
        .expect("request_image_with_password must end before archive entry loading");
    &MAIN_SOURCE[start..end]
}

#[test]
fn main_keeps_preview_loading_separate_and_preserves_archive_loader() {
    let request_image = request_image_body();

    assert!(
        MAIN_SOURCE.contains("preview_loading: Option<Receiver<Result<LoadedImage, ViewerError>>>"),
        "WidnoApp must have a separate preview receiver"
    );
    assert!(
        MAIN_SOURCE.contains("load_image_preview_async("),
        "main.rs must call viewer::load_image_preview_async for ordinary images"
    );
    assert!(
        request_image.contains("self.preview_loading = Some(load_image_preview_async("),
        "ordinary image requests must publish through the separate preview receiver"
    );
    assert!(
        MAIN_SOURCE.contains("load_archive_entry_async_with_prepared_texture_and_cancel("),
        "archive requests must retain the archive loader"
    );
    assert!(
        request_image.find("if archive::archive_kind(&path).is_some()")
            < request_image.find("self.preview_loading = Some(load_image_preview_async("),
        "preview loading must be in the ordinary-image path, not the archive path"
    );
}
