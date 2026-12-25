//! A native fault (D267): the program says where on its error stream, in one line, and ends as it
//! would have. Each fault is provoked in a process of its own: this file's, started again on the test
//! that faults, or `kitokey-transcription` itself, given a model whisper.cpp stops on.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    fs,
    path::Path,
    process::{Command, ExitStatus, Output},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
};

use kitokey_transcription::fault;

/// Names the fault the process started again provokes.
const PROVOKED: &str = "KITOKEY_TEST_FAULT";
/// A word no line may hold: it stands for what a person says, and names the folder a program runs in.
const MARK: &str = "zirconium-perroquet";

/// From here on the program is broken, perhaps as it took memory: whoever takes some again would wait for ever. It ends
/// the program with this code instead, on any thread but the test harness's, which may still be settling to wait.
static BROKEN: AtomicBool = AtomicBool::new(false);
const TOOK_MEMORY: i32 = 77;

/// The test harness's thread, the program's first to take memory: the test, and so the fault, is on another.
static HARNESS: AtomicUsize = AtomicUsize::new(0);

/// A number of the thread's own, had without taking memory.
fn thread() -> usize {
    thread_local!(static HERE: u8 = const { 0 });
    HERE.with(|here| std::ptr::from_ref(here) as usize)
}

struct Watched;

#[global_allocator]
static MEMORY: Watched = Watched;

// SAFETY: the system's own allocator, but for a program that is broken.
unsafe impl GlobalAlloc for Watched {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let harness = HARNESS.compare_exchange(0, thread(), SeqCst, SeqCst).unwrap_or_else(|first| first);
        if harness != thread() && BROKEN.swap(false, SeqCst) {
            std::process::exit(TOOK_MEMORY);
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        unsafe { System.dealloc(memory, layout) }
    }
}

/// This file started again on `provoked`, in an empty folder, which it must leave empty.
fn faulted(fault: &str) -> Output {
    let folder = tempfile::Builder::new().prefix(MARK).tempdir().unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["provoked", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env(PROVOKED, fault)
        .current_dir(folder.path())
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(TOOK_MEMORY), "{fault}: the handler took memory");
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().collect();
    assert!(left.is_empty(), "{fault}: something was written, a dump perhaps: {left:?}");
    #[cfg(target_os = "linux")]
    not_kept(output.status);
    output
}

/// The fields of the one line a fault leaves: its kind, code, module and offset.
fn said(output: &Output) -> [String; 4] {
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.ends_with('\n'), "the line is not ended: {err}");
    let lines: Vec<_> = err.lines().filter(|line| !line.is_empty()).collect();
    let [line] = lines[..] else {
        panic!("one line was expected: {err}")
    };
    assert!(line.is_ascii() && !line.contains(MARK) && !line.contains(['/', '\\']), "{line}");
    let fields: Vec<_> = line.split(' ').collect();
    let ["kitokey-fault:", "1", kind, code, module, offset] = fields[..] else {
        panic!("not the form the shell reads: {line}")
    };
    [("kind=", kind), ("code=", code), ("module=", module), ("offset=", offset)].map(|(name, field)| {
        field
            .strip_prefix(name)
            .unwrap_or_else(|| panic!("no {name} in {line}"))
            .to_string()
    })
}

fn hex(field: &str) -> u64 {
    u64::from_str_radix(field.strip_prefix("0x").unwrap(), 16).unwrap()
}

/// This program's file, as a fault names it.
fn this() -> String {
    let file = std::env::current_exe().unwrap();
    file.file_name().unwrap().to_str().unwrap().to_string()
}

/// The system was given none of the memory to keep: neither a file nor a program of its own, systemd-coredump or Apport.
#[cfg(target_os = "linux")]
fn not_kept(status: ExitStatus) {
    assert!(
        !std::os::unix::process::ExitStatusExt::core_dumped(&status),
        "the system took the program's memory: {status}"
    );
}

#[cfg(unix)]
fn ended_by(status: ExitStatus) -> u64 {
    std::os::unix::process::ExitStatusExt::signal(&status).unwrap() as u64
}

#[test]
#[ignore = "faults: started by the tests of this file, in a process of its own"]
fn provoked() {
    let Ok(fault) = std::env::var(PROVOKED) else { return };
    fault::watch();
    match fault.as_str() {
        "memory" => fault_in(wrong_address),
        "abort" => fault_in(engine_aborts),
        "check" => fault_in(engine_checks),
        #[cfg(unix)]
        "uncaught" => fault_in(exception_uncaught),
        "thread" => std::thread::spawn(|| fault_in(wrong_address)).join().unwrap(),
        // Held where a system takes no dump of any program, too.
        #[cfg(target_os = "linux")]
        "none" => assert_eq!(unsafe { libc::prctl(libc::PR_GET_DUMPABLE) }, 0),
        #[cfg(not(target_os = "linux"))]
        "none" => {}
        #[cfg(target_os = "linux")]
        "overflow" => assert_ne!(deep(1), 0),
        other => panic!("no such fault: {other}"),
    }
}

/// Opens the line of the output stream that says where the function about to fault is.
const FAULTS_IN: &str = "faults-in: ";

/// Says where a function is, then faults in it. Said from here: macOS lists the modules of a program that is watched
/// alone, and the test's own is not, or the one it starts would be given its watch.
fn fault_in(function: unsafe fn()) {
    let (module, offset) = fault::place(function as *const () as usize).expect("this program's own module");
    println!("\n{FAULTS_IN}{offset:#x} {module}");
    assert_ne!(HARNESS.load(SeqCst), thread(), "a fault on the harness's thread is not watched");
    BROKEN.store(true, SeqCst);
    // SAFETY: none: it faults, in a process of its own.
    unsafe { function() }
}

/// Reads an address no program holds, as a C++ engine or a driver would.
#[inline(never)]
unsafe fn wrong_address() {
    let nowhere = std::hint::black_box(16 as *const u64);
    std::hint::black_box(unsafe { nowhere.read_volatile() });
}

/// Calls itself until its stack is full.
#[cfg(target_os = "linux")]
#[inline(never)]
fn deep(call: u64) -> u64 {
    let held = std::hint::black_box([call; 512]);
    if call == 0 {
        0
    } else {
        deep(call + 1) + held[(call % 512) as usize]
    }
}

/// Aborts as a C++ library does, by C's own `abort`.
#[inline(never)]
unsafe fn engine_aborts() {
    unsafe extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

/// Aborts as whisper.cpp does when a check of its own fails.
#[inline(never)]
unsafe fn engine_checks() {
    unsafe { whisper_rs::whisper_rs_sys::ggml_abort(c"zirconium-perroquet.cpp".as_ptr(), 1, c"zirconium-perroquet".as_ptr()) };
    // Not its last act: optimised, a last call takes its caller's place, and this function would not be met.
    std::hint::black_box(());
}

/// Ends as C++ does on an exception nobody caught.
#[cfg(unix)]
#[inline(never)]
unsafe fn exception_uncaught() {
    unsafe extern "C" {
        #[link_name = "_ZSt9terminatev"]
        fn terminate() -> !;
    }
    unsafe { terminate() }
}

/// An offset lies in the function of this program that was to fault, as the process said it.
fn within(output: &Output, offset: &str, fault: &str) {
    let out = String::from_utf8_lossy(&output.stdout);
    let place = out.lines().find_map(|line| line.strip_prefix(FAULTS_IN));
    let (start, module) = place.and_then(|place| place.split_once(' ')).expect("where it faults");
    assert_eq!(module, this());
    assert!(
        (hex(start)..hex(start) + 512).contains(&hex(offset)),
        "{fault}: {offset} is not in the function that faulted, which starts at {start}"
    );
}

#[test]
fn a_wrong_address_is_said_with_its_module_and_offset() {
    for fault in ["memory", "thread"] {
        let output = faulted(fault);
        let [kind, code, module, offset] = said(&output);
        assert_eq!((kind.as_str(), module), ("memory", this()), "{fault}");
        within(&output, &offset, fault);
        assert_ne!(hex(&code), 0);
        // It ends as it would have: by the system's signal, or by the exception's code.
        #[cfg(target_os = "linux")]
        assert_eq!((ended_by(output.status), hex(&code)), (libc::SIGSEGV as u64, libc::SIGSEGV as u64));
        #[cfg(target_os = "macos")]
        assert_eq!((ended_by(output.status), hex(&code)), (libc::SIGSEGV as u64, 1));
        #[cfg(windows)]
        assert_eq!(
            (output.status.code().unwrap() as u32 as u64, hex(&code)),
            (0xc000_0005, 0xc000_0005)
        );
    }
}

#[test]
fn an_abort_is_said_where_it_was_asked_not_in_the_systems_library() {
    let aborts = [
        "abort",
        "check",
        #[cfg(unix)]
        "uncaught",
    ];
    for fault in aborts {
        let output = faulted(fault);
        let [kind, _code, module, offset] = said(&output);
        assert_eq!((kind.as_str(), module), ("abort", this()), "{fault}");
        within(&output, &offset, fault);
        aborted(output.status);
    }
}

/// A full stack is a wrong address that Rust's own handler ends by an abort, after its own sentence: watched, it still
/// has its turn.
#[cfg(target_os = "linux")]
#[test]
fn a_full_stack_is_said_then_ends_as_rust_ends_it() {
    let output = faulted("overflow");
    let err = String::from_utf8_lossy(&output.stderr);
    let first = err.lines().find(|line| !line.is_empty()).unwrap_or_default();
    assert!(first.starts_with("kitokey-fault: 1 kind=memory code=0xb module="), "{err}");
    assert_eq!(err.matches("kitokey-fault:").count(), 1, "{err}");
    assert_eq!(ended_by(output.status), libc::SIGABRT as u64, "{err}");
}

/// How a program that aborts ends, watched or not.
fn aborted(status: ExitStatus) {
    #[cfg(unix)]
    assert_eq!(ended_by(status), libc::SIGABRT as u64);
    #[cfg(windows)]
    assert_eq!(status.code().unwrap() as u32, 0xc000_0409);
}

#[test]
fn a_program_that_ends_well_says_nothing() {
    let output = faulted("none");
    assert!(output.status.success() && output.stderr.is_empty(), "{output:?}");
}

/// A session with no sound, and a model whose header names a form of numbers whisper.cpp does not
/// know: ggml stops the program on it, by its own abort.
fn engine_stopped(folder: &Path) -> Command {
    let empty = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff";
    fs::write(folder.join("session.json"), r#"{"contract":"session-audio/v1"}"#).unwrap();
    fs::write(folder.join("me.wav"), empty).unwrap();
    fs::write(folder.join("others.wav"), empty).unwrap();
    let header = [0x6767_6d6c, 51865, 1500, 384, 6, 4, 448, 384, 6, 4, 80, 999];
    let model = folder.join("model.bin");
    fs::write(&model, header.map(i32::to_le_bytes).concat()).unwrap();
    let mut program = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"));
    program
        .arg(folder)
        .arg("--model")
        .arg(model)
        .env("KITOKEY_LOG_DIR", Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"));
    program
}

/// The program itself, its engine stopping on its own check: neither ggml's sentence, which names
/// the folder it was built in, nor the debugger ggml starts, nor the model's path.
#[test]
fn whisper_cpps_own_abort_is_said_by_the_program_in_one_line() {
    let folder = tempfile::Builder::new().prefix(MARK).tempdir().unwrap();
    let output = engine_stopped(folder.path()).output().unwrap();
    let [kind, _code, module, offset] = said(&output);
    let program = Path::new(env!("CARGO_BIN_EXE_kitokey-transcription"));
    assert_eq!(
        (kind.as_str(), module.as_str()),
        ("abort", program.file_name().unwrap().to_str().unwrap())
    );
    assert_ne!(hex(&offset), 0);
    assert!(output.stdout.is_empty(), "{output:?}");
    aborted(output.status);
    #[cfg(target_os = "linux")]
    not_kept(output.status);
}
