use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use noteapp_core::document::Document;
use noteapp_core::vault::Vault;

fn vault_path() -> PathBuf {
    // En Windows usa %APPDATA%\Knob\vault.knob
    if let Some(mut dir) = std::env::var_os("APPDATA").map(PathBuf::from) {
        dir.push("Knob");
        let _ = std::fs::create_dir_all(&dir);
        dir.push("vault.knob");
        return dir;
    }

    // En Linux/mac usa ~/.knob/vault.knob
    if let Some(mut dir) = std::env::var_os("HOME").map(PathBuf::from) {
        dir.push(".knob");
        let _ = std::fs::create_dir_all(&dir);
        dir.push("vault.knob");
        return dir;
    }

    // Último recurso: carpeta actual
    PathBuf::from("vault.knob")
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Knob",
        options,
        Box::new(|_cc| Ok(Box::new(KnobApp::load()))),
    )
}

struct KnobApp {
    vault: Vault,
    selected: Option<usize>, // índice de la nota seleccionada en la lista
    title_input: String,
    body_input: String,
    search: String,
    status: String,
}

impl KnobApp {
      fn load() -> Self {
        let path = vault_path();
        let vault = Vault::load(&path).unwrap_or_default();
        Self {
            vault,
            selected: None,
            title_input: String::new(),
            body_input: String::new(),
            search: String::new(),
            status: format!("Archivo: {}", path.display()),
        }
    }

    fn save_vault(&mut self) {
        let path = vault_path();
        match self.vault.save(&path) {
            Ok(()) => self.status = "Guardado".to_string(),
            Err(e) => self.status = format!("Error al guardar en {}: {e}", path.display()),
        }
    }
    
    fn new_note(&mut self) {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        let doc = Document::new(id, "Nueva nota", "");
        self.vault.add(doc);
        self.selected = Some(self.vault.documents.len() - 1);
        self.sync_inputs_from_selected();
        self.save_vault();
    }

    fn sync_inputs_from_selected(&mut self) {
        if let Some(i) = self.selected {
            if let Some(doc) = self.vault.documents.get(i) {
                self.title_input = doc.title.clone();
                self.body_input = doc.body.clone();
                return;
            }
        }
        self.title_input.clear();
        self.body_input.clear();
    }

    fn apply_inputs_to_selected(&mut self) {
        if let Some(i) = self.selected {
            if let Some(doc) = self.vault.documents.get_mut(i) {
                doc.title = self.title_input.clone();
                doc.body = self.body_input.clone();
            }
        }
    }
}

impl eframe::App for KnobApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Barra superior: acciones
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Knob");
                if ui.button("Nueva nota").clicked() {
                    self.new_note();
                }
                if ui.button("Guardar").clicked() {
                    self.apply_inputs_to_selected();
                    self.save_vault();
                }
                ui.label(&self.status);
            });

            ui.horizontal(|ui| {
                ui.label("Buscar:");
                ui.text_edit_singleline(&mut self.search);
            });
        });

        // Panel izquierdo: lista de notas
        egui::SidePanel::left("notes")
            .resizable(true)
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.heading("Notas");

                let mut clicked: Option<usize> = None;
                for (i, doc) in self.vault.documents.iter().enumerate() {
                    if !self.search.is_empty() && !doc.matches(&self.search) {
                        continue;
                    }

                    let label = if doc.title.is_empty() {
                        "(sin título)".to_string()
                    } else {
                        doc.title.clone()
                    };

                    if ui
                        .selectable_label(self.selected == Some(i), label)
                        .clicked()
                    {
                        clicked = Some(i);
                    }
                }

                // Si el usuario hace clic en otra nota, guardamos los cambios en memoria
                // de la nota actual y luego cambiamos la selección.
                if let Some(i) = clicked {
                    self.apply_inputs_to_selected();
                    self.selected = Some(i);
                    self.sync_inputs_from_selected();
                }
            });

               // Panel central: editor
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.selected.is_some() {
                ui.label("Título");
                let title_changed = ui.text_edit_singleline(&mut self.title_input).changed();

                ui.add_space(8.0);
                ui.label("Contenido");
                let body_changed = ui
                    .add(
                        egui::TextEdit::multiline(&mut self.body_input)
                            .desired_width(f32::INFINITY)
                            .min_size(egui::vec2(ui.available_width(), ui.available_height())),
                    )
                    .changed();

                // Autosave: cada vez que escribes, se aplica y se guarda
                if title_changed || body_changed {
                    self.apply_inputs_to_selected();
                    self.save_vault();
                }
            } else {
                ui.label("Crea una nota o selecciona una de la lista.");
            }
        });
    }
}
