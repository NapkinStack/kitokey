//! The graphics card the engine computes on, and its driver (D267, ADR-0026): a native fault often comes
//! from the driver, and is never made again without knowing it. One line on the error stream —
//!
//! ```text
//! kitokey-gpu: 1 {"card":"AMD Radeon 890M (RADV STRIX1)","driver":"radv","version":"Mesa 25.1.4"}
//! ```
//!
//! — once whisper.cpp says it runs on the card, before a segment is heard; `1` is its form's number,
//! `?` what could not be told. Nothing else of the computer is in it: no identifier, no memory, no other card.
//! The card is ggml's word; the driver's version, which ggml never says, is asked of Vulkan itself.

use std::{ffi::CStr, io::Write};

use whisper_rs::whisper_rs_sys::{ggml_backend_dev_by_name, ggml_backend_dev_description};

/// A driver's name and its version, as the system gives them.
type Driver = (String, String);

/// Says where whisper.cpp runs, the moment it says it: its card on the error stream when it is one, then the event a shell reads.
pub fn tell(place: &str) {
    if let Some(card) = line(place) {
        let _ = writeln!(std::io::stderr(), "{card}");
    }
    let _ = writeln!(std::io::stdout(), "{}", serde_json::json!({ "event": "ran_on", "place": place }));
}

/// The line that says the card whisper.cpp named, `Vulkan0` or `MTL0`; `None` where it is no card.
pub fn line(place: &str) -> Option<String> {
    let place = std::ffi::CString::new(place).ok()?;
    // SAFETY: a C string; ggml's devices live as long as the program, and their description with them.
    let card = unsafe {
        let device = ggml_backend_dev_by_name(place.as_ptr());
        if device.is_null() {
            return None;
        }
        CStr::from_ptr(ggml_backend_dev_description(device)).to_string_lossy().into_owned()
    };
    let driver = driver(&card);
    Some(said(&card, driver))
}

fn said(card: &str, driver: Option<Driver>) -> String {
    let or_unknown = |text: String| if text.is_empty() { "?".to_string() } else { text };
    let (driver, version) = driver.unwrap_or_default();
    let fields = serde_json::json!({ "card": or_unknown(card.into()), "driver": or_unknown(driver), "version": or_unknown(version) });
    format!("kitokey-gpu: 1 {fields}")
}

/// Vulkan's loader is there: ggml found the card through it.
#[cfg(feature = "vulkan")]
fn driver(card: &str) -> Option<Driver> {
    // Linked, and on Windows delayed (`src/loader.rs`), by whisper.cpp's own build.
    unsafe extern "system" {
        fn vkGetInstanceProcAddr(instance: ash::vk::Instance, name: *const std::ffi::c_char) -> ash::vk::PFN_vkVoidFunction;
    }
    // SAFETY: the loader's own function.
    unsafe { vulkan::driver(vkGetInstanceProcAddr, card) }
}

/// Metal is a part of the system, and has its version.
#[cfg(all(target_os = "macos", not(feature = "vulkan")))]
fn driver(_card: &str) -> Option<Driver> {
    let mut version = [0u8; 32];
    let mut length = version.len();
    // SAFETY: a name the system documents, a place of the length given, nothing set.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            version.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    let version = (read == 0).then(|| CStr::from_bytes_until_nul(&version).ok()).flatten();
    Some((
        "Metal".into(),
        version.map(|text| text.to_string_lossy().into_owned()).unwrap_or_default(),
    ))
}

#[cfg(not(any(feature = "vulkan", target_os = "macos")))]
fn driver(_card: &str) -> Option<Driver> {
    None
}

#[cfg(any(feature = "vulkan", test))]
mod vulkan {
    use std::ffi::CStr;

    use ash::vk;

    use super::Driver;

    /// The driver of the card that bears this name; `None` where Vulkan does not say, or where two cards
    /// of that name have two drivers.
    ///
    /// # Safety
    /// `loader` is a Vulkan loader's `vkGetInstanceProcAddr`.
    pub unsafe fn driver(loader: vk::PFN_vkGetInstanceProcAddr, card: &str) -> Option<Driver> {
        // Asked first: ash stops the program on a function the loader does not give.
        // SAFETY: a loader's function, a C string.
        unsafe { loader(vk::Instance::null(), c"vkCreateInstance".as_ptr()) }?;
        // SAFETY: the loader's functions are called as Vulkan declares them, and the instance is ended here.
        unsafe {
            let entry = ash::Entry::from_static_fn(ash::StaticFn {
                get_instance_proc_addr: loader,
            });
            // The version ggml asks for: the driver's name and version are in it.
            let program = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_2);
            let instance = entry
                .create_instance(&vk::InstanceCreateInfo::default().application_info(&program), None)
                .ok()?;
            let devices = instance.enumerate_physical_devices().unwrap_or_default();
            let mut drivers = devices.into_iter().filter_map(|device| {
                let mut driver = vk::PhysicalDeviceDriverProperties::default();
                let mut described = vk::PhysicalDeviceProperties2::default().push_next(&mut driver);
                instance.get_physical_device_properties2(device, &mut described);
                let properties = described.properties;
                (text(properties.device_name_as_c_str()) == card)
                    .then(|| (text(driver.driver_name_as_c_str()), version(&driver, properties.driver_version)))
            });
            let first = drivers.next();
            let one = drivers.all(|other| Some(&other) == first.as_ref());
            instance.destroy_instance(None);
            first.filter(|_| one)
        }
    }

    fn text<E>(words: Result<&CStr, E>) -> String {
        words.map(|words| words.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// The version as the driver writes it; where it writes none — Intel's on Windows —, its number.
    fn version(driver: &vk::PhysicalDeviceDriverProperties<'_>, number: u32) -> String {
        let words = text(driver.driver_info_as_c_str());
        if words.contains(|letter: char| letter.is_ascii_digit()) {
            words
        } else if driver.driver_id == vk::DriverId::INTEL_PROPRIETARY_WINDOWS {
            format!("{}.{}", number >> 14, number & 0x3fff)
        } else {
            let (major, minor, patch) = (
                vk::api_version_major(number),
                vk::api_version_minor(number),
                vk::api_version_patch(number),
            );
            format!("{major}.{minor}.{patch}")
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        ffi::{CStr, c_char},
    };

    use ash::vk::{self, Handle};

    /// A card a played loader gives: its name, its driver's name, information, number and maker.
    type Played = (&'static str, &'static CStr, &'static CStr, u32, vk::DriverId);

    thread_local! {
        static CARDS: RefCell<Vec<Played>> = const { RefCell::new(Vec::new()) };
        static OPEN: Cell<i32> = const { Cell::new(0) };
        static STARTS: Cell<bool> = const { Cell::new(true) };
    }

    unsafe extern "system" fn create(
        _: *const vk::InstanceCreateInfo<'_>,
        _: *const vk::AllocationCallbacks<'_>,
        instance: *mut vk::Instance,
    ) -> vk::Result {
        if !STARTS.get() {
            return vk::Result::ERROR_INCOMPATIBLE_DRIVER;
        }
        OPEN.set(OPEN.get() + 1);
        unsafe { *instance = vk::Instance::from_raw(1) };
        vk::Result::SUCCESS
    }

    unsafe extern "system" fn destroy(_: vk::Instance, _: *const vk::AllocationCallbacks<'_>) {
        OPEN.set(OPEN.get() - 1);
    }

    unsafe extern "system" fn enumerate(_: vk::Instance, count: *mut u32, devices: *mut vk::PhysicalDevice) -> vk::Result {
        let cards = CARDS.with_borrow(Vec::len);
        unsafe {
            *count = cards as u32;
            if !devices.is_null() {
                for index in 0..cards {
                    *devices.add(index) = vk::PhysicalDevice::from_raw(index as u64 + 1);
                }
            }
        }
        vk::Result::SUCCESS
    }

    unsafe extern "system" fn properties(device: vk::PhysicalDevice, answer: *mut vk::PhysicalDeviceProperties2<'_>) {
        let (card, name, info, number, id) = CARDS.with_borrow(|cards| cards[device.as_raw() as usize - 1]);
        unsafe {
            let given = &mut (*answer).properties;
            for (place, byte) in given.device_name.iter_mut().zip(card.bytes()) {
                *place = byte as c_char;
            }
            given.driver_version = number;
            let driver = (*answer).p_next.cast::<vk::PhysicalDeviceDriverProperties<'_>>();
            assert!((*driver).s_type == vk::StructureType::PHYSICAL_DEVICE_DRIVER_PROPERTIES);
            *driver = vk::PhysicalDeviceDriverProperties::default()
                .driver_id(id)
                .driver_name(name)
                .unwrap()
                .driver_info(info)
                .unwrap();
        }
    }

    /// A loader played: the functions Vulkan's own would give.
    unsafe extern "system" fn loader(_: vk::Instance, name: *const c_char) -> vk::PFN_vkVoidFunction {
        let function = match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"vkCreateInstance" => create as *const (),
            b"vkDestroyInstance" => destroy as *const (),
            b"vkEnumeratePhysicalDevices" => enumerate as *const (),
            b"vkGetPhysicalDeviceProperties2" => properties as *const (),
            _ => return None,
        };
        Some(unsafe { std::mem::transmute::<*const (), unsafe extern "system" fn()>(function) })
    }

    /// No loader, as `src/loader.rs` stands in for it: nothing is given.
    unsafe extern "system" fn absent(_: vk::Instance, _: *const c_char) -> vk::PFN_vkVoidFunction {
        None
    }

    fn driver(cards: &[Played], card: &str) -> Option<super::Driver> {
        CARDS.set(cards.to_vec());
        let driver = unsafe { super::vulkan::driver(loader, card) };
        assert_eq!(OPEN.get(), 0, "Vulkan was started and not ended");
        driver
    }

    fn told(name: &str, version: &str) -> Option<super::Driver> {
        Some((name.into(), version.into()))
    }

    const RADV: Played = ("AMD Radeon 890M", c"radv", c"Mesa 25.1.4", 0x0640_1004, vk::DriverId::MESA_RADV);
    const NVIDIA: Played = (
        "NVIDIA GeForce RTX 4060",
        c"NVIDIA",
        c"570.86.16",
        0x8e95_8400,
        vk::DriverId::NVIDIA_PROPRIETARY,
    );

    #[test]
    fn the_driver_is_the_one_of_the_card_the_engine_took() {
        assert_eq!(driver(&[RADV, NVIDIA], RADV.0), told("radv", "Mesa 25.1.4"));
        assert_eq!(driver(&[RADV, NVIDIA], NVIDIA.0), told("NVIDIA", "570.86.16"));
    }

    /// Intel's on Windows writes « Intel driver » where others write their version: its number is read, in its own
    /// form, 101.8331; a driver of another maker with no version in words has Vulkan's form.
    #[test]
    fn a_driver_that_names_no_version_in_words_has_its_number_read() {
        let arc = |id| {
            (
                "Intel(R) Arc(TM) Graphics",
                c"Intel Corporation",
                c"Intel driver",
                101 << 14 | 8331,
                id,
            )
        };
        let windows = arc(vk::DriverId::INTEL_PROPRIETARY_WINDOWS);
        assert_eq!(driver(&[windows], windows.0), told("Intel Corporation", "101.8331"));
        let other = (
            "A card",
            c"a driver",
            c"",
            vk::make_api_version(0, 2, 13, 7),
            vk::DriverId::MOLTENVK,
        );
        assert_eq!(driver(&[other], other.0), told("a driver", "2.13.7"));
    }

    #[test]
    fn a_card_that_is_not_there_or_has_two_drivers_has_none_said() {
        assert_eq!(driver(&[NVIDIA], RADV.0), None);
        assert_eq!(driver(&[], RADV.0), None);
        let other = (RADV.0, c"AMD proprietary driver", c"24.10.1", 1, vk::DriverId::AMD_PROPRIETARY);
        assert_eq!(driver(&[RADV, other], RADV.0), None);
        assert_eq!(driver(&[RADV, RADV], RADV.0), told("radv", "Mesa 25.1.4"));
    }

    #[test]
    fn without_vulkan_no_driver_is_said_and_the_program_goes_on() {
        assert_eq!(unsafe { super::vulkan::driver(absent, RADV.0) }, None);
        STARTS.set(false);
        assert_eq!(driver(&[RADV], RADV.0), None);
        STARTS.set(true);
    }

    #[test]
    fn the_line_holds_the_card_the_driver_and_its_version_and_nothing_else() {
        assert_eq!(
            super::said("AMD \"Radeon\"\n890M", told("radv", "Mesa 25.1.4")),
            r#"kitokey-gpu: 1 {"card":"AMD \"Radeon\"\n890M","driver":"radv","version":"Mesa 25.1.4"}"#
        );
        assert_eq!(
            super::said("", told("radv", "")),
            r#"kitokey-gpu: 1 {"card":"?","driver":"radv","version":"?"}"#
        );
        assert_eq!(
            super::said("Apple M4", None),
            r#"kitokey-gpu: 1 {"card":"Apple M4","driver":"?","version":"?"}"#
        );
    }

    /// The processor is no card, nor is a name ggml does not know.
    #[test]
    fn the_processor_has_no_line() {
        for place in ["processor", "Vulkan99", "", "a\0b"] {
            assert_eq!(super::line(place), None, "{place:?}");
        }
    }

    /// Metal's version is the system's: read on the Mac itself.
    #[cfg(all(target_os = "macos", not(feature = "vulkan")))]
    #[test]
    fn metal_has_the_systems_version() {
        let (name, version) = super::driver("Apple M4").unwrap();
        assert_eq!(name, "Metal");
        assert!(
            version.split('.').count() >= 2 && version.split('.').all(|part| part.parse::<u32>().is_ok()),
            "{version}"
        );
    }
}
