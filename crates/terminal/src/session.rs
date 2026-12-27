use std::collections::{BTreeSet, VecDeque};
use std::convert::Infallible;
use std::fmt::Write;
use std::rc::Rc;

use common::files::{FIRST_INPUT, SOURCE, without_dot_slash};
use common::limits::{LIMITS, MB};
use common::number::{show_one_decimal, whole};
use common::text::{bytes, first_units, units};
use explorer::{Answer, Build, COMMANDS, GCC, Gcc, HOST, OUTPUT_CUT, SourceFile, compiler, on_codeforces, signal};
use source::{Standard, included};

use crate::Host;
use crate::command::{Command, Redirect, Step, When, parse};
use crate::editor::{Editor, Pressed};
use crate::keys::Key;
use crate::mailbox::{Event, Mailbox};
use crate::output::{FileOutput, Output};
use crate::plan::{Folder, plan};
use crate::style::{ERASE, FORGET_LINE, dim, ends_a_line, green, red};

type Status = i32;

const WORKED: Status = 0;
const FAILED: Status = 1;
const TIMED_OUT: Status = 124;
const NOT_ALLOWED: Status = 126;
const NOT_FOUND: Status = 127;
const INTERRUPTED: Status = 130;

const FEW_COMMANDS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Builtin {
    Cat,
    Cd,
    Clear,
    Code,
    Echo,
    Help,
    Ls,
    Rm,
    Time,
}

const BUILTINS: [(&str, Builtin); 9] = [
    ("cat", Builtin::Cat),
    ("cd", Builtin::Cd),
    ("clear", Builtin::Clear),
    ("code", Builtin::Code),
    ("echo", Builtin::Echo),
    ("help", Builtin::Help),
    ("ls", Builtin::Ls),
    ("rm", Builtin::Rm),
    ("time", Builtin::Time),
];

#[derive(Debug, PartialEq, Eq)]
enum Typed {
    Line(String),
    End,
    Stopped,
}

#[derive(Debug)]
struct Program {
    name: String,
    build: Rc<Build>,
}

struct Files<'a, H>(&'a H);

impl<H: Host> Folder for Files<'_, H> {
    fn has(&self, name: &str) -> bool {
        self.0.file_names().iter().any(|file| file == name)
    }

    fn is_code(&self, name: &str) -> bool {
        self.0.is_code(name)
    }

    fn allows(&self, name: &str) -> bool {
        self.0.allows_name(name)
    }
}

pub(crate) struct Session<H> {
    host: H,
    mailbox: Rc<Mailbox>,
    modifier_key: String,
    later: VecDeque<Event>,
    editor: Editor,
    echo: String,
    programs: Vec<Program>,
    problem: u32,
    questions: u32,
    last_run_ms: Option<u32>,
    is_at_line_start: bool,
}

impl<H: Host> Session<H> {
    pub(crate) fn new(host: H, mailbox: Rc<Mailbox>, modifier_key: String) -> Self {
        Self {
            host,
            mailbox,
            modifier_key,
            later: VecDeque::new(),
            editor: Editor::default(),
            echo: String::new(),
            programs: Vec::new(),
            problem: 0,
            questions: 0,
            last_run_ms: None,
            is_at_line_start: true,
        }
    }

    pub(crate) async fn run(mut self) -> Infallible {
        loop {
            let line = self.command_line().await;
            self.execute(&line).await;
        }
    }

    fn out(&mut self, text: &str) {
        if !text.is_empty() {
            self.host.write(text);
            self.is_at_line_start = ends_a_line(text);
        }
    }

    fn draw(&mut self, drawn: &str) {
        self.host.write(drawn);
        self.is_at_line_start = false;
    }

    fn start_a_line(&mut self) {
        if !self.is_at_line_start {
            self.out("\n");
        }
    }

    fn fail(&mut self, message: &str) -> Status {
        self.out(&format!("{message}\n"));
        FAILED
    }

    fn clear_screen(&mut self) {
        self.host.clear_screen();
        self.is_at_line_start = true;
    }

    fn forget_programs(&mut self) {
        self.programs.clear();
        self.problem += 1;
    }

    fn show_echo(&mut self) {
        let echo = std::mem::take(&mut self.echo);
        self.out(&echo);
    }

    fn show_line(&mut self) {
        if let Some(drawn) = self.editor.settle(self.host.columns()) {
            self.draw(&drawn);
        }
    }

    async fn next(&mut self, before_waiting: impl FnOnce(&mut Self)) -> Event {
        if let Some(event) = self.later.pop_front().or_else(|| self.mailbox.take()) {
            return event;
        }
        before_waiting(self);
        self.mailbox.next().await
    }

    fn open_prompt(&mut self) {
        self.start_a_line();
        let drawn = self.editor.open(self.host.columns());
        self.draw(&drawn);
    }

    fn redraw_prompt(&mut self) {
        let drawn = self.editor.redraw(self.host.columns());
        self.draw(&drawn);
    }

    async fn command_line(&mut self) -> String {
        self.open_prompt();
        loop {
            match self.next(Self::show_line).await {
                Event::Key(key) => match self.editor.press(key) {
                    Pressed::Edited => {}
                    Pressed::Submitted(line) => {
                        self.leave_prompt("\n");
                        return line;
                    }
                    Pressed::Interrupted => {
                        self.leave_prompt("^C\n");
                        self.open_prompt();
                    }
                    Pressed::AskedToClear => {
                        self.clear_screen();
                        self.redraw_prompt();
                    }
                    Pressed::AskedToComplete => self.complete(),
                },
                Event::CompileCommand => self.editor.replace(self.host.compile_command()),
                Event::TestCommand => {
                    let command = self.test_command();
                    self.editor.replace(command);
                }
                Event::Clear => {
                    self.clear_screen();
                    self.redraw_prompt();
                }
                Event::NewProblem => self.forget_programs(),
                Event::Stop | Event::Reply(..) => {}
            }
        }
    }

    fn leave_prompt(&mut self, then: &str) {
        let drawn = self.editor.leave(self.host.columns());
        self.draw(&drawn);
        self.out(then);
    }

    fn test_command(&self) -> String {
        let compile = self.host.compile_command();
        let test = format!("./{} < {FIRST_INPUT}", self.usual_program(&compile));
        let both = if compile.ends_with(&test) { compile.clone() } else { format!("{compile} && {test}") };
        let waiting = self.editor.text();
        if waiting == compile || waiting == both { both } else { test }
    }

    fn usual_program(&self, compile: &str) -> String {
        let files = Files(&self.host);
        let program = |step: Step| {
            let (name, words) = step.command.words.split_first()?;
            compiler(name)?;
            plan(name, words, &files).ok().filter(|plan| plan.source == SOURCE).map(|plan| plan.program)
        };
        parse(compile).ok().and_then(|steps| steps.into_iter().find_map(program)).unwrap_or_else(|| "main".into())
    }

    fn complete(&mut self) {
        let before = self.editor.before_cursor();
        let word = before.rsplit(common::text::is_space).next().unwrap_or_default();
        let head = common::text::trim_end(before.strip_suffix(word).unwrap_or_default());
        let is_first = head.is_empty() || head.ends_with("&&") || head.ends_with(';');
        let prefix = without_dot_slash(word).to_string();
        let choices = self.choices(prefix.len() < word.len(), is_first);
        let matches: BTreeSet<&str> =
            choices.iter().map(String::as_str).filter(|name| name.starts_with(&prefix)).collect();
        let (Some(&least), Some(&most)) = (matches.first(), matches.last()) else { return };
        let common: String = least.chars().zip(most.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a).collect();
        let missing = common.strip_prefix(&prefix).unwrap_or_default();
        let missing = if matches.len() == 1 { format!("{missing} ") } else { missing.into() };
        if missing.is_empty() {
            let list = matches.into_iter().collect::<Vec<_>>().join("  ");
            let drawn = self.editor.leave(self.host.columns());
            self.draw(&format!("{drawn}\n{list}\n"));
            self.redraw_prompt();
        } else {
            self.editor.insert(&missing);
        }
    }

    fn choices(&self, is_path: bool, is_first: bool) -> Vec<String> {
        let programs = self.programs.iter().map(|program| program.name.clone());
        if is_path {
            programs.collect()
        } else if is_first {
            let commands = COMMANDS.iter().map(|(name, _)| *name).chain(BUILTINS.iter().map(|(name, _)| *name));
            commands.map(String::from).chain(programs).collect()
        } else {
            self.names().into_iter().collect()
        }
    }

    fn names(&self) -> BTreeSet<String> {
        let files = self.host.file_names();
        let programs = self.programs.iter().map(|program| program.name.clone());
        files.into_iter().chain(programs).chain([SOURCE.into()]).collect()
    }

    async fn typed(&mut self, line: &mut String) -> Typed {
        loop {
            match self.next(Self::show_echo).await {
                Event::Key(Key::Text(text)) => {
                    self.echo.push_str(&text);
                    line.push_str(&text);
                }
                Event::Key(Key::Tab) => {
                    self.echo.push(' ');
                    line.push('\t');
                }
                Event::Key(Key::Enter) => {
                    self.echo.push('\n');
                    self.show_echo();
                    return Typed::Line(std::mem::take(line) + "\n");
                }
                Event::Key(Key::Backspace) => {
                    let cells = line.pop().map_or(0, char::len_utf16);
                    self.echo.push_str(&ERASE.repeat(cells));
                }
                Event::Key(Key::EraseBefore) => {
                    self.echo.push_str(&ERASE.repeat(units(line)));
                    line.clear();
                }
                Event::Key(Key::EndOfInput) if line.is_empty() => return Typed::End,
                Event::Key(Key::EndOfInput) => {
                    self.later.push_front(Event::Key(Key::EndOfInput));
                    self.later.push_front(Event::Key(Key::Enter));
                }
                Event::Key(Key::Interrupt) => {
                    if !line.is_empty() {
                        self.later.push_front(Event::Key(Key::Text(std::mem::take(line))));
                    }
                    return Typed::Stopped;
                }
                Event::Key(_) | Event::Reply(..) => {}
                Event::Clear => self.clear_screen(),
                Event::Stop => return Typed::Stopped,
                Event::NewProblem => {
                    self.forget_programs();
                    return Typed::Stopped;
                }
                command @ (Event::CompileCommand | Event::TestCommand) => {
                    self.later.push_front(command);
                    return Typed::Stopped;
                }
            }
        }
    }

    async fn typed_lines(&mut self, mut each: impl FnMut(&mut Self, &str)) -> Status {
        let mut line = String::new();
        loop {
            match self.typed(&mut line).await {
                Typed::Line(text) => each(self, &text),
                Typed::End => {
                    self.show_echo();
                    return WORKED;
                }
                Typed::Stopped => {
                    self.show_echo();
                    self.out("^C\n");
                    return INTERRUPTED;
                }
            }
        }
    }

    async fn execute(&mut self, line: &str) {
        self.editor.remember(line);
        let steps = match parse(line) {
            Ok(steps) => steps,
            Err(mistake) => {
                self.fail(&format!("skeletal: {mistake}"));
                return;
            }
        };
        let mut status = WORKED;
        for Step { when, command } in steps {
            if when == When::Always || status == WORKED {
                status = self.redirected(command).await;
            }
            if status == INTERRUPTED {
                return;
            }
        }
    }

    fn read_file(&self, name: &str) -> Option<String> {
        let name = without_dot_slash(name);
        if name == SOURCE { Some(self.host.source()) } else { self.host.file(name) }
    }

    fn has_file(&self, name: &str) -> bool {
        Files(&self.host).has(name)
    }

    fn has_room_for_one_more(&self) -> bool {
        self.host.file_names().len() < LIMITS.max_files as usize
    }

    async fn redirected(&mut self, command: Command) -> Status {
        let input = match &command.input {
            None => None,
            Some(name) => match self.read_file(name) {
                Some(text) => Some(text),
                None => return self.fail(&format!("skeletal: {name}: No such file or directory")),
            },
        };
        let mut output = match command.output {
            None => Output::Terminal { left: LIMITS.terminal_chars as usize, is_cut: false },
            Some(redirect) => match self.file_output(&redirect) {
                Ok(output) => Output::File(output),
                Err(message) => return self.fail(&message),
            },
        };
        let status = self.dispatch(&command.words, input, &mut output).await;
        if let Output::File(output) = output {
            self.close(output);
        }
        status
    }

    fn file_output(&mut self, redirect: &Redirect) -> Result<FileOutput, String> {
        let name = without_dot_slash(&redirect.file);
        if name == SOURCE {
            return Err(format!("skeletal: {SOURCE} is the editor's code and can't be written here"));
        }
        if !self.host.allows_name(name) {
            return Err(format!("skeletal: {}: can't create a file with that name", redirect.file));
        }
        if !self.has_file(name) && !self.has_room_for_one_more() {
            return Err(format!("skeletal: {name}: too many files (at most {}); rm some first", LIMITS.max_files));
        }
        let before = if redirect.appends { self.host.file(name).unwrap_or_default() } else { String::new() };
        let output = FileOutput::new(name, &before, self.host.room_for(name), self.problem);
        self.programs.retain(|program| program.name != name);
        self.host.set_file(name, &output.text);
        Ok(output)
    }

    fn print(&mut self, output: &mut Output, text: &str) {
        match output {
            Output::File(file) => file.add(text),
            Output::Terminal { is_cut: true, .. } => {}
            Output::Terminal { left, is_cut } => {
                let shown = first_units(text, *left);
                *left -= units(shown);
                *is_cut = shown.len() < text.len();
                self.out(shown);
                if *is_cut {
                    let most = bytes(LIMITS.terminal_chars.into());
                    let note = format!("[output cut off after {most} in the terminal; use > FILE to keep all of it]");
                    self.out(&format!("\n{}\n", dim(&note)));
                }
            }
        }
    }

    fn close(&mut self, output: FileOutput) {
        if output.problem != self.problem {
            return;
        }
        let FileOutput { name, text, room, is_cut, .. } = output;
        self.host.set_file(&name, &text);
        if is_cut {
            let why = if room < LIMITS.file_chars as usize {
                format!("files can hold {} in all", bytes(LIMITS.total_file_chars.into()))
            } else {
                format!("a file can hold {}", bytes(LIMITS.file_chars.into()))
            };
            #[expect(clippy::cast_precision_loss)]
            let size = show_one_decimal(room as f64 / f64::from(MB));
            self.out(&format!("{}\n", dim(&format!("[{name} was cut off at {size} MB: {why}]"))));
        }
    }

    async fn dispatch(&mut self, words: &[String], input: Option<String>, output: &mut Output) -> Status {
        let Some((name, words)) = words.split_first() else { return WORKED };
        if let Some(&(_, builtin)) = BUILTINS.iter().find(|(known, _)| known == name) {
            return self.builtin(builtin, words, input, output).await;
        }
        if let Some(gcc) = compiler(name) {
            return self.compile(gcc, name, words).await;
        }
        if let Some(program) = self.find_program(name) {
            return self.execute_program(&program, input, output).await;
        }
        self.not_found(name)
    }

    async fn builtin(
        &mut self,
        builtin: Builtin,
        words: &[String],
        input: Option<String>,
        output: &mut Output,
    ) -> Status {
        match builtin {
            Builtin::Cd => WORKED,
            Builtin::Clear => {
                self.clear_screen();
                WORKED
            }
            Builtin::Help => {
                let help = help(&self.host.compile_command(), &self.modifier_key);
                self.print(output, &help);
                WORKED
            }
            Builtin::Echo => {
                let (words, end) = match words.split_first() {
                    Some((first, rest)) if first == "-n" => (rest, ""),
                    _ => (words, "\n"),
                };
                self.print(output, &(words.join(" ") + end));
                WORKED
            }
            Builtin::Ls => {
                let list = self.list(matches!(output, Output::Terminal { .. }));
                self.print(output, &list);
                WORKED
            }
            Builtin::Cat => self.cat(words, input, output).await,
            Builtin::Rm => self.remove(words),
            Builtin::Code => self.open_files(words),
            Builtin::Time => self.time(words, input, output).await,
        }
    }

    fn list(&self, is_terminal: bool) -> String {
        let is_program = |name: &str| self.programs.iter().any(|program| program.name == name);
        let shown = |name: String| if is_terminal && is_program(&name) { green(&name) } else { name };
        let names: Vec<_> = self.names().into_iter().map(shown).collect();
        names.join(if is_terminal { "  " } else { "\n" }) + "\n"
    }

    async fn cat(&mut self, words: &[String], input: Option<String>, output: &mut Output) -> Status {
        if words.is_empty() {
            return match input {
                Some(text) => {
                    self.print(output, &text);
                    WORKED
                }
                None => self.typed_lines(|session, line| session.print(output, line)).await,
            };
        }
        let mut status = WORKED;
        for name in words {
            match self.read_file(name) {
                Some(text) => self.print(output, &text),
                None => status = self.fail(&format!("cat: {name}: No such file or directory")),
            }
        }
        status
    }

    fn remove(&mut self, words: &[String]) -> Status {
        let is_force = |word: &String| {
            let flags = word.strip_prefix('-').unwrap_or_default();
            flags
                .split_once('f')
                .is_some_and(|(before, _)| before.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        };
        let forces = words.iter().any(is_force);
        let mut status = WORKED;
        for word in words.iter().filter(|word| !word.starts_with('-')) {
            let name = without_dot_slash(word);
            if name == SOURCE {
                status = self.fail(&format!("rm: {SOURCE} is the editor's code and can't be removed"));
            } else if self.programs.iter().any(|program| program.name == name) {
                self.programs.retain(|program| program.name != name);
            } else if self.has_file(name) {
                self.host.remove_file(name);
            } else if !forces {
                status = self.fail(&format!("rm: cannot remove '{word}': No such file or directory"));
            }
        }
        status
    }

    fn open_files(&mut self, words: &[String]) -> Status {
        if words.is_empty() {
            return self.fail("code: name a file to open, like code in1");
        }
        let mut status = WORKED;
        for word in words {
            let name = without_dot_slash(word);
            let problem = if name == SOURCE {
                None
            } else if !self.host.allows_name(name) {
                Some(format!("code: {word}: can't create a file with that name"))
            } else if self.programs.iter().any(|program| program.name == name) {
                Some(format!("code: {word} is a compiled program, not a text file"))
            } else if self.has_file(name) {
                None
            } else if self.has_room_for_one_more() {
                self.host.set_file(name, "");
                None
            } else {
                Some(format!("code: {name}: too many files (at most {}); rm some first", LIMITS.max_files))
            };
            match problem {
                Some(problem) => status = self.fail(&problem),
                None => self.host.open_file(name),
            }
        }
        status
    }

    async fn time(&mut self, words: &[String], input: Option<String>, output: &mut Output) -> Status {
        if words.is_empty() {
            return WORKED;
        }
        self.last_run_ms = None;
        let started = self.host.now_ms();
        let status = Box::pin(self.dispatch(words, input, output)).await;
        if status != INTERRUPTED {
            let ms = self.last_run_ms.unwrap_or_else(|| whole(self.host.now_ms() - started));
            let hundredths = (ms + 5) / 10;
            let took =
                if ms < 1000 { format!("{ms} ms") } else { format!("{}.{:02} s", hundredths / 100, hundredths % 100) };
            self.start_a_line();
            self.out(&format!("{}\n", dim(&format!("real {took}"))));
        }
        status
    }

    fn find_program(&self, name: &str) -> Option<Rc<Build>> {
        let plain = without_dot_slash(name);
        let with_ending = format!("{plain}.exe");
        let without_ending = plain.strip_suffix(".exe").unwrap_or(plain);
        [plain, &with_ending, without_ending].iter().find_map(|name| {
            self.programs.iter().find(|program| program.name == **name).map(|program| Rc::clone(&program.build))
        })
    }

    fn not_found(&mut self, name: &str) -> Status {
        let plain = without_dot_slash(name);
        if plain == SOURCE || self.has_file(plain) {
            self.fail(&format!("skeletal: {name}: Permission denied"));
            return NOT_ALLOWED;
        }
        let compiled: Vec<_> = self.programs.iter().map(|program| format!("./{}", program.name)).collect();
        let is_path = name.starts_with("./");
        let hint = match compiled.as_slice() {
            [] if is_path => " (compile it first, with g++)".into(),
            [] if self.editor.remembered() < FEW_COMMANDS => " (type help to see the commands)".into(),
            [] => String::new(),
            [only] => format!(" (your compiled program is {only})"),
            several => format!(" (your compiled programs are {})", several.join(", ")),
        };
        self.fail(&if is_path {
            format!("skeletal: {name}: No such file or directory{hint}")
        } else {
            format!("{name}: command not found{hint}")
        });
        NOT_FOUND
    }

    async fn ask(&mut self, doing: &str, build: &Build, body: &str) -> Result<Answer, Status> {
        self.host.write(&dim(&format!("{doing} on {HOST}…")));
        self.questions += 1;
        let question = self.questions;
        self.host.ask(question, &build.compiler, body);
        let reply = loop {
            match self.mailbox.next().await {
                Event::Reply(answered, reply) if answered == question => break Some(reply),
                Event::Reply(..) => {}
                Event::Key(Key::Interrupt) | Event::Stop => break None,
                Event::NewProblem => {
                    self.forget_programs();
                    break None;
                }
                Event::Clear => self.clear_screen(),
                typed @ (Event::Key(_) | Event::CompileCommand | Event::TestCommand) => self.later.push_back(typed),
            }
        };
        self.host.write(FORGET_LINE);
        self.is_at_line_start = true;
        let Some(reply) = reply else {
            self.later.clear();
            self.host.cancel(question);
            self.fail("^C");
            return Err(INTERRUPTED);
        };
        reply.read(&build.name).map_err(|error| self.fail(&red(&format!("skeletal: {error}"))))
    }

    async fn compile(&mut self, gcc: Gcc, command: &str, words: &[String]) -> Status {
        let plan = match plan(command, words, &Files(&self.host)) {
            Ok(plan) => plan,
            Err(error) => return self.fail(&error),
        };
        let source = self.read_file(&plan.source).unwrap_or_default();
        let files = included(&source, |name| self.read_file(name));
        let files = files.into_iter().map(|(filename, contents)| SourceFile { filename, contents }).collect();
        let doing = format!("compiling {}", plan.source);
        let build = Build { compiler: gcc.id.into(), name: plan.source, source, args: plan.args, files };
        let answer = match self.ask(&doing, &build, &build.compile_request()).await {
            Ok(answer) => answer,
            Err(status) => return status,
        };
        self.out(&(answer.stdout + &answer.stderr));
        if answer.code != 0 {
            return FAILED;
        }
        if self.has_file(&plan.program) {
            self.host.remove_file(&plan.program);
        }
        let build = Rc::new(build);
        match self.programs.iter_mut().find(|program| program.name == plan.program) {
            Some(program) => program.build = build,
            None => self.programs.push(Program { name: plan.program, build }),
        }
        WORKED
    }

    async fn execute_program(&mut self, build: &Build, input: Option<String>, output: &mut Output) -> Status {
        let input = if let Some(input) = input {
            input
        } else {
            self.out(&format!("{}\n", dim("type the input, then press Ctrl+D to run")));
            let mut typed = String::new();
            if self.typed_lines(|_, line| typed.push_str(line)).await == INTERRUPTED {
                return INTERRUPTED;
            }
            typed
        };
        let answer = match self.ask("running", build, &build.run_request(&input)).await {
            Ok(answer) => answer,
            Err(status) => return status,
        };
        if !answer.ran {
            let said = answer.build.map_or_default(|build| build.stdout + &build.stderr);
            self.out(&(said + &answer.stderr));
            return FAILED;
        }
        self.print(output, &answer.stdout);
        self.out(&answer.stderr);
        self.last_run_ms = answer.ms;
        if answer.code != 0 || answer.truncated {
            self.start_a_line();
        }
        if answer.truncated {
            return self.fail(&dim(&format!("[{OUTPUT_CUT}]")));
        }
        if answer.timed_out {
            return TIMED_OUT;
        }
        if let Some(name) = signal(answer.code) {
            self.fail(&red(name));
        } else if answer.code != 0 {
            self.out(&format!("{}\n", dim(&format!("exit code {}", answer.code))));
        }
        answer.code
    }
}

fn help(compile_command: &str, modifier_key: &str) -> String {
    let codeforces = |standard| on_codeforces(standard).version;
    let mut text = String::new();
    let _ = writeln!(
        text,
        "Compile the editor's code (it is {SOURCE}) with your usual flags. {modifier_key}+Shift+B types this for you, and Settings changes it:
  {compile_command}
g++ is GCC {} on Compiler Explorer ({HOST}): your code and its input are sent there to compile and run.
Codeforces has other versions: g++-13 is its {} for C++20, and g++-14 its {} for C++23.
Run it, type the input, then press Ctrl+D to send it; Ctrl+C stops waiting:
  ./main
Keep a test in a file: click + beside {SOURCE} (or type code in1), paste the input there, then run on it:
  ./main < in1        ./main < in1 > out1
Other .cpp files compile the same way, such as a brute force: g++ brute.cpp -o brute
Also: ls, cat FILE, code FILE (opens it in the editor), echo TEXT > FILE, rm FILE, time ./main < in1, clear.
Join commands with && or ;. Ctrl+V pastes, Ctrl+C copies what you select.",
        GCC.version,
        codeforces(Standard::Cpp20),
        codeforces(Standard::Cpp23),
    );
    text
}
