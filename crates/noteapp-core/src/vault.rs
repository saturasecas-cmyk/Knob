use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::document::Document;

#[derive(Debug, Default)]
pub struct Vault {
    pub documents: Vec<Document>,
}

impl Vault {
    pub fn add(&mut self, document: Document) {
        self.documents.push(document);
    }

    pub fn search(&self, query: &str) -> Vec<&Document> {
        self.documents
            .iter()
            .filter(|doc| doc.matches(query))
            .collect()
    }

    /// Guardado simple en texto, sin dependencias extra.
    /// Formato: ID|título|cuerpo|tag1,tag2
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut file = fs::File::create(path)?;

        for doc in &self.documents {
            let tags = doc.tags.join(",");
            writeln!(file, "{}|{}|{}|{}", doc.id, doc.title, doc.body, tags)?;
        }

        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        let mut vault = Vault::default();

        for line in text.lines() {
            let mut parts = line.splitn(4, '|');

            let id = parts.next().and_then(|p| p.parse().ok());
            let title = parts.next().unwrap_or("").to_string();
            let body = parts.next().unwrap_or("").to_string();
            let tags = parts
                .next()
                .unwrap_or("")
                .split(',')
                .filter(|tag| !tag.is_empty())
                .map(str::to_string)
                .collect();

            if let Some(id) = id {
                vault.add(Document { id, title, body, tags });
            }
        }

        Ok(vault)
    }
}
