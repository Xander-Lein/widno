const MAIN_SOURCE: &str = include_str!("../src/main.rs");

fn function_body(name: &str, next_function: &str) -> &'static str {
    let start = MAIN_SOURCE
        .find(name)
        .unwrap_or_else(|| panic!("main.rs must keep {name}"));
    if next_function.is_empty() {
        return &MAIN_SOURCE[start..];
    }
    let end = MAIN_SOURCE[start..]
        .find(next_function)
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("{name} must end before {next_function}"));
    &MAIN_SOURCE[start..end]
}

fn directory_resolution_body() -> &'static str {
    MAIN_SOURCE
        .split("\n    fn ")
        .find(|body| {
            body.contains("is_dir()")
                && body.contains("read_dir")
                && body.contains("is_supported_image_path")
        })
        .unwrap_or_else(|| {
            panic!("main.rs must have a helper that resolves a directory to a supported image")
        })
}

#[test]
fn directory_helper_selects_the_first_supported_image_deterministically() {
    let helper = directory_resolution_body();

    assert!(
        helper.contains("sort"),
        "directory candidates must be sorted before selecting one"
    );
    assert!(
        helper.contains("first") || helper.contains(".next()"),
        "directory helper must select the first sorted supported image"
    );
}

#[test]
fn request_image_normalizes_directories_before_starting_any_decoder() {
    let request = function_body(
        "fn request_image_with_password(",
        "\n    fn request_archive_entry(",
    );

    assert!(
        request.contains("is_dir()"),
        "request_image must recognize directory input"
    );
    assert!(
        request.contains("read_dir") || request.contains("resolve"),
        "request_image must normalize a directory through the directory helper"
    );

    let normalization = request
        .find("is_dir()")
        .or_else(|| request.find("resolve"))
        .expect("directory normalization seam");
    let decoder = request
        .find("load_image_preview_async(")
        .or_else(|| request.find("load_image_async_with_prepared_texture_and_cancel("))
        .expect("request_image decoder call");
    assert!(
        normalization < decoder,
        "directory normalization must happen before the decoder is started"
    );
}

#[test]
fn initial_path_without_argument_is_guarded_before_decoder_startup() {
    let main = function_body("fn main()", "");

    assert!(
        main.contains("path.exists()") || main.contains("path.is_file()"),
        "initial_path must be validated before it can reach a decoder"
    );
    assert!(
        main.contains("if let Some") || main.contains("filter"),
        "decoder startup must be conditional on a valid initial path"
    );
    assert!(
        main.contains("initial_path.is_none()")
            || main.contains("initial_path.as_ref()")
            || main.contains("initial_path ="),
        "the no-argument initial state must be explicit"
    );
}

#[test]
fn empty_or_unreadable_directories_have_explicit_state_instead_of_load_image() {
    let helper = directory_resolution_body();

    assert!(
        helper.contains("map_err")
            || helper.contains("read_dir(") && helper.contains("Err")
            || helper.contains("unwrap_or_else"),
        "unreadable directories must produce an explicit error/state"
    );
    assert!(
        helper.contains("empty") || helper.contains("no supported") || helper.contains("None"),
        "empty directories must produce an explicit empty/error state"
    );
    assert!(
        !helper.contains("load_image("),
        "directory resolution must not pass the directory to load_image"
    );
}
