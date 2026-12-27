//! Temperature and fan of the processor, from a program that reads them and is running already. Nothing is started or installed for it.
use smooth_core::sensors::{core_temp, hwinfo, hwinfo_size, Sensors, CORE_TEMP_SIZE, HWINFO_HEAD};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Memory::*;

pub fn processor() -> Sensors {
    from_hwinfo().or_else(|| core_temp(&shared(w!("CoreTempMappingObjectEx"), CORE_TEMP_SIZE)?)).unwrap_or_default()
}
fn from_hwinfo() -> Option<Sensors> {
    let name = w!(r"Global\HWiNFO_SENS_SM2");
    let size = hwinfo_size(&shared(name, HWINFO_HEAD)?)?;
    hwinfo(&shared(name, size)?, crate::util::now())
}

/// A copy of what another program shares. Held on to, it would stay there after that program has ended.
fn shared(name: PCWSTR, bytes: usize) -> Option<Vec<u8>> {
    unsafe {
        let h = OpenFileMappingW(FILE_MAP_READ.0, false, name).ok()?;
        // Fails if there is less than that.
        let view = MapViewOfFile(h, FILE_MAP_READ, 0, 0, bytes);
        let _ = CloseHandle(h);
        if view.Value.is_null() {
            return None;
        }
        let mut copy = vec![0u8; bytes];
        std::ptr::copy_nonoverlapping(view.Value.cast(), copy.as_mut_ptr(), bytes);
        let _ = UnmapViewOfFile(view);
        Some(copy)
    }
}
