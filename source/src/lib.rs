use mod_api_stable::{declare_stable_mod, GameVersionV1, LogLevel, StableHost, StableMod};

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod turbo;

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod settings;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod theme;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod menu;

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod calendar;

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod adaptive;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod dashboard;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod guide;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod advance_time;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod match_report;

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod simulation;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod image_check;

const MOD_ID: &str = "Turbo_Sim";
const SUPPORTED_VERSION: GameVersionV1 = GameVersionV1 {
    major: 0,
    minor: 8,
    patch: 0,
};

fn init(host: &StableHost) -> StableMod {
    #[allow(unused_mut)]
    let mut module = StableMod::new(MOD_ID);
    if host.game_version() != SUPPORTED_VERSION {
        host.log(LogLevel::Warn, "Turbo Sim requires Teamfight Manager 2 version 0.8.0.");
        return module;
    }
    match platform::apply(host) {
        Ok(message) => host.log(LogLevel::Info, message),
        Err(reason) => host.log(
            LogLevel::Warn,
            &format!("Turbo Sim left the game unchanged. {reason}"),
        ),
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    if let Some(result) = turbo::status() {
        match result {
            Ok(()) => {
                if settings::invalid_file() {
                    host.log(LogLevel::Warn, "Invalid turbo.txt. Using Faster Days. Select a mode on the title screen to save a valid setting.");
                }
                if !settings::keep_replays() {
                    host.log(LogLevel::Info, settings::mode().label());
                    module.set_server_extension(turbo::DraftCounter::default());
                }
                module.set_extension(settings::Menu::default());
            }
            Err(reason) => host.log(LogLevel::Warn, &format!("Turbo Sim kept its original speed mode. Turbo: {reason}")),
        }
    }
    module
}

// Match the ABI level in the SDK's export structure. The mod uses the ABI 10 interface.
declare_stable_mod!(init, requires = mod_api_stable::ABI_LEVEL);

#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
mod platform {
    pub fn apply(_host: &super::StableHost) -> Result<&'static str, &'static str> {
        Err("The patch requires the Windows x64 release.")
    }
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod platform {
    use std::ffi::c_void;
    use std::fs;
    use std::io::ErrorKind;
    use std::path::Path;
    use std::ptr;
    use std::slice;
    use std::sync::atomic::{AtomicU8, Ordering};

    const EXECUTABLE_LENGTH: usize = 103_913_984;
    const EXECUTABLE_SHA256: [u8; 32] = [
        0x7a, 0xa5, 0xb1, 0x30, 0x8f, 0x75, 0x27, 0xb7,
        0xde, 0x09, 0x19, 0x6e, 0xf3, 0x51, 0xa5, 0x55,
        0x25, 0x46, 0x08, 0x4d, 0x93, 0x13, 0x0f, 0x5a,
        0xf4, 0x6e, 0xb0, 0xf6, 0xf7, 0x79, 0xc7, 0x94,
    ];
    const REGION_BRANCH_RVA: usize = 0x035b_7085;
    const ORIGINAL_BRANCH: [u8; 2] = [0x74, 0x19];
    const BRANCH_ORIGINAL_OPCODE: u8 = ORIGINAL_BRANCH[0];
    const BRANCH_PATCHED_OPCODE: u8 = 0xeb;
    const PAGE_EXECUTE_READWRITE: u32 = 0x40;
    const SHA256_ALGORITHM: &[u16] = &[
        b'S' as u16, b'H' as u16, b'A' as u16, b'2' as u16, b'5' as u16, b'6' as u16, 0,
    ];

    #[link(name = "kernel32")]
    extern "system" {
        pub(super) fn GetModuleHandleW(name: *const u16) -> *mut u8;
        pub(super) fn GetCurrentProcess() -> *mut c_void;
        pub(super) fn VirtualProtect(address: *mut c_void, len: usize, protection: u32, old: *mut u32) -> i32;
        pub(super) fn FlushInstructionCache(process: *mut c_void, address: *const c_void, len: usize) -> i32;
    }

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptOpenAlgorithmProvider(
            handle: *mut *mut c_void,
            algorithm: *const u16,
            implementation: *const u16,
            flags: u32,
        ) -> i32;
        fn BCryptCreateHash(
            provider: *mut c_void, hash: *mut *mut c_void,
            object: *mut u8, object_len: u32, secret: *const u8, secret_len: u32, flags: u32,
        ) -> i32;
        fn BCryptHashData(hash: *mut c_void, input: *const u8, len: u32, flags: u32) -> i32;
        fn BCryptFinishHash(hash: *mut c_void, output: *mut u8, len: u32, flags: u32) -> i32;
        fn BCryptDestroyHash(hash: *mut c_void) -> i32;
        fn BCryptCloseAlgorithmProvider(handle: *mut c_void, flags: u32) -> i32;
    }

    fn enabled(executable: &Path) -> Result<bool, &'static str> {
        let directory = executable.parent().ok_or("Could not locate the game folder.")?;
        let path = directory.join("mods").join(super::MOD_ID).join("enabled.txt");
        match fs::read_to_string(path) {
            Ok(text) => match text.trim_start_matches('\u{feff}').trim() {
                "on" => Ok(true),
                "off" => Ok(false),
                _ => Err("Set enabled.txt to on or off."),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(true),
            Err(_) => Err("Could not read enabled.txt."),
        }
    }

    fn verify_executable(path: &Path) -> Result<(), &'static str> {
        let file = fs::File::open(path).map_err(|_| "Could not read the game executable.")?;
        let metadata = file.metadata().map_err(|_| "Could not inspect the game executable.")?;
        if metadata.len() != EXECUTABLE_LENGTH as u64 {
            return Err("The executable size differs from the supported 0.8.0 build.");
        }
        struct Provider(*mut c_void);
        impl Drop for Provider {
            fn drop(&mut self) { unsafe { BCryptCloseAlgorithmProvider(self.0, 0); } }
        }
        struct Digest(*mut c_void);
        impl Drop for Digest {
            fn drop(&mut self) { unsafe { BCryptDestroyHash(self.0); } }
        }
        let mut hash = [0u8; 32];
        const FAILED: &str = "Could not verify the executable SHA-256.";
        unsafe {
            let mut handle = ptr::null_mut();
            if BCryptOpenAlgorithmProvider(&mut handle, SHA256_ALGORITHM.as_ptr(), ptr::null(), 0) < 0 {
                return Err("Could not open the Windows SHA-256 provider.");
            }
            let provider = Provider(handle);
            let mut context = ptr::null_mut();
            // Windows owns the hash object's storage until BCryptDestroyHash.
            if BCryptCreateHash(provider.0, &mut context, ptr::null_mut(), 0, ptr::null(), 0, 0) < 0 {
                return Err(FAILED);
            }
            let digest = Digest(context);
            super::image_check::stream(file, EXECUTABLE_LENGTH, |block| {
                if BCryptHashData(digest.0, block.as_ptr(), block.len() as u32, 0) < 0 {
                    return Err(FAILED);
                }
                Ok(())
            })?;
            if BCryptFinishHash(digest.0, hash.as_mut_ptr(), hash.len() as u32, 0) < 0 {
                return Err(FAILED);
            }
        }
        if hash != EXECUTABLE_SHA256 {
            return Err("The executable SHA-256 differs from the supported 0.8.0 build.");
        }
        Ok(())
    }

    unsafe fn patch_loaded_image() -> Result<(), &'static str> {
        let image = GetModuleHandleW(ptr::null());
        if image.is_null() {
            return Err("Could not locate the loaded game image.");
        }
        let site = image.add(REGION_BRANCH_RVA);
        if slice::from_raw_parts(site, ORIGINAL_BRANCH.len()) != ORIGINAL_BRANCH {
            return Err("The game instructions differ from the supported build.");
        }
        // After the Simple and human-team checks, skip only the regional exclusion.
        // JE rel8 and JMP rel8 share the displacement and instruction length.
        let opcode = AtomicU8::from_ptr(site);
        let address = site.cast::<c_void>();
        let len = ORIGINAL_BRANCH.len();
        let mut old_protection = 0;
        if VirtualProtect(address, len, PAGE_EXECUTE_READWRITE, &mut old_protection) == 0 {
            return Err("Windows rejected the temporary change to code page protection.");
        }
        let changed = opcode
            .compare_exchange(
                BRANCH_ORIGINAL_OPCODE,
                BRANCH_PATCHED_OPCODE,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_ok();

        let process = GetCurrentProcess();
        let flushed = changed && FlushInstructionCache(process, address, len) != 0;
        if changed && !flushed {
            opcode.store(BRANCH_ORIGINAL_OPCODE, Ordering::SeqCst);
            FlushInstructionCache(process, address, len);
        }

        let mut ignored = 0;
        if VirtualProtect(address, len, old_protection, &mut ignored) == 0 {
            if flushed {
                opcode.store(BRANCH_ORIGINAL_OPCODE, Ordering::SeqCst);
                FlushInstructionCache(process, address, len);
            }
            VirtualProtect(address, len, old_protection, &mut ignored);
            return Err("Windows could not restore the original code page protection.");
        }
        if !changed {
            return Err("The game instructions changed during initialization.");
        }
        if !flushed {
            return Err("Windows rejected the instruction cache flush.");
        }
        Ok(())
    }

    pub fn apply(host: &super::StableHost) -> Result<&'static str, &'static str> {
        let executable = std::env::current_exe().map_err(|_| "Could not locate the game executable.")?;
        if !enabled(&executable)? {
            return Ok("Turbo Sim is off (enabled.txt).");
        }
        verify_executable(&executable)?;
        // Opting into the original replay coverage skips both calendar and
        // draft shortcuts. Leave the normal game policy entirely in charge.
        let keep = super::settings::start_replay_mode(&executable)?;
        if !keep { unsafe { patch_loaded_image()? }; }
        match super::simulation::install_lookup() {
            Ok(()) => host.log(super::LogLevel::Info, "Indexed unit lookup is active at all simulation intensities."),
            Err(reason) => host.log(super::LogLevel::Warn, reason),
        }
        match super::simulation::install_unit_id() {
            Ok(()) => host.log(super::LogLevel::Info, "Unit ID lookup is active at all simulation intensities."),
            Err(reason) => host.log(super::LogLevel::Warn, reason),
        }
        match super::simulation::install_sqrt() {
            Ok(()) => host.log(super::LogLevel::Info, "Exact integer square root optimization is active."),
            Err(reason) => host.log(super::LogLevel::Warn, reason),
        }
        super::turbo::configure(&executable);
        match super::simulation::install_coverage() {
            Ok(()) => host.log(super::LogLevel::Info, "Five-slot draft coverage optimization active."),
            Err(reason) => host.log(super::LogLevel::Warn, &format!("Five-slot draft coverage unchanged. {reason}")),
        }
        match super::simulation::install_score_sum() {
            Ok(()) => host.log(super::LogLevel::Info, "Interleaved draft score sums optimization active."),
            Err(reason) => host.log(super::LogLevel::Warn, &format!("Interleaved draft score sums unchanged. {reason}")),
        }
        match super::simulation::install_unit_state() {
            Ok(()) => host.log(super::LogLevel::Info, "Unit state lookup optimization active."),
            Err(reason) => host.log(super::LogLevel::Warn, &format!("Unit state lookup unchanged. {reason}")),
        }
        match super::simulation::install_nearby() {
            Ok(()) => host.log(super::LogLevel::Info, "Nearby unit search optimization active."),
            Err(reason) => host.log(super::LogLevel::Warn, &format!("Nearby unit search unchanged. {reason}")),
        }
        Ok(if keep { "Turbo Sim keeps the game's replay coverage and ordinary AI drafts." } else { "Turbo Sim is active for eligible AI-only matches in Simple mode." })
    }
}
