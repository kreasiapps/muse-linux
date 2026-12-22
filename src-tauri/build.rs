fn main() {
    // Daftarkan perintah akun supaya bisa diberi izin khusus ke jendela
    // lokal pengelola akun lewat capabilities/default.json.
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "get_accounts",
                "switch_account",
                "create_account",
                "rename_account",
                "delete_account",
            ]),
        ),
    )
    .expect("gagal menjalankan tauri-build");
}
