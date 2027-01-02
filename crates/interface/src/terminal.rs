use std::rc::Rc;

use browser::{Node, Screen, Task, Text};
use explorer::Reply;
use problem::{Tab, is_cpp, is_file_name};
use services::ask_explorer;
use terminal::{Host, Shell};
use view::Link;

use crate::App;
use crate::layout::Panel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wish {
    Look,
    Compile,
    Test,
}

#[derive(Debug)]
struct Running {
    screen: Rc<Screen>,
    shell: Shell,
    font_size: u32,
}

#[derive(Debug)]
pub(crate) struct Terminal {
    pub(crate) host: Node,
    pub(crate) wish: Option<Wish>,
    starting: Option<Task>,
    running: Option<Running>,
}

impl Default for Terminal {
    fn default() -> Self {
        let host = Node::element("div");
        host.set("class", "terminal-host");
        Self { host, wish: None, starting: None, running: None }
    }
}

impl Terminal {
    pub(crate) fn start_new_problem(&self) {
        if let Some(running) = &self.running {
            running.shell.new_problem();
        }
    }

    pub(crate) fn stop(&self) {
        if let Some(running) = &self.running {
            running.shell.stop();
        }
    }

    pub(crate) fn clear(&self) {
        if let Some(running) = &self.running {
            running.shell.clear();
            running.screen.focus();
        }
    }
}

struct Page {
    link: Link<App>,
    screen: Rc<Screen>,
}

impl Page {
    fn read<T: Default>(&self, read: impl FnOnce(&App) -> T) -> T {
        self.link.read(read).unwrap_or_default()
    }
}

impl Host for Page {
    fn write(&self, text: &str) {
        self.screen.write(text);
    }

    fn clear_screen(&self) {
        self.screen.clear();
    }

    fn columns(&self) -> usize {
        self.screen.columns()
    }

    fn source(&self) -> String {
        self.read(|app| app.problem().source.read())
    }

    fn file(&self, name: &str) -> Option<String> {
        self.read(|app| app.problem().files.get(name).map(Text::read))
    }

    fn file_names(&self) -> Vec<String> {
        self.read(|app| app.problem().files.names().map(Into::into).collect())
    }

    fn allows_name(&self, name: &str) -> bool {
        is_file_name(name)
    }

    fn is_code(&self, name: &str) -> bool {
        is_cpp(name)
    }

    fn room_for(&self, name: &str) -> usize {
        self.read(|app| app.problem().files.room_for(name))
    }

    fn set_file(&self, name: &str, text: &str) {
        let (name, text) = (name.to_owned(), Text::from(text));
        self.link.update(move |app| app.edit(|problem| problem.files.set(&name, &text)));
    }

    fn remove_file(&self, name: &str) {
        let name = name.to_owned();
        self.link.update(move |app| app.edit(|problem| problem.files.remove(&name)));
    }

    fn open_file(&self, name: &str) {
        let tab = Tab::named(name);
        self.link.update(move |app| app.open_tab(tab));
    }

    fn compile_command(&self) -> String {
        self.read(|app| app.prefs.compile_command())
    }

    fn ask(&self, compiler: &str, body: &str) -> impl Future<Output = Reply> + use<> {
        let (compiler, body) = (compiler.to_owned(), body.to_owned());
        async move { ask_explorer(&compiler, &body).await }
    }
}

impl App {
    fn start_terminal(&mut self) {
        let (link, host) = (self.link.clone(), self.terminal.host.clone());
        let (font, font_size) = (self.platform.mono_font(), self.prefs.font_size);
        self.terminal.starting = Some(Task::start(async move {
            let hears = link.clone();
            let hear = move |keys: String| {
                hears.read(|app| app.terminal.running.as_ref().map(|running| running.shell.receive(&keys)));
            };
            if let Some(screen) = Screen::open(&host, font, font_size, hear).await {
                link.update(move |app| app.take_screen(screen, font_size));
            }
        }));
    }

    fn take_screen(&mut self, screen: Screen, font_size: u32) {
        let screen = Rc::new(screen);
        let page = Page { link: self.link.clone(), screen: Rc::clone(&screen) };
        let shell = Shell::start(page, self.platform.modifier_key().into());
        self.terminal.running = Some(Running { screen, shell, font_size });
    }

    pub(crate) fn tell_terminal(&mut self) {
        if !self.dock.layout.shows(Panel::Terminal) {
            return;
        }
        let Some(running) = &mut self.terminal.running else {
            if self.terminal.starting.is_none() {
                self.start_terminal();
            }
            return;
        };
        if running.font_size != self.prefs.font_size {
            running.font_size = self.prefs.font_size;
            running.screen.set_font_size(running.font_size);
        }
        let Some(wish) = self.terminal.wish.take() else { return };
        running.screen.fit();
        running.screen.focus();
        match wish {
            Wish::Look => {}
            Wish::Compile => running.shell.type_compile_command(),
            Wish::Test => running.shell.type_test_command(),
        }
    }
}
