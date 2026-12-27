//! What a program's end says of an error of Kitokey's (D261): read from its error stream and its
//! status alone, never its sentence, and named alike on the three systems.

use kitokey_shell::errors::{End, Seen, Witness, killed};

/// What is seen of a program that wrote `said` and ended so.
fn seen(said: &str, end: End) -> Option<Seen> {
    let mut witness = Witness::default();
    said.lines().for_each(|line| {
        witness.hears(line);
    });
    witness.at_the_end(end)
}

#[test]
fn a_panic_gives_its_place_and_never_its_sentence() {
    let said = "thread 'main' (4242) panicked at src/whisper.rs:120:9:\nMarguerite said the budget is 12\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";
    let seen = seen(said, End::Code(101)).unwrap();
    assert_eq!((seen.code.as_str(), seen.place.as_deref()), ("panic", Some("src/whisper.rs:120")));
    assert!(!format!("{seen:?}").contains("Marguerite"));
}

#[test]
fn a_panic_on_another_thread_is_seen_though_the_program_goes_on_and_ends_well() {
    let seen = seen("thread 'hears' panicked at src/step.rs:7:1:\nx", End::Code(0)).unwrap();
    assert_eq!((seen.code.as_str(), seen.place.as_deref()), ("panic", Some("src/step.rs:7")));
}

#[test]
fn a_panics_place_holds_no_folder_of_the_computer_it_was_built_on() {
    for (place, kept) in [
        (
            "/srv/marguerite/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/hound-3.5.1/src/read.rs:5:2:",
            "hound-3.5.1/src/read.rs:5",
        ),
        (
            "C:\\Users\\marguerite\\.cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\hound-3.5.1\\src\\read.rs:5:2:",
            "hound-3.5.1/src/read.rs:5",
        ),
        // The packages of Ubuntu and Fedora are built from the crates put beside the code, the standard library from its own.
        ("/build/marguerite/vendor/hound-3.5.1/src/read.rs:5:2:", "hound-3.5.1/src/read.rs:5"),
        (
            "C:\\marguerite\\vendor\\ash-0.38.0+1.3.281\\src\\vk\\a.rs:5:2:",
            "ash-0.38.0+1.3.281/src/vk/a.rs:5",
        ),
        ("/rust/deps/hashbrown-0.17.1/src/raw.rs:5:2:", "hashbrown-0.17.1/src/raw.rs:5"),
        (
            "/srv/src/marguerite/vendor/hound-3.5.1/src/read.rs:5:2:",
            "hound-3.5.1/src/read.rs:5",
        ),
        ("/srv/marguerite-1.2/src/step.rs:5:2:", "src/step.rs:5"),
        ("/rustc/b940084d7aa/library/core/src/option.rs:5:2:", "library/core/src/option.rs:5"),
        ("/srv/marguerite/kitokey/src/step.rs:5:2:", "src/step.rs:5"),
        ("C:\\Users\\marguerite\\kitokey\\src\\step.rs:5:2:", "src/step.rs:5"),
        ("src\\step.rs:5:2:", "src/step.rs:5"),
        // A library of ours that another program of its module is built with.
        ("/src/src/app/online.rs:5:2:", "src/app/online.rs:5"),
        ("/srv/marguerite/step.rs:5:2:", "step.rs:5"),
    ] {
        let seen = seen(&format!("thread 'main' panicked at {place}\nx"), End::Code(101)).unwrap();
        assert_eq!(seen.place.as_deref(), Some(kept), "{place}");
    }
}

#[test]
fn a_panic_whose_place_cannot_be_read_is_reported_without_one() {
    // The form before Rust 1.73 quoted the sentence on the same line.
    let seen = seen("thread 'main' panicked at 'Marguerite said 12', src/step.rs:5:2", End::Code(101)).unwrap();
    assert_eq!((seen.code.as_str(), seen.place), ("panic", None));
}

#[test]
fn a_place_that_is_not_a_file_of_the_code_is_never_kept() {
    let long = format!("src/{}.rs:5:2:", "a".repeat(128));
    for place in [
        "src/marguerite.md:5:2:",
        "src/marguerite said 12.rs:5:2:",
        "src/réunion.rs:5:2:",
        "src/step.rs:5:marguerite:",
        &long,
    ] {
        let seen = seen(&format!("thread 'main' panicked at {place}"), End::Code(101)).unwrap();
        assert_eq!((seen.code.as_str(), seen.place), ("panic", None), "{place}");
    }
}

#[test]
fn what_a_program_said_first_is_kept_and_its_panic_before_the_abort_it_ends_in() {
    let fault = |module: &str| format!("kitokey-fault: 1 kind=abort code=0x6 module={module} offset=0x1");
    let panics = "thread 'a' panicked at src/a.rs:1:1:\nthread 'b' panicked at src/b.rs:2:1:";
    for (said, code, place) in [
        (format!("{panics}\n{}", fault("a.so")), "panic", "src/a.rs:1"),
        (format!("{}\n{}", fault("a.so"), fault("b.so")), "fault.abort", "a.so+0x1"),
    ] {
        let seen = seen(&said, End::Signal(6)).unwrap();
        assert_eq!((seen.code.as_str(), seen.place.as_deref()), (code, Some(place)));
    }
}

#[test]
fn a_fault_gives_its_kind_its_module_and_its_offset() {
    let seen = seen(
        "kitokey-fault: 1 kind=memory code=0xb module=libggml-vulkan.so offset=0x1f40",
        End::Signal(11),
    )
    .unwrap();
    assert_eq!(
        (seen.code.as_str(), seen.place.as_deref()),
        ("fault.memory", Some("libggml-vulkan.so+0x1f40"))
    );
    assert_eq!(seen.ended, "signal 11");
}

#[test]
fn a_fault_line_that_is_not_in_its_form_gives_nothing_it_holds() {
    for place in [
        "module=/srv/marguerite/x offset=0x1",
        "module=a.so offset=ici",
        "module=a.so offset=0x",
        "module=a.so offset=0x12345678901234567",
    ] {
        let seen = seen(&format!("kitokey-fault: 1 kind=Marguerite code=12 {place}"), End::Signal(6)).unwrap();
        assert_eq!((seen.code.as_str(), seen.place), ("fault.abort", None), "{place}");
    }
}

#[test]
fn a_fault_in_a_file_that_is_no_program_nor_library_never_gives_its_name() {
    let place = |module: &str| {
        let said = format!("kitokey-fault: 1 kind=memory code=0xb module={module} offset=0x10");
        seen(&said, End::Signal(11)).unwrap().place.unwrap()
    };
    // A meeting's sound mapped in memory, and what only looks like a library or a program of Kitokey's.
    for module in [
        "local.wav",
        "Point-Durand",
        "Point-Durand.wav",
        "kitokey-Durand",
        "Durand.so.wav",
        "Durand.so.",
        ".so.6",
        "AGXMetal-Durand",
    ] {
        assert_eq!(place(module), "other-file+0x10", "{module}");
    }
    for module in [
        "kitokey-transcription",
        "kitokey-llm.exe",
        "libc.so.6",
        "nvidia_drv.so",
        "libobjc.A.dylib",
        "KERNELBASE.dll",
        "ggml-vulkan.dll",
        "AGXMetalG16X",
        "Metal",
    ] {
        assert_eq!(place(module), format!("{module}+0x10"));
    }
}

#[test]
fn a_killed_program_is_memorys_only_when_the_system_counted_one_more() {
    for (before, now, code) in [
        (Some(2), Some(3), "killed.memory"),
        (Some(2), Some(2), "killed"),
        (None, Some(3), "killed"),
        (None, None, "killed"),
    ] {
        assert_eq!(killed(before, now), code, "{before:?} {now:?}");
    }
}

#[test]
fn an_end_with_no_line_is_named_by_its_status_alike_on_the_three_systems() {
    let (bus, sys) = if cfg!(target_os = "macos") { (10, 12) } else { (7, 31) };
    for (end, code) in [
        (End::Signal(11), "fault.memory"),
        (End::Signal(6), "fault.abort"),
        (End::Signal(4), "fault.instruction"),
        (End::Signal(8), "fault.arithmetic"),
        (End::Signal(bus), "fault.memory"),
        (End::Signal(5), "fault.trap"),
        (End::Signal(sys), "fault.other"),
        (End::Signal(9), "killed"),
        (End::Code(101), "panic"),
        (End::Exception(0xC000_0005), "fault.memory"),
        (End::Exception(0xC000_0409), "fault.abort"),
        (End::Exception(0xC000_001D), "fault.instruction"),
        (End::Exception(0xC000_0094), "fault.arithmetic"),
        (End::Exception(0xC000_00FD), "fault.memory"),
        (End::Exception(0x8000_0003), "fault.trap"),
        (End::Exception(0xE06D_7363), "fault.other"),
        (End::Exception(0xC000_0135), "not_started.incomplete"),
    ] {
        assert_eq!(seen("", end).map(|seen| seen.code), Some(code.to_string()), "{end:?}");
    }
}

#[test]
fn an_end_that_is_no_crash_makes_nothing() {
    // A failure said and handled, a session that ends (TERM, HUP), Ctrl + C on Windows.
    for end in [
        End::Code(0),
        End::Code(1),
        End::Signal(15),
        End::Signal(1),
        End::Signal(2),
        End::Exception(0xC000_013A),
    ] {
        assert_eq!(seen("kitokey-transcription: no model there", end), None, "{end:?}");
    }
}

#[test]
fn the_graphics_card_is_kept_only_when_its_program_stopped() {
    let card = r#"kitokey-gpu: 1 {"card":"Intel(R) Arc A770","driver":"Intel open-source Mesa driver","version":"26.2.1"}"#;
    let stopped = seen(
        &format!("{card}\nkitokey-fault: 1 kind=abort code=0x6 module=? offset=?"),
        End::Signal(6),
    )
    .unwrap();
    let graphics = stopped.graphics.unwrap();
    assert_eq!((graphics.card.as_str(), graphics.version.as_str()), ("Intel(R) Arc A770", "26.2.1"));
    assert_eq!(stopped.place, None);
    assert_eq!(seen(card, End::Code(0)), None);
    // Its thread panicked and it went on, or said its failure and left: it was not stopped.
    let panics = format!("{card}\nthread 'hears' panicked at src/step.rs:7:1:");
    for (end, stopped) in [(End::Code(0), false), (End::Code(1), false), (End::Code(101), true)] {
        assert_eq!(seen(&panics, end).unwrap().graphics.is_some(), stopped, "{end:?}");
    }
    // Another version of the line is not read.
    assert_eq!(seen(&card.replace(": 1 ", ": 2 "), End::Signal(6)).unwrap().graphics, None);
}

#[test]
fn the_lines_for_a_report_are_never_the_sentence_shown() {
    let mut witness = Witness::default();
    assert!(!witness.hears("kitokey-transcription: the model cannot be read"));
    assert!(witness.hears("kitokey-fault: 1 kind=memory code=0xb module=a.so offset=0x1"));
    assert!(witness.hears(r#"kitokey-gpu: 1 {"card":"a","driver":"b","version":"c"}"#));
}
