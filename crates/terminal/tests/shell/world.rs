use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use browser::News;
use browser::stand_in::settle;
use common::limits::LIMITS;
use explorer::Reply;
use serde_json::{Value, json};
use terminal::{Host, Shell};

use crate::screen::Screen;

pub(crate) const COMPILE: &str = "g++ main.cpp -o main -Wall";
pub(crate) const NO_FILES: [String; 0] = [];

type Program = Box<dyn Fn(&str) -> Value>;

pub(crate) struct Asked {
    pub(crate) compiler: String,
    pub(crate) body: Value,
    is_over: Rc<Cell<bool>>,
}

impl Asked {
    pub(crate) fn is_waiting(&self) -> bool {
        !self.is_over.get()
    }

    pub(crate) fn input(&self) -> &str {
        self.body["options"]["executeParameters"]["stdin"].as_str().unwrap()
    }
}

struct Ends(Rc<Cell<bool>>);

impl Drop for Ends {
    fn drop(&mut self) {
        self.0.set(true);
    }
}

pub(crate) struct World {
    pub(crate) screen: RefCell<Screen>,
    pub(crate) source: RefCell<String>,
    pub(crate) files: RefCell<BTreeMap<String, String>>,
    pub(crate) opened: RefCell<Vec<String>>,
    pub(crate) compile_command: RefCell<String>,
    pub(crate) most_chars: Cell<usize>,
    pub(crate) asked: RefCell<Vec<Asked>>,
    pub(crate) is_held: Cell<bool>,
    pub(crate) is_offline: Cell<bool>,
    pub(crate) types_when_a_file_opens: Cell<&'static str>,
    answers: News,
    programs: RefCell<Vec<(&'static str, Program)>>,
    shell: RefCell<Weak<Shell>>,
}

pub(crate) fn lines(text: &str) -> Value {
    text.lines().map(|line| json!({ "text": line })).collect()
}

pub(crate) fn ran(stdout: &str) -> Value {
    json!({ "code": 0, "didExecute": true, "execTime": 12, "stdout": lines(stdout) })
}

impl World {
    fn reply(&self, body: &Value) -> Reply {
        if self.is_offline.get() {
            return Reply::Unreachable;
        }
        let source = body["source"].as_str().unwrap();
        let answer = if body["options"]["compilerOptions"]["executorRequest"] == json!(true) {
            let input = body["options"]["executeParameters"]["stdin"].as_str().unwrap();
            let programs = self.programs.borrow();
            let program = programs.iter().rev().find(|(name, _)| source.contains(name));
            program.map_or_else(|| ran(&input.to_uppercase()), |(_, act)| act(input))
        } else if source.contains("broken") {
            json!({ "code": 1, "stderr": lines("<source>:1:1: error: expected ';'") })
        } else {
            json!({ "code": 0 })
        };
        Reply::Answered(answer.to_string())
    }
}

#[derive(Clone)]
struct Fake(Rc<World>);

impl Host for Fake {
    fn write(&self, text: &str) {
        self.0.screen.borrow_mut().write(text);
    }

    fn clear_screen(&self) {
        self.0.screen.borrow_mut().clear();
    }

    fn columns(&self) -> usize {
        500
    }

    fn source(&self) -> String {
        self.0.source.borrow().clone()
    }

    fn file(&self, name: &str) -> Option<String> {
        self.0.files.borrow().get(name).cloned()
    }

    fn file_names(&self) -> Vec<String> {
        self.0.files.borrow().keys().cloned().collect()
    }

    fn allows_name(&self, name: &str) -> bool {
        !name.contains('/')
    }

    fn is_code(&self, name: &str) -> bool {
        name.split_once('.').is_some_and(|(_, ending)| ending == "cpp")
    }

    fn room_for(&self, _: &str) -> usize {
        self.0.most_chars.get()
    }

    fn set_file(&self, name: &str, text: &str) {
        self.0.files.borrow_mut().insert(name.into(), text.into());
    }

    fn remove_file(&self, name: &str) {
        self.0.files.borrow_mut().remove(name);
    }

    fn open_file(&self, name: &str) {
        self.0.opened.borrow_mut().push(name.into());
        self.0.shell.borrow().upgrade().unwrap().receive(self.0.types_when_a_file_opens.get());
    }

    fn compile_command(&self) -> String {
        self.0.compile_command.borrow().clone()
    }

    fn ask(&self, compiler: &str, body: &str) -> impl Future<Output = Reply> + use<> {
        let body: Value = serde_json::from_str(body).unwrap();
        let ends = Ends(Rc::default());
        let asked = Asked { compiler: compiler.into(), body: body.clone(), is_over: Rc::clone(&ends.0) };
        self.0.asked.borrow_mut().push(asked);
        let world = Rc::clone(&self.0);
        async move {
            let _ends = ends;
            if world.is_held.get() {
                world.answers.after(world.answers.count()).await;
            }
            world.reply(&body)
        }
    }
}

pub(crate) struct Terminal {
    pub(crate) world: Rc<World>,
    pub(crate) shell: Rc<Shell>,
}

impl Terminal {
    pub(crate) fn open(files: &[(&str, &str)]) -> Self {
        let world = Rc::new(World {
            screen: RefCell::default(),
            source: RefCell::new("int main() {}\n".into()),
            files: RefCell::new(files.iter().map(|&(name, text)| (name.into(), text.into())).collect()),
            opened: RefCell::default(),
            compile_command: RefCell::new(COMPILE.into()),
            most_chars: Cell::new(LIMITS.file_chars as usize),
            asked: RefCell::default(),
            is_held: Cell::default(),
            is_offline: Cell::default(),
            types_when_a_file_opens: Cell::default(),
            answers: News::default(),
            programs: RefCell::default(),
            shell: RefCell::default(),
        });
        let shell = Rc::new(Shell::start(Fake(Rc::clone(&world)), "Ctrl".into()));
        *world.shell.borrow_mut() = Rc::downgrade(&shell);
        settle();
        Self { world, shell }
    }

    pub(crate) fn with_program(files: &[(&str, &str)]) -> Self {
        let terminal = Self::open(files);
        terminal.run("g++ main.cpp -o main");
        terminal
    }

    pub(crate) fn code(&self, source: &str) {
        *self.world.source.borrow_mut() = source.into();
    }

    pub(crate) fn when(&self, source_has: &'static str, act: impl Fn(&str) -> Value + 'static) {
        self.world.programs.borrow_mut().push((source_has, Box::new(act)));
    }

    pub(crate) fn hold(&self) {
        self.world.is_held.set(true);
    }

    pub(crate) fn answer(&self) {
        self.world.answers.tell();
        settle();
    }

    pub(crate) fn keys(&self, keys: &str) {
        self.shell.receive(keys);
        settle();
    }

    pub(crate) fn types_compile_command(&self) {
        self.shell.type_compile_command();
        settle();
    }

    pub(crate) fn types_test_command(&self) {
        self.shell.type_test_command();
        settle();
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        self.world.screen.borrow().lines()
    }

    pub(crate) fn last(&self, count: usize) -> Vec<String> {
        let lines = self.lines();
        lines[lines.len() - count..].to_vec()
    }

    pub(crate) fn line(&self) -> String {
        self.lines().pop().unwrap()
    }

    pub(crate) fn column(&self) -> usize {
        self.world.screen.borrow().column()
    }

    pub(crate) fn run(&self, line: &str) -> Vec<String> {
        let before = self.lines().len();
        self.keys(&format!("{line}\r"));
        self.lines().split_off(before)
    }

    pub(crate) fn file(&self, name: &str) -> String {
        self.world.files.borrow()[name].clone()
    }

    pub(crate) fn file_names(&self) -> Vec<String> {
        self.world.files.borrow().keys().cloned().collect()
    }

    pub(crate) fn asked(&self) -> usize {
        self.world.asked.borrow().len()
    }

    pub(crate) fn compilers(&self) -> Vec<String> {
        self.world.asked.borrow().iter().map(|asked| asked.compiler.clone()).collect()
    }

    pub(crate) fn body(&self, question: usize) -> Value {
        self.world.asked.borrow()[question].body.clone()
    }

    pub(crate) fn last_input(&self) -> String {
        self.world.asked.borrow().last().unwrap().input().into()
    }

    pub(crate) fn is_waiting(&self) -> bool {
        self.world.asked.borrow().last().is_some_and(Asked::is_waiting)
    }
}
