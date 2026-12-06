//! Desktop binary entry point for the Wiwitool UI.

fn main() {
    #[cfg(not(target_family = "wasm"))]
    wiwitool_ui::run_app();
}
