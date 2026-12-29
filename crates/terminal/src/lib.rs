#![forbid(unsafe_code)]

mod command;
mod editor;
mod keys;
mod mailbox;
mod output;
mod plan;
mod session;
mod style;

use std::cell::RefCell;
use std::convert::Infallible;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Waker};

use explorer::Reply;

use keys::Keys;
use mailbox::{Event, Mailbox};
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
    fn now_ms(&self) -> f64;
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
    fn ask(&self, question: u32, compiler: &str, body: &str);
    fn cancel(&self, question: u32);
}

type Task = Pin<Box<dyn Future<Output = Infallible>>>;

pub struct Shell {
    mailbox: Rc<Mailbox>,
    task: RefCell<Option<Task>>,
}

impl Shell {
    pub fn start(host: impl Host + 'static, modifier_key: String) -> Self {
        let mailbox = Rc::new(Mailbox::default());
        let session = Session::new(host, Rc::clone(&mailbox), modifier_key);
        let shell = Self { mailbox, task: RefCell::new(Some(Box::pin(session.run()))) };
        shell.go_on();
        shell
    }

    pub fn receive(&self, data: &str) {
        self.mailbox.put(Keys(data).map(Event::Key));
        self.go_on();
    }

    pub fn type_compile_command(&self) {
        self.tell(Event::CompileCommand);
    }

    pub fn type_test_command(&self) {
        self.tell(Event::TestCommand);
    }

    pub fn clear(&self) {
        self.tell(Event::Clear);
    }

    pub fn stop(&self) {
        self.tell(Event::Stop);
    }

    pub fn new_problem(&self) {
        self.tell(Event::NewProblem);
    }

    pub fn answer(&self, question: u32, reply: Reply) {
        self.tell(Event::Reply(question, reply));
    }

    fn tell(&self, event: Event) {
        self.mailbox.put([event]);
        self.go_on();
    }

    fn go_on(&self) {
        let Some(mut task) = self.task.take() else { return };
        let mut context = Context::from_waker(Waker::noop());
        while self.mailbox.has_news() {
            let _ = task.as_mut().poll(&mut context);
        }
        self.task.replace(Some(task));
    }
}
