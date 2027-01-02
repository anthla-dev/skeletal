use std::ops::Deref;
use std::rc::Rc;

use browser::stand_in::{Node, advance, body, press, screen, settle};
use interface::App;
use view::Page;

pub(crate) type Change = (&'static str, fn(&Visit));

const LONGEST_WAIT_MS: f64 = 600_000.0;
const STEP_MS: f64 = 10.0;

pub(crate) const TEMPLATE: &str = "#include <bits/stdc++.h>

using namespace std;

int main() {
  ios::sync_with_stdio(false);
  cin.tie(nullptr);
  
  return 0;
}
";

pub(crate) fn with_class(place: &Node, class: &str) -> Vec<Node> {
    let has_it = |node: &Node| node.attribute("class").is_some_and(|names| names.split(' ').any(|name| name == class));
    place.all().into_iter().filter(has_it).collect()
}

fn texts(place: &Node, class: &str) -> Vec<String> {
    with_class(place, class).iter().map(Node::written).collect()
}

pub(crate) struct Visit {
    root: Node,
    _page: Rc<Page<App>>,
}

impl Deref for Visit {
    type Target = Node;

    fn deref(&self) -> &Node {
        &self.root
    }
}

impl Visit {
    pub(crate) fn of(root: Node, page: Rc<Page<App>>) -> Self {
        settle();
        Self { root, _page: page }
    }

    pub(crate) fn start() -> Self {
        let root = Node::element("div");
        body().insert(&root, None);
        let page = interface::start(&root, "21.1.0");
        Self::of(root, page)
    }

    pub(crate) fn with_every_panel() -> Self {
        let visit = Self::start();
        visit.press("Settings");
        for panel in ["Explorer…", "Test cases…", "Output…"] {
            visit.find("checkbox", panel).click();
        }
        visit.press("Done");
        visit.reset_layout();
        visit
    }

    pub(crate) fn press(&self, button: &str) {
        self.find("button", button).click();
        settle();
    }

    pub(crate) fn turn(&self, switch: &str) {
        self.press("Settings");
        self.find("checkbox", switch).click();
        self.press("Done");
    }

    pub(crate) fn fill(&self, field: &str, text: &str) {
        self.press("Settings");
        self.find("spinbutton", field).fill(text);
        self.press("Done");
    }

    pub(crate) fn choose(&self, list: &str, value: &str) {
        self.press("Settings");
        self.find("combobox", list).choose(value);
        self.press("Done");
    }

    pub(crate) fn reset_layout(&self) {
        self.open_menu("Terminal").find("menuitem", "Reset layout").click();
    }

    pub(crate) fn open_menu(&self, panel: &str) -> Node {
        self.find("tab", panel).happens("contextmenu", browser::stand_in::Details::default());
        self.find("menu", &format!("{panel} view"))
    }

    pub(crate) fn panels(&self) -> Vec<String> {
        let shown = |tab: &Node| tab.attribute("aria-selected").as_deref() == Some("true");
        let tabs = self.all().into_iter().filter(|node| {
            let id = node.attribute("id").unwrap_or_default();
            id.starts_with("tab-") && node.is_drawn()
        });
        let edge = |tab: &Node| tab.way_up().find_map(|node| node.attribute("data-area")).unwrap();
        tabs.map(|tab| format!("{}{} {}", if shown(&tab) { "*" } else { "" }, edge(&tab), tab.name())).collect()
    }

    pub(crate) fn tabs(&self) -> Vec<String> {
        let tabs = self.find("tablist", "Open files").with_role("tab");
        let is_open = |tab: &Node| tab.attribute("aria-selected").as_deref() == Some("true");
        tabs.iter().map(|tab| format!("{}{}", if is_open(tab) { "*" } else { "" }, tab.name())).collect()
    }

    pub(crate) fn tab(&self, name: &str) -> Node {
        self.find("tablist", "Open files").find("tab", name)
    }

    pub(crate) fn files(&self) -> Vec<String> {
        self.find("tree", "Files")
            .with_role("treeitem")
            .iter()
            .map(|row| texts(row, "explorer-name").concat())
            .collect()
    }

    pub(crate) fn case(&self, number: usize) -> Node {
        self.find("region", &format!("Case {number}"))
    }

    pub(crate) fn fill_case(&self, number: usize, input: &str, expected: &str) {
        let case = self.case(number);
        case.find("textbox", "Input").fill(input);
        case.find("textbox", "Expected output").fill(expected);
    }

    pub(crate) fn texts_of_case(&self, number: usize) -> [String; 2] {
        let case = self.case(number);
        ["Input", "Expected output"].map(|name| case.find("textbox", name).value().read())
    }

    pub(crate) fn badges(&self) -> Vec<String> {
        with_class(self, "case-head").iter().flat_map(|head| texts(head, "badge")).collect()
    }

    pub(crate) fn headline(&self) -> String {
        with_class(self, "strip")[0].children().iter().map(Node::written).collect::<Vec<_>>().join(": ")
    }

    pub(crate) fn is_running(&self) -> bool {
        self.has("button", "Stop")
    }

    pub(crate) fn wait(&self) {
        settle();
        let mut waited_ms = 0.0;
        while self.is_running() {
            assert!(waited_ms < LONGEST_WAIT_MS, "the run never ended: {}", self.headline());
            advance(STEP_MS);
            waited_ms += STEP_MS;
        }
    }

    pub(crate) fn run(&self) {
        self.press("Run all cases");
        self.wait();
    }
}

pub(crate) fn printed() -> String {
    let shown = screen().shows().replace('\r', "");
    let mut pieces = shown.split('\u{1B}');
    let first = pieces.next().unwrap_or_default().to_owned();
    let after_code =
        |piece: &'_ str| piece.split_once(|c: char| c.is_ascii_alphabetic()).map(|(_, rest)| rest.to_owned());
    pieces.filter_map(after_code).fold(first, |all, piece| all + &piece)
}

pub(crate) fn enter(command: &str) {
    screen().types(command);
    settle();
    screen().types("\r");
    settle();
}

pub(crate) fn hit(keys: &str) -> bool {
    let is_prevented = press(keys);
    settle();
    is_prevented
}
