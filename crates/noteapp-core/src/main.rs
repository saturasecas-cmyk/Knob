use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use noteapp_core::document::Document;
use noteapp_core::vault::Vault;

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".to_string());
    let vault_path = "vault.knob";

    let mut vault = match Vault::load(vault_path) {
        Ok(v) => v,
        Err(_) => Vault::default(),
    };

    match command.as_str() {
        "new" => {
            let title = args.next().unwrap_or_else(|| "Sin título".to_string());
            let body = args.collect::<Vec<_>>().join(" ");

            let id = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;

            vault.add(Document::new(id, title, body));
            vault.save(vault_path).expect("no se pudo guardar");
            println!("Nota creada con id {id}");
        }

        "list" => {
            if vault.documents.is_empty() {
                println!("No hay notas todavía.");
            } else {
                for doc in &vault.documents {
                    println!("[{}] {}", doc.id, doc.title);
                }
            }
        }

        "find" => {
            let query = args.collect::<Vec<_>>().join(" ");
            for doc in vault.search(&query) {
                println!("[{}] {}\n{}", doc.id, doc.title, doc.body);
            }
        }

        "help" | _ => {
            println!("Uso:");
            println!("  cargo run -p noteapp -- new \"Título\" \"Cuerpo de la nota\"");
            println!("  cargo run -p noteapp -- list");
            println!("  cargo run -p noteapp -- find texto");
        }
    }
}
