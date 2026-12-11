#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use eframe::egui;

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 760.0])
            .with_title("Shader Lab \u{2013} \u{17e}iv\u{fd} editor shader\u{16f}"),
        ..Default::default()
    };
    eframe::run_native("Shader Lab", options, Box::new(|cc| Ok(Box::new(shader_lab_lib::App::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    eframe::WebLogger::init(log_filter()).ok();
    wasm_bindgen_futures::spawn_local(async {
        let canvas = eframe::web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("the_canvas_id"))
            .and_then(|e| e.dyn_into::<eframe::web_sys::HtmlCanvasElement>().ok())
            .expect("canvas #the_canvas_id nenalezen");
        let res = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(shader_lab_lib::App::new(cc)))))
            .await;
        if let Err(e) = res {
            eframe::web_sys::console::error_1(&e);
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn log_filter() -> log::LevelFilter {
    log::LevelFilter::Warn
}

#[cfg(target_os = "android")]
fn main() {}
