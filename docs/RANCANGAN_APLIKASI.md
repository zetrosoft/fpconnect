### **Rancangan Aplikasi Desktop Pembaca Mesin Absensi (Tauri + Rust)**

Dokumen ini menguraikan arsitektur, desain, dan rencana implementasi untuk aplikasi desktop yang berfungsi sebagai jembatan antara mesin absensi sidik jari dan server database pusat.

#### **1. Ringkasan**

Aplikasi ini akan dibangun sebagai aplikasi desktop untuk platform Windows yang berjalan di latar belakang (system tray). Aplikasi ini akan menyediakan antarmuka (GUI) untuk konfigurasi dan akan secara otomatis menarik data absensi dari satu atau lebih mesin sidik jari, lalu mengirimkannya ke server yang telah ditentukan.

-   **Platform Target:** Windows
-   **Teknologi Utama:**
    -   **Backend & Core Logic:** Rust
    -   **Framework Aplikasi:** Tauri
    -   **Frontend (GUI):** Web-based (React/Svelte + TypeScript)
    -   **Database Lokal:** SQLite

#### **2. Arsitektur & Teknologi**

Aplikasi akan terdiri dari dua bagian utama: proses backend Rust yang menangani semua logika inti, dan frontend berbasis web untuk antarmuka pengguna.

1.  **Frontend (GUI)**
    -   Dibangun menggunakan teknologi web modern (disarankan **React** atau **Svelte** dengan **TypeScript**) untuk membuat antarmuka yang responsif dan mudah dikelola.
    -   Menggunakan library komponen seperti **Shadcn-UI** atau **Mantine** untuk mempercepat pengembangan dengan komponen yang sudah jadi dan terlihat profesional.
    -   Antarmuka ini hanya akan muncul ketika pengguna memintanya dari ikon system tray.
    -   Komunikasi dengan backend Rust dilakukan melalui sistem IPC (Inter-Process Communication) yang disediakan oleh Tauri.

2.  **Backend (Core Logic - Rust)**
    -   **System Tray:** Menggunakan `tauri::SystemTray` untuk membuat ikon di taskbar Windows. Ikon ini akan memiliki menu konteks (klik kanan) dengan opsi seperti "Buka Pengaturan" dan "Keluar".
    -   **Komunikasi Hardware (Mesin Sidik Jari):** Ini adalah bagian paling krusial. Kita akan berasumsi mesin yang digunakan kompatibel dengan protokol ZKTeco, yang merupakan standar industri.
        -   Kita akan menggunakan crate Rust seperti **`zkt-sdk-rust`** atau sejenisnya. Crate ini menyediakan fungsi untuk terhubung ke perangkat melalui IP, mengautentikasi, dan mengunduh log absensi.
        -   Jika mesin menggunakan protokol yang berbeda, kita perlu mencari atau membangun pustaka khusus untuk itu.
    -   **Database Lokal (SQLite):**
        -   Semua pengaturan (IP mesin, metode, alamat server, jadwal) akan disimpan dalam satu file database SQLite lokal.
        -   Kita akan menggunakan crate **`rusqlite`** untuk interaksi langsung yang aman dengan database. Ini menghilangkan kebutuhan untuk server database eksternal di sisi klien.
    -   **Penjadwalan (Scheduler):**
        -   Untuk metode "Terjadwal", kita akan menggunakan **`tokio::time::interval`** dari runtime async Tokio. Ini memungkinkan kita menjalankan tugas secara periodik di thread background tanpa memblokir UI.
        -   Logika penjadwalan berjenjang akan diimplementasikan dengan mengelola beberapa *timer* atau satu *timer* utama yang memeriksa jadwal mana yang harus dijalankan.
    -   **Komunikasi Server:**
        -   Data absensi yang berhasil diunduh akan dikirim ke alamat server database menggunakan permintaan HTTP POST.
        -   Crate **`reqwest`** akan digunakan untuk membuat permintaan HTTP client yang andal dan asynchronous.

#### **3. Struktur Proyek**

Struktur direktori akan mengikuti standar proyek Tauri.

```
FPMachine/
├── src/                      # Folder Frontend (React/Svelte)
│   ├── components/
│   │   └── SettingsForm.tsx  # Komponen form utama untuk GUI
│   ├── lib/
│   │   └── tauri.ts          # Helper untuk memanggil command Rust
│   ├── styles/
│   │   └── main.css
│   ├── App.tsx
│   └── main.tsx
├── src-tauri/                # Folder Backend (Rust)
│   ├── src/
│   │   ├── main.rs           # Entry point, setup window & system tray
│   │   ├── db.rs             # Modul untuk semua operasi database SQLite
│   │   ├── fingerprint.rs    # Modul untuk koneksi & download data dari mesin
│   │   ├── scheduler.rs      # Logika untuk pembacaan terjadwal & live
│   │   ├── api.rs            # Modul untuk mengirim data ke server pusat
│   │   └── models.rs         # Definisi struct (Settings, Schedule, etc.)
│   ├── tauri.conf.json       # Konfigurasi aplikasi Tauri
│   └── Cargo.toml            # Dependensi Rust
└── ...
```

#### **4. Desain Antarmuka (UI) & Alur Kerja**

1.  **Ikon System Tray:**
    -   Saat aplikasi dimulai, hanya ikon yang muncul di system tray.
    -   **Klik Kanan** pada ikon akan menampilkan menu:
        -   `Buka Pengaturan`
        -   `Status: (Idle / Membaca / Mengirim...)`
        -   `Keluar`
    -   **Klik Kiri** akan langsung membuka jendela Pengaturan.

2.  **Jendela Pengaturan:**
    -   Sebuah jendela tunggal berisi form konfigurasi.
    -   **Alamat IP Mesin FP:**
        -   Area teks dimana pengguna bisa memasukkan satu atau lebih alamat IP, dipisahkan oleh koma atau baris baru.
    -   **Alamat Server Database:**
        -   Input teks untuk URL endpoint server (mis: `https://api.perusahaan.com/attendance`).
    -   **Metode Pembacaan:**
        -   Pilihan Radio: `Live` atau `Terjadwal`.
    -   **Pengaturan Jadwal (hanya muncul jika "Terjadwal" dipilih):**
        -   Judul: "Periode Penjadwalan"
        -   Daftar dinamis untuk jadwal berjenjang. Setiap baris berisi:
            -   Input Angka: `Jalankan setiap [  ] jam`.
            -   Tombol `[+] Tambah Jadwal` untuk menambahkan baris baru.
            -   Tombol `[-]` di setiap baris untuk menghapus jadwal tersebut.
    -   **Tombol Aksi:**
        -   `[ Simpan Pengaturan ]`
        -   `[ Test Koneksi Mesin ]` (Opsional, tapi sangat berguna)
        -   `[ Test Kirim Data Palsu ]` (Opsional, untuk verifikasi server)

#### **5. Model Data (Struktur Database Lokal)**

Kita akan menggunakan beberapa tabel sederhana di SQLite.

**Tabel: `settings`**

| Nama Kolom    | Tipe Data | Deskripsi                                     |
| :------------ | :-------- | :-------------------------------------------- |
| `key`         | TEXT      | Kunci unik untuk pengaturan (mis: "server\_url") |
| `value`       | TEXT      | Nilai dari pengaturan                         |

*Contoh Isi:*

| key              | value                                |
| :--------------- | :----------------------------------- |
| `device_ips`     | `192.168.1.201,192.168.1.202`        |
| `server_url`     | `https://api.domain.com/absensi`     |
| `read_method`    | `scheduled`                          |

**Tabel: `schedules`**

| Nama Kolom       | Tipe Data | Deskripsi                  |
| :--------------- | :-------- | :------------------------- |
| `id`             | INTEGER   | Primary Key, Auto Increment |
| `interval_hours` | INTEGER   | Interval jadwal dalam jam  |

#### **6. Rencana Implementasi (Fase)**

Proses pengembangan akan dibagi menjadi beberapa fase:

1.  **Fase 1: Inisialisasi & UI Dasar**
    -   Membuat proyek baru Tauri + React/Svelte.
    -   Merancang dan membuat seluruh komponen UI/GUI untuk jendela pengaturan.
    -   Membuat logika system tray dan menu-nya. Saat ini, semua tombol belum memiliki fungsi.

2.  **Fase 2: Implementasi Database Lokal**
    -   Membuat modul `db.rs` di Rust.
    -   Implementasikan fungsi untuk `save_settings` dan `load_settings`.
    -   Hubungkan tombol "Simpan" di UI untuk memanggil fungsi `save_settings` dari Rust.
    -   Saat aplikasi start, panggil `load_settings` untuk mengisi form UI dengan data yang tersimpan.

3.  **Fase 3: Integrasi Mesin Sidik Jari**
    -   Menambahkan crate `zkt-sdk-rust` ke `Cargo.toml`.
    -   Membuat fungsi di `fingerprint.rs` untuk menghubungkan ke satu IP dan mengunduh data absensi.
    -   Membuat command Tauri yang bisa dipanggil dari UI untuk testing (`test_connection`).

4.  **Fase 4: Implementasi Logika Pembacaan (Scheduler & Live)**
    -   Di `scheduler.rs`, buat fungsi yang berjalan di background thread.
    -   Jika mode `Live`, fungsi akan terus-menerus (dengan jeda singkat) memeriksa data baru.
    -   Jika mode `Terjadwal`, fungsi akan menggunakan `tokio::time::interval` berdasarkan data dari tabel `schedules` untuk menjalankan proses unduh data.

5.  **Fase 5: Pengiriman Data ke Server**
    -   Di `api.rs`, buat fungsi `send_data_to_server` menggunakan `reqwest`.
    -   Fungsi ini akan dipanggil oleh scheduler setelah data berhasil diunduh.
    -   Implementasikan logging untuk melacak keberhasilan atau kegagalan pengiriman.

6.  **Fase 6: Finalisasi & Build**
    -   Menambahkan penanganan error yang solid di semua bagian.
    -   Memoles UI dan alur kerja.
    -   Menggunakan `tauri build` untuk menghasilkan file installer (`.msi`) untuk Windows.