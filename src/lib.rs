pub mod api;
pub mod model;
pub mod ui;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use api::SpacetimeClient;
use model::DashboardData;
use ui::Screen;

pub struct HarnessApp {
    screen: Screen,
    server_url: String,
    database: String,
    auto_refresh: bool,
    data: Arc<Mutex<DashboardData>>,
    last_fetch: Instant,
    fetch_in_flight: Arc<Mutex<bool>>,
}

impl Default for HarnessApp {
    fn default() -> Self {
        Self {
            screen: Screen::Dashboard,
            server_url: "http://127.0.0.1:3001".to_string(),
            database: "harness".to_string(),
            auto_refresh: true,
            data: Arc::new(Mutex::new(DashboardData::default())),
            last_fetch: Instant::now() - std::time::Duration::from_secs(10),
            fetch_in_flight: Arc::new(Mutex::new(false)),
        }
    }
}

impl HarnessApp {
    fn trigger_fetch(&self, ctx: &egui::Context) {
        let mut in_flight = self.fetch_in_flight.lock().unwrap();
        if *in_flight {
            return;
        }
        *in_flight = true;

        let server = self.server_url.clone();
        let db = self.database.clone();
        let data = Arc::clone(&self.data);
        let flag = Arc::clone(&self.fetch_in_flight);
        let ctx = ctx.clone();

        std::thread::spawn(move || {
            let client = SpacetimeClient::new(&server, &db);
            let result = client.fetch_all();
            *data.lock().unwrap() = result;
            *flag.lock().unwrap() = false;
            ctx.request_repaint();
        });
    }
}

impl eframe::App for HarnessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.auto_refresh && self.last_fetch.elapsed().as_secs() >= 5 {
            self.last_fetch = Instant::now();
            self.trigger_fetch(ctx);
        }

        egui::TopBottomPanel::top("nav_bar").show(ctx, |ui| {
            if let Some(next) = ui::render_nav(ui, &self.screen) {
                self.screen = next;
            }
            ui.horizontal(|ui| {
                if ui.button("Refresh Now").clicked() {
                    self.last_fetch = Instant::now();
                    self.trigger_fetch(ctx);
                }
                let in_flight = *self.fetch_in_flight.lock().unwrap();
                if in_flight {
                    ui.spinner();
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let data = self.data.lock().unwrap().clone();
                let next = match &self.screen {
                    Screen::Dashboard => ui::render_dashboard(ui, &data),
                    Screen::Completed => ui::render_completed(ui, &data),
                    Screen::Reports => {
                        ui::render_reports(ui, &data);
                        None
                    }
                    Screen::GoalDetail(key) => ui::render_goal_detail(ui, key, &data),
                    Screen::Settings => {
                        ui::render_settings(
                            ui,
                            &mut self.server_url,
                            &mut self.database,
                            &mut self.auto_refresh,
                        );
                        None
                    }
                };
                if let Some(next) = next {
                    self.screen = next;
                }
            });
        });
    }
}

pub fn run_native() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 700.0])
            .with_title("Harness Dashboard"),
        ..Default::default()
    };
    eframe::run_native(
        "Harness Dashboard",
        options,
        Box::new(|_cc| Ok(Box::new(HarnessApp::default()))),
    )
}

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Harness Dashboard",
        options,
        Box::new(|_cc| Ok(Box::new(HarnessApp::default()))),
    )
    .unwrap();
}
