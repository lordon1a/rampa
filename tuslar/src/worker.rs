//! Arka plan iş parçacığı: oyun exe'sini doğrular, eşlenmiş görüntüyü bulur ve kancayı kurar.

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

use crate::{bindings, hook, log, pe, prompts};

/// larp-game KNOWN_BUILDS: "Xbox Series master"
const KNOWN_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const MOVIE_ADDRESS_BUILDER_RVA: u32 = 0x062F_3388;
const STRING_ASSIGN_RVA: u32 = 0x00EB_BA60;
const TIMEOUT: Duration = Duration::from_secs(60);

fn parse_run_exe_arg() -> Option<PathBuf> {
    let mut args = std::env::args_os();
    let _exe = args.next();
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case("run") {
            let next = args.next()?;
            let s = next.to_string_lossy();
            if !s.starts_with('-') {
                return Some(PathBuf::from(next));
            }
        }
    }
    None
}

pub fn run(self_module: usize) {
    log::init();
    log::line(&format!("rampa-tuslar başladı (pid={})", std::process::id()));

    let Some(exe_path) = parse_run_exe_arg() else {
        log::line("çıkış: komut satırında `run <oyun>` argümanı yok");
        return;
    };
    log::line(&format!("oyun yolu: {}", exe_path.display()));

    let disk_info = match pe::inspect_disk_exe(&exe_path) {
        Ok(info) => info,
        Err(e) => {
            log::line(&format!("çıkış: disk exe okunamadı: {e}"));
            return;
        }
    };

    if !disk_info.blake3_hex.eq_ignore_ascii_case(KNOWN_BLAKE3) {
        log::line(&format!(
            "çıkış: bilinmeyen build blake3={} (beklenen {}), işlem yapılmadı",
            disk_info.blake3_hex, KNOWN_BLAKE3
        ));
        return;
    }
    log::line(&format!(
        "build doğrulandı: Xbox Series master (ts={:#x}, size={:#x}, blake3={}…)",
        disk_info.time_date_stamp,
        disk_info.size_of_image,
        &disk_info.blake3_hex[..16]
    ));

    prompts::detect_and_set_printed_letters();
    if let Some(bpath) = bindings::find_bindings_file() {
        if let Some(keys) = bindings::load_file(&bpath) {
            log::line(&format!(
                "tuş bağları yüklendi: {} ({} kontrol)",
                bpath.display(),
                keys.len()
            ));
            prompts::use_bound_keys(keys);
        } else {
            log::line(&format!(
                "bindings.ini boş veya geçersiz ({}), varsayılan tuşlar kullanılacak",
                bpath.display()
            ));
        }
    } else {
        log::line("bindings.ini bulunamadı, larp varsayılan klavye tuşları kullanılacak");
    }

    let main_module = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let exclude = [main_module, self_module];
    let started = Instant::now();

    let base = loop {
        if let Some(found) =
            pe::find_mapped_image(disk_info.time_date_stamp, disk_info.size_of_image, &exclude)
        {
            break found;
        }
        let elapsed = started.elapsed();
        if elapsed >= TIMEOUT {
            log::line("çıkış: eşlenmiş oyun görüntüsü 60 sn içinde bulunamadı");
            return;
        }
        let sleep_ms = if elapsed < Duration::from_secs(5) { 10 } else { 50 };
        thread::sleep(Duration::from_millis(sleep_ms));
    };

    log::line(&format!("görüntü bulundu: base={base:#x}"));
    let mapped = pe::MappedImage::new(base, &disk_info);

    // Slot'taki işaretçinin görüntünün kod bölgesini göstermesini bekle (relocation/binding sonrası).
    loop {
        if let Ok(ptr) = mapped.read_pointer_safe(MOVIE_ADDRESS_BUILDER_RVA)
            && let Some(rva) = ptr.checked_sub(base).and_then(|d| u32::try_from(d).ok())
            && mapped.code_address(rva).is_ok()
        {
            break;
        }
        if started.elapsed() >= TIMEOUT {
            log::line("çıkış: movie_address_builder slot'u 60 sn içinde kod adresine dönmedi");
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }

    match unsafe { hook::install(&mapped, MOVIE_ADDRESS_BUILDER_RVA, STRING_ASSIGN_RVA) } {
        Ok((orig, assign)) => {
            log::line(&format!(
                "kanca kuruldu: base={base:#x} slot=+{MOVIE_ADDRESS_BUILDER_RVA:#x} orig={orig:#x} assign={assign:#x}"
            ));
        }
        Err(e) => {
            log::line(&format!("çıkış: kanca kurulamadı: {e}"));
        }
    }
}
