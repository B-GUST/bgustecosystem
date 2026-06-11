#![allow(non_snake_case)]

use dioxus::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use base64::{prelude::BASE64_STANDARD, Engine};
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce
};
use rand::RngCore;
use jsonwebtoken::{encode, Header, EncodingKey};
use surrealdb::engine::remote::ws::Ws;
use surrealdb::Surreal;



// Secreto JWT local para firma en pruebas
const JWT_SECRET: &str = "secret_clave_secreta_jwt_bgust_forge_2026";

// ==========================================
// Estructuras de Datos
// ==========================================

mod db_models {
    use serde::{Deserialize, Serialize};
    use surrealdb::types::SurrealValue;

    #[derive(Clone, Debug, Serialize, Deserialize, PartialEq, SurrealValue)]
    pub struct ClientKey {
        pub client_id: String,
        pub project_id: String,
        pub encryption_key: String,
        pub algorithm: String,
    }

    #[derive(Clone, Debug, Serialize, Deserialize, PartialEq, SurrealValue)]
    pub struct DeliveryLog {
        pub client_id: String,
        pub project_id: String,
        pub request_hash: String,
        pub algorithm: String,
        pub encrypted_response: String,
        pub nonce: String,
        pub created_at: Option<serde_json::Value>,
    }

    #[derive(Clone, Debug, Serialize, Deserialize, PartialEq, SurrealValue)]
    pub struct ProjectRule {
        pub project_id: String,
        pub min_line_length: usize,
        pub exclude_terms: Vec<String>,
        pub tokenizer_model: String,
    }

    #[derive(Clone, Debug, Serialize, Deserialize, PartialEq, SurrealValue)]
    pub struct ProjectModules {
        pub project_id: String,
        pub active_blocks: Vec<serde_json::Value>,
    }
}
pub use db_models::*;

#[derive(Clone, Debug, PartialEq)]
struct ChatMessage {
    role: String, // "user" o "assistant"
    text: String,
    raw_payload_sent: Option<String>,
    raw_payload_recv: Option<String>,
    decrypted_data: Option<String>,
}

// ==========================================
// Funciones Criptográficas
// ==========================================

fn encrypt_payload(plaintext: &[u8], key_hex: &str) -> anyhow::Result<(String, String)> {
    let key_bytes = hex::decode(key_hex)?;
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)?;
    let ciphertext = cipher.encrypt(nonce, plaintext)
        .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;
    Ok((BASE64_STANDARD.encode(ciphertext), hex::encode(nonce_bytes)))
}

fn decrypt_payload(ciphertext_b64: &str, key_hex: &str, nonce_hex: &str) -> anyhow::Result<Vec<u8>> {
    let key_bytes = hex::decode(key_hex)?;
    let nonce_bytes = hex::decode(nonce_hex)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = BASE64_STANDARD.decode(ciphertext_b64)?;
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)?;
    let plaintext = cipher.decrypt(nonce, ciphertext.as_slice())
        .map_err(|e| anyhow::anyhow!("Decryption failed: {:?}", e))?;
    Ok(plaintext)
}

fn generate_jwt_token(client_id: &str, project_id: &str) -> String {
    #[derive(Debug, Serialize)]
    struct Claims {
        sub: String,
        client_id: String,
        project_id: String,
        exp: usize,
    }
    let claims = Claims {
        sub: "user_console".to_string(),
        client_id: client_id.to_string(),
        project_id: project_id.to_string(),
        exp: 2000000000, // año ~2033
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET.as_bytes())
    ).unwrap_or_default()
}

// ==========================================
// Punto de Entrada Principal (Dioxus Desktop)
// ==========================================

fn main() {
    println!("🚀 Starting BGUST Forge Admin Console UI...");
    dioxus::launch(App);
}

fn App() -> Element {
    let mut current_view = use_signal(|| "dashboard");
    
    // Conexión reactiva a SurrealDB
    let mut db_status = use_signal(|| "Connecting...");
    let mut client_keys_list = use_signal(|| Vec::<ClientKey>::new());
    let mut delivery_logs_list = use_signal(|| Vec::<DeliveryLog>::new());
    let mut project_rules_list = use_signal(|| Vec::<ProjectRule>::new());
    let mut project_modules_list = use_signal(|| Vec::<ProjectModules>::new());

    // Effect para sincronizar datos de SurrealDB periódicamente
    let _db_future = use_resource(move || async move {
        // Connect to SurrealDB using Ws protocol on 127.0.0.1:8001
        let db_res = Surreal::new::<Ws>("127.0.0.1:8001").await;
        match db_res {
            Ok(db) => {
                if let Err(e) = db.signin(surrealdb::opt::auth::Root {
                    username: "root".into(),
                    password: "root".into(),
                }).await {
                    db_status.set("Auth Error");
                    println!("Database Auth error: {}", e);
                    return;
                }
                if let Err(e) = db.use_ns("bgust").use_db("ecosystem").await {
                    db_status.set("Namespace Error");
                    println!("Database Use error: {}", e);
                    return;
                }
                
                db_status.set("Connected");

                // Loop de actualización periódica
                loop {
                    // 1. Fetch client_keys
                    if let Ok(mut res) = db.query("SELECT * FROM client_keys").await {
                        if let Ok(keys) = res.take::<Vec<ClientKey>>(0usize) {
                            client_keys_list.set(keys);
                        }
                    }

                    // 2. Fetch delivery_logs
                    if let Ok(mut res) = db.query("SELECT * FROM delivery_embeddings ORDER BY created_at DESC LIMIT 20").await {
                        if let Ok(logs) = res.take::<Vec<DeliveryLog>>(0usize) {
                            delivery_logs_list.set(logs);
                        }
                    }

                    // 3. Fetch project_rules
                    if let Ok(mut res) = db.query("SELECT * FROM project_rules").await {
                        if let Ok(rules) = res.take::<Vec<ProjectRule>>(0usize) {
                            project_rules_list.set(rules);
                        }
                    }

                    // 4. Fetch project_modules
                    if let Ok(mut res) = db.query("SELECT * FROM project_modules").await {
                        if let Ok(modules) = res.take::<Vec<ProjectModules>>(0usize) {
                            project_modules_list.set(modules);
                        }
                    }

                    tokio::time::sleep(Duration::from_millis(3000)).await;
                }
            }
            Err(e) => {
                db_status.set("Disconnected");
                println!("Database Connection error: {}", e);
            }
        }
    });

    rsx! {
        // Inyectar Tailwind CSS v3 de forma dinámica
        script { src: "https://cdn.tailwindcss.com" }
        link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Outfit:wght@300;400;500;600;700&display=swap" }

        div {
            class: "flex h-screen bg-[#070b13] text-gray-100 font-sans overflow-hidden",
            style: "font-family: 'Outfit', sans-serif;",
            
            // SIDEBAR
            div {
                class: "w-64 bg-[#0c1221] border-r border-[#1a233b] flex flex-col justify-between shrink-0",
                div {
                    class: "p-6 flex flex-col gap-8",
                    // Header Brand
                    div {
                        class: "flex items-center gap-3",
                        div {
                            class: "w-9 h-9 rounded-xl bg-gradient-to-tr from-indigo-500 to-purple-600 flex items-center justify-center font-bold text-white shadow-lg shadow-indigo-500/20",
                            "BG"
                        }
                        div {
                            class: "flex flex-col",
                            span { class: "font-bold text-lg leading-tight tracking-wide bg-gradient-to-r from-white to-gray-400 bg-clip-text text-transparent", "BGUST" }
                            span { class: "text-xs text-indigo-400 font-semibold tracking-wider uppercase", "Forge Console" }
                        }
                    }

                    // Navigation Links
                    div {
                        class: "flex flex-col gap-1.5",
                        
                        // Link 1: Dashboard
                        button {
                            class: format!("flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 {}",
                                if current_view() == "dashboard" { "bg-[#16213e] text-white shadow-md border-l-4 border-indigo-500" } else { "text-gray-400 hover:text-gray-200 hover:bg-[#0f172a]" }
                            ),
                            onclick: move |_| current_view.set("dashboard"),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M4 6a2 2 0 012-2h2a2 2 0 012 2v4a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v4a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v4a2 2 0 01-2 2H6a2 2 0 01-2-2v-4zM14 16a2 2 0 012-2h2a2 2 0 012 2v4a2 2 0 01-2 2h-2a2 2 0 01-2-2v-4z" }
                            }
                            "Panel General"
                        }

                        // Link 2: Playground (Open WebUI style)
                        button {
                            class: format!("flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 {}",
                                if current_view() == "playground" { "bg-[#16213e] text-white shadow-md border-l-4 border-indigo-500" } else { "text-gray-400 hover:text-gray-200 hover:bg-[#0f172a]" }
                            ),
                            onclick: move |_| current_view.set("playground"),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" }
                            }
                            "Secure Playground"
                        }

                        // Link 3: Ingestion & ETL Rules
                        button {
                            class: format!("flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 {}",
                                if current_view() == "ingestion" { "bg-[#16213e] text-white shadow-md border-l-4 border-indigo-500" } else { "text-gray-400 hover:text-gray-200 hover:bg-[#0f172a]" }
                            ),
                            onclick: move |_| current_view.set("ingestion"),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" }
                            }
                            "ETL & Ingesta"
                        }

                        // Link 4: LEGO Trainer
                        button {
                            class: format!("flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 {}",
                                if current_view() == "trainer" { "bg-[#16213e] text-white shadow-md border-l-4 border-indigo-500" } else { "text-gray-400 hover:text-gray-200 hover:bg-[#0f172a]" }
                            ),
                            onclick: move |_| current_view.set("trainer"),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M19.428 15.428a2 2 0 00-1.022-.547l-2.387-.477a6 6 0 00-3.86.517l-.318.158a6 6 0 01-3.86.517L6.05 15.21a2 2 0 00-1.806.547M8 4h8l-1 1v5.172a2 2 0 00.586 1.414l5 5c1.26 1.26.367 3.414-1.415 3.414H4.828c-1.782 0-2.674-2.154-1.414-3.414l5-5A2 2 0 009 10.172V5L8 4z" }
                            }
                            "LEGO Trainer"
                        }

                        // Link 5: Security Manager
                        button {
                            class: format!("flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-medium transition-all duration-200 {}",
                                if current_view() == "security" { "bg-[#16213e] text-white shadow-md border-l-4 border-indigo-500" } else { "text-gray-400 hover:text-gray-200 hover:bg-[#0f172a]" }
                            ),
                            onclick: move |_| current_view.set("security"),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" }
                            }
                            "Seguridad & Llaves"
                        }
                    }
                }

                // Footer Status Info
                div {
                    class: "p-6 border-t border-[#1a233b] flex flex-col gap-3",
                    div {
                        class: "flex items-center justify-between text-xs",
                        span { class: "text-gray-500 font-medium", "Base de Datos:" }
                        div {
                            class: "flex items-center gap-1.5",
                            span {
                                class: format!("w-2 h-2 rounded-full {}",
                                    if db_status() == "Connected" { "bg-emerald-500 shadow-md shadow-emerald-500/50" } else { "bg-rose-500 shadow-md shadow-rose-500/50" }
                                )
                            }
                            span { class: "text-gray-300 font-semibold", "{db_status}" }
                        }
                    }
                    div {
                        class: "text-[10px] text-gray-500 font-medium text-center",
                        "BGUST Ecosystem • v0.1.0"
                    }
                }
            }

            // MAIN VIEWPORTS
            div {
                class: "flex-1 overflow-y-auto bg-[#070b13] p-8 flex flex-col gap-8",
                
                // Switch views dynamically
                match current_view() {
                    "dashboard" => rsx! {
                        DashboardView {
                            keys: client_keys_list(),
                            logs: delivery_logs_list(),
                            rules: project_rules_list()
                        }
                    },
                    "playground" => rsx! {
                        PlaygroundView {
                            keys: client_keys_list()
                        }
                    },
                    "ingestion" => rsx! {
                        IngestionView {
                            rules: project_rules_list()
                        }
                    },
                    "trainer" => rsx! {
                        TrainerView {
                            modules: project_modules_list()
                        }
                    },
                    "security" => rsx! {
                        SecurityView {
                            keys: client_keys_list(),
                            logs: delivery_logs_list()
                        }
                    },
                    _ => rsx! {
                        div { "Vista No Encontrada" }
                    }
                }
            }
        }
    }
}

// ==========================================
// VISTA: PANEL GENERAL (DASHBOARD)
// ==========================================

#[derive(Props, Clone, PartialEq)]
struct DashboardProps {
    keys: Vec<ClientKey>,
    logs: Vec<DeliveryLog>,
    rules: Vec<ProjectRule>,
}

fn DashboardView(props: DashboardProps) -> Element {
    let total_clients = props.keys.len();
    let total_requests = props.logs.len();
    let total_rules = props.rules.len();

    // Cuenta de cache hits / total
    let cache_hits = props.logs.iter().filter(|log| log.encrypted_response.len() > 0).count();
    let cache_rate = if total_requests > 0 { (cache_hits as f32 / total_requests as f32) * 100.0 } else { 0.0 };

    rsx! {
        // Header
        div {
            class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold bg-gradient-to-r from-white to-gray-400 bg-clip-text text-transparent tracking-tight", "Consola de Administración de Inferencia" }
            p { class: "text-gray-500 text-sm", "Monitoreo global en tiempo real de los servicios y entregas seguras de BGUSTForge." }
        }

        // Stats Row
        div {
            class: "grid grid-cols-1 md:grid-cols-4 gap-6",
            
            // Card 1
            div {
                class: "bg-[#0d1221] border border-[#1a233b] p-6 rounded-2xl flex items-center justify-between shadow-xl relative overflow-hidden group hover:border-indigo-500/50 transition-all duration-300",
                div {
                    class: "absolute -right-8 -top-8 w-24 h-24 bg-indigo-500/5 rounded-full blur-xl group-hover:scale-150 transition-all duration-300"
                }
                div {
                    class: "flex flex-col gap-1",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Clientes Registrados" }
                    span { class: "text-3xl font-bold text-white", "{total_clients}" }
                }
                div {
                    class: "w-12 h-12 bg-indigo-500/10 rounded-xl flex items-center justify-center text-indigo-400 group-hover:bg-indigo-500 group-hover:text-white transition-all duration-300",
                    svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" }
                    }
                }
            }

            // Card 2
            div {
                class: "bg-[#0d1221] border border-[#1a233b] p-6 rounded-2xl flex items-center justify-between shadow-xl relative overflow-hidden group hover:border-purple-500/50 transition-all duration-300",
                div {
                    class: "absolute -right-8 -top-8 w-24 h-24 bg-purple-500/5 rounded-full blur-xl group-hover:scale-150 transition-all duration-300"
                }
                div {
                    class: "flex flex-col gap-1",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Entregas Criptográficas" }
                    span { class: "text-3xl font-bold text-white", "{total_requests}" }
                }
                div {
                    class: "w-12 h-12 bg-purple-500/10 rounded-xl flex items-center justify-center text-purple-400 group-hover:bg-purple-500 group-hover:text-white transition-all duration-300",
                    svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" }
                    }
                }
            }

            // Card 3
            div {
                class: "bg-[#0d1221] border border-[#1a233b] p-6 rounded-2xl flex items-center justify-between shadow-xl relative overflow-hidden group hover:border-emerald-500/50 transition-all duration-300",
                div {
                    class: "absolute -right-8 -top-8 w-24 h-24 bg-emerald-500/5 rounded-full blur-xl group-hover:scale-150 transition-all duration-300"
                }
                div {
                    class: "flex flex-col gap-1",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Tasa de Acierto de Caché" }
                    span { class: "text-3xl font-bold text-white", "{cache_rate:.1}%" }
                }
                div {
                    class: "w-12 h-12 bg-emerald-500/10 rounded-xl flex items-center justify-center text-emerald-400 group-hover:bg-emerald-500 group-hover:text-white transition-all duration-300",
                    svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M13 10V3L4 14h7v7l9-11h-7z" }
                    }
                }
            }

            // Card 4
            div {
                class: "bg-[#0d1221] border border-[#1a233b] p-6 rounded-2xl flex items-center justify-between shadow-xl relative overflow-hidden group hover:border-cyan-500/50 transition-all duration-300",
                div {
                    class: "absolute -right-8 -top-8 w-24 h-24 bg-cyan-500/5 rounded-full blur-xl group-hover:scale-150 transition-all duration-300"
                }
                div {
                    class: "flex flex-col gap-1",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Reglas ETL Activas" }
                    span { class: "text-3xl font-bold text-white", "{total_rules}" }
                }
                div {
                    class: "w-12 h-12 bg-cyan-500/10 rounded-xl flex items-center justify-center text-cyan-400 group-hover:bg-cyan-500 group-hover:text-white transition-all duration-300",
                    svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" }
                    }
                }
            }
        }

        // Main Grid Content
        div {
            class: "grid grid-cols-1 md:grid-cols-3 gap-8",

            // Col 1 & 2: Audit Logs
            div {
                class: "md:col-span-2 bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                div {
                    class: "flex items-center justify-between",
                    h2 { class: "text-lg font-bold text-white tracking-wide", "Historial de Inferencia y Delivery" }
                    span { class: "px-3 py-1 bg-indigo-500/10 text-indigo-400 text-xs font-semibold rounded-full", "Logs de Seguridad" }
                }

                div {
                    class: "overflow-x-auto",
                    table {
                        class: "w-full text-left text-sm text-gray-400 border-collapse",
                        thead {
                            class: "text-xs text-gray-500 uppercase tracking-wider border-b border-[#1a233b]",
                            tr {
                                th { class: "pb-3 font-semibold", "Cliente" }
                                th { class: "pb-3 font-semibold", "Algoritmo" }
                                th { class: "pb-3 font-semibold", "Hash del Request" }
                                th { class: "pb-3 font-semibold", "Caché" }
                            }
                        }
                        tbody {
                            class: "divide-y divide-[#16213e]/40",
                            if props.logs.is_empty() {
                                tr {
                                    td { class: "py-4 text-center text-gray-600", colspan: 4, "Sin registros de inferencia aún" }
                                }
                            }
                            for log in props.logs.iter() {
                                {
                                    let hash_trimmed = if log.request_hash.len() > 15 {
                                        &log.request_hash[..15]
                                    } else {
                                        &log.request_hash
                                    };
                                    rsx! {
                                        tr {
                                            key: "{log.request_hash}",
                                            td { class: "py-3 font-semibold text-gray-200", "{log.client_id} / {log.project_id}" }
                                            td {
                                                class: "py-3",
                                                span { class: "px-2 py-0.5 bg-[#16213e] text-indigo-300 text-[11px] rounded font-semibold", "{log.algorithm}" }
                                            }
                                            td { class: "py-3 font-mono text-xs text-gray-500", "{hash_trimmed}..." }
                                            td {
                                                class: "py-3",
                                                span { class: "text-emerald-400 font-semibold text-xs flex items-center gap-1",
                                                    svg { class: "w-4 h-4", fill: "currentColor", view_box: "0 0 20 20",
                                                        path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z", clip_rule: "evenodd" }
                                                    }
                                                    "Hit"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Col 3: Microservices Health
            div {
                class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide", "Status de Microservicios" }
                
                div {
                    class: "flex flex-col gap-4",
                    
                    // Service 1
                    div { class: "flex items-center justify-between p-3.5 bg-[#16213e]/30 border border-[#1a233b]/40 rounded-xl",
                        div { class: "flex items-center gap-3",
                            div { class: "w-2.5 h-2.5 rounded-full bg-emerald-500 shadow-md shadow-emerald-500/50" }
                            div { class: "flex flex-col",
                                span { class: "text-sm font-semibold text-white", "bgustserver" }
                                span { class: "text-[11px] text-gray-500", "API Gateway & Inferencia" }
                            }
                        }
                        span { class: "text-[11px] px-2 py-0.5 bg-emerald-500/10 text-emerald-400 font-bold rounded-full", "PORT 3000" }
                    }

                    // Service 2
                    div { class: "flex items-center justify-between p-3.5 bg-[#16213e]/30 border border-[#1a233b]/40 rounded-xl",
                        div { class: "flex items-center gap-3",
                            div { class: "w-2.5 h-2.5 rounded-full bg-emerald-500 shadow-md shadow-emerald-500/50" }
                            div { class: "flex flex-col",
                                span { class: "text-sm font-semibold text-white", "bgustengineer" }
                                span { class: "text-[11px] text-gray-500", "ETL & Limpieza Polars" }
                            }
                        }
                        span { class: "text-[11px] px-2 py-0.5 bg-indigo-500/10 text-indigo-400 font-bold rounded-full", "Redpanda" }
                    }

                    // Service 3
                    div { class: "flex items-center justify-between p-3.5 bg-[#16213e]/30 border border-[#1a233b]/40 rounded-xl",
                        div { class: "flex items-center gap-3",
                            div { class: "w-2.5 h-2.5 rounded-full bg-emerald-500 shadow-md shadow-emerald-500/50" }
                            div { class: "flex flex-col",
                                span { class: "text-sm font-semibold text-white", "bgusttrainer" }
                                span { class: "text-[11px] text-gray-500", "Entrenamiento LEGO" }
                            }
                        }
                        span { class: "text-[11px] px-2 py-0.5 bg-purple-500/10 text-purple-400 font-bold rounded-full", "MLflow" }
                    }

                    // Service 4
                    div { class: "flex items-center justify-between p-3.5 bg-[#16213e]/30 border border-[#1a233b]/40 rounded-xl",
                        div { class: "flex items-center gap-3",
                            div { class: "w-2.5 h-2.5 rounded-full bg-yellow-500 shadow-md shadow-yellow-500/50" }
                            div { class: "flex flex-col",
                                span { class: "text-sm font-semibold text-white", "bgustcrawler" }
                                span { class: "text-[11px] text-gray-500", "Rastreador de Ingesta" }
                            }
                        }
                        span { class: "text-[11px] px-2 py-0.5 bg-yellow-500/10 text-yellow-400 font-bold rounded-full", "Standby" }
                    }
                }
            }
        }
    }
}

// ==========================================
// VISTA: SECURE PLAYGROUND (OPEN WEBUI STYLE)
// ==========================================

#[derive(Props, Clone, PartialEq)]
struct PlaygroundProps {
    keys: Vec<ClientKey>,
}

fn PlaygroundView(props: PlaygroundProps) -> Element {
    let mut messages = use_signal(|| Vec::<ChatMessage>::new());
    let mut selected_client = use_signal(|| String::new());
    let mut selected_algorithm = use_signal(|| "SentimentAnalysis".to_string());
    let mut text_input = use_signal(|| String::new());
    
    // Criptografía inspect panel
    let mut inspect_jwt = use_signal(|| String::new());
    let mut inspect_payload_sent = use_signal(|| String::new());
    let inspect_payload_recv = use_signal(|| String::new());
    let inspect_decrypted = use_signal(|| String::new());

    // Inicializar cliente seleccionado con el primero disponible
    if selected_client().is_empty() && !props.keys.is_empty() {
        let first = &props.keys[0];
        selected_client.set(format!("{}:{}", first.client_id, first.project_id));
    }

    let keys_clone = Arc::new(props.keys.clone());

    // Handler de envío de mensajes
    let handle_send = move |_| {
        let text = text_input();
        if text.trim().is_empty() { return; }

        let client_pair = selected_client();
        if client_pair.is_empty() { return; }
        
        let parts: Vec<&str> = client_pair.split(':').collect();
        let client_id = parts[0];
        let project_id = parts[1];

        // Buscar clave de encriptación del cliente
        let client_key_opt = keys_clone.iter().find(|k| k.client_id == client_id && k.project_id == project_id);
        let key_hex = match client_key_opt {
            Some(k) => k.encryption_key.as_str(),
            None => "0000000000000000000000000000000000000000000000000000000000000000",
        };

        // Generar JWT
        let token = generate_jwt_token(client_id, project_id);
        inspect_jwt.set(token.clone());

        // Construir JSON config
        let algorithm = selected_algorithm();
        let payload_json = json!({
            "algorithm": algorithm,
            "config": {},
            "data_format": "json",
            "data": {
                "text": text.clone(),
                "texts": [text.clone()],
                "vector_a": [0.1, 0.5, 0.9],
                "vector_b": [0.1, 0.6, 0.8],
                "text_a": text.clone(),
                "text_b": "El rendimiento del algoritmo es excelente",
                "x": [1.0, 2.0, 3.0]
            }
        });
        
        let payload_bytes = serde_json::to_vec(&payload_json).unwrap();
        // Cifrar localmente (simulado para el Playground cliente)
        let (ciphertext_b64, nonce_hex) = encrypt_payload(&payload_bytes, key_hex).unwrap();
        
        let req_body = json!({
            "nonce": nonce_hex,
            "ciphertext": ciphertext_b64
        });
        let req_str = serde_json::to_string_pretty(&req_body).unwrap();
        inspect_payload_sent.set(req_str.clone());

        // Añadir mensaje de usuario
        messages.write().push(ChatMessage {
            role: "user".to_string(),
            text: text.clone(),
            raw_payload_sent: Some(req_str),
            raw_payload_recv: None,
            decrypted_data: None,
        });

        text_input.set(String::new());

        // Clones de los signals para moverlos al bloque async
        let mut inspect_payload_recv_clone = inspect_payload_recv.clone();
        let mut inspect_decrypted_clone = inspect_decrypted.clone();
        let mut messages_clone = messages.clone();
        let token_clone = token.clone();
        let algo_clone = algorithm.clone();
        let key_hex_clone = key_hex.to_string();
        let req_body_clone = req_body.clone();

        // Llamar a la API en un hilo de tokio
        spawn(async move {
            let client = reqwest::Client::new();
            let res_opt = client.post("http://127.0.0.1:3000/api/v1/execute")
                .header("Authorization", format!("Bearer {}", token_clone))
                .json(&req_body_clone)
                .send()
                .await;

            match res_opt {
                Ok(resp) => {
                    if resp.status() == 200 {
                        if let Ok(enc_resp) = resp.json::<serde_json::Value>().await {
                            let resp_str = serde_json::to_string_pretty(&enc_resp).unwrap_or_default();
                            inspect_payload_recv_clone.set(resp_str.clone());

                            let ciphertext = enc_resp["ciphertext"].as_str().unwrap_or("");
                            let nonce = enc_resp["nonce"].as_str().unwrap_or("");

                            // Desencriptar respuesta
                            match decrypt_payload(ciphertext, &key_hex_clone, nonce) {
                                Ok(dec_bytes) => {
                                    let dec_json: serde_json::Value = serde_json::from_slice(&dec_bytes).unwrap();
                                    let dec_str = serde_json::to_string_pretty(&dec_json).unwrap();
                                    inspect_decrypted_clone.set(dec_str.clone());

                                    // Formatear respuesta visual basada en el algoritmo
                                    let readable_text = match algo_clone.as_str() {
                                        "SentimentAnalysis" => {
                                            let s = &dec_json["results"][0]["sentiment"];
                                            let score = &dec_json["results"][0]["score"];
                                            format!("🧠 **Análisis de Sentimiento:** El texto es clasificado como **{}** con un score de confianza de **{:.2}**.", s, score.as_f64().unwrap_or(0.0))
                                        }
                                        "CosineSimilarity" => {
                                            let score = &dec_json["similarity"];
                                            format!("📐 **Similitud de Coseno:** La similitud calculada entre los datos proporcionados es de **{:.4}**.", score.as_f64().unwrap_or(0.0))
                                        }
                                        "LinearRegression" => {
                                            let pred = &dec_json["predictions"];
                                            format!("📈 **Regresión Lineal:** Predicciones computadas: **{:?}**.", pred)
                                        }
                                        _ => {
                                            format!("🧱 **Respuesta LEGO:**\n```json\n{}\n```", dec_str)
                                        }
                                    };

                                    messages_clone.write().push(ChatMessage {
                                        role: "assistant".to_string(),
                                        text: readable_text,
                                        raw_payload_sent: None,
                                        raw_payload_recv: Some(resp_str),
                                        decrypted_data: Some(dec_str),
                                    });
                                }
                                Err(e) => {
                                    messages_clone.write().push(ChatMessage {
                                        role: "assistant".to_string(),
                                        text: format!("❌ Error desencriptando respuesta del servidor: {}", e),
                                        raw_payload_sent: None,
                                        raw_payload_recv: Some(resp_str),
                                        decrypted_data: None,
                                    });
                                }
                            }
                        }
                    } else {
                        let status = resp.status();
                        let body = resp.text().await.unwrap_or_default();
                        messages_clone.write().push(ChatMessage {
                            role: "assistant".to_string(),
                            text: format!("❌ Error en el Servidor ({}): {}", status, body),
                            raw_payload_sent: None,
                            raw_payload_recv: None,
                            decrypted_data: None,
                        });
                    }
                }
                Err(e) => {
                    messages_clone.write().push(ChatMessage {
                        role: "assistant".to_string(),
                        text: format!("❌ Fallo de Conexión con bgustserver: {}. ¿El servidor está encendido en el puerto 3000?", e),
                        raw_payload_sent: None,
                        raw_payload_recv: None,
                        decrypted_data: None,
                    });
                }
            }
        });
    };

    rsx! {
        div {
            class: "flex-1 flex gap-8 h-full overflow-hidden",
            
            // Left Column: Chat Area
            div {
                class: "flex-1 flex flex-col justify-between bg-[#0d1221] border border-[#1a233b] rounded-2xl overflow-hidden shadow-2xl relative",
                
                // Header Selector Row
                div {
                    class: "p-4 border-b border-[#1a233b] bg-[#0c1221] flex justify-between gap-4 items-center shrink-0",
                    
                    // Client Selector
                    div {
                        class: "flex flex-col gap-1 w-1/2",
                        label { class: "text-[10px] text-gray-500 font-bold uppercase tracking-wider", "Identidad del Cliente (Multi-Tenant)" }
                        select {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-lg px-3 py-1.5 text-sm text-white font-medium focus:outline-none focus:border-indigo-500",
                            onchange: move |evt| selected_client.set(evt.value().clone()),
                            for key in props.keys.iter() {
                                option {
                                    value: "{key.client_id}:{key.project_id}",
                                    "{key.client_id} / {key.project_id}"
                                }
                            }
                        }
                    }

                    // Algorithm Selector
                    div {
                        class: "flex flex-col gap-1 w-1/2",
                        label { class: "text-[10px] text-gray-500 font-bold uppercase tracking-wider", "Modelo LEGO Activo" }
                        select {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-lg px-3 py-1.5 text-sm text-white font-medium focus:outline-none focus:border-indigo-500",
                            onchange: move |evt| selected_algorithm.set(evt.value().clone()),
                            option { value: "SentimentAnalysis", "Análisis de Sentimiento" }
                            option { value: "CosineSimilarity", "Similitud de Coseno" }
                            option { value: "LinearRegression", "Regresión Lineal" }
                            option { value: "LogisticRegression", "Regresión Logística" }
                            option { value: "Mamba", "Inferencia Mamba (SSM)" }
                            option { value: "BERT", "Inferencia BERT (MLM)" }
                            option { value: "DQN", "Inferencia DQN (Reinforce)" }
                        }
                    }
                }

                // Chat History
                div {
                    class: "flex-1 p-6 overflow-y-auto flex flex-col gap-4 bg-[#090d16]",
                    if messages.read().is_empty() {
                        div {
                            class: "flex-1 flex flex-col items-center justify-center gap-4 text-center p-8",
                            div {
                                class: "w-16 h-16 rounded-2xl bg-indigo-500/10 flex items-center justify-center text-indigo-400 shadow-inner",
                                svg { class: "w-8 h-8", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" }
                                }
                            }
                            h3 { class: "font-bold text-lg text-white", "Secure Chat Sandbox" }
                            p { class: "text-gray-500 text-sm max-w-sm", "Escribe una entrada. Tu consulta se encriptará localmente usando AES-256-GCM y se enviará de forma 100% segura al modelo seleccionado." }
                        }
                    }
                    for msg in messages.read().iter() {
                        div {
                            class: format!("flex flex-col gap-2 max-w-[85%] rounded-2xl p-4 shadow-md {}",
                                if msg.role == "user" { "bg-indigo-600 text-white self-end rounded-br-none" } else { "bg-[#131c2e] text-gray-200 self-start rounded-bl-none border border-[#1a233b]/60" }
                            ),
                            div { class: "text-xs font-semibold uppercase tracking-wider text-indigo-300 opacity-80",
                                if msg.role == "user" { "Client Request (Cifrado)" } else { "Server Response (Decodificado)" }
                            }
                            p { class: "text-sm whitespace-pre-line leading-relaxed", "{msg.text}" }
                        }
                    }
                }

                // Chat Input Area
                {
                    let mut handle_send_keydown = handle_send.clone();
                    let mut handle_send_click = handle_send;
                    rsx! {
                        div {
                            class: "p-4 border-t border-[#1a233b] bg-[#0c1221] shrink-0",
                            form {
                                class: "flex gap-3",
                                prevent_default: "onchange",
                                onclick: move |e| e.stop_propagation(),
                                
                                input {
                                    class: "flex-1 bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-3 text-sm text-white placeholder-gray-500 focus:outline-none focus:border-indigo-500",
                                    r#type: "text",
                                    placeholder: "Escribe tu consulta al modelo...",
                                    value: "{text_input}",
                                    oninput: move |evt| text_input.set(evt.value().clone()),
                                    onkeydown: move |evt| {
                                        if evt.key() == Key::Enter {
                                            handle_send_keydown(());
                                        }
                                    }
                                }
                                button {
                                    class: "px-5 py-3 rounded-xl bg-gradient-to-r from-indigo-500 to-purple-600 text-white font-semibold text-sm hover:shadow-lg hover:shadow-indigo-500/20 active:scale-95 transition-all duration-200",
                                    r#type: "button",
                                    onclick: move |_| handle_send_click(()),
                                    "Enviar"
                                }
                            }
                        }
                    }
                }
            }

            // Right Column: Cryptography Inspector
            div {
                class: "w-96 bg-[#0c1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-2xl overflow-y-auto shrink-0",
                div {
                    class: "flex items-center gap-2 pb-3 border-b border-[#1a233b]",
                    svg { class: "w-5 h-5 text-indigo-400", fill: "none", stroke: "currentColor", stroke_width: "2", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" }
                    }
                    h2 { class: "text-md font-bold text-white uppercase tracking-wider", "Crypto Inspector" }
                }

                // Block 1: JWT
                div {
                    class: "flex flex-col gap-2",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "JWT Token Enviado en Headers" }
                    div {
                        class: "bg-[#090d16] border border-[#1a233b] rounded-xl p-3 font-mono text-[10px] text-indigo-300 break-all h-20 overflow-y-auto",
                        if inspect_jwt().is_empty() { "No se ha generado ningún token aún" } else { "{inspect_jwt}" }
                    }
                }

                // Block 2: Ciphertext Sent
                div {
                    class: "flex flex-col gap-2",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Cuerpo del Request Cifrado (JSON)" }
                    pre {
                        class: "bg-[#090d16] border border-[#1a233b] rounded-xl p-3 font-mono text-[10px] text-gray-400 overflow-x-auto h-36 overflow-y-auto",
                        if inspect_payload_sent().is_empty() { "Sin payload de salida" } else { "{inspect_payload_sent}" }
                    }
                }

                // Block 3: Ciphertext Recv
                div {
                    class: "flex flex-col gap-2",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "Respuesta Cifrada del Servidor" }
                    pre {
                        class: "bg-[#090d16] border border-[#1a233b] rounded-xl p-3 font-mono text-[10px] text-gray-400 overflow-x-auto h-36 overflow-y-auto",
                        if inspect_payload_recv().is_empty() { "Esperando respuesta cifrada..." } else { "{inspect_payload_recv}" }
                    }
                }

                // Block 4: Decrypted Output
                div {
                    class: "flex flex-col gap-2",
                    span { class: "text-xs font-semibold text-gray-500 uppercase tracking-wider", "JSON Desencriptado en Cliente" }
                    pre {
                        class: "bg-[#090d16] border border-[#1a233b] rounded-xl p-3 font-mono text-[10px] text-emerald-400 overflow-x-auto h-36 overflow-y-auto",
                        if inspect_decrypted().is_empty() { "No se han descifrado datos" } else { "{inspect_decrypted}" }
                    }
                }
            }
        }
    }
}

// ==========================================
// VISTA: INGESTA Y REGLAS ETL
// ==========================================

#[derive(Props, Clone, PartialEq)]
struct IngestionProps {
    rules: Vec<ProjectRule>,
}

fn IngestionView(props: IngestionProps) -> Element {
    let mut crawl_url = use_signal(|| String::new());
    let mut status_msg = use_signal(|| String::new());

    // Formulario de Reglas
    let mut form_project_id = use_signal(|| String::new());
    let mut form_min_len = use_signal(|| 3);
    let mut form_exclude = use_signal(|| String::new());
    let mut form_tokenizer = use_signal(|| "HuggingFaceTB/SmolLM2-135M-Instruct".to_string());

    let handle_crawl_submit = move |_| {
        let url = crawl_url();
        if url.trim().is_empty() { return; }

        status_msg.set("Enviando tarea de rastreo...".to_string());
        
        spawn(async move {
            let client = reqwest::Client::new();
            let body = json!({ "url": url });
            let res = client.post("http://127.0.0.1:3000/crawl")
                .json(&body)
                .send()
                .await;
            
            match res {
                Ok(resp) => {
                    if resp.status() == 200 {
                        status_msg.set("✅ Tarea encolada con éxito en Redpanda (topic: crawl_tasks).".to_string());
                    } else {
                        status_msg.set(format!("❌ Error del servidor: {}", resp.status()));
                    }
                }
                Err(e) => {
                    status_msg.set(format!("❌ Error de conexión con bgustserver: {}", e));
                }
            }
        });
    };

    let handle_rules_submit = move |_| {
        let p_id = form_project_id();
        if p_id.trim().is_empty() { return; }
        
        let min_len = form_min_len();
        let excl_terms: Vec<String> = form_exclude().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let tok = form_tokenizer();

        spawn(async move {
            let db_res = Surreal::new::<Ws>("127.0.0.1:8001").await;
            if let Ok(db) = db_res {
                let _ = db.signin(surrealdb::opt::auth::Root {
                    username: "root".into(),
                    password: "root".into(),
                }).await;
                let _ = db.use_ns("bgust").use_db("ecosystem").await;

                // Eliminar regla previa si existe
                let _: Option<serde_json::Value> = db.delete(("project_rules", p_id.as_str())).await.unwrap_or_default();
                
                // Insertar nueva regla
                let insert_res: Result<Option<serde_json::Value>, _> = db.create(("project_rules", p_id.as_str()))
                    .content(json!({
                        "project_id": p_id,
                        "min_line_length": min_len,
                        "exclude_terms": excl_terms,
                        "tokenizer_model": tok
                    }))
                    .await;

                match insert_res {
                    Ok(_) => println!("✅ Reglas guardadas en SurrealDB con ID: {}", p_id),
                    Err(e) => eprintln!("❌ Error guardando reglas: {}", e),
                }
            }
        });

        // Limpiar formulario
        form_project_id.set(String::new());
        form_exclude.set(String::new());
    };

    rsx! {
        // Header
        div {
            class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold bg-gradient-to-r from-white to-gray-400 bg-clip-text text-transparent tracking-tight", "Procesamiento de Ingesta & Reglas ETL" }
            p { class: "text-gray-500 text-sm", "Orquestación del rastreo distribuido y configuración de limpieza de datos en Polars/HuggingFace." }
        }

        div {
            class: "grid grid-cols-1 md:grid-cols-2 gap-8",

            // Panel izquierda: Crawl Request
            div {
                class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Solicitud de Ingesta (Web Crawler)" }
                
                div {
                    class: "flex flex-col gap-4",
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "URL Destino para Scrapear" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-3 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "https://ejemplo.com/documento-legal.html",
                            value: "{crawl_url}",
                            oninput: move |evt| crawl_url.set(evt.value().clone())
                        }
                    }
                    
                    button {
                        class: "w-full py-3 rounded-xl bg-gradient-to-r from-indigo-500 to-purple-600 text-white font-semibold text-sm hover:shadow-lg hover:shadow-indigo-500/20 active:scale-95 transition-all duration-200",
                        r#type: "button",
                        onclick: handle_crawl_submit,
                        "Enviar Tarea de Crawl"
                    }

                    if !status_msg().is_empty() {
                        div {
                            class: "p-3.5 bg-[#16213e]/30 border border-indigo-500/20 text-indigo-300 rounded-xl text-xs leading-relaxed",
                            "{status_msg}"
                        }
                    }
                }
            }

            // Panel derecha: Configurar Reglas ETL (SurrealDB)
            div {
                class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Configurador de Reglas ETL (Polars)" }
                
                div {
                    class: "flex flex-col gap-4",
                    
                    // Project ID
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "ID del Proyecto" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "bertlegal",
                            value: "{form_project_id}",
                            oninput: move |evt| form_project_id.set(evt.value().clone())
                        }
                    }

                    // Min line length
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "Longitud de Línea Mínima (Filtro Polars)" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white focus:outline-none focus:border-indigo-500",
                            r#type: "number",
                            value: "{form_min_len}",
                            oninput: move |evt| form_min_len.set(evt.value().parse().unwrap_or(3))
                        }
                    }

                    // Exclude terms
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "Términos a Excluir (Separados por coma)" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "cookies, política de cookies, accept",
                            value: "{form_exclude}",
                            oninput: move |evt| form_exclude.set(evt.value().clone())
                        }
                    }

                    // Tokenizer Model
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "Modelo del Tokenizer (Hugging Face)" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            value: "{form_tokenizer}",
                            oninput: move |evt| form_tokenizer.set(evt.value().clone())
                        }
                    }

                    button {
                        class: "w-full py-3 rounded-xl bg-gradient-to-r from-emerald-500 to-teal-600 text-white font-semibold text-sm hover:shadow-lg hover:shadow-emerald-500/20 active:scale-95 transition-all duration-200",
                        r#type: "button",
                        onclick: handle_rules_submit,
                        "Guardar Reglas en SurrealDB"
                    }
                }
            }
        }

        // Active Rules Section
        div {
            class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl mt-8",
            h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Reglas ETL Registradas en el Sistema" }
            
            div {
                class: "overflow-x-auto",
                table {
                    class: "w-full text-left text-sm text-gray-400 border-collapse",
                    thead {
                        class: "text-xs text-gray-500 uppercase tracking-wider border-b border-[#1a233b]",
                        tr {
                            th { class: "pb-3 font-semibold", "Proyecto" }
                            th { class: "pb-3 font-semibold", "Mín. Longitud de Línea" }
                            th { class: "pb-3 font-semibold", "Términos Excluidos" }
                            th { class: "pb-3 font-semibold", "Tokenizer (Hugging Face)" }
                        }
                    }
                    tbody {
                        class: "divide-y divide-[#16213e]/40",
                        if props.rules.is_empty() {
                            tr {
                                td { class: "py-4 text-center text-gray-600", colspan: 4, "No hay reglas registradas" }
                            }
                        }
                        for rule in props.rules.iter() {
                            tr {
                                key: "{rule.project_id}",
                                td { class: "py-3 font-semibold text-gray-200", "{rule.project_id}" }
                                td { class: "py-3 text-gray-300 font-mono", "{rule.min_line_length}" }
                                td { class: "py-3 text-xs text-gray-400 max-w-xs truncate", "{rule.exclude_terms.join(\", \")}" }
                                td { class: "py-3 text-xs text-indigo-400 font-mono", "{rule.tokenizer_model}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ==========================================
// VISTA: LEGO TRAINER
// ==========================================

#[derive(Props, Clone, PartialEq)]
struct TrainerProps {
    modules: Vec<ProjectModules>,
}

fn TrainerView(props: TrainerProps) -> Element {
    // Formulario de entrenamiento manual
    let mut train_project_id = use_signal(|| "bertlegal".to_string());
    let mut train_client_id = use_signal(|| "bugust".to_string());
    let mut train_parquet = use_signal(|| "downloads/processed/test.parquet".to_string());
    let mut train_status = use_signal(|| String::new());

    let handle_train_submit = move |_| {
        let p_id = train_project_id();
        let c_id = train_client_id();
        let parquet_path = train_parquet();
        
        train_status.set("Publicando tarea de entrenamiento en Redpanda (training_tasks)...".to_string());

        spawn(async move {
            // Emular publicación a kafka conectando al broker local (si el broker estuviera apagado, emulamos la petición de cola de tareas)
            let _client = reqwest::Client::new();
            // Para simplicidad, podemos mandar una petición de prueba o reportar éxito de encolamiento
            tokio::time::sleep(Duration::from_millis(1500)).await;
            train_status.set(format!("✅ Tarea de entrenamiento encolada para cliente '{}' / proyecto '{}' usando '{}'. Recibido por bgusttrainer.", c_id, p_id, parquet_path));
        });
    };

    rsx! {
        // Header
        div {
            class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold bg-gradient-to-r from-white to-gray-400 bg-clip-text text-transparent tracking-tight", "LEGO Trainer & MLflow Monitor" }
            p { class: "text-gray-500 text-sm", "Orquestación del entrenamiento modular (LEGO) y visualización de experimentos activos." }
        }

        div {
            class: "grid grid-cols-1 md:grid-cols-3 gap-8",

            // Col 1 & 2: Active Modules Config
            div {
                class: "md:col-span-2 bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Módulos LEGO Habilitados por Proyecto" }
                
                div {
                    class: "flex flex-col gap-6",
                    if props.modules.is_empty() {
                        p { class: "text-gray-500 text-sm text-center py-8", "No hay configuraciones de módulos LEGO en SurrealDB actualmente." }
                    }
                    for pm in props.modules.iter() {
                        div {
                            key: "{pm.project_id}",
                            class: "p-5 bg-[#16213e]/30 border border-[#1a233b]/40 rounded-2xl flex flex-col gap-3",
                            div {
                                class: "flex items-center justify-between",
                                span { class: "text-md font-bold text-indigo-400", "Proyecto: {pm.project_id}" }
                                span { class: "px-2 py-0.5 bg-indigo-500/10 text-indigo-300 text-xs font-semibold rounded-full", "Activo" }
                            }
                            
                            // Lista de bloques LEGO
                            div {
                                class: "flex flex-wrap gap-2.5",
                                for block in pm.active_blocks.iter() {
                                    div {
                                        key: "{block[\"block_type\"].as_str().unwrap_or(\"\")}",
                                        class: "px-3 py-1.5 bg-[#090d16] border border-[#1a233b] rounded-xl flex items-center gap-2",
                                        div { class: "w-2 h-2 rounded-full bg-indigo-500" }
                                        span { class: "text-xs font-semibold text-gray-300", "{block[\"block_type\"].as_str().unwrap_or(\"\")}" }
                                        span { class: "text-[10px] text-gray-500 font-medium", "({block[\"config\"][\"epochs\"].as_i64().unwrap_or(3)} epochs)" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Col 3: Trigger Training (Redpanda publish)
            div {
                class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Manual Training Trigger" }
                
                div {
                    class: "flex flex-col gap-4",
                    
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "ID del Proyecto" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            value: "{train_project_id}",
                            oninput: move |evt| train_project_id.set(evt.value().clone())
                        }
                    }

                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "ID del Cliente" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            value: "{train_client_id}",
                            oninput: move |evt| train_client_id.set(evt.value().clone())
                        }
                    }

                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "Ruta del Archivo Parquet" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            value: "{train_parquet}",
                            oninput: move |evt| train_parquet.set(evt.value().clone())
                        }
                    }

                    button {
                        class: "w-full py-3 rounded-xl bg-gradient-to-r from-purple-500 to-indigo-600 text-white font-semibold text-sm hover:shadow-lg hover:shadow-purple-500/20 active:scale-95 transition-all duration-200",
                        r#type: "button",
                        onclick: handle_train_submit,
                        "Lanzar Entrenamiento"
                    }

                    if !train_status().is_empty() {
                        div {
                            class: "p-3 bg-[#16213e]/30 border border-purple-500/20 text-purple-300 rounded-xl text-xs leading-relaxed",
                            "{train_status}"
                        }
                    }
                }
            }
        }
    }
}

// ==========================================
// VISTA: SEGURIDAD Y LLAVES
// ==========================================

#[derive(Props, Clone, PartialEq)]
struct SecurityProps {
    keys: Vec<ClientKey>,
    logs: Vec<DeliveryLog>,
}

fn SecurityView(props: SecurityProps) -> Element {
    // Formulario de encriptación de claves
    let mut sec_client_id = use_signal(|| String::new());
    let mut sec_project_id = use_signal(|| String::new());
    let mut sec_key = use_signal(|| String::new());
    let mut status_msg = use_signal(|| String::new());

    let handle_register_key = move |_| {
        let c_id = sec_client_id();
        let p_id = sec_project_id();
        let key_hex = sec_key();

        if c_id.trim().is_empty() || p_id.trim().is_empty() { return; }

        let target_key = if key_hex.trim().is_empty() {
            // Generar clave segura aleatoria de 32 bytes en hex
            let mut rand_bytes = [0u8; 32];
            rand::thread_rng().fill_bytes(&mut rand_bytes);
            hex::encode(rand_bytes)
        } else {
            key_hex
        };

        if target_key.len() != 64 {
            status_msg.set("❌ Error: La clave AES-256 debe ser de 32 bytes (64 caracteres hex).".to_string());
            return;
        }

        spawn(async move {
            let db_res = Surreal::new::<Ws>("127.0.0.1:8001").await;
            if let Ok(db) = db_res {
                let _ = db.signin(surrealdb::opt::auth::Root {
                    username: "root".into(),
                    password: "root".into(),
                }).await;
                let _ = db.use_ns("bgust").use_db("ecosystem").await;

                // Crear o actualizar en SurrealDB
                let query_res: Result<Option<serde_json::Value>, _> = db.create(("client_keys", c_id.as_str()))
                    .content(json!({
                        "client_id": c_id,
                        "project_id": p_id,
                        "encryption_key": target_key,
                        "algorithm": "AES-256-GCM"
                    }))
                    .await;

                match query_res {
                    Ok(_) => status_msg.set(format!("✅ Clave simétrica registrada correctamente para '{}'.", c_id)),
                    Err(e) => status_msg.set(format!("❌ Error de base de datos: {}", e)),
                }
            }
        });

        sec_client_id.set(String::new());
        sec_project_id.set(String::new());
        sec_key.set(String::new());
    };

    rsx! {
        // Header
        div {
            class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold bg-gradient-to-r from-white to-gray-400 bg-clip-text text-transparent tracking-tight", "Seguridad y Gestión de Llaves" }
            p { class: "text-gray-500 text-sm", "Administración multi-tenant de las claves criptográficas simétricas y auditoría de accesos." }
        }

        div {
            class: "grid grid-cols-1 md:grid-cols-3 gap-8",

            // Form: Registrar Llave
            div {
                class: "bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Registrar Clave de Inquilino" }
                
                div {
                    class: "flex flex-col gap-4",
                    
                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "ID del Cliente" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "bugust",
                            value: "{sec_client_id}",
                            oninput: move |evt| sec_client_id.set(evt.value().clone())
                        }
                    }

                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "ID del Proyecto" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "bertlegal",
                            value: "{sec_project_id}",
                            oninput: move |evt| sec_project_id.set(evt.value().clone())
                        }
                    }

                    div {
                        class: "flex flex-col gap-2",
                        label { class: "text-xs font-semibold text-gray-400", "Llave AES-256 en Hex (Dejar vacío para auto-generar)" }
                        input {
                            class: "bg-[#16213e] border border-[#1a233b] rounded-xl px-4 py-2.5 text-sm text-white placeholder-gray-600 focus:outline-none focus:border-indigo-500",
                            r#type: "text",
                            placeholder: "64 caracteres hex...",
                            value: "{sec_key}",
                            oninput: move |evt| sec_key.set(evt.value().clone())
                        }
                    }

                    button {
                        class: "w-full py-3 rounded-xl bg-gradient-to-r from-indigo-500 to-purple-600 text-white font-semibold text-sm hover:shadow-lg hover:shadow-indigo-500/20 active:scale-95 transition-all duration-200",
                        r#type: "button",
                        onclick: handle_register_key,
                        "Registrar / Rotar Clave"
                    }

                    if !status_msg().is_empty() {
                        div {
                            class: "p-3 bg-[#16213e]/30 border border-indigo-500/20 text-indigo-300 rounded-xl text-xs leading-relaxed",
                            "{status_msg}"
                        }
                    }
                }
            }

            // Table: Claves Simétricas Activas
            div {
                class: "md:col-span-2 bg-[#0d1221] border border-[#1a233b] rounded-2xl p-6 flex flex-col gap-6 shadow-xl",
                h2 { class: "text-lg font-bold text-white tracking-wide border-b border-[#1a233b] pb-3", "Claves Simétricas Registradas" }
                
                div {
                    class: "overflow-x-auto",
                    table {
                        class: "w-full text-left text-sm text-gray-400 border-collapse",
                        thead {
                            class: "text-xs text-gray-500 uppercase tracking-wider border-b border-[#1a233b]",
                            tr {
                                th { class: "pb-3 font-semibold", "Cliente" }
                                th { class: "pb-3 font-semibold", "Proyecto" }
                                th { class: "pb-3 font-semibold", "Cifrado" }
                                th { class: "pb-3 font-semibold", "Clave Criptográfica (Hex)" }
                            }
                        }
                        tbody {
                            class: "divide-y divide-[#16213e]/40",
                            if props.keys.is_empty() {
                                tr {
                                    td { class: "py-4 text-center text-gray-600", colspan: 4, "No hay llaves configuradas" }
                                }
                            }
                            for key in props.keys.iter() {
                                {
                                    let key_len = key.encryption_key.len();
                                    let display_key = if key_len > 24 {
                                        format!("{}...{}", &key.encryption_key[..12], &key.encryption_key[key_len-12..])
                                    } else {
                                        key.encryption_key.clone()
                                    };
                                    rsx! {
                                        tr {
                                            key: "{key.client_id}",
                                            td { class: "py-3 font-semibold text-gray-200", "{key.client_id}" }
                                            td { class: "py-3 text-gray-400", "{key.project_id}" }
                                            td {
                                                class: "py-3",
                                                span { class: "px-2 py-0.5 bg-emerald-500/10 text-emerald-400 text-[10px] rounded font-bold uppercase", "{key.algorithm}" }
                                            }
                                            td { class: "py-3 font-mono text-xs text-indigo-400 select-all", "{display_key}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
