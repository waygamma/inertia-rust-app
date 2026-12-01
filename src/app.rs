use inertia::{Config, View, props};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct ViteManifestEntry {
    file: String,
    #[serde(default)]
    css: Vec<String>,
}

fn vite_tags() -> String {
    // Jika env VITE_DEV=1 atau belum ada hasil build, gunakan Vite dev server (HMR)
    let use_dev_server = std::env::var("VITE_DEV").as_deref() == Ok("1")
        || !Path::new("public/build/.vite/manifest.json").exists();

    if use_dev_server {
        let dev_url = std::env::var("VITE_DEV_URL")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());

        return format!(
            r#"<script type="module">
import RefreshRuntime from '{dev_url}/@react-refresh'
RefreshRuntime.injectIntoGlobalHook(window)
window.$RefreshReg$ = () => {{}}
window.$RefreshSig$ = () => (type) => type
window.__vite_plugin_react_preamble_installed__ = true
</script>
<script type="module" src="{dev_url}/@vite/client"></script>
<script type="module" src="{dev_url}/resources/js/app.tsx"></script>"#,
        );
    }

    // Production: baca manifest.json hasil `npm run build`
    let manifest_raw = fs::read_to_string("public/build/.vite/manifest.json")
        .expect("Gagal membaca public/build/.vite/manifest.json");
    let manifest: HashMap<String, ViteManifestEntry> =
        serde_json::from_str(&manifest_raw).expect("Format manifest.json tidak valid");

    let entry = manifest
        .get("resources/js/app.tsx")
        .expect("Entry resources/js/app.tsx tidak ditemukan di manifest.json");

    let mut tags = String::new();
    for css in &entry.css {
        tags.push_str(&format!(r#"<link rel="stylesheet" href="/build/{css}">"#));
        tags.push('\n');
    }
    tags.push_str(&format!(
        r#"<script type="module" src="/build/{}"></script>"#,
        entry.file
    ));
    tags
}

pub fn inertia_config(app_name: String) -> Config {
    Config::new()
        .version("1")
        .share(move |_req| {
            let name = app_name.clone();
            props! {
                appName => name,
            }
        })
        .root_view(|view: &View<'_>| {
            let vite = vite_tags();
            format!(
                r#"<!DOCTYPE html>
<html lang="id">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <link rel="icon" type="image/svg+xml" href="/favicon.svg" />
    <title>Inertia Rust App</title>
    {vite}
    {head}
</head>
<body class="bg-slate-950 text-slate-100 antialiased">
    {body}
</body>
</html>"#,
                head = view.head.join("\n"),
                body = view.body,
            )
        })
}
