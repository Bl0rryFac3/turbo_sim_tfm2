use crate::platform::{FlushInstructionCache, GetCurrentProcess, GetModuleHandleW, VirtualProtect};
use std::{arch::global_asm, ptr, slice};

global_asm!(include_str!("unit_lookup.s"));

const SITE: usize = 0x03bb_ee39;
const ORIGINAL: [u8; 58] = [
    0x90, 0x48, 0x85, 0xf6, 0x74, 0x24, 0x48, 0x8d, 0x5d, 0xc0, 0x31, 0xff, 0x66, 0x66,
    0x2e, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0xd9, 0xe8, 0xb8,
    0x0c, 0x03, 0xfe, 0x90, 0x48, 0x85, 0xc0, 0x74, 0x12, 0x48, 0xff, 0xce, 0x75, 0xed,
    0x48, 0x8d, 0x4d, 0xc0, 0xe8, 0xa4, 0x0c, 0x03, 0xfe, 0x90, 0x48, 0x89, 0xc7, 0x48,
    0x89, 0xf8,
];

extern "C" {
    static tfm2_unit_lookup: [u8; ORIGINAL.len()];
}

// Called during mod initialization after verification of the 0.8.0 executable.
pub(crate) fn install() -> Result<(), &'static str> {
    unsafe {
        let image = GetModuleHandleW(ptr::null());
        if image.is_null() {
            return Err("Could not locate the unit lookup.");
        }
        let site = image.add(SITE);
        let len = ORIGINAL.len();
        if slice::from_raw_parts(site, len) != ORIGINAL {
            return Err("Unit lookup differs from the verified build.");
        }
        let mut old = 0;
        if VirtualProtect(site.cast(), len, 0x40, &mut old) == 0 {
            return Err("Could not update unit lookup page protection.");
        }
        ptr::copy_nonoverlapping(tfm2_unit_lookup.as_ptr(), site, len);
        let process = GetCurrentProcess();
        let mut ignored = 0;
        if FlushInstructionCache(process, site.cast(), len) != 0
            && VirtualProtect(site.cast(), len, old, &mut ignored) != 0
        {
            return Ok(());
        }
        ptr::copy_nonoverlapping(ORIGINAL.as_ptr(), site, len);
        FlushInstructionCache(process, site.cast(), len);
        VirtualProtect(site.cast(), len, old, &mut ignored);
        Err("Could not activate indexed unit lookup.")
    }
}
