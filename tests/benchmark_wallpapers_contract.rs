use std::path::{Path, PathBuf};

struct BenchmarkSources {
    wrapper: String,
    helper: String,
}

fn benchmark_sources() -> (PathBuf, BenchmarkSources) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wrapper_path = root.join("scripts").join("benchmark-wallpapers.ps1");
    let helper_path = root.join("scripts").join("benchmark_wallpapers_visual.py");
    let read = |path: &Path| {
        std::fs::read_to_string(path).unwrap_or_else(|error| {
            panic!("benchmark source must be readable at {path:?}: {error}")
        })
    };
    (
        wrapper_path.clone(),
        BenchmarkSources {
            wrapper: read(&wrapper_path),
            helper: read(&helper_path),
        },
    )
}

#[test]
fn wallpaper_benchmark_script_exists_and_declares_required_parameters() {
    let (_, sources) = benchmark_sources();

    for parameter in ["Directory", "Runs", "WidnoBinary", "TowavueBinary"] {
        assert!(
            sources.wrapper.contains(&format!("${parameter}")),
            "benchmark script must declare -{parameter}"
        );
    }
}

#[test]
fn wallpaper_benchmark_recursively_selects_supported_images() {
    let (_, sources) = benchmark_sources();
    let helper = sources.helper.to_ascii_lowercase();

    assert!(
        helper.contains("rglob(") && helper.contains(".is_file()"),
        "helper must recursively select files, equivalent to PowerShell -Recurse -File"
    );
    for extension in [
        ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".tif", ".tiff", ".webp", ".ico", ".svg", ".tga",
        ".pnm",
    ] {
        assert!(
            helper.contains(extension),
            "supported image extension {extension} must be included"
        );
    }
}

#[test]
fn wallpaper_benchmark_runs_both_apps_for_each_file_and_run() {
    let (_, sources) = benchmark_sources();
    let combined = format!("{}\n{}", sources.wrapper, sources.helper);
    let helper = sources.helper.to_ascii_lowercase();

    assert!(
        combined.contains("$Runs") && helper.contains("--runs"),
        "benchmark must be parameterized by the requested run count"
    );
    assert!(
        combined.contains("WidnoBinary")
            && combined.contains("TowavueBinary")
            && helper.contains("args.widno")
            && helper.contains("args.towavue"),
        "benchmark must invoke both application binaries"
    );
    assert!(
        helper.contains("subprocess.popen"),
        "helper must launch applications as subprocesses"
    );
    assert!(
        helper.contains("for run in range")
            && helper.contains("for path in files")
            && helper.contains("for name, executable"),
        "benchmark must loop over files and repeated runs"
    );
}

#[test]
fn visual_helper_normalizes_both_windows_before_starting_the_timer() {
    let (_, sources) = benchmark_sources();
    let helper = sources.helper.to_ascii_lowercase();
    let measure_start = helper
        .find("def measure(")
        .expect("visual helper must define the shared measure path");
    let measure = &helper[measure_start..];
    let timer = measure
        .find("started = time.perf_counter()")
        .expect("measure must define the benchmark start timestamp");
    let normalization = [
        "normalize_window(",
        "set_window_pos(",
        "setwindowpos(",
        "move_window(",
        "movewindow(",
    ]
    .iter()
    .find_map(|marker| measure[..timer].find(marker));

    assert!(
        helper.contains("800") && helper.contains("650"),
        "visual helper must use a common 800x650 benchmark geometry"
    );
    assert!(
        helper.contains("restore") || helper.contains("showwindow"),
        "visual helper must restore each window before applying geometry"
    );
    assert!(
        normalization.is_some(),
        "each measured process window must be normalized before the timer starts"
    );
    assert!(
        measure.contains("handles[0]"),
        "normalization must target the measured process window"
    );
    assert!(
        measure[normalization.expect("checked above")..].contains("started ="),
        "the metric must start only after window normalization"
    );
    assert!(
        sources.helper.contains("args.widno")
            && sources.helper.contains("args.towavue")
            && measure.contains("windows_for_process(process.pid)"),
        "both applications must use the same normalized measurement path"
    );
}

#[test]
fn wallpaper_benchmark_reports_per_file_samples_and_separate_percentiles() {
    let (_, sources) = benchmark_sources();
    let lower = format!("{}\n{}", sources.wrapper, sources.helper).to_ascii_lowercase();

    for marker in ["samples", "p50", "p95", "widno", "towavue"] {
        assert!(
            lower.contains(marker),
            "benchmark output must contain {marker} data"
        );
    }
    assert!(
        lower.contains("file") || lower.contains("path"),
        "benchmark output must identify each input file"
    );
    assert!(
        lower.contains("per_file"),
        "benchmark output must include per-file results"
    );
}

#[test]
fn wallpaper_benchmark_does_not_use_internal_widno_load_timing_metric() {
    let (_, sources) = benchmark_sources();

    assert!(
        !format!("{}\n{}", sources.wrapper, sources.helper).contains("WIDNO_LOAD_TIMING"),
        "benchmark result must not use the internal WIDNO_LOAD_TIMING metric"
    );
}
