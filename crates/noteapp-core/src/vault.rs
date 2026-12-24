use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::document::Document;

/// Un nodo del árbol: carpeta (con hijos) o nota.
#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Vault {
    pub root: Vec<Node>,
}

impl Vault {
    /// Añade un nodo en la raíz o dentro de la carpeta indicada por `path`.
    pub fn add_at(&mut self, path: &[String], node: Node) -> io::Result<()> {
        let children = Self::find_folder_mut(&mut self.root, path).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "carpeta no encontrada")
        })?;
        children.push(node);
        Ok(())
    }

    /// Crea una carpeta (si no existe) en `path`, o en la raíz si `path` está vacío.
    pub fn create_folder(&mut self, path: &[String], name: &str) -> io::Result<()> {
        if name.trim().is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "nombre vacío"));
        }
        let children = Self::find_folder_mut(&mut self.root, path).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "carpeta padre no encontrada")
        })?;

        if children.iter().any(|n| n.name() == name) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "ya existe una carpeta o nota con ese nombre",
            ));
        }

        children.push(Node::folder(name));
        Ok(())
    }

     fn find_folder_mut<'a>(nodes: &'a mut [Node], path: &[String]) -> Option<&'a mut Vec<Node>> {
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

    /// Guarda todo el árbol como JSON (soporta saltos de línea y `|` sin problema).
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        serde_json::from_str(&text)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}
