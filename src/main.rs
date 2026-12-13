use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicU32, Ordering};

const SAMPLE_RATE: u32 = 48_000;
const FRAME_SIZE: usize = nnnoiseless::DenoiseState::FRAME_SIZE;
const MAX_BUFFER_SAMPLES: usize = SAMPLE_RATE as usize * 2;
const GITHUB_URL: &str = "https://github.com/SimonWalther-Dev/Open-Noice-Canceling";
const PAYPAL_URL: &str = "https://www.paypal.me/SimonWaltherDev";
const KOFI_URL: &str = "https://ko-fi.com/simonwaltherdev";

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Language { English, German, Spanish, French, Italian, Dutch, Polish, Portuguese, Turkish }

impl Default for Language { fn default() -> Self { Self::English } }

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Theme { Dark, Light }

impl Default for Theme { fn default() -> Self { Self::Dark } }

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings { language: Language, theme: Theme }

impl Default for Settings {
    fn default() -> Self { Self { language: Language::English, theme: Theme::Dark } }
}

#[derive(PartialEq)]
enum Page { Dashboard, Settings }

struct AudioEngine {
    stop: mpsc::Sender<()>,
    events: mpsc::Receiver<String>,
}

struct App {
    settings: Settings,
    page: Page,
    show_donate: bool,
    audio: Option<AudioEngine>,
    status: String,
    error: Option<String>,
    input_level: Arc<AtomicU32>,
    session_started: Option<Instant>,
    show_visualizer: bool,
    reduce_motion: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = cc.storage
            .and_then(|s| eframe::get_value::<Settings>(s, eframe::APP_KEY))
            .unwrap_or_default();
        let mut app = Self {
            settings, page: Page::Dashboard, show_donate: false, audio: None,
            status: String::new(), error: None,
            input_level: Arc::new(AtomicU32::new(0.0_f32.to_bits())),
            session_started: None, show_visualizer: true, reduce_motion: false,
        };
        app.status = app.t("Ready — audio processing is stopped.", "Bereit — Audioverarbeitung ist ausgeschaltet.");
        app.apply_theme(&cc.egui_ctx);
        app
    }

    fn t(&self, en: &str, de: &str) -> String {
        match self.settings.language {
            Language::German => de.to_owned(),
            Language::English => en.to_owned(),
            Language::Spanish => match en {
                "Dashboard" => "Panel".into(), "Settings" => "Ajustes".into(), "Donate" => "Donar".into(),
                "Start processing" => "Iniciar procesamiento".into(), "Stop processing" => "Detener procesamiento".into(),
                "Audio processing" => "Procesamiento de audio".into(), "Noise reduction" => "Reducción de ruido".into(),
                "Appearance" => "Apariencia".into(), "Language" => "Idioma".into(), "Dark" => "Oscuro".into(),
                "Light" => "Claro".into(), "Ready — audio processing is stopped." => "Listo — el procesamiento está detenido.".into(),
                _ => en.into(),
            },
            Language::French => match en {
                "Dashboard" => "Tableau de bord".into(), "Settings" => "Paramètres".into(), "Donate" => "Faire un don".into(),
                "Start processing" => "Démarrer le traitement".into(), "Stop processing" => "Arrêter le traitement".into(),
                "Audio processing" => "Traitement audio".into(), "Noise reduction" => "Réduction du bruit".into(),
                "Appearance" => "Apparence".into(), "Language" => "Langue".into(), "Dark" => "Sombre".into(),
                "Light" => "Clair".into(), _ => en.into(),
            },
            Language::Italian => match en {
                "Dashboard" => "Pannello".into(), "Settings" => "Impostazioni".into(), "Donate" => "Dona".into(),
                "Start processing" => "Avvia elaborazione".into(), "Stop processing" => "Ferma elaborazione".into(),
                "Audio processing" => "Elaborazione audio".into(), "Noise reduction" => "Riduzione del rumore".into(),
                "Appearance" => "Aspetto".into(), "Language" => "Lingua".into(), "Dark" => "Scuro".into(),
                "Light" => "Chiaro".into(), _ => en.into(),
            },
            Language::Dutch => match en {
                "Dashboard" => "Overzicht".into(), "Settings" => "Instellingen".into(), "Donate" => "Doneren".into(),
                "Start processing" => "Verwerking starten".into(), "Stop processing" => "Verwerking stoppen".into(),
                "Audio processing" => "Audioverwerking".into(), "Noise reduction" => "Ruisonderdrukking".into(),
                "Appearance" => "Weergave".into(), "Language" => "Taal".into(), "Dark" => "Donker".into(),
                "Light" => "Licht".into(), _ => en.into(),
            },
            Language::Polish => match en {
                "Dashboard" => "Pulpit".into(), "Settings" => "Ustawienia".into(), "Donate" => "Wesprzyj".into(),
                "Start processing" => "Rozpocznij przetwarzanie".into(), "Stop processing" => "Zatrzymaj przetwarzanie".into(),
                "Audio processing" => "Przetwarzanie audio".into(), "Noise reduction" => "Redukcja szumów".into(),
                "Appearance" => "Wygląd".into(), "Language" => "Język".into(), "Dark" => "Ciemny".into(),
                "Light" => "Jasny".into(), _ => en.into(),
            },
            Language::Portuguese => match en {
                "Dashboard" => "Painel".into(), "Settings" => "Configurações".into(), "Donate" => "Doar".into(),
                "Start processing" => "Iniciar processamento".into(), "Stop processing" => "Parar processamento".into(),
                "Audio processing" => "Processamento de áudio".into(), "Noise reduction" => "Redução de ruído".into(),
                "Appearance" => "Aparência".into(), "Language" => "Idioma".into(), "Dark" => "Escuro".into(),
                "Light" => "Claro".into(), _ => en.into(),
            },
            Language::Turkish => match en {
                "Dashboard" => "Kontrol paneli".into(), "Settings" => "Ayarlar".into(), "Donate" => "Bağış yap".into(),
                "Start processing" => "İşlemeyi başlat".into(), "Stop processing" => "İşlemeyi durdur".into(),
                "Audio processing" => "Ses işleme".into(), "Noise reduction" => "Gürültü azaltma".into(),
                "Appearance" => "Görünüm".into(), "Language" => "Dil".into(), "Dark" => "Koyu".into(),
                "Light" => "Açık".into(), _ => en.into(),
            },
        }
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = match self.settings.theme {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        };
        visuals.selection.bg_fill = egui::Color32::from_rgb(235, 145, 55);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(220, 125, 40);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(190, 105, 35);
        ctx.set_visuals(visuals);
    }

    fn start_audio(&mut self) {
        if self.audio.is_some() { return; }
        let (stop_tx, stop_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let meter = Arc::clone(&self.input_level);
        thread::spawn(move || {
            if let Err(e) = run_audio(stop_rx, event_tx.clone(), meter) {
                let _ = event_tx.send(format!("Audio error: {e}"));
            }
        });
        self.audio = Some(AudioEngine { stop: stop_tx, events: event_rx });
        self.status = self.t("Starting audio engine…", "Audio-Engine wird gestartet…");
        self.error = None;
    }

    fn stop_audio(&mut self) {
        if let Some(engine) = self.audio.take() { let _ = engine.stop.send(()); }
        self.session_started = None;
        self.input_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.status = self.t("Audio processing stopped.", "Audioverarbeitung gestoppt.");
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.settings);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let space_pressed = ctx.input(|i| i.key_pressed(egui::Key::Space));
        if space_pressed && !ctx.wants_keyboard_input() {
            if self.audio.is_some() { self.stop_audio(); } else { self.start_audio(); }
        }
        if let Some(engine) = &self.audio {
            if let Ok(message) = engine.events.try_recv() {
                if message.starts_with("RUNNING") {
                    self.session_started = Some(Instant::now());
                    self.status = self.t("Audio processing is running locally.", "Audioverarbeitung läuft lokal.");
                } else {
                    self.error = Some(message.clone());
                    self.status = self.t("Audio engine stopped.", "Audio-Engine gestoppt.");
                    self.audio = None;
                }
            }
        }

        let accent = egui::Color32::from_rgb(235, 145, 55);
        egui::SidePanel::left("sidebar").exact_width(206.0).show(ctx, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("◉").size(28.0).color(accent).strong());
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("OPEN NOICE").strong().size(16.0));
                    ui.label(egui::RichText::new("CANCELING").size(11.0).color(egui::Color32::GRAY));
                });
            });
            ui.add_space(30.0);
            if ui.selectable_label(self.page == Page::Dashboard, format!("▦  {}", self.t("Dashboard", "Dashboard"))).clicked() { self.page = Page::Dashboard; }
            if ui.selectable_label(self.page == Page::Settings, format!("⚙  {}", self.t("Settings", "Einstellungen"))).clicked() { self.page = Page::Settings; }
            ui.add_space(10.0);
            if ui.button(format!("♡  {}", self.t("Donate", "Spenden"))).clicked() { self.show_donate = true; }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.hyperlink_to("GitHub ↗", GITHUB_URL);
                ui.label(egui::RichText::new("v0.2.0 • Early development").size(10.0).color(egui::Color32::GRAY));
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);
            match self.page {
                Page::Dashboard => {
                    ui.heading(self.t("Dashboard", "Dashboard"));
                    ui.label(egui::RichText::new(self.t("Private, local microphone noise suppression.", "Private, lokale Rauschunterdrückung für dein Mikrofon.")).color(egui::Color32::GRAY));
                    ui.add_space(22.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("●").color(if self.audio.is_some() { egui::Color32::GREEN } else { egui::Color32::GRAY }).size(20.0));
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(self.t("Audio processing", "Audioverarbeitung")).strong().size(18.0));
                                ui.label(&self.status);
                            });
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if self.audio.is_some() {
                                if ui.button(self.t("Stop processing", "Verarbeitung stoppen")).clicked() { self.stop_audio(); }
                            } else if ui.add(egui::Button::new(self.t("Start processing", "Verarbeitung starten")).fill(accent)).clicked() {
                                self.start_audio();
                            }
                        });
                    });
                    ui.add_space(16.0);
                    ui.columns(2, |cols| {
                        egui::Frame::group(cols[0].style()).show(&mut cols[0], |ui| {
                            ui.label(egui::RichText::new(self.t("Noise reduction", "Rauschunterdrückung")).strong());
                            ui.add_space(5.0);
                            ui.label(self.t("RNNoise processing", "RNNoise-Verarbeitung"));
                            ui.label(egui::RichText::new(self.t("Local • No cloud • No account", "Lokal • Keine Cloud • Kein Konto")).color(egui::Color32::GREEN).small());
                        });
                        egui::Frame::group(cols[1].style()).show(&mut cols[1], |ui| {
                            ui.label(egui::RichText::new(self.t("Audio devices", "Audiogeräte")).strong());
                            ui.add_space(5.0);
                            ui.label(self.t("System default input and output", "System-Standard für Ein- und Ausgabe"));
                            ui.label(egui::RichText::new("48 kHz • f32 (prototype requirement)").color(egui::Color32::GRAY).small());
                        });
                    });
                    ui.add_space(16.0);
                    let level = f32::from_bits(self.input_level.load(Ordering::Relaxed)).clamp(0.0, 1.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(self.t("Live microphone", "Live-Mikrofon")).strong().size(16.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let active = self.audio.is_some();
                                let color = if active { egui::Color32::from_rgb(90, 205, 135) } else { egui::Color32::GRAY };
                                ui.label(egui::RichText::new(if active { "● LIVE" } else { "● IDLE" }).color(color).strong().small());
                            });
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(self.t("Input level", "Eingangspegel"));
                            ui.add(egui::ProgressBar::new(level).desired_width(ui.available_width()).show_percentage());
                        });
                        if self.show_visualizer {
                            let desired = egui::vec2(ui.available_width(), 58.0);
                            let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
                            let painter = ui.painter_at(rect);
                            let time = ctx.input(|i| i.time) as f32;
                            let bars = 48;
                            let gap = 3.0;
                            let bar_width = (rect.width() - gap * (bars - 1) as f32) / bars as f32;
                            for i in 0..bars {
                                let phase = i as f32 * 0.31 + time * if self.reduce_motion { 0.0 } else { 3.2 };
                                let envelope = (phase.sin().abs() * 0.55 + 0.18) * level;
                                let height = (4.0 + envelope * rect.height()).min(rect.height());
                                let x = rect.left() + i as f32 * (bar_width + gap);
                                let bar = egui::Rect::from_min_size(egui::pos2(x, rect.center().y - height * 0.5), egui::vec2(bar_width, height));
                                let color = egui::Color32::from_rgb(235, (145.0 + envelope * 65.0) as u8, 55);
                                painter.rect_filled(bar, 2.0, color);
                            }
                        }
                        if let Some(started) = self.session_started {
                            let elapsed = started.elapsed().as_secs();
                            ui.label(egui::RichText::new(format!("{}: {:02}:{:02}", self.t("Session", "Sitzung"), elapsed / 60, elapsed % 60)).small().color(egui::Color32::GRAY));
                        }
                    });
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(self.t("Prototype notice", "Hinweis zum Prototyp")).strong());
                    ui.label(self.t(
                        "This is an early audio prototype. It currently uses the default microphone and speakers/headphones, requires 48 kHz f32 devices, and does not create a virtual microphone. Use headphones to prevent feedback.",
                        "Dies ist ein früher Audio-Prototyp. Er verwendet derzeit das Standardmikrofon und die Standardausgabe, benötigt 48-kHz-f32-Geräte und erstellt noch kein virtuelles Mikrofon. Verwende Kopfhörer, um Rückkopplungen zu vermeiden."
                    ));
                    if let Some(err) = &self.error {
                        ui.add_space(10.0);
                        ui.colored_label(egui::Color32::LIGHT_RED, err);
                    }
                }
                Page::Settings => {
                    ui.heading(self.t("Settings", "Einstellungen"));
                    ui.label(egui::RichText::new(self.t("Customize your experience.", "Passe die Anwendung an.")).color(egui::Color32::GRAY));
                    ui.add_space(20.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(self.t("Appearance", "Darstellung")).strong());
                        ui.horizontal(|ui| {
                            if ui.selectable_label(self.settings.theme == Theme::Dark, format!("☾  {}", self.t("Dark", "Dunkel"))).clicked() { self.settings.theme = Theme::Dark; self.apply_theme(ctx); }
                            if ui.selectable_label(self.settings.theme == Theme::Light, format!("☀  {}", self.t("Light", "Hell"))).clicked() { self.settings.theme = Theme::Light; self.apply_theme(ctx); }
                        });
                    });
                    ui.add_space(12.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(self.t("Language", "Sprache")).strong());
                        egui::ComboBox::from_id_salt("language")
                            .selected_text(match self.settings.language {
                                Language::English => "English", Language::German => "Deutsch", Language::Spanish => "Español",
                                Language::French => "Français", Language::Italian => "Italiano", Language::Dutch => "Nederlands",
                                Language::Polish => "Polski", Language::Portuguese => "Português", Language::Turkish => "Türkçe",
                            })
                            .show_ui(ui, |ui| {
                                for (lang, name) in [
                                    (Language::English, "English"), (Language::German, "Deutsch"), (Language::Spanish, "Español"),
                                    (Language::French, "Français"), (Language::Italian, "Italiano"), (Language::Dutch, "Nederlands"),
                                    (Language::Polish, "Polski"), (Language::Portuguese, "Português"), (Language::Turkish, "Türkçe")
                                ] { ui.selectable_value(&mut self.settings.language, lang, name); }
                            });
                    });
                    ui.add_space(12.0);
                    let visualizer_label = self.t("Show animated microphone visualizer", "Animierten Mikrofon-Visualizer anzeigen");
                    let motion_label = self.t("Reduce motion", "Animationen reduzieren");
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(self.t("Interface", "Oberfläche")).strong());
                        ui.checkbox(&mut self.show_visualizer, visualizer_label);
                        ui.checkbox(&mut self.reduce_motion, motion_label);
                    });
                    ui.add_space(12.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(self.t("Audio", "Audio")).strong());
                        ui.label(self.t("Device selection, strength controls and virtual microphone output are planned for upcoming versions.", "Geräteauswahl, Intensitätsregler und virtuelles Mikrofon sind für kommende Versionen geplant."));
                    });
                }
            }
        });

        if self.show_donate {
            // Resolve translated strings before mutably borrowing the window's open flag.
            let donate_title = self.t("Support the project", "Projekt unterstützen");
            let donate_description = self.t(
                "Open Noice Canceling is free and open source. Donations help with development and testing.",
                "Open Noice Canceling ist kostenlos und Open Source. Spenden helfen bei Entwicklung und Tests."
            );
            let source_label = self.t("View source code", "Quellcode ansehen");
            let donate_footer = self.t(
                "Donations are optional. The app remains free.",
                "Spenden sind freiwillig. Die App bleibt kostenlos."
            );

            egui::Window::new(donate_title)
                .collapsible(false)
                .resizable(false)
                .open(&mut self.show_donate)
                .show(ctx, |ui| {
                    ui.label(donate_description);
                    ui.add_space(12.0);
                    if ui.button("PayPal ↗").clicked() {
                        let _ = open::that(PAYPAL_URL);
                    }
                    if ui.button("Ko-fi ↗").clicked() {
                        let _ = open::that(KOFI_URL);
                    }
                    ui.add_space(8.0);
                    ui.hyperlink_to(source_label, GITHUB_URL);
                    ui.label(
                        egui::RichText::new(donate_footer)
                            .small()
                            .color(egui::Color32::GRAY)
                    );
                });
        }
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

fn run_audio(stop: mpsc::Receiver<()>, events: mpsc::Sender<String>, input_level: Arc<AtomicU32>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let input_device = host.default_input_device().ok_or("No default microphone found")?;
    let output_device = host.default_output_device().ok_or("No default audio output found")?;
    let input_supported = input_device.default_input_config()?;
    let output_supported = output_device.default_output_config()?;
    if input_supported.sample_format() != cpal::SampleFormat::F32 || output_supported.sample_format() != cpal::SampleFormat::F32 {
        return Err("This prototype requires f32 input and output devices.".into());
    }
    if input_supported.sample_rate().0 != SAMPLE_RATE || output_supported.sample_rate().0 != SAMPLE_RATE {
        return Err(format!("This prototype requires 48 kHz. Input: {} Hz, output: {} Hz.", input_supported.sample_rate().0, output_supported.sample_rate().0).into());
    }
    let input_config = input_supported.config();
    let output_config = output_supported.config();
    let input_channels = input_config.channels as usize;
    let output_channels = output_config.channels as usize;
    if input_channels == 0 || output_channels == 0 { return Err("Invalid audio channel count.".into()); }

    let queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(MAX_BUFFER_SAMPLES)));
    let out_queue = Arc::clone(&queue);
    let output_stream = output_device.build_output_stream(&output_config, move |out: &mut [f32], _| {
        if let Ok(mut q) = out_queue.try_lock() {
            for frame in out.chunks_mut(output_channels) {
                let sample = q.pop_front().unwrap_or(0.0);
                frame.fill(sample);
            }
        } else { out.fill(0.0); }
    }, |e| eprintln!("Output stream error: {e}"), None)?;

    let in_queue = Arc::clone(&queue);
    let meter = Arc::clone(&input_level);
    let mut denoiser = nnnoiseless::DenoiseState::new();
    let mut frame = [0.0_f32; FRAME_SIZE];
    let mut denoised = [0.0_f32; FRAME_SIZE];
    let mut pos = 0usize;
    let mut first = true;
    let input_stream = input_device.build_input_stream(&input_config, move |input: &[f32], _| {
        for samples in input.chunks(input_channels) {
            let mono = samples.iter().copied().sum::<f32>() / input_channels as f32;
            meter.store(mono.abs().min(1.0).to_bits(), Ordering::Relaxed);
            frame[pos] = mono * i16::MAX as f32;
            pos += 1;
            if pos == FRAME_SIZE {
                denoiser.process_frame(&mut denoised, &frame);
                pos = 0;
                if first { first = false; continue; }
                if let Ok(mut q) = in_queue.try_lock() {
                    while q.len() + FRAME_SIZE > MAX_BUFFER_SAMPLES { q.pop_front(); }
                    for sample in denoised { q.push_back(sample / i16::MAX as f32); }
                }
            }
        }
    }, |e| eprintln!("Input stream error: {e}"), None)?;

    output_stream.play()?;
    input_stream.play()?;
    let _ = events.send("RUNNING".into());
    loop {
        if stop.recv_timeout(Duration::from_millis(100)).is_ok() { break; }
    }
    input_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
    drop(input_stream);
    drop(output_stream);
    Ok(())
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 650.0])
            .with_min_inner_size([720.0, 520.0])
            .with_title("Open Noice Canceling"),
        ..Default::default()
    };
    eframe::run_native("Open Noice Canceling", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
