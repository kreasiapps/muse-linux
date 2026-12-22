// Muse Linux v0.2.0 — wrapper Tauri 2 untuk muse.ai dengan multi akun.
//
// Setiap akun adalah jendela WebView sendiri dengan folder data sendiri
// (data_directory), jadi cookie, sesi login, dan localStorage tiap akun
// terpisah total — seperti profil di Chrome. Akun pertama ("default")
// memakai folder data aplikasi yang lama (~/.local/share/id.stb.muse-linux)
// supaya sesi login dari versi 0.1.x tetap terbawa; akun berikutnya tinggal
// di subfolder profiles/<id> di dalam folder yang sama.
//
// Daftar akun + akun aktif terakhir disimpan di
// ~/.config/id.stb.muse-linux/accounts.json.
//
// Keamanan: jendela muse.ai (label acct-*) TIDAK punya capability Tauri
// apa pun, jadi konten remote tidak bisa memanggil API native. Hanya
// jendela lokal "accounts" (pengelola akun) yang boleh memanggil perintah
// akun di bawah ini.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const MUSE_URL: &str = "https://muse.ai";

#[derive(Clone, Serialize, Deserialize)]
struct Account {
    id: String,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct SavedState {
    accounts: Vec<Account>,
    active: String,
    next_id: u32,
}

struct Inner {
    accounts: Vec<Account>,
    active: String,
    next_id: u32,
    tray: Option<TrayIcon>,
}

struct AppState {
    inner: Mutex<Inner>,
}

fn state_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("accounts.json"))
}

fn load_state(app: &AppHandle) -> Inner {
    if let Some(path) = state_file(app) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SavedState>(&text) {
                if !saved.accounts.is_empty() {
                    let active = if saved.accounts.iter().any(|a| a.id == saved.active) {
                        saved.active
                    } else {
                        saved.accounts[0].id.clone()
                    };
                    return Inner {
                        accounts: saved.accounts,
                        active,
                        next_id: saved.next_id.max(2),
                        tray: None,
                    };
                }
            }
        }
    }
    // Pertama kali (atau naik dari 0.1.x): satu akun default yang memakai
    // folder data lama, jadi sesi yang sudah login tidak hilang.
    Inner {
        accounts: vec![Account {
            id: "default".to_string(),
            name: "Akun 1".to_string(),
        }],
        active: "default".to_string(),
        next_id: 2,
        tray: None,
    }
}

fn save_state(app: &AppHandle, inner: &Inner) {
    if let Some(path) = state_file(app) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let saved = SavedState {
            accounts: inner.accounts.clone(),
            active: inner.active.clone(),
            next_id: inner.next_id,
        };
        if let Ok(text) = serde_json::to_string_pretty(&saved) {
            let _ = std::fs::write(path, text);
        }
    }
}

/// Folder data WebView untuk satu akun. Akun default = folder data aplikasi
/// itu sendiri (persis lokasi versi 0.1.x); akun lain di profiles/<id>.
fn account_data_dir(app: &AppHandle, id: &str) -> PathBuf {
    let base = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    if id == "default" {
        base
    } else {
        base.join("profiles").join(id)
    }
}

fn window_label(id: &str) -> String {
    format!("acct-{id}")
}

fn ensure_account_window(app: &AppHandle, account: &Account) {
    let label = window_label(&account.id);
    if app.get_webview_window(&label).is_some() {
        return;
    }
    let data_dir = account_data_dir(app, &account.id);
    let _ = std::fs::create_dir_all(&data_dir);
    let url = MUSE_URL.parse().expect("URL muse.ai valid");
    let _ = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(url))
        .title(format!("Muse — {}", account.name))
        .inner_size(1280.0, 860.0)
        .min_inner_size(480.0, 600.0)
        .resizable(true)
        .data_directory(data_dir)
        .build();
}

/// Pindah ke akun tertentu: sembunyikan jendela akun lain, tampilkan yang
/// dipilih (dibuat dulu bila belum ada), ingat sebagai akun aktif.
/// Harus dipanggil dari thread utama.
fn switch_to(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    let account = {
        let mut inner = state.inner.lock().unwrap();
        let Some(account) = inner.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        inner.active = id.to_string();
        save_state(app, &inner);
        account
    };
    ensure_account_window(app, &account);
    for (label, window) in app.webview_windows() {
        if label.starts_with("acct-") && label != window_label(id) {
            let _ = window.hide();
        }
    }
    if let Some(window) = app.get_webview_window(&window_label(id)) {
        let _ = window.set_title(&format!("Muse — {}", account.name));
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    rebuild_tray_menu(app);
}

fn show_active(app: &AppHandle) {
    let active = app.state::<AppState>().inner.lock().unwrap().active.clone();
    switch_to(app, &active);
}

fn toggle_window(app: &AppHandle) {
    let active = app.state::<AppState>().inner.lock().unwrap().active.clone();
    if let Some(window) = app.get_webview_window(&window_label(&active)) {
        if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
            let _ = window.hide();
            return;
        }
    }
    switch_to(app, &active);
}

fn rebuild_tray_menu(app: &AppHandle) {
    let state = app.state::<AppState>();
    let inner = state.inner.lock().unwrap();
    let Ok(menu) = Menu::new(app) else { return };
    for (index, account) in inner.accounts.iter().enumerate() {
        let label = format!("{}  (Ctrl+Alt+{})", account.name, index + 1);
        if let Ok(item) = CheckMenuItem::with_id(
            app,
            format!("acct:{}", account.id),
            label,
            account.id == inner.active,
            true,
            None::<&str>,
        ) {
            let _ = menu.append(&item);
        }
    }
    if let Ok(sep) = PredefinedMenuItem::separator(app) {
        let _ = menu.append(&sep);
    }
    for (id, text) in [
        ("add", "Tambah Akun"),
        ("manage", "Kelola Akun…"),
        ("show", "Tampilkan Muse"),
        ("quit", "Keluar"),
    ] {
        if let Ok(item) = MenuItem::with_id(app, id, text, true, None::<&str>) {
            let _ = menu.append(&item);
        }
    }
    if let Some(tray) = &inner.tray {
        let _ = tray.set_menu(Some(menu));
    }
}

fn open_manager(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("accounts") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    // Folder data sendiri supaya halaman lokal ini tidak berbagi konteks
    // WebView dengan akun mana pun.
    let data_dir = app
        .path()
        .app_data_dir()
        .map(|dir| dir.join("profiles").join("_manager"))
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = WebviewWindowBuilder::new(app, "accounts", WebviewUrl::App("accounts.html".into()))
        .title("Kelola Akun — Muse")
        .inner_size(520.0, 560.0)
        .min_inner_size(420.0, 420.0)
        .resizable(true)
        .data_directory(data_dir)
        .build();
}

fn add_account(app: &AppHandle, name: Option<String>) -> String {
    let state = app.state::<AppState>();
    let account = {
        let mut inner = state.inner.lock().unwrap();
        let id = format!("akun-{}", inner.next_id);
        inner.next_id += 1;
        let name = name
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("Akun {}", inner.accounts.len() + 1));
        let account = Account { id, name };
        inner.accounts.push(account.clone());
        save_state(app, &inner);
        account
    };
    switch_to(app, &account.id);
    account.id
}

// ---- Perintah untuk jendela lokal pengelola akun saja ----

#[tauri::command]
fn get_accounts(app: AppHandle) -> serde_json::Value {
    let state = app.state::<AppState>();
    let inner = state.inner.lock().unwrap();
    serde_json::json!({
        "accounts": inner.accounts,
        "active": inner.active,
    })
}

#[tauri::command]
fn switch_account(app: AppHandle, id: String) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || switch_to(&handle, &id));
}

#[tauri::command]
fn create_account(app: AppHandle, name: Option<String>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        add_account(&handle, name);
    });
}

#[tauri::command]
fn rename_account(app: AppHandle, id: String, name: String) -> Result<(), String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Nama tidak boleh kosong.".to_string());
    }
    let state = app.state::<AppState>();
    {
        let mut inner = state.inner.lock().unwrap();
        let Some(account) = inner.accounts.iter_mut().find(|a| a.id == id) else {
            return Err("Akun tidak ditemukan.".to_string());
        };
        account.name = name.clone();
        save_state(&app, &inner);
    }
    if let Some(window) = app.get_webview_window(&window_label(&id)) {
        let _ = window.set_title(&format!("Muse — {name}"));
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || rebuild_tray_menu(&handle));
    Ok(())
}

#[tauri::command]
fn delete_account(app: AppHandle, id: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let (was_active, fallback) = {
        let mut inner = state.inner.lock().unwrap();
        if inner.accounts.len() <= 1 {
            return Err("Akun terakhir tidak bisa dihapus.".to_string());
        }
        let Some(pos) = inner.accounts.iter().position(|a| a.id == id) else {
            return Err("Akun tidak ditemukan.".to_string());
        };
        inner.accounts.remove(pos);
        let was_active = inner.active == id;
        if was_active {
            inner.active = inner.accounts[0].id.clone();
        }
        save_state(&app, &inner);
        (was_active, inner.active.clone())
    };
    // Tutup jendelanya, lalu hapus folder datanya (sesi login akun itu ikut
    // hilang). WebKit kadang masih memegang file sesaat setelah jendela
    // ditutup, jadi penghapusan dicoba beberapa kali di thread terpisah.
    if let Some(window) = app.get_webview_window(&window_label(&id)) {
        let _ = window.destroy();
    }
    let data_dir = account_data_dir(&app, &id);
    let is_default = id == "default";
    std::thread::spawn(move || {
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let done = if is_default {
                // Folder akun default adalah folder data aplikasi itu
                // sendiri dan menampung profiles/ akun lain: hapus isinya
                // kecuali folder profiles.
                let mut ok = true;
                if let Ok(entries) = std::fs::read_dir(&data_dir) {
                    for entry in entries.flatten() {
                        if entry.file_name() == "profiles" {
                            continue;
                        }
                        let path = entry.path();
                        let removed = if path.is_dir() {
                            std::fs::remove_dir_all(&path)
                        } else {
                            std::fs::remove_file(&path)
                        };
                        if removed.is_err() {
                            ok = false;
                        }
                    }
                }
                ok
            } else {
                std::fs::remove_dir_all(&data_dir).is_ok() || !data_dir.exists()
            };
            if done {
                break;
            }
        }
    });
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if was_active {
            switch_to(&handle, &fallback);
        } else {
            rebuild_tray_menu(&handle);
        }
    });
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance harus didaftarkan pertama. Peluncuran kedua tidak
        // membuka jendela baru: tanpa argumen = tampilkan/fokus, dengan
        // --toggle = tampil/sembunyi (untuk pintasan kustom di Wayland,
        // karena pintasan global aplikasi tidak diizinkan compositor),
        // dengan --account N = pindah ke akun ke-N (1-based).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(pos) = args.iter().position(|a| a == "--account") {
                if let Some(n) = args.get(pos + 1).and_then(|v| v.parse::<usize>().ok()) {
                    let id = {
                        let state = app.state::<AppState>();
                        let inner = state.inner.lock().unwrap();
                        inner.accounts.get(n.saturating_sub(1)).map(|a| a.id.clone())
                    };
                    if let Some(id) = id {
                        switch_to(app, &id);
                        return;
                    }
                }
            }
            if args.iter().any(|a| a == "--toggle") {
                toggle_window(app);
            } else {
                show_active(app);
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    // Ctrl+Shift+M = tampil/sembunyi.
                    let toggle =
                        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyM);
                    if *shortcut == toggle {
                        toggle_window(app);
                        return;
                    }
                    // Ctrl+Alt+1..9 = pindah akun. Sengaja pakai Alt supaya
                    // tidak menabrak Ctrl+1..9 milik halaman muse.ai.
                    let digits = [
                        Code::Digit1,
                        Code::Digit2,
                        Code::Digit3,
                        Code::Digit4,
                        Code::Digit5,
                        Code::Digit6,
                        Code::Digit7,
                        Code::Digit8,
                        Code::Digit9,
                    ];
                    for (index, code) in digits.iter().enumerate() {
                        let combo =
                            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), *code);
                        if *shortcut == combo {
                            let id = {
                                let state = app.state::<AppState>();
                                let inner = state.inner.lock().unwrap();
                                inner.accounts.get(index).map(|a| a.id.clone())
                            };
                            if let Some(id) = id {
                                switch_to(app, &id);
                            }
                            return;
                        }
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            get_accounts,
            switch_account,
            create_account,
            rename_account,
            delete_account
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState {
                inner: Mutex::new(load_state(&handle)),
            });

            // Pintasan global: Ctrl+Shift+M tampil/sembunyi,
            // Ctrl+Alt+1..9 pindah akun (X11; Wayland pakai --toggle /
            // --account lewat pintasan kustom desktop).
            let toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyM);
            let _ = app.global_shortcut().register(toggle);
            for code in [
                Code::Digit1,
                Code::Digit2,
                Code::Digit3,
                Code::Digit4,
                Code::Digit5,
                Code::Digit6,
                Code::Digit7,
                Code::Digit8,
                Code::Digit9,
            ] {
                let combo = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), code);
                let _ = app.global_shortcut().register(combo);
            }

            // Tray icon: klik untuk tampil/sembunyi, menu berisi daftar
            // akun (centang = aktif), tambah/kelola akun, dan keluar.
            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Muse")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if let Some(account_id) = id.strip_prefix("acct:") {
                        switch_to(app, account_id);
                    } else {
                        match id {
                            "add" => {
                                add_account(app, None);
                            }
                            "manage" => open_manager(app),
                            "show" => toggle_window(app),
                            "quit" => app.exit(0),
                            _ => {}
                        }
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle());
                    }
                })
                .build(app)?;
            app.state::<AppState>().inner.lock().unwrap().tray = Some(tray);
            rebuild_tray_menu(&handle);

            // Buka akun aktif terakhir.
            show_active(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Tutup jendela akun = sembunyi ke tray, bukan keluar dan bukan
            // logout. Jendela pengelola akun boleh benar-benar ditutup.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label().starts_with("acct-") {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Muse Linux");
}
