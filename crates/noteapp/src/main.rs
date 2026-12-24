use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use noteapp_core::document::Document;
use noteapp_core::vault::{Node, Vault};

fn vault_path() -> PathBuf {
    if let Some(mut dir) = std::env::var_os("APPDATA").map(PathBuf::from) {
        dir.push("Knob");
        let _ = std::fs::create_dir_all(&dir);
        dir.push("vault.knob");
        return dir;
    }
    if let Some(mut dir) = std::env::var_os("HOME").map(PathBuf::from) {
        dir.push(".knob");
        let _ = std::fs::create_dir_all(&dir);
        dir.push("vault.knob");
        return dir;
    }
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

#[derive(Clone)]
enum Selection {
    None,
    Folder(Vec<String>),
    Note { path: Vec<String>, id: u64 },
}

struct KnobApp {
    vault: Vault,
    selected: Selection,
    title_input: String,
    body_input: String,
    search: String,
    new_name: String,
    status: String,
}

impl KnobApp {
    fn load() -> Self {
        let path = vault_path();
        let vault = Vault::load(&path).unwrap_or_default();
        Self {
            vault,
            selected: Selection::None,
            title_input: String::new(),
            body_input: String::new(),
            search: String::new(),
            new_name: String::new(),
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

    /// Ruta de carpetas de la selección actual.
    fn current_folder_path(&self) -> Vec<String> {
        match &self.selected {
            Selection::Folder(path) => path.clone(),
            Selection::Note { path, .. } => path.clone(),
            Selection::None => Vec::new(),
        }
    }

    fn create_folder(&mut self) {
        let name = self.new_name.trim().to_string();
        let path = self.current_folder_path();
        match self.vault.create_folder(&path, &name) {
            Ok(()) => {
                self.new_name.clear();
                self.status = format!("Carpeta '{name}' creada");
                self.save_vault();
            }
            Err(e) => self.status = format!("Error: {e}"),
        }
    }

    fn new_note(&mut self) {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        let path = self.current_folder_path();
        let doc = Document::new(id, "Nueva nota", "");
        if let Err(e) = self.vault.add_at(&path, Node::Note(doc)) {
            self.status = format!("Error al crear nota: {e}");
            return;
        }
        self.selected = Selection::Note { path, id };
        self.title_input = "Nueva nota".to_string();
        self.body_input.clear();
        self.save_vault();
    }

    fn apply_inputs_to_selected(&mut self) {
        if let Selection::Note { path, id } = &self.selected {
            if let Some(nodes) = Self::find_folder_mut(&mut self.vault.root, path) {
                for node in nodes {
                    if let Node::Note(doc) = node {
                        if doc.id == *id {
                            doc.title = self.title_input.clone();
                            doc.body = self.body_input.clone();
                            break;
                        }
                    }
                }
            }
        }
    }

    fn find_folder_mut(nodes: &mut [Node], path: &[String]) -> Option<&mut Vec<Node>> {
        let (first, rest) = path.split_first()?;
        for node in nodes {
            if let Node::Folder { name, children } = node {
                if name == first {
                    return if rest.is_empty() {
                        Some(children)
                    } else {
                        Self::find_folder_mut(children, rest)
                    };
                }
            }
        }
        None
    }

    /// Devuelve los hijos visibles de la carpeta actual (o la raíz).
    fn visible_nodes(&self) -> Vec<(String, Selection)> {
        let path = self.current_folder_path();
        let nodes = if path.is_empty() {
            &self.vault.root
        } else {
            match Self::find_folder_ref(&self.vault.root, &path) {
                Some(n) => n,
                None => &self.vault.root,
            }
        };

        let mut items = Vec::new();
        for node in nodes {
            match node {
                Node::Folder { name, .. } => {
                    let mut child_path = path.clone();
                    child_path.push(name.clone());
                    items.push((format!("📁 {name}"), Selection::Folder(child_path)));
                }
                Node::Note(doc) => {
                    if !self.search.is_empty() && !doc.matches(&self.search) {
                        continue;
                    }
                    items.push((
                        format!("📝 {}", if doc.title.is_empty() { "(sin título)" } else { &doc.title }),
                        Selection::Note {
                            path: path.clone(),
                            id: doc.id,
                        },
                    ));
                }
            }
        }
        items
    }

       fn find_folder_ref<'a>(nodes: &'a [Node], path: &[String]) -> Option<&'a [Node]> {
        let (first, rest) = path.split_first()?;
        for node in nodes {
            if let Node::Folder { name, children } = node {
                if name == first {
                    return if rest.is_empty() {
                        Some(children)
                    } else {
                        Self::find_folder_ref(children, rest)
                    };
                }
            }
        }
        None
    }
}

impl eframe::App for KnobApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Knob");
                if ui.button("Nueva nota").clicked() {
                    self.apply_inputs_to_selected();
                    self.new_note();
                }
                if ui.button("Guardar").clicked() {
                    self.apply_inputs_to_selected();
                    self.save_vault();
                }
                ui.label(&self.status);
            });

            ui.horizontal(|ui| {
                ui.label("Nombre de carpeta:");
                ui.text_edit_singleline(&mut self.new_name);
                if ui.button("Crear carpeta").clicked() {
                    self.create_folder();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Buscar:");
                ui.text_edit_singleline(&mut self.search);
            });
        });

        egui::SidePanel::left("notes")
            .resizable(true)
            .default_width(240.0)
            .show(ctx, |ui| {
                let here = self.current_folder_path();
                ui.heading(if here.is_empty() {
                    "Raíz".to_string()
                } else {
                    here.join(" / ")
                });

                if !here.is_empty() {
                    if ui.button("← Subir").clicked() {
                        self.apply_inputs_to_selected();
                        let mut parent = here.clone();
                        parent.pop();
                        self.selected = Selection::Folder(parent);
                    }
                }

                ui.separator();

                let items = self.visible_nodes();
                let mut clicked: Option<Selection> = None;
                for (label, sel) in items {
                    let is_selected = match (&self.selected, &sel) {
                        (Selection::Folder(a), Selection::Folder(b)) => a == b,
                        (Selection::Note { id: a, .. }, Selection::Note { id: b, .. }) => a == b,
                        _ => false,
                    };
                    if ui.selectable_label(is_selected, label).clicked() {
                        clicked = Some(sel);
                    }
                }

                if let Some(sel) = clicked {
                    self.apply_inputs_to_selected();
                    match sel {
                        Selection::Folder(path) => {
                            self.selected = Selection::Folder(path);
                            self.title_input.clear();
                            self.body_input.clear();
                        }
                        Selection::Note { path, id } => {
                            self.selected = Selection::Note { path: path.clone(), id };
                            if let Some(nodes) = Self::find_folder_ref(&self.vault.root, &path) {
                                for node in nodes {
                                    if let Node::Note(doc) = node {
                                        if doc.id == id {
                                            self.title_input = doc.title.clone();
                                            self.body_input = doc.body.clone();
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        Selection::None => {}
                    }
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if matches!(self.selected, Selection::Note { .. }) {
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

                if title_changed || body_changed {
                    self.apply_inputs_to_selected();
                    self.save_vault();
                }
            } else if matches!(self.selected, Selection::Folder(_)) {
                ui.heading("Carpeta seleccionada");
                ui.label("Crea una nota o una subcarpeta con los botones de arriba.");
            } else {
                ui.label("Crea una nota o una carpeta, o selecciona una de la lista.");
            }
        });
    }
}
