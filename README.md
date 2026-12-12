# Pico Flasher RS (`pico-flasher-rs`)

**Pico Flasher RS** adalah aplikasi desktop berbasis **Rust (`eframe` / `egui`)** untuk sistem operasi Windows yang mengubah papan mikrokontroler **Raspberry Pi Pico (RP2040)** menjadi alat pembaca dan penulis chip memori **SPI Flash / BIOS** (seperti Winbond `W25Qxx`, Macronix, GigaDevice) berkecepatan tinggi.

Aplikasi ini dirancang memiliki antarmuka visual yang familiar seperti *CH341A Programmer* atau *AsProgrammer*—lengkap dengan pemindai `COM` port otomatis, tombol aksi satu klik (**Detect, Read, Write, Verify, Erase**), **Hex Viewer** 16-kolom secara *real-time*, dan panel log aktivitas—tanpa perlu mengetik perintah baris (*command-line*) secara manual.

---

## Daftar Isi
1. [Bagaimana Cara Kerja Sistem Ini?](#1-bagaimana-cara-kerja-sistem-ini)
2. [Persiapan Alat & Bahan](#2-persiapan-alat--bahan)
3. [Tahap 1: Mengisi Firmware Serprog ke Raspberry Pi Pico](#3-tahap-1-mengisi-firmware-serprog-ke-raspberry-pi-pico)
4. [Tahap 2: Pengkabelan (Wiring) Pico ke Chip BIOS / SPI Flash](#4-tahap-2-pengkabelan-wiring-pico-ke-chip-bios--spi-flash)
5. [Tahap 3: Menjalankan Aplikasi GUI (Untuk Pengguna Umum / Release)](#5-tahap-3-menjalankan-aplikasi-gui-untuk-pengguna-umum--release)
6. [Panduan Prosedur Flashing Chip yang Aman](#6-panduan-prosedur-flashing-chip-yang-aman)
7. [Panduan Kompilasi dari Kode Sumber (Untuk Developer)](#7-panduan-kompilasi-dari-kode-sumber-untuk-developer)
8. [Pemecahan Masalah (Troubleshooting)](#8-pemecahan-masalah-troubleshooting)
9. [Lisensi](#9-lisensi)

---

## 1. Bagaimana Cara Kerja Sistem Ini?

Bagi pemula, proyek ini bekerja dengan menghubungkan tiga komponen utama secara berurutan dari perangkat keras hingga ke layar komputer Anda:

```text
+--------------------+      SPI (3.3V)      +----------------------------+
|  Chip SPI Flash /  | <------------------> |  Raspberry Pi Pico RP2040  |
|   BIOS (25xx)      |  CS, CLK, MOSI, MISO |  (Firmware: pico-serprog)  |
+--------------------+                      +-------------+--------------+
                                                          |
                                              USB Virtual COM Port (COMx)
                                                          |
                                                          v
+--------------------+     Background CLI   +----------------------------+
|  Pico Flasher RS   | <------------------> |       flashrom.exe         |
|  (Aplikasi GUI)    |   Baca/Tulis File    |  (Engine Pengenal Chip)    |
+--------------------+                      +----------------------------+
```

1. **Raspberry Pi Pico (`pico-serprog`):** Secara bawaan, Pico adalah papan mikrokontroler kosong. Setelah diisi firmware `pico-serprog.uf2`, Pico berubah fungsi menjadi penerjemah protokol **Serprog** (*Serial Programmer Protocol*). Ketika dicolokkan ke PC Windows, Pico akan dikenali sebagai *USB Serial Device* (`COMx`).
2. **Backend Engine (`flashrom.exe`):** `flashrom` adalah perangkat lunak standar industri sumber terbuka (*open-source*) yang memiliki basis data ratusan jenis chip memori SPI. Ia bertugas mengirim perintah lewat port `COM` ke Pico untuk mengenali identitas chip (*JEDEC ID*), menghapus sektor, menulis data biner, dan memverifikasi hasilnya.
3. **Antarmuka Visual (`pico-serprog-gui.exe`):** Aplikasi yang ditulis dengan bahasa **Rust** ini membungkus kerja `flashrom.exe` di latar belakang (*background thread*). Anda cukup mengklik tombol di layar, melihat perkembangan proses di panel log, dan memeriksa isi data mentah chip langsung di dalam **Hex Viewer**.

---

## 2. Persiapan Alat & Bahan

Sebelum memulai, pastikan Anda sudah menyiapkan perlengkapan berikut:
* **1x Raspberry Pi Pico (RP2040)** (versi standar maupun Pico H).
* **1x Kabel Micro-USB Data** (pastikan kabel mendukung transfer data, bukan kabel khusus pengisian daya/*charge-only*).
* **Kabel Jumper Female-to-Female** (minimal 6–8 helai, disarankan panjang pendek sekitar 10–15 cm agar sinyal stabil).
* **Socket SOP8-to-DIP8** (jika chip BIOS dilepas dari motherboard) **ATAU** **Test Clip SOIC8** (jika chip dijepit langsung di papan).
* *(Opsional, wajib untuk metode In-Circuit)* **2x Resistor 10kΩ** sebagai *pull-up*.
* **Komputer/Laptop dengan OS Windows 10 atau Windows 11**.

---

## 3. Tahap 1: Mengisi Firmware Serprog ke Raspberry Pi Pico

Langkah ini hanya perlu dilakukan **satu kali** pada papan Raspberry Pi Pico Anda:

1. **Unduh Firmware:**
   * Unduh file firmware berekstensi **`.uf2`** dari repositori rilis **`dword1511/pico-serprog`** (sangat disarankan karena mendukung pemetaan pin standar SPI0 `GP2`–`GP5`) atau **`stacksmashing/pico-serprog`**.
2. **Masuk ke Mode Bootloader (`BOOTSEL`):**
   * Dalam kondisi kabel USB **tercabut**, tekan dan tahan tombol putih bertuliskan **`BOOTSEL`** di atas papan Raspberry Pi Pico.
   * Sambil tetap menahan tombol tersebut, colokkan kabel USB ke komputer Windows Anda, lalu lepaskan tombolnya.
   * Di *Windows File Explorer*, akan muncul drive penyimpanan baru bernama **`RPI-RP2`**.
3. **Salin File Firmware:**
   * Salin (*copy-paste*) atau seret (*drag and drop*) file **`pico-serprog.uf2`** ke dalam drive **`RPI-RP2`**.
   * Setelah selesai disalin, drive `RPI-RP2` akan otomatis menghilang dan papan Pico melakukan *restart* sendiri. *(Catatan: Jika suatu saat Anda menekan BOOTSEL lagi, file `.uf2` memang tidak tampak di dalam drive karena sudah tersimpan permanen di memori internal Pico).*
4. **Cek Nomor COM Port:**
   * Klik kanan tombol **Start Windows** → pilih **Device Manager** → buka bagian **Ports (COM & LPT)**.
   * Pastikan muncul perangkat baru bernama **`USB Serial Device (COMx)`** (misalnya `COM4` atau `COM5`). Catat nomor port tersebut.

---

## 4. Tahap 2: Pengkabelan (Wiring) Pico ke Chip BIOS / SPI Flash

> **PERINGATAN KESELAMATAN TEGANGAN (WAJIB DIBACA):**
> Raspberry Pi Pico beroperasi pada tegangan logika **3.3V**. Pastikan chip SPI Flash target adalah tipe **3.3V** (umumnya seri Winbond `W25Q16`, `W25Q32`, `W25Q64`, `W25Q128` tanpa akhiran `FW`/`JW`).
> **JANGAN** menghubungkan Pico secara langsung ke chip tipe **1.8V** (seperti `W25Q64FW`, `W25Q128JW`, atau `MX25U6435F`) tanpa modul *1.8V SPI Level Shifter*, karena tegangan 3.3V akan merusak chip BIOS tersebut secara permanen.

Kenali tanda titik bulat kecil atau lekukan pada sudut badan chip IC 8-kaki — kaki di dekat tanda tersebut adalah **Pin 1**, lalu urutan kaki dihitung berlawanan arah jarum jam (1 sampai 4 di sisi kiri, 5 sampai 8 di sisi kanan).

### Pilihan A: Metode Off-Board (Chip Dilepas & Dipasang di Socket SOP8) — *Paling Direkomendasikan*
Jika chip BIOS dilepas dari motherboard menggunakan *heat blower*, kaki chip terisolasi sepenuhnya sehingga pin `/WP` dan `/HOLD` boleh dihubungkan langsung ke `3V3`:

| Kaki Chip SOIC-8 | Nama Sinyal | Hubungkan ke Pin Pico | Nomor Pin Fisik Pico |
| :--- | :--- | :--- | :--- |
| **Pin 1** | `/CS` (Chip Select) | **GP5** *(atau GP1)* | Pin 7 *(atau Pin 2)* |
| **Pin 2** | `DO` / MISO | **GP4** *(atau GP0)* | Pin 6 *(atau Pin 1)* |
| **Pin 3** | `/WP` (Write Protect) | **3V3(OUT)** | Pin 36 |
| **Pin 4** | `GND` (Ground) | **GND** | Pin 8 *(atau Pin 3 / 38)* |
| **Pin 5** | `DI` / MOSI | **GP3** | Pin 5 |
| **Pin 6** | `CLK` / SCK | **GP2** | Pin 4 |
| **Pin 7** | `/HOLD` | **3V3(OUT)** | Pin 36 |
| **Pin 8** | `VCC` (Daya 3.3V) | **3V3(OUT)** | Pin 36 |

*(Catatan: Pemetaan `GP2=SCK`, `GP3=MOSI`, `GP4=MISO`, `GP5=CS` adalah standar untuk firmware `dword1511/pico-serprog`. Jika menggunakan `stacksmashing/pico-serprog`, sesuaikan pin MISO ke `GP0` dan CS ke `GP1`).*

### Pilihan B: Metode In-Circuit (Chip Dijepit Langsung di Motherboard dengan Clip SOIC8)
Jika Anda menjepit chip tanpa melepasnya dari motherboard laptop/router:
1. **Matikan Daya Total:** Cabut adaptor/charger, lepaskan baterai utama laptop, dan **cabut baterai CMOS (CR2032)** dari motherboard. Tekan tombol *power* selama 10 detik untuk membuang sisa muatan kapasitor.
2. **Gunakan Resistor Pull-Up 10kΩ:** Hubungkan **Pin 3 (`/WP`)** dan **Pin 7 (`/HOLD`)** ke jalur **`3V3(OUT)`** melalui masing-masing satu buah **resistor 10kΩ** (jangan dihubungkan langsung tanpa resistor untuk mencegah *short* jika chipset motherboard menarik pin tersebut ke Ground).
3. Hubungkan pin lainnya (`Pin 1`, `Pin 2`, `Pin 4`, `Pin 5`, `Pin 6`, `Pin 8`) sesuai tabel di atas menggunakan kabel jumper pendek.

---

## 5. Tahap 3: Menjalankan Aplikasi GUI (Untuk Pengguna Umum / Release)

Anda tidak perlu menginstal bahasa pemrograman apa pun jika hanya ingin menggunakan aplikasi ini:

1. Buka halaman **[Releases](../../releases)** pada repositori GitHub ini dan unduh file arsip Windows terbaru (misalnya `pico-serprog-gui-v0.1.0-win64.zip`).
2. Klik kanan file `.zip` tersebut → pilih **Extract All...** ke dalam satu folder permanen (misalnya `C:\Tools\Pico-Flasher\`).
   > **Penting:** Pastikan file `pico-serprog-gui.exe`, `flashrom.exe`, dan seluruh file `.dll` pendukung berada di dalam **satu folder yang sama** dan tidak dijalankan langsung dari dalam pratinjau ZIP.
3. Hubungkan Raspberry Pi Pico yang sudah terpasang ke chip target ke port USB PC Anda.
4. Klik ganda **`pico-serprog-gui.exe`**. *(Jika muncul peringatan Windows SmartScreen, klik **More info** → **Run anyway**).*
5. Pada bilah atas aplikasi:
   * Pilih nomor **Port** sesuai dengan yang tercatat di *Device Manager* (klik tombol **`↻`** jika Pico baru saja dicolokkan).

---

## 6. Panduan Prosedur Flashing Chip yang Aman

Agar proses pemrograman BIOS berjalan aman tanpa risiko kehilangan data asli perangkat, ikuti urutan tombol berikut di dalam aplikasi:

1. **🔍 Detect (Deteksi Chip):**
   * Klik tombol **Detect** terlebih dahulu.
   * Perhatikan panel **Info Perangkat** di sebelah kiri dan **Log Output** di bagian bawah. Pastikan muncul nama dan kapasitas chip yang sesuai (contoh: `Found Winbond flash chip "W25Q64.V" (8192 kB, SPI)`).
2. **📖 Read & 💾 Save Buffer (Wajib Backup Data Asli!):**
   * Klik tombol **Read** dan tunggu indikator berputar selesai membaca seluruh isi memori chip.
   * Isi data chip akan tampil di panel tengah (**Hex Viewer**).
   * Klik **Save Buffer** dan simpan file cadangan dengan nama seperti `backup_bios_asli.bin` di tempat yang aman. *Jangan pernah melewati tahap backup ini sebelum menulis file baru.*
3. **🗑 Erase (Hapus Isi Chip — Opsional):**
   * Klik **Erase** jika Anda ingin mengosongkan seluruh blok memori chip menjadi `0xFF`. *(Catatan: Tombol Write pada Flashrom secara otomatis juga melakukan proses erase sebelum menulis).*
4. **✍ Write (Tulis Firmware Baru):**
   * Klik tombol **Write**, lalu pilih file firmware baru (`.bin` atau `.rom`) yang ingin diisikan ke chip.
   * Tunggu hingga proses *Reading -> Erasing and writing -> Verifying* selesai sepenuhnya di panel log tanpa memutus kabel USB.
5. **✔ Verify (Verifikasi Ulang — Opsional):**
   * Klik **Verify** dan pilih kembali file firmware yang baru saja ditulis untuk memastikan 100% isi chip identik dengan file sumber.

---

## 7. Panduan Kompilasi dari Kode Sumber (Untuk Developer)

Jika Anda ingin memodifikasi kode sumber atau meng-compile proyek ini sendiri dari nol di Windows:

### Langkah 1: Menyusun `flashrom.exe` (via MSYS2 MinGW64)
1. Instal **MSYS2** (`msys2.org`) dan buka terminal **MSYS2 MINGW64** (ikon biru).
2. Instal dependensi kompilasi:
   ```bash
   pacman -Syu --noconfirm
   pacman -S --needed --noconfirm base-devel mingw-w64-x86_64-toolchain mingw-w64-x86_64-meson mingw-w64-x86_64-ninja mingw-w64-x86_64-pkgconf
   ```
3. Unduh kode sumber resmi **Flashrom**, masuk ke direktorinya, lalu compile dengan hanya mengaktifkan dukungan `serprog`:
   ```bash
   meson setup builddir -Dprogrammer=serprog -Dtests=disabled -Ddocumentation=disabled
   ninja -C builddir
   ```
4. Salin `builddir/flashrom.exe` dan pustaka `.dll` terkait ke satu folder distribusi:
   ```bash
   mkdir -p /c/flashrom
   cp builddir/flashrom.exe /c/flashrom/
   ldd /c/flashrom/flashrom.exe | grep '/mingw64/bin/' | awk '{print $3}' | xargs -I '{}' cp -v '{}' /c/flashrom/
   ```

### Langkah 2: Menyusun GUI Rust (`pico-flasher-rs`)
1. Instal **Rust** (`rustup-init.exe` dari `rust-lang.org`) dengan *host triple* `x86_64-pc-windows-gnu` (agar memakai linker MinGW64) atau `x86_64-pc-windows-msvc`.
2. Clone repositori ini dan jalankan build mode *release*:
   ```bash
   git clone https://github.com/MamanqGacor/pico-flasher-rs.git
   cd pico-flasher-rs
   cargo build --release
   ```
3. Salin hasil kompilasi `target/release/pico-serprog-gui.exe` ke dalam folder `C:\flashrom\` yang berisi `flashrom.exe` dan file `.dll` tadi.

---

## 8. Pemecahan Masalah (Troubleshooting)

* **Log menampilkan `No EEPROM/flash device found`:**
  * Periksa posisi **Pin 1** pada *clip* atau *socket* SOIC8 (sering terbalik).
  * Pastikan urutan pin `MISO` (`GP4` vs `GP0`) dan `CS` (`GP5` vs `GP1`) sesuai dengan versi `.uf2` yang ada di Pico Anda.
  * Jika menjepit langsung di motherboard (*in-circuit*), motherboard kemungkinan menyedot arus `3.3V` dari Pico terlalu besar sehingga tegangan turun (*drop*). Lepas chip dari motherboard menggunakan *heat blower* untuk hasil 100% stabil.
* **Log menampilkan `Gagal menjalankan flashrom.exe`:**
  * Pastikan `flashrom.exe` dan semua file `.dll` MinGW berada di folder yang sama persis dengan `pico-serprog-gui.exe`.
* **Nomor COM Port tidak muncul di daftar aplikasi:**
  * Pastikan kabel USB yang digunakan adalah **kabel data** (bukan kabel *charger* HP murahan yang hanya berisi 2 kabel daya).
  * Tekan tombol **`↻`** di samping pilihan Port setelah mencolokkan Pico.

---

## 9. Lisensi

Proyek ini didistribusikan secara bebas di bawah lisensi **MIT License**. Silakan lihat berkas [LICENSE](LICENSE) untuk informasi hak cipta dan ketentuan penggunaan selengkapnya.
