use serde::{Deserialize, Serialize};

/// Tipo de enlace: otra nota, una URL o un archivo local.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LinkKind {
    Note,
    Url,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub kind: LinkKind,
    pub target: String,
}

impl Link {
    pub fn note(id: u64) -> Self {
        Self {
            kind: LinkKind::Note,
            target: id.to_string(),
        }
    }

    pub fn url(url: impl Into<String>) -> Self {
        Self {
            kind: LinkKind::Url,
            target: url.into(),
        }
    }
}
