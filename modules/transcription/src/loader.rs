//! Vulkan's loader found when Whisper first asks for it, not when the program starts (D183,
//! ADR-0003). ggml reaches Vulkan through `vkGetInstanceProcAddr` and what it answers (Vulkan-Hpp's
//! dynamic dispatch, `ggml-vulkan.cpp:9`), and calls two more by name once a device is there. On
//! Windows this program defines those three itself: linked by name, `vulkan-1.dll` — which a graphics
//! driver installs — would stop the program before it starts on a machine with no driver. Here it is
//! loaded from the system's folder when asked for; where it is not there, Vulkan is said to fail
//! to start, ggml leaves it out, and whisper.cpp hears on the processor and says it found no GPU.

use std::ffi::{CStr, c_char, c_void};

/// A Vulkan function as `vkGetInstanceProcAddr` returns one (`PFN_vkVoidFunction`).
pub type Function = Option<unsafe extern "system" fn()>;
/// `vkGetInstanceProcAddr`, as Vulkan's loader exports it.
pub type GetInstanceProcAddr = unsafe extern "system" fn(*mut c_void, *const c_char) -> Function;

/// `VK_ERROR_INITIALIZATION_FAILED`: what Vulkan says when it cannot start.
const INITIALIZATION_FAILED: i32 = -3;

/// `vkEnumerateInstanceVersion` where there is no loader: Vulkan cannot start. ggml catches the
/// error Vulkan-Hpp throws for it and registers no Vulkan device (`ggml_backend_vk_reg`).
unsafe extern "system" fn no_loader(_version: *mut u32) -> i32 {
    INITIALIZATION_FAILED
}

/// What `vkGetInstanceProcAddr` answers: the loader's own answer where there is one; without it,
/// a `vkEnumerateInstanceVersion` that fails — the first thing ggml asks — and nothing else.
///
/// # Safety
/// `name` is null or a C string, as Vulkan's callers give it; `loader` is the loader's own function.
pub unsafe fn answer(loader: Option<GetInstanceProcAddr>, instance: *mut c_void, name: *const c_char) -> Function {
    match loader {
        // SAFETY: the loader's function, given what it was given.
        Some(real) => unsafe { real(instance, name) },
        // SAFETY: a C string, as the caller promised; the function returned is called as Vulkan
        // declares `vkEnumerateInstanceVersion`: one pointer in, a VkResult out.
        None if !name.is_null() && unsafe { CStr::from_ptr(name) } == c"vkEnumerateInstanceVersion" => {
            Some(unsafe { std::mem::transmute::<unsafe extern "system" fn(*mut u32) -> i32, unsafe extern "system" fn()>(no_loader) })
        }
        None => None,
    }
}

#[cfg(all(windows, feature = "vulkan"))]
mod windows {
    use std::{
        ffi::{CStr, c_char, c_void},
        sync::OnceLock,
    };

    use super::{Function, GetInstanceProcAddr, answer};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    /// From the system's folder only, where a driver installs the loader: never one beside the
    /// program or in the folder it was started from (Khronos's loader guide, « Windows » section).
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;

    /// The address of a function the system's loader exports, the loader loaded once; `None`
    /// where there is no loader or it exports no such function.
    fn exported(name: &CStr) -> Option<usize> {
        static MODULE: OnceLock<Option<usize>> = OnceLock::new();
        let module = (*MODULE.get_or_init(|| {
            let name: Vec<u16> = "vulkan-1.dll".encode_utf16().chain([0]).collect();
            // SAFETY: a file name ended by a zero, no file handle, a documented flag.
            let module = unsafe { LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
            (!module.is_null()).then_some(module as usize)
        }))?;
        // SAFETY: a module loaded and never freed, a C string.
        let function = unsafe { GetProcAddress(module as *mut c_void, name.as_ptr()) };
        (!function.is_null()).then_some(function as usize)
    }

    /// The loader's `vkGetInstanceProcAddr`, looked for once.
    fn loader() -> Option<GetInstanceProcAddr> {
        static FOUND: OnceLock<Option<usize>> = OnceLock::new();
        let found = *FOUND.get_or_init(|| exported(c"vkGetInstanceProcAddr"));
        // SAFETY: the address of the loader's `vkGetInstanceProcAddr`, of that very signature.
        found.map(|address| unsafe { std::mem::transmute::<usize, GetInstanceProcAddr>(address) })
    }

    /// The loader's own function for one ggml calls by name, looked for once. ggml calls it only on
    /// a device Vulkan gave, so the loader is there; were it not, the program stops rather than
    /// call nothing.
    fn forwarded(found: &OnceLock<Option<usize>>, name: &CStr) -> usize {
        found
            .get_or_init(|| exported(name))
            .unwrap_or_else(|| panic!("Vulkan's loader has no {name:?}, which ggml called"))
    }

    /// ggml calls two more Vulkan functions by name, beside `vkGetInstanceProcAddr`
    /// (`ggml-vulkan.cpp`, whisper-rs-sys 0.15.0: `vkGetPhysicalDeviceFeatures2` at 4862, 5348 and
    /// 15171, `vkCmdCopyBuffer` at 6313, 6384 and 6535), seen in the zip's program's imports (#1634).
    /// Defined here, each hands the call to the loader's own.
    ///
    /// # Safety
    /// As Vulkan's own.
    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn vkGetPhysicalDeviceFeatures2(device: *mut c_void, features: *mut c_void) {
        static FOUND: OnceLock<Option<usize>> = OnceLock::new();
        let address = forwarded(&FOUND, c"vkGetPhysicalDeviceFeatures2");
        // SAFETY: the loader's function of that name, of the signature Vulkan declares for it.
        let real = unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void, *mut c_void)>(address) };
        // SAFETY: as the caller promised.
        unsafe { real(device, features) }
    }

    /// See `vkGetPhysicalDeviceFeatures2`.
    ///
    /// # Safety
    /// As Vulkan's own.
    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn vkCmdCopyBuffer(
        command: *mut c_void,
        source: *mut c_void,
        destination: *mut c_void,
        count: u32,
        regions: *const c_void,
    ) {
        static FOUND: OnceLock<Option<usize>> = OnceLock::new();
        let address = forwarded(&FOUND, c"vkCmdCopyBuffer");
        // SAFETY: the loader's function of that name, of the signature Vulkan declares for it on a
        // 64-bit system, where a VkBuffer is a pointer.
        let real = unsafe {
            std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, u32, *const c_void)>(address)
        };
        // SAFETY: as the caller promised.
        unsafe { real(command, source, destination, count, regions) }
    }

    /// The function ggml links to by name: this program's, so that the system's loader is not.
    ///
    /// # Safety
    /// As Vulkan's own: `name` is null or a C string.
    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn vkGetInstanceProcAddr(instance: *mut c_void, name: *const c_char) -> Function {
        // SAFETY: as the caller promised.
        unsafe { answer(loader(), instance, name) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without a loader, the first thing ggml asks fails as Vulkan fails to start, and nothing
    /// else is answered: ggml registers no Vulkan device and whisper.cpp hears on the processor.
    #[test]
    fn without_a_loader_vulkan_fails_to_start_and_nothing_else_is_answered() {
        let asked = |name: &CStr| unsafe { answer(None, std::ptr::null_mut(), name.as_ptr()) };
        let version = asked(c"vkEnumerateInstanceVersion").expect("vkEnumerateInstanceVersion is answered");
        let version = unsafe { std::mem::transmute::<unsafe extern "system" fn(), unsafe extern "system" fn(*mut u32) -> i32>(version) };
        let mut said = 0u32;
        assert_eq!(unsafe { version(&mut said) }, INITIALIZATION_FAILED);
        for name in [
            c"vkCreateInstance",
            c"vkEnumerateInstanceExtensionProperties",
            c"vkEnumerateInstanceLayerProperties",
        ] {
            assert!(asked(name).is_none(), "{name:?} is answered");
        }
        assert!(unsafe { answer(None, std::ptr::null_mut(), std::ptr::null()) }.is_none());
    }

    /// With a loader, its own answer, whatever is asked.
    #[test]
    fn with_a_loader_its_own_answer_is_given() {
        unsafe extern "system" fn marker() {}
        unsafe extern "system" fn loader(_: *mut c_void, _: *const c_char) -> Function {
            Some(marker)
        }
        let answered = unsafe { answer(Some(loader), std::ptr::null_mut(), c"vkEnumerateInstanceVersion".as_ptr()) };
        assert_eq!(
            answered.map(|function| function as usize),
            Some(marker as unsafe extern "system" fn() as usize)
        );
    }
}
