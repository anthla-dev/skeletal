#![allow(clippy::unwrap_used)]

mod support;

use pipe::{Observer, PIPE_BYTES, Reader, Recorder, Side, TRANSCRIPT_BYTES, Writer, read_transcript};
use proptest::prelude::*;
use support::{DATA, Fake, GUEST, Memory, OUT, VECTORS, print};
use system::{Contents, Errno, Files, Halt, Plumbing, Setup, Stop};

type System = system::System<Fake, Memory>;

const STDERR: usize = 2 * GUEST;

fn setup() -> Setup {
    Setup { output_limit: 1000, keep_stdout: 1000, keep_stderr: STDERR, ..Setup::default() }
}

fn open(setup: Setup) -> (Fake, System) {
    let fake = Fake::new();
    (fake.clone(), System::new(fake, setup, Plumbing::default()))
}

fn with_files() -> (Fake, System) {
    let mut files = Files::new(1000);
    for (name, text) in [("input.txt", "1 2 3\n"), ("output.txt", ""), ("answer.txt", "6\n")] {
        files.put(name, text.as_bytes().to_vec());
    }
    open(Setup { files: Some(files), ..setup() })
}

fn refused<T>(error: Errno) -> Result<T, Halt> {
    Err(Halt::Refused(error))
}

fn read(fake: &Fake, system: &mut System, fd: u32, most: usize) -> Result<String, Halt> {
    let count = fake.vectors(&[(DATA, most)]);
    system.fd_read(fd, VECTORS, count, OUT)?;
    Ok(String::from_utf8(fake.get(DATA, fake.number(OUT) as usize)).unwrap())
}

const READ: u64 = 1 << 1;
const WRITE: u64 = 1 << 6;

fn open_file(fake: &Fake, system: &mut System, path: &str, how: u32, rights: u64, flags: u32) -> Result<u32, Halt> {
    fake.set(DATA, path.as_bytes());
    system.path_open(3, (DATA, u32::try_from(path.len()).unwrap()), how, rights, flags, OUT)?;
    Ok(fake.number(OUT))
}

#[test]
fn a_program_gets_its_name_and_arguments() {
    let (fake, system) = open(Setup { args: ["main", "input.txt", "é"].map(String::from).into(), ..setup() });
    system.args_sizes_get(OUT, OUT + 4).unwrap();
    assert_eq!((fake.number(OUT), fake.number(OUT + 4)), (3, 5 + 10 + 3));
    system.args_get(VECTORS, DATA).unwrap();
    assert_eq!(fake.get(DATA, 18), "main\0input.txt\0é\0".as_bytes());
    assert_eq!([0, 4, 8].map(|at| fake.number(VECTORS + at) - DATA), [0, 5, 15]);
    system.environ_sizes_get(OUT, OUT + 4).unwrap();
    assert_eq!((fake.number(OUT), fake.number(OUT + 4)), (0, 0));
}

#[test]
fn input_is_read_into_several_buffers_until_it_ends_and_can_be_read_again() {
    let (fake, mut system) = open(Setup { input: b"hello world".to_vec(), ..setup() });
    let count = fake.vectors(&[(DATA, 0), (DATA + 100, 4), (DATA + 200, 100), (DATA + 300, 5)]);
    system.fd_read(0, VECTORS, count, OUT).unwrap();
    assert_eq!(fake.number(OUT), 11);
    assert_eq!((fake.get(DATA + 100, 4), fake.get(DATA + 200, 7)), (b"hell".to_vec(), b"o world".to_vec()));
    assert_eq!(read(&fake, &mut system, 0, 10).unwrap(), "");
    system.fd_seek(0, -5, 2, OUT).unwrap();
    assert_eq!(fake.long(OUT), 6);
    assert_eq!(read(&fake, &mut system, 0, 10).unwrap(), "world");
    system.fd_seek(0, -11, 1, OUT).unwrap();
    system.fd_tell(0, OUT).unwrap();
    assert_eq!(fake.long(OUT), 0);
    assert_eq!(system.fd_seek(0, -1, 0, OUT), refused(Errno::Invalid));
    assert_eq!(system.fd_seek(0, 0, 9, OUT), refused(Errno::Invalid));
    assert_eq!(print(&fake, &mut system, 0, "x"), refused(Errno::BadDescriptor));
    system.fd_pread(0, VECTORS, 1, 4, OUT).unwrap();
}

#[test]
fn too_much_output_stops_the_program_and_is_the_reason_it_ended() {
    let (fake, mut system) = open(Setup { output_limit: 6, keep_stdout: 2, ..setup() });
    print(&fake, &mut system, 1, "abc").unwrap();
    print(&fake, &mut system, 1, "def").unwrap();
    assert_eq!(print(&fake, &mut system, 1, "g"), Err(Halt::Stopped));
    assert_eq!(system.proc_exit(3), Halt::Stopped);
    assert_eq!(system.close(), Some(Stop::OutputLimit));
    assert_eq!((system.stdout(), system.stdout_bytes()), (b"ab".as_slice(), 7));
}

#[test]
fn a_program_ends_by_itself_with_a_code_or_by_a_signal() {
    let ends = |stop: &dyn Fn(&mut System)| {
        let (_, mut system) = open(setup());
        stop(&mut system);
        system.close()
    };
    assert_eq!(ends(&|_| {}), None);
    assert_eq!(ends(&|system| assert_eq!(system.proc_exit(3), Halt::Stopped)), Some(Stop::Exit(3)));
    assert_eq!(ends(&|system| assert_eq!(system.proc_raise(6), Err(Halt::Stopped))), Some(Stop::Raised(6)));
}

#[test]
fn the_end_of_standard_error_stays_even_after_one_huge_write() {
    let (fake, mut system) = open(setup());
    print(&fake, &mut system, 2, "first ").unwrap();
    let count = fake.vectors(&[(0, GUEST), (0, GUEST), (0, GUEST)]);
    fake.set(0, b"");
    system.fd_write(2, VECTORS, count, OUT).unwrap();
    print(&fake, &mut system, 2, "last").unwrap();
    let stderr = system.stderr();
    assert_eq!((stderr.len(), &stderr[stderr.len() - 4..]), (STDERR, b"last".as_slice()));
}

#[test]
fn a_checker_finds_its_files_and_can_write_its_own() {
    let (fake, mut system) = with_files();
    system.fd_prestat_get(3, OUT).unwrap();
    assert_eq!((fake.number(OUT), fake.number(OUT + 4)), (0, 1));
    system.fd_prestat_dir_name(3, DATA, 1).unwrap();
    assert_eq!(fake.get(DATA, 1), b".");
    assert_eq!(system.fd_prestat_get(4, OUT), refused(Errno::BadDescriptor));
    assert_eq!(system.fd_prestat_dir_name(3, DATA, 0), refused(Errno::NameTooLong));

    let input = open_file(&fake, &mut system, "input.txt", 0, READ, 0).unwrap();
    assert_eq!((input, read(&fake, &mut system, input, 99).unwrap()), (4, "1 2 3\n".into()));
    assert_eq!(print(&fake, &mut system, input, "x"), refused(Errno::BadDescriptor));
    assert_eq!(system.fd_filestat_set_size(input, 0), refused(Errno::Invalid));

    let output = open_file(&fake, &mut system, "log.txt", 1, WRITE, 0).unwrap();
    print(&fake, &mut system, output, "one two").unwrap();
    system.fd_seek(output, 4, 0, OUT).unwrap();
    print(&fake, &mut system, output, "TWO!").unwrap();
    assert_eq!(read(&fake, &mut system, output, 9), refused(Errno::BadDescriptor));
    system.fd_close(output).unwrap();
    assert_eq!(system.fd_close(output), refused(Errno::BadDescriptor));

    let appended = open_file(&fake, &mut system, "./log.txt", 0, READ | WRITE, 1).unwrap();
    assert_eq!(appended, output);
    print(&fake, &mut system, appended, "...").unwrap();
    system.fd_seek(appended, 0, 0, OUT).unwrap();
    assert_eq!(read(&fake, &mut system, appended, 99).unwrap(), "one TWO!...");
    system.fd_fdstat_get(appended, OUT).unwrap();
    assert_eq!((fake.get(OUT, 1), fake.get(OUT + 2, 1)), (vec![4], vec![1]));
    assert_eq!(fake.long(OUT + 8) & (READ | WRITE), READ | WRITE);

    assert_eq!(open_file(&fake, &mut system, "none", 0, READ, 0), refused(Errno::NotFound));
    assert_eq!(open_file(&fake, &mut system, ".", 0, WRITE, 0), refused(Errno::IsDirectory));
    assert_eq!(open_file(&fake, &mut system, "../x", 0, READ, 0), refused(Errno::NotCapable));
}

#[test]
fn a_status_has_every_field_where_c_looks_for_it() {
    let (fake, system) = with_files();
    fake.set(DATA, b"input.txt");
    system.path_filestat_get(3, DATA, 9, OUT).unwrap();
    assert_eq!((fake.get(OUT + 16, 1), fake.long(OUT + 24), fake.long(OUT + 32)), (vec![4], 1, 6));
    system.fd_filestat_get(3, OUT).unwrap();
    assert_eq!(fake.get(OUT + 16, 1), [3]);
    system.fd_fdstat_get(1, OUT).unwrap();
    assert_eq!((fake.get(OUT, 1), fake.long(OUT + 8)), (vec![4], WRITE));
}

#[test]
fn a_directory_is_listed_in_parts_when_the_buffer_is_small() {
    let (fake, system) = with_files();
    let mut names = Vec::new();
    let mut next = 0;
    loop {
        system.fd_readdir(3, DATA, 40, next, OUT).unwrap();
        let used = fake.number(OUT);
        let length = fake.number(DATA + 16);
        if used < 24 || used < 24 + length {
            assert!(used < 40);
            break;
        }
        names.push(String::from_utf8(fake.get(DATA + 24, length as usize)).unwrap());
        next = fake.long(DATA);
    }
    assert_eq!(names, [".", "..", "answer.txt", "input.txt", "output.txt"]);
}

#[test]
fn files_lie_in_folders_and_what_a_program_wrote_can_be_taken_out() {
    let mut files = Files::new(1000);
    files.put("lib/a.h", b"int a;".to_vec());
    files.put("lib/deep/b.h", b"int b;".to_vec());
    files.put("lib/a.h", b"int c;".to_vec());
    let (fake, mut system) = open(Setup { files: Some(files.clone()), ..setup() });
    let header = open_file(&fake, &mut system, "lib/deep/../a.h", 0, READ, 0).unwrap();
    assert_eq!(read(&fake, &mut system, header, 99).unwrap(), "int c;");
    let made = open_file(&fake, &mut system, "lib/made.o", 1, WRITE, 0).unwrap();
    print(&fake, &mut system, made, "code").unwrap();
    let after = system.into_files();
    assert_eq!(
        (after.get("lib/made.o"), after.get("lib/deep/b.h")),
        (Some(b"code".as_slice()), Some(b"int b;".as_slice()))
    );
    assert_eq!((after.get("lib"), after.get("none"), files.get("lib/made.o")), (None, None, None));
}

#[test]
fn files_share_their_bytes_until_one_of_them_changes() {
    let whole = Contents::from(b"one two three".to_vec());
    let mut files = Files::new(1000);
    files.put("whole", whole.clone());
    files.put("two", whole.part(4..7));
    files.put("beyond", whole.part(9..99));
    let (fake, mut system) = open(Setup { files: Some(files.clone()), ..setup() });
    let two = open_file(&fake, &mut system, "two", 0, READ | WRITE, 0).unwrap();
    assert_eq!(read(&fake, &mut system, two, 99).unwrap(), "two");
    print(&fake, &mut system, two, "!").unwrap();
    let after = system.into_files();
    assert_eq!(
        ["whole", "two", "beyond"].map(|name| after.get(name).unwrap()),
        [b"one two three".as_slice(), b"two!", b""]
    );
    assert_eq!(files.get("two").unwrap(), b"two");
}

#[test]
fn a_file_can_take_the_place_of_standard_input_as_freopen_does() {
    let (fake, mut system) = with_files();
    let input = open_file(&fake, &mut system, "answer.txt", 0, READ, 0).unwrap();
    system.fd_renumber(input, 0).unwrap();
    assert_eq!(read(&fake, &mut system, 0, 9).unwrap(), "6\n");
    assert_eq!(system.fd_check(input), refused(Errno::BadDescriptor));
    system.fd_renumber(0, 0).unwrap();
    assert_eq!(system.fd_renumber(0, 9), refused(Errno::BadDescriptor));
}

#[test]
fn addresses_outside_of_memory_are_refused_and_nothing_is_printed() {
    let (fake, mut system) = open(Setup { input: b"12".to_vec(), ..setup() });
    let count = fake.vectors(&[(u32::try_from(GUEST).unwrap() - 1, 5)]);
    assert_eq!(system.fd_write(1, VECTORS, count, OUT), refused(Errno::Fault));
    assert_eq!(system.fd_read(0, VECTORS, count, OUT), refused(Errno::Fault));
    assert_eq!(system.fd_write(2, u32::MAX - 3, 1, OUT), refused(Errno::Fault));
    assert_eq!(system.clock_time_get(1, u32::MAX - 100), refused(Errno::Fault));
    assert_eq!(system.stdout(), b"");
    print(&fake, &mut system, 1, "fine").unwrap();
    assert_eq!(system.stdout(), b"fine");
}

fn subscribe(fake: &Fake, number: u32, kind: u8, id: u32, timeout: u64, absolute: bool) {
    let at = DATA + 48 * number;
    fake.set(at, &[0; 48]);
    fake.set(at, &u64::from(number + 10).to_le_bytes());
    fake.set(at + 8, &[kind]);
    fake.set(at + 16, &id.to_le_bytes());
    fake.set(at + 24, &timeout.to_le_bytes());
    fake.set(at + 40, &u16::from(absolute).to_le_bytes());
}

#[test]
fn sleeping_lasts_as_long_as_asked_and_reading_wins_over_it() {
    let (fake, system) = open(setup());
    let events = 1024;
    subscribe(&fake, 0, 0, 1, 5_000_000, false);
    subscribe(&fake, 1, 0, 0, 1_700_000_000_003_000_000, true);
    system.poll_oneoff(DATA, events, 2, OUT).unwrap();
    assert_eq!((fake.number(OUT), fake.long(events), fake.now_ms()), (1, 11, 3.0));
    subscribe(&fake, 1, 1, 0, 0, false);
    subscribe(&fake, 2, 2, 77, 0, false);
    system.poll_oneoff(DATA, events, 3, OUT).unwrap();
    assert_eq!((fake.number(OUT), fake.long(events), fake.long(events + 32)), (2, 11, 12));
    assert_eq!((fake.get(events + 10, 1), fake.get(events + 40, 1)), (vec![1], vec![8]));
    assert_eq!(system.poll_oneoff(DATA, events, 0, OUT), refused(Errno::Invalid));
}

#[test]
fn clocks_and_random_numbers_come_from_the_machine() {
    let (fake, system) = open(setup());
    system.clock_time_get(1, OUT).unwrap();
    assert_eq!(fake.long(OUT), 1_000_000);
    system.clock_time_get(0, OUT).unwrap();
    assert_eq!(fake.long(OUT), 1_700_000_000_001_000_000);
    assert_eq!(system.clock_time_get(9, OUT), refused(Errno::Invalid));
    system.random_get(DATA, 5000).unwrap();
    assert_eq!(fake.get(DATA, 5001), [vec![7; 5000], vec![0]].concat());
}

#[test]
fn an_interactive_program_talks_through_pipes_and_leaves_a_transcript() {
    let (there, back) = (Memory::new(PIPE_BYTES), Memory::new(PIPE_BYTES));
    let log = Memory::new(TRANSCRIPT_BYTES);
    let fake = Fake::new();
    let plumbing = Plumbing {
        stdin: Some(Reader::new(back.clone())),
        stdout: Some(Writer::new(there.clone())),
        recorder: Some(Recorder::new(log.clone(), Side::Program)),
    };
    let mut system = System::new(fake.clone(), setup(), plumbing);
    let (mut hears, mut answers) = (Reader::new(there.clone()), Writer::new(back));
    print(&fake, &mut system, 1, "? 5\n").unwrap();
    let mut question = [0; 9];
    assert_eq!((hears.read(&mut question), &question[..4]), (4, b"? 5\n".as_slice()));
    answers.write(b">\n").unwrap();
    let count = fake.vectors(&[(DATA, 1), (DATA + 10, 1), (DATA + 20, 9)]);
    system.fd_read(0, VECTORS, count, OUT).unwrap();
    assert_eq!((fake.number(OUT), fake.get(DATA, 1), fake.get(DATA + 10, 1)), (2, b">".to_vec(), b"\n".to_vec()));
    assert_eq!(system.fd_seek(0, 0, 1, OUT), refused(Errno::CannotSeek));
    system.close();
    assert_eq!(hears.read(&mut question), 0);
    assert_eq!(answers.write(b"x"), Err(pipe::ReaderGone));
    assert_eq!((system.stdout(), read_transcript(&log).turns[0].text.as_str()), (b"? 5\n".as_slice(), "? 5\n"));
}

#[test]
fn printing_to_someone_who_has_left_is_an_error_and_not_a_wait() {
    let there = Memory::new(PIPE_BYTES);
    let fake = Fake::new();
    let plumbing = Plumbing { stdin: None, stdout: Some(Writer::new(there.clone())), recorder: None };
    let mut system = System::new(fake.clone(), setup(), plumbing);
    Observer::new(there).close_reader();
    assert_eq!(print(&fake, &mut system, 1, "hello"), refused(Errno::BrokenPipe));
}

proptest! {
    #[test]
    fn no_call_with_any_arguments_crashes_the_system(
        calls in prop::collection::vec((0..24_u8, any::<[u32; 4]>(), any::<bool>()), 1..40), noise in prop::collection::vec(any::<u8>(), 300)
    ) {
        let (fake, mut system) = with_files();
        fake.set(0, &noise);
        for (call, numbers, small) in calls {
            let [a, b, c, d] = if small { numbers.map(|number| number % 300) } else { numbers };
            let fd = a % 6;
            let _ = match call {
                0 => system.fd_read(fd, b, c, d),
                1 => system.fd_write(fd, b, c, d),
                2 => system.fd_seek(fd, i64::from(b.cast_signed()), c % 4, d),
                3 => system.fd_pread(fd, b, c, d.into(), a),
                4 => system.fd_pwrite(fd, b, c, d.into(), a),
                5 => system.fd_close(fd),
                6 => system.fd_renumber(fd, b % 6),
                7 => system.fd_readdir(fd, b, c, d.into(), a),
                8 => system.path_open(fd, (b, c % 20), d, u64::from(a) << 1, d, a),
                9 => system.path_filestat_get(fd, b, c % 20, d),
                10 => system.path_create_directory(fd, b, c % 20),
                11 => system.path_remove_directory(fd, b, c % 20),
                12 => system.path_unlink_file(fd, b, c % 20),
                13 => system.path_rename(fd, (b, c % 20), 3, (d, a % 20)),
                14 => system.path_link(fd, (b, c % 20), 3, (d, a % 20)),
                15 => system.fd_filestat_set_size(fd, b.into()),
                16 => system.fd_allocate(fd, b.into(), c.into()),
                17 => system.fd_fdstat_set_flags(fd, b),
                18 => system.fd_fdstat_get(fd, b).and_then(|()| system.fd_filestat_get(fd, c)),
                19 => system.args_get(a, b).and_then(|()| system.args_sizes_get(c, d)),
                20 => system.random_get(a, b % 9000),
                21 => system.clock_time_get(a % 6, b).and_then(|()| system.clock_res_get(a % 6, c)),
                22 => system.fd_tell(fd, b),
                _ => system.fd_prestat_get(fd, b).and_then(|()| system.fd_prestat_dir_name(fd, c, d)),
            };
        }
        system.close();
    }
}
