//! Android entry point for the Serein client.
//!
//! The UI and Discord protocol crates are linked directly; platform-specific desktop
//! startup is intentionally not imported into this Android binary.

use android_activity::AndroidApp;
use eframe::{egui, NativeOptions};

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let options = NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "Serein",
        options,
        Box::new(|creation| {
            creation.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(SereinAndroid::default()))
        }),
    ) {
        eprintln!("Serein Android startup failed: {error}");
    }
}

#[derive(Default)]
struct SereinAndroid {
    show_details: bool,
}

impl eframe::App for SereinAndroid {
    fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(24.0);
            ui.heading("Serein");
            ui.label("Discord client · Android");
            ui.add_space(16.0);
            ui.label("The Android runtime is running.");
            ui.label("The shared Rust UI, API and Gateway crates are linked into this app.");
            ui.add_space(12.0);
            ui.separator();
            ui.label("Account sign-in and the mobile navigation flow are the next integration stage.");
            ui.add_space(12.0);
            if ui.button("Build information").clicked() {
                self.show_details = !self.show_details;
            }
            if self.show_details {
                ui.group(|ui| {
                    ui.label(format!("Architecture: {}", std::env::consts::ARCH));
                    ui.label("Renderer: eframe / wgpu");
                    ui.label("Runtime: Android NativeActivity");
                });
            }
        });
    }
}
