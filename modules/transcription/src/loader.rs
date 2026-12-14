//! Vulkan's loader found when Whisper first asks for it, not when the program starts (D183,
//! ADR-0003). On Windows the linker delays `vulkan-1.dll` (`/DELAYLOAD`, `build.rs`): linked by
//! name, the loader — which a graphics driver installs — would stop the program before it starts on
//! a machine with no driver. Delayed, it is loaded at Vulkan's first call, from the system's folder
//! only; where it is not there, MSVC's delay-load hooks stand in for one function alone,
//! `vkGetInstanceProcAddr`, which says Vulkan cannot start: ggml leaves Vulkan out, and whisper.cpp
//! hears on the processor and says it found no GPU. Every other function resolves through the
//! loader itself, whichever ggml calls by name.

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

/// The one function the delay-load hooks stand in for, where `vulkan-1.dll` is not there; any
/// other library or function is left to the linker's own failure (ADR-0003).
pub fn stood_in_for(library: &CStr, function: &CStr) -> bool {
    library.to_bytes().eq_ignore_ascii_case(b"vulkan-1.dll") && function == c"vkGetInstanceProcAddr"
}

#[cfg(all(windows, feature = "vulkan"))]
mod windows {
    use std::ffi::{CStr, c_char, c_void};

    use super::{Function, answer, stood_in_for};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }

    /// From the system's folder only, where a driver installs the loader: never one beside the
    /// program or in the folder it was started from (Khronos's loader guide, « Windows » section).
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
    /// `delayimp.h`'s events: before a delayed library is loaded; a function it does not have.
    const BEFORE_LOAD_LIBRARY: u32 = 1;
    const FAILED_GET_PROC: u32 = 4;

    /// `delayimp.h`'s `DelayLoadProc`: a function asked by name, or by number.
    #[repr(C)]
    pub struct Proc {
        by_name: i32,
        name: *const c_char,
    }

    /// `delayimp.h`'s `DelayLoadInfo`, as the delay-load helper gives it to a hook.
    #[repr(C)]
    pub struct Info {
        size: u32,
        descriptor: *const c_void,
        slot: *mut *mut c_void,
        library: *const c_char,
        function: Proc,
        module: *mut c_void,
        found: *mut c_void,
        last_error: u32,
    }

    type Hook = unsafe extern "system" fn(u32, *mut Info) -> *mut c_void;

    /// Before `vulkan-1.dll` is loaded: the system's own, and where there is none, this program —
    /// which exports no Vulkan function, so that each one asked fails to the hook below. Any other
    /// library: the helper's own load.
    unsafe extern "system" fn before(event: u32, info: *mut Info) -> *mut c_void {
        // SAFETY: the helper gives a filled `DelayLoadInfo`, its library's name a C string.
        let library = unsafe { CStr::from_ptr((*info).library) };
        if event != BEFORE_LOAD_LIBRARY || !library.to_bytes().eq_ignore_ascii_case(b"vulkan-1.dll") {
            return std::ptr::null_mut();
        }
        let name: Vec<u16> = "vulkan-1.dll".encode_utf16().chain([0]).collect();
        // SAFETY: a file name ended by a zero, no file handle, a documented flag.
        let module = unsafe { LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            // SAFETY: no name: this program's own module.
            unsafe { GetModuleHandleW(std::ptr::null()) }
        } else {
            module
        }
    }

    /// Where there is no loader, `vkGetInstanceProcAddr` says Vulkan cannot start.
    unsafe extern "system" fn no_loader(instance: *mut c_void, name: *const c_char) -> Function {
        // SAFETY: as Vulkan's callers give it.
        unsafe { answer(None, instance, name) }
    }

    /// A function of a delayed library not found: `vkGetInstanceProcAddr` of `vulkan-1.dll` is
    /// answered; anything else gets 0, and the helper's exception, as without this hook.
    unsafe extern "system" fn failed(event: u32, info: *mut Info) -> *mut c_void {
        // SAFETY: the helper gives a filled `DelayLoadInfo`; a function asked by name has a C string.
        let (library, function) = unsafe { (CStr::from_ptr((*info).library), &(*info).function) };
        if event != FAILED_GET_PROC || function.by_name == 0 {
            return std::ptr::null_mut();
        }
        // SAFETY: asked by name, so a C string.
        if stood_in_for(library, unsafe { CStr::from_ptr(function.name) }) {
            no_loader as *mut c_void
        } else {
            std::ptr::null_mut()
        }
    }

    /// MSVC's delay-load helper reads these two by name (`delayimp.h`).
    #[unsafe(no_mangle)]
    #[used]
    pub static __pfnDliNotifyHook2: Hook = before;
    #[unsafe(no_mangle)]
    #[used]
    pub static __pfnDliFailureHook2: Hook = failed;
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

    /// The hooks stand in for `vulkan-1.dll`'s `vkGetInstanceProcAddr` alone, whatever the case of
    /// the library's name; any other function or library is the linker's own failure.
    #[test]
    fn only_the_loaders_first_function_is_stood_in_for() {
        assert!(stood_in_for(c"vulkan-1.dll", c"vkGetInstanceProcAddr"));
        assert!(stood_in_for(c"VULKAN-1.DLL", c"vkGetInstanceProcAddr"));
        assert!(!stood_in_for(c"vulkan-1.dll", c"vkCmdCopyBuffer"));
        assert!(!stood_in_for(c"vulkan-1.dll", c"vkGetPhysicalDeviceFeatures2"));
        assert!(!stood_in_for(c"other.dll", c"vkGetInstanceProcAddr"));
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
