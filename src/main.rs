//! todo-rs: Hızlı, terminal tabanlı bir todo listesi yöneticisi.
//! Görevler `~/.todo-rs.json` dosyasında saklanır. Harici bağımlılık
//! yoktur — JSON serileştirme/ayrıştırma elle (minimal) yazılmıştır.
//!
//! Kullanım:
//!     todo-rs add "Sütü al"
//!     todo-rs add "Rapor yaz" --priority high
//!     todo-rs list
//!     todo-rs list --pending
//!     todo-rs done 2
//!     todo-rs remove 3
//!     todo-rs clear-done

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Clone)]
struct TodoItem {
    id: u32,
    text: String,
    done: bool,
    priority: String,
}

fn todo_file_path() -> PathBuf {
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".todo-rs.json")
}

// --- Minimal JSON serileştirme (harici crate kullanmadan) ---
// Bu basit bir el yazımı serileştiricidir; genel amaçlı bir JSON
// kütüphanesinin yerini tutmaz, sadece TodoItem listesi için yeterlidir.

fn escape_json_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\t' => result.push_str("\\t"),
            _ => result.push(c),
        }
    }
    result
}

fn unescape_json_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => result.push('"'),
                Some('\\') => result.push('\\'),
                Some('n') => result.push('\n'),
                Some('t') => result.push('\t'),
                Some(other) => result.push(other),
                None => {}
            }
        } else {
            result.push(c);
        }
    }
    result
}

fn serialize_items(items: &[TodoItem]) -> String {
    let entries: Vec<String> = items
        .iter()
        .map(|item| {
            format!(
                r#"{{"id":{},"text":"{}","done":{},"priority":"{}"}}"#,
                item.id,
                escape_json_string(&item.text),
                item.done,
                escape_json_string(&item.priority)
            )
        })
        .collect();
    format!("[{}]", entries.join(","))
}

/// Çok basit bir JSON ayrıştırıcı, sadece bu programın ürettiği formatı
/// okumak için tasarlanmıştır (genel amaçlı bir JSON parser değildir).
fn parse_items(json: &str) -> Vec<TodoItem> {
    let trimmed = json.trim();
    if trimmed.len() < 2 {
        return Vec::new();
    }
    let inner = &trimmed[1..trimmed.len() - 1]; // Dış [ ] parantezlerini çıkar

    let mut items = Vec::new();
    let mut depth = 0;
    let mut current = String::new();

    for c in inner.chars() {
        match c {
            '{' => {
                depth += 1;
                current.push(c);
            }
            '}' => {
                depth -= 1;
                current.push(c);
                if depth == 0 {
                    if let Some(item) = parse_single_object(&current) {
                        items.push(item);
                    }
                    current.clear();
                }
            }
            ',' if depth == 0 => { /* objeler arası virgülü atla */ }
            _ => {
                if depth > 0 {
                    current.push(c);
                }
            }
        }
    }

    items
}

fn parse_single_object(obj_str: &str) -> Option<TodoItem> {
    let inner = obj_str.trim().trim_start_matches('{').trim_end_matches('}');

    let mut id = 0u32;
    let mut text = String::new();
    let mut done = false;
    let mut priority = "normal".to_string();

    for field in split_top_level_commas(inner) {
        let parts: Vec<&str> = field.splitn(2, ':').collect();
        if parts.len() != 2 {
            continue;
        }
        let key = parts[0].trim().trim_matches('"');
        let value = parts[1].trim();

        match key {
            "id" => id = value.parse().unwrap_or(0),
            "text" => text = unescape_json_string(value.trim_matches('"')),
            "done" => done = value == "true",
            "priority" => priority = unescape_json_string(value.trim_matches('"')),
            _ => {}
        }
    }

    Some(TodoItem { id, text, done, priority })
}

/// Bir JSON obje içeriğindeki alanları virgülle ayırır, ama string
/// değerlerin içindeki virgülleri (tırnak içindeyse) görmezden gelir.
fn split_top_level_commas(s: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let mut escape_next = false;

    for c in s.chars() {
        if escape_next {
            current.push(c);
            escape_next = false;
            continue;
        }
        match c {
            '\\' if in_string => {
                current.push(c);
                escape_next = true;
            }
            '"' => {
                in_string = !in_string;
                current.push(c);
            }
            ',' if !in_string => {
                result.push(current.clone());
                current.clear();
            }
            _ => current.push(c),
        }
    }
    if !current.trim().is_empty() {
        result.push(current);
    }
    result
}

fn load_items() -> Vec<TodoItem> {
    let path = todo_file_path();
    match fs::read_to_string(&path) {
        Ok(content) => parse_items(&content),
        Err(_) => Vec::new(),
    }
}

fn save_items(items: &[TodoItem]) {
    let path = todo_file_path();
    let json = serialize_items(items);
    if let Err(e) = fs::write(&path, json) {
        eprintln!("Hata: Görevler kaydedilemedi: {}", e);
        process::exit(1);
    }
}

fn next_id(items: &[TodoItem]) -> u32 {
    items.iter().map(|i| i.id).max().unwrap_or(0) + 1
}

const COLOR_RESET: &str = "\x1b[0m";
const COLOR_GREEN: &str = "\x1b[92m";
const COLOR_RED: &str = "\x1b[91m";
const COLOR_YELLOW: &str = "\x1b[93m";
const COLOR_DIM: &str = "\x1b[2m";

fn priority_color(priority: &str) -> &'static str {
    match priority {
        "high" => COLOR_RED,
        "low" => COLOR_DIM,
        _ => COLOR_YELLOW,
    }
}

fn cmd_add(args: &[String]) {
    let mut items = load_items();

    let mut priority = "normal".to_string();
    let mut text_parts = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--priority" {
            if let Some(p) = args.get(i + 1) {
                priority = p.clone();
                i += 1;
            }
        } else {
            text_parts.push(args[i].clone());
        }
        i += 1;
    }

    let text = text_parts.join(" ");
    if text.is_empty() {
        eprintln!("Hata: Görev metni boş olamaz.");
        process::exit(1);
    }

    let id = next_id(&items);
    items.push(TodoItem { id, text: text.clone(), done: false, priority: priority.clone() });
    save_items(&items);

    println!("{}✓{} Görev #{} eklendi: \"{}\" [{}]", COLOR_GREEN, COLOR_RESET, id, text, priority);
}

fn cmd_list(pending_only: bool) {
    let items = load_items();

    if items.is_empty() {
        println!("Henüz görev yok. 'todo-rs add \"görev metni\"' ile ekleyebilirsiniz.");
        return;
    }

    let filtered: Vec<&TodoItem> = items.iter().filter(|i| !pending_only || !i.done).collect();

    if filtered.is_empty() {
        println!("Bekleyen görev yok. 🎉");
        return;
    }

    for item in filtered {
        let checkbox = if item.done {
            format!("{}[x]{}", COLOR_GREEN, COLOR_RESET)
        } else {
            "[ ]".to_string()
        };
        let color = priority_color(&item.priority);
        let text_display = if item.done {
            format!("{}{}{}", COLOR_DIM, item.text, COLOR_RESET)
        } else {
            item.text.clone()
        };
        println!("{} #{:<3} {}{}{} {}", checkbox, item.id, color, item.priority, COLOR_RESET, text_display);
    }
}

fn cmd_done(id: u32) {
    let mut items = load_items();
    match items.iter_mut().find(|i| i.id == id) {
        Some(item) => {
            item.done = true;
            save_items(&items);
            println!("{}✓{} Görev #{} tamamlandı.", COLOR_GREEN, COLOR_RESET, id);
        }
        None => {
            eprintln!("Görev #{} bulunamadı.", id);
            process::exit(1);
        }
    }
}

fn cmd_remove(id: u32) {
    let mut items = load_items();
    let original_len = items.len();
    items.retain(|i| i.id != id);

    if items.len() == original_len {
        eprintln!("Görev #{} bulunamadı.", id);
        process::exit(1);
    }

    save_items(&items);
    println!("{}✓{} Görev #{} silindi.", COLOR_GREEN, COLOR_RESET, id);
}

fn cmd_clear_done() {
    let mut items = load_items();
    let before = items.len();
    items.retain(|i| !i.done);
    let removed = before - items.len();
    save_items(&items);
    println!("{} tamamlanmış görev temizlendi.", removed);
}

fn print_help() {
    println!("todo-rs — terminal todo listesi yöneticisi\n");
    println!("Kullanım:");
    println!("  todo-rs add \"<görev>\" [--priority high|normal|low]");
    println!("  todo-rs list [--pending]");
    println!("  todo-rs done <id>");
    println!("  todo-rs remove <id>");
    println!("  todo-rs clear-done");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        return;
    }

    match args[0].as_str() {
        "add" => cmd_add(&args[1..]),
        "list" => {
            let pending_only = args.iter().any(|a| a == "--pending");
            cmd_list(pending_only);
        }
        "done" => {
            let id = args.get(1).and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                eprintln!("Kullanım: todo-rs done <id>");
                process::exit(1);
            });
            cmd_done(id);
        }
        "remove" => {
            let id = args.get(1).and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                eprintln!("Kullanım: todo-rs remove <id>");
                process::exit(1);
            });
            cmd_remove(id);
        }
        "clear-done" => cmd_clear_done(),
        "--help" | "-h" => print_help(),
        other => {
            eprintln!("Bilinmeyen komut: '{}'", other);
            print_help();
            process::exit(1);
        }
    }
}
