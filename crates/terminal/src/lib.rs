#![forbid(unsafe_code)]

mod command;
mod editor;
mod keys;
mod output;
mod plan;
mod session;
mod style;

use std::rc::Rc;

use browser::{Inbox, Task};
use explorer::Reply;

use keys::{Key, Keys};
use session::Session;

pub const DEFAULT_COMMAND: &str = "g++ -std=c++20 -O2
-Wall -Wextra -Wshadow
-DLOCAL -D_GLIBCXX_DEBUG
-fsanitize=address,undefined -g
main.cpp -o main";

pub trait Host {
    fn write(&self, text: &str);
    fn clear_screen(&self);
    fn columns(&self) -> usize;
    fn source(&self) -> String;
    fn file(&self, name: &str) -> Option<String>;
    fn file_names(&self) -> Vec<String>;
    fn allows_name(&self, name: &str) -> bool;
    fn is_code(&self, name: &str) -> bool;
    fn room_for(&self, name: &str) -> usize;
    fn set_file(&self, name: &str, text: &str);
    fn remove_file(&self, name: &str);
    fn open_file(&self, name: &str);
    fn compile_command(&self) -> String;
    fn ask(&self, compiler: &str, body: &str) -> impl Future<Output = Reply> + use<Self>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Event {
    Key(Key),
    CompileCommand,
    TestCommand,
    Clear,
    Stop,
    NewProblem,
}

#[derive(Debug)]
pub struct Shell {
    events: Rc<Inbox<Event>>,
    _session: Task,
}

impl Shell {
    pub fn start(host: impl Host + 'static, modifier_key: String) -> Self {
        let events = Rc::default();
        let session = Session::new(host, Rc::clone(&events), modifier_key);
        Self { events, _session: Task::start(session.run()) }
    }

    pub fn receive(&self, data: &str) {
        for key in Keys(data) {
            self.events.put(Event::Key(key));
        }
    }

    pub fn type_compile_command(&self) {
        self.events.put(Event::CompileCommand);
    }

    pub fn type_test_command(&self) {
        self.events.put(Event::TestCommand);
    }

    pub fn clear(&self) {
        self.events.put(Event::Clear);
    }

    pub fn stop(&self) {
        self.events.put(Event::Stop);
    }

    pub fn new_problem(&self) {
        self.events.put(Event::NewProblem);
    }
}
