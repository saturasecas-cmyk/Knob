use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::document::Document;

/// Un nodo del árbol: o es una carpeta (con hijos) o es una nota.
#[derive(Debug, Clone)]
pub enum Node {
    Folder {
        name: String,
        children: Vec<Node>,
    },
    Note(Document),
}

impl Node {
    pub fn folder(name: impl Into<String>) -> Self {
        Self::Folder {
            name: name.into(),
            children: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Folder { name, .. } => name,
            Self::Note(doc) => &doc.title,
        }
    }
}

#[derive(Debug, Default)]
pub struct Vault {
    pub root: Vec<Node>,
}

impl Vault {
    pub fn add_to_root(&mut self, node: Node) {
        self.root.push(node);
    }

    /// Añade un nodo dentro de la carpeta cuya ruta es `path`.
    /// `path` es una lista de nombres de carpetas, p. ej. ["Proyectos", "Rust"].
    pub fn add_at(&mut self, path: &[&str], node: Node) -> io::Result<()> {
        let target = Self::find_folder_mut(&mut self.root, path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "carpeta no encontrada"))?;
        target.push(node);
        Ok(())
    }

    /// Busca una carpeta anidada y devuelve sus hijos mudables.
    fn find_folder_mut(nodes: &mut [Node], path: &[&str]) -> Option<&mut Vec<Node>> {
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

    /// Todas las notas del árbol, sin importar la carpeta.
    pub fn all_documents(&self) -> Vec<&Document> {
        fn collect<'a>(nodes: &'a [Node], out: &mut Vec<&'a Document>) {
            for node in nodes {
                match node {
                    Node::Note(doc) => out.push(doc),
                    Node::Folder { children, .. } => collect(children, out),
                }
            }
        }

        let mut out = Vec::new();
        collect(&self.root, &mut out);
        out
    }

    /// Guardado simple en texto, una línea por nodo:
    ///   F|ruta|a|la|carpeta
    ///   N|id|título|cuerpo|tag1,tag2|ruta|a|la|carpeta
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut file = fs::File::create(path)?;

        fn write_nodes(
            file: &mut fs::File,
            nodes: &[Node],
            folder_path: &[&str],
        ) -> io::Result<()> {
            for node in nodes {
                match node {
                    Node::Folder { name, children } => {
                        let mut full = folder_path.to_vec();
                        full.push(name);
                        writeln!(file, "F|{}", full.join("/"))?;
                        write_nodes(file, children, &full)?;
                    }
                    Node::Note(doc) => {
                        let tags = doc.tags.join(",");
                        writeln!(
                            file,
                            "N|{}|{}|{}|{}|{}",
                            doc.id,
                            doc.title,
                            doc.body,
                            tags,
                            folder_path.join("/")
                        )?;
                    }
                }
            }
            Ok(())
        }

        write_nodes(&mut file, &self.root, &[])
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        let mut vault = Vault::default();

        for line in text.lines() {
            let mut parts = line.splitn(6, '|');

            match parts.next() {
                Some("F") => {
                    if let Some(full_path) = parts.next() {
                        let names: Vec<&str> = full_path.split('/').collect();
                        ensure_folder(&mut vault.root, &names);
                    }
                }
                Some("N") => {
                    let id = parts.next().and_then(|p| p.parse().ok());
                    let title = parts.next().unwrap_or("").to_string();
                    // El cuerpo puede tener '|' así que juntamos el resto y lo separamos al revés
                    let rest = parts.next().unwrap_or("").to_string();
                    // ... simplificación: ver nota abajo
                    if let Some(id) = id {
                        let doc = Document {
                            id,
                            title,
                            body: rest,
                            tags: Vec::new(),
                        };
                        let folder_path: Vec<&str> = parts.next().unwrap_or("").split('/').collect();
                        let folder_path: Vec<&str> =
                            folder_path.into_iter().filter(|s| !s.is_empty()).collect();
                        let _ = vault.add_at(&folder_path, Node::Note(doc));
                    }
                }
                _ => {}
            }
        }

        Ok(vault)
    }
}

fn ensure_folder(nodes: &mut Vec<Node>, path: &[&str]) {
    let (first, rest) = match path.split_first() {
        Some(p) => p,
        None => return,
    };

    let idx = nodes
        .iter()
        .position(|n| matches!(n, Node::Folder { name, .. } if name == first))
        .unwrap_or_else(|| {
            nodes.push(Node::folder(*first));
            nodes.len() - 1
        });

    if let Node::Folder { children, .. } = &mut nodes[idx] {
        ensure_folder(children, rest);
    }
}
