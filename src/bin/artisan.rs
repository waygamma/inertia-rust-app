use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "help" || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }

    match args[0].as_str() {
        "make:controller" => {
            let name = require_arg(&args, 1, "Contoh: cargo run --bin artisan -- make:controller Post");
            make_controller(&name);
        }
        "make:model" => {
            let name = require_arg(&args, 1, "Contoh: cargo run --bin artisan -- make:model Post");
            make_model(&name);
        }
        "make:migration" => {
            let name = require_arg(&args, 1, "Contoh: cargo run --bin artisan -- make:migration create_posts_table");
            make_migration(&name);
        }
        "storage:init" | "storage:link" => {
            init_storage_dirs();
        }
        other => {
            eprintln!("Perintah '{other}' tidak dikenal.\n");
            print_help();
            process::exit(1);
        }
    }
}

fn print_help() {
    println!(
        "Inertia Rust Artisan CLI\n\n\
        Penggunaan:\n  \
          cargo run --bin artisan -- <command> [args]\n\n\
        Perintah yang tersedia:\n  \
          make:controller <Nama>   Buat controller baru di src/controllers/\n  \
          make:model <Nama>        Buat model baru di src/models/\n  \
          make:migration <nama>    Buat file migrasi SQL baru di migrations/\n  \
          storage:init             Pastikan seluruh direktori storage/ tersedia\n  \
          help                     Tampilkan bantuan ini"
    );
}

fn require_arg(args: &[String], idx: usize, hint: &str) -> String {
    args.get(idx).cloned().unwrap_or_else(|| {
        eprintln!("Argumen kurang. {hint}");
        process::exit(1);
    })
}

fn to_snake_case(input: &str) -> String {
    let mut out = String::new();
    for (i, ch) in input.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else if ch == '-' || ch == ' ' {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    out
}

fn to_pascal_case(input: &str) -> String {
    input
        .split(['_', '-', ' '])
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn make_controller(name: &str) {
    let raw = name.trim_end_matches("Controller").trim_end_matches("_controller");
    let snake = to_snake_case(raw);
    let pascal = to_pascal_case(raw);
    let mod_name = format!("{snake}_controller");
    let path = format!("src/controllers/{mod_name}.rs");

    if Path::new(&path).exists() {
        eprintln!("Controller sudah ada: {path}");
        process::exit(1);
    }

    let content = format!(
        "use inertia::{{Inertia, Response, props}};\n\n\
         pub async fn index(inertia: Inertia) -> Response {{\n    \
             inertia.render(\n        \
                 \"{pascal}\",\n        \
                 props! {{\n            \
                     title => \"{pascal}\",\n        \
                 }},\n    \
             )\n\
         }}\n"
    );

    fs::write(&path, content).expect("Gagal menulis file controller");
    println!("Controller dibuat: {path}");
    println!("Tambahkan `pub mod {mod_name};` di src/controllers/mod.rs");
}

fn make_model(name: &str) {
    let snake = to_snake_case(name);
    let pascal = to_pascal_case(name);
    let path = format!("src/models/{snake}.rs");

    if Path::new(&path).exists() {
        eprintln!("Model sudah ada: {path}");
        process::exit(1);
    }

    let content = format!(
        "use serde::{{Deserialize, Serialize}};\n\
         use sqlx::FromRow;\n\n\
         #[derive(Debug, Clone, Serialize, Deserialize, FromRow)]\n\
         pub struct {pascal} {{\n    \
             pub id: i64,\n    \
             pub created_at: String,\n\
         }}\n"
    );

    fs::write(&path, content).expect("Gagal menulis file model");
    println!("Model dibuat: {path}");
    println!("Tambahkan `pub mod {snake};` di src/models/mod.rs");
}

fn make_migration(name: &str) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let snake = to_snake_case(name);
    let path = format!("migrations/{ts}_{snake}.sql");

    fs::create_dir_all("migrations").expect("Gagal membuat folder migrations");
    fs::write(&path, "-- Tulis query SQL migrasi di sini\n")
        .expect("Gagal menulis file migrasi");
    println!("Migrasi dibuat: {path}");
}

fn init_storage_dirs() {
    for dir in [
        "storage/app/private",
        "storage/app/public",
        "storage/framework/cache",
        "storage/framework/sessions",
        "storage/logs",
    ] {
        fs::create_dir_all(dir).expect("Gagal membuat direktori storage");
    }
    println!("Direktori storage siap digunakan.");
}
