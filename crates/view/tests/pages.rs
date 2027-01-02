#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::trivially_copy_pass_by_ref,
    clippy::type_complexity
)]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use browser::Text;
use browser::stand_in::{Node, body, focused, last_revealed, press, settle};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use view::{App, Element, Focus, Html, Link, Page, Part, memo};

macro_rules! tags {
    ($($tag:ident)*) => {
        $(fn $tag<A>() -> Element<A> {
            Element::new(stringify!($tag))
        })*
    };
}

tags! { button dialog div input li span ul }

#[derive(Debug, Clone)]
enum Tree {
    Text(u8),
    Field { value: u8, is_checked: bool },
    Element { tag: bool, attributes: BTreeMap<u8, u8>, children: Vec<Self> },
    Keyed { key: u8, tag: bool, children: Vec<Self> },
    Memo { key: u8, inputs: u8 },
    Nothing,
}

const NAMES: [&str; 3] = ["class", "title", "hidden"];

fn boxed(inputs: &u32) -> Element<Drawing> {
    div().set("title", *inputs).with(*inputs).with((*inputs > 1).then(|| span().with("more")))
}

impl Tree {
    fn key(&self) -> Option<u8> {
        match self {
            Self::Keyed { key, .. } | Self::Memo { key, .. } => Some(*key),
            _ => None,
        }
    }

    fn html(&self) -> Option<Html<Drawing>> {
        let tag = |is_div: bool| if is_div { div() } else { span() };
        let mut parts = Vec::new();
        match self {
            Self::Nothing => return None,
            Self::Text(text) => u32::from(*text).add_to(&mut parts),
            Self::Memo { key, inputs } => return Some(memo(key.to_string(), u32::from(*inputs), boxed)),
            Self::Keyed { key, tag: is_div, children } => {
                tag(*is_div).key(key.to_string()).with(all(children)).add_to(&mut parts);
            }
            Self::Field { value, is_checked } => {
                input().value(Text::from(&*value.to_string())).checked(*is_checked).add_to(&mut parts);
            }
            Self::Element { tag: is_div, attributes, children } => {
                let element = attributes.iter().fold(tag(*is_div), |element, (name, value)| {
                    element.set(NAMES[usize::from(*name)], u32::from(*value))
                });
                element.with(all(children)).add_to(&mut parts);
            }
        }
        parts.pop()
    }
}

fn all(trees: &[Tree]) -> Vec<Option<Html<Drawing>>> {
    trees.iter().map(Tree::html).collect()
}

struct Drawing(Vec<Tree>);

impl App for Drawing {
    fn view(&self) -> Element<Self> {
        div().with(all(&self.0))
    }
}

fn with_own_keys(mut trees: Vec<Tree>) -> Vec<Tree> {
    let mut seen = Vec::new();
    trees.retain(|tree| {
        tree.key().is_none_or(|key| {
            !seen.contains(&key) && {
                seen.push(key);
                true
            }
        })
    });
    trees
}

fn trees() -> impl Strategy<Value = Vec<Tree>> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(|is_text| if is_text { Tree::Text(1) } else { Tree::Nothing }),
        (0..4_u8).prop_map(Tree::Text),
        (0..6_u8, 0..3_u8).prop_map(|(key, inputs)| Tree::Memo { key, inputs }),
        (0..3_u8, any::<bool>()).prop_map(|(value, is_checked)| Tree::Field { value, is_checked }),
    ];
    let tree = leaf.prop_recursive(3, 24, 6, |inner| {
        let children = vec(inner, 0..6).prop_map(with_own_keys).boxed();
        let element = (any::<bool>(), btree_map(0..3_u8, 0..3_u8, 0..3), children.clone());
        prop_oneof![
            element.prop_map(|(tag, attributes, children)| Tree::Element { tag, attributes, children }),
            (0..6_u8, any::<bool>(), children).prop_map(|(key, tag, children)| Tree::Keyed { key, tag, children }),
        ]
    });
    vec(tree, 0..6).prop_map(with_own_keys)
}

fn start(trees: Vec<Tree>) -> (Node, Link<Drawing>, Rc<Page<Drawing>>) {
    let root = Node::element("root");
    let mut link = None;
    let page = Page::start(&root, |given| {
        link = Some(given);
        Drawing(trees)
    });
    (root, link.unwrap(), page)
}

fn keyed(root: &Node, trees: &[Tree]) -> BTreeMap<(u8, String), Node> {
    let nodes = root.children()[0].children();
    let places = trees.iter().zip(nodes);
    places.filter_map(|(tree, node)| Some(((tree.key()?, node.tag().to_owned()), node))).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn changing_a_page_ends_where_drawing_it_anew_would(before in trees(), after in trees()) {
        let (root, link, _page) = start(before.clone());
        let known = keyed(&root, &before);
        link.update({ let after = after.clone(); move |app| app.0 = after });
        let (fresh, _, _fresh_page) = start(after.clone());
        prop_assert_eq!(format!("{root:?}"), format!("{fresh:?}"));
        for (place, node) in keyed(&root, &after) {
            if let Some(was) = known.get(&place) {
                prop_assert!(*was == node, "{:?} was made again", place);
            }
        }
    }
}

struct Little<S: 'static> {
    state: S,
    view: fn(&S) -> Element<Self>,
}

impl<S> App for Little<S> {
    fn view(&self) -> Element<Self> {
        (self.view)(&self.state)
    }
}

fn show<S>(state: S, view: fn(&S) -> Element<Little<S>>) -> (Node, Link<Little<S>>, Rc<Page<Little<S>>>) {
    let root = Node::element("root");
    body().insert(&root, None);
    let mut link = None;
    let page = Page::start(&root, |given| {
        link = Some(given);
        Little { state, view }
    });
    (root, link.unwrap(), page)
}

#[test]
fn a_click_changes_the_state_and_the_page() {
    let (root, link, _page) =
        show(0, |count| button().on("click", |app: &mut Little<u32>, _| app.state += 1).with(*count));
    root.find("button", "0").click();
    root.find("button", "1").click();
    assert_eq!((root.written(), link.read(|app| app.state)), ("2".into(), Some(2)));
}

#[test]
fn news_that_comes_during_an_update_waits_for_its_end() {
    struct Talk {
        link: Link<Self>,
        said: Vec<&'static str>,
    }
    impl App for Talk {
        fn view(&self) -> Element<Self> {
            button().with(self.said.join(" ")).on("click", |app: &mut Self, _| {
                app.link.update(|app| app.said.push("later"));
                app.said.push("first");
            })
        }

        fn drawn(&mut self) {
            if self.said.last() == Some(&"later") {
                self.link.update(|app| app.said.push("last"));
            }
        }
    }
    let root = Node::element("root");
    body().insert(&root, None);
    let page = Page::start(&root, |link| {
        link.update(|app: &mut Talk| app.said.push("early"));
        assert_eq!(link.read(|app| app.said.len()), None, "there is nothing to read yet");
        Talk { link, said: Vec::new() }
    });
    root.find("button", "early").click();
    assert_eq!(root.written(), "early first later last");
    assert!(!page.is_busy());
}

#[test]
fn a_memo_is_drawn_again_only_when_its_inputs_change() {
    thread_local!(static DRAWN: Cell<u32> = const { Cell::new(0) });
    fn card(name: &&'static str) -> Element<Little<(&'static str, u32)>> {
        DRAWN.set(DRAWN.get() + 1);
        div().with(*name)
    }
    let (root, link, _page) = show(("one", 0), |(name, count)| div().with(memo("card", *name, card)).with(*count));
    link.update(|app| app.state.1 = 5);
    assert_eq!((root.written(), DRAWN.get()), ("one5".into(), 1));
    link.update(|app| app.state.0 = "two");
    assert_eq!((root.written(), DRAWN.get()), ("two5".into(), 2));
}

fn list(names: &Vec<&'static str>) -> Element<Little<Vec<&'static str>>> {
    let item = |name: &&'static str| {
        let name = *name;
        li().key(name).with(
            button().with(name).on("click", move |app: &mut Little<Vec<_>>, _| app.state.retain(|kept| *kept != name)),
        )
    };
    ul().with(names.iter().map(item).collect::<Vec<_>>()).with(button().with("end"))
}

#[test]
fn a_list_that_loses_an_item_leaves_the_others_where_they_are() {
    let (root, link, _page) = show(vec!["a", "b", "c"], list);
    let end = root.find("button", "end");
    root.find("button", "c").focus();
    link.update(|app| app.state.retain(|name| *name != "a"));
    assert_eq!(focused(), Some(root.find("button", "c")));
    assert_eq!(root.find("button", "end"), end);
    link.update(|app| app.state.insert(0, "z"));
    assert_eq!((root.written(), focused()), ("zbcend".into(), Some(root.find("button", "c"))));
    root.find("button", "b").click();
    assert_eq!(root.written(), "zcend");
}

#[test]
fn a_field_shows_what_the_state_made_of_the_typing() {
    let (root, link, _page) = show(String::new(), |name| {
        input().set("aria-label", "Name").value(Text::from(&**name)).on("input", |app: &mut Little<String>, event| {
            app.state = event.here().value().read().chars().take(3).collect();
        })
    });
    let field = root.find("textbox", "Name");
    field.fill("abc");
    field.fill("abcd");
    assert_eq!((field.value().read(), link.read(|app| app.state.clone())), ("abc".into(), Some("abc".into())));
}

#[test]
fn a_switch_keeps_its_new_position_until_the_change_is_heard() {
    let (root, link, _page) = show((false, 0), |(is_on, clicks)| {
        let switch = |is_on: bool| {
            input().set("type", "checkbox").set("aria-label", "On").checked(is_on).on(
                "change",
                |app: &mut Little<(bool, u32)>, event| {
                    if app.state.1 < 3 {
                        app.state.0 = event.here().is_checked();
                    }
                },
            )
        };
        div().on("click", |app: &mut Little<(bool, u32)>, _| app.state.1 += 1).with(*clicks).with(switch(*is_on))
    });
    let switch = root.find("checkbox", "On");
    switch.click();
    assert_eq!((switch.is_checked(), link.read(|app| app.state)), (true, Some((true, 1))));
    switch.click();
    assert_eq!((switch.is_checked(), link.read(|app| app.state)), (false, Some((false, 2))));
    switch.click();
    assert_eq!(
        (switch.is_checked(), link.read(|app| app.state)),
        (false, Some((false, 3))),
        "the state has the last word"
    );
}

#[derive(Default)]
struct Renaming {
    is_going_on: bool,
    is_asking: bool,
    left: u32,
}

#[test]
fn the_focus_goes_where_it_is_asked_to_go_and_an_element_that_goes_says_nothing() {
    let (root, link, _page) = show(Renaming::default(), |state| {
        let field = || {
            let focus = state.is_asking.then_some(Focus::Selecting(4));
            input()
                .value("main.cpp".into())
                .focus(focus)
                .on("blur", |app: &mut Little<Renaming>, _| app.state.left += 1)
        };
        div().with(state.is_going_on.then(field)).with(button().with("other"))
    });
    link.update(|app| app.state = Renaming { is_going_on: true, is_asking: true, left: 0 });
    let field = focused().unwrap();
    assert_eq!((field.tag(), field.selection()), ("input", (0, 4)));
    link.update(|app| app.state.is_asking = false);
    root.find("button", "other").focus();
    assert_eq!(link.read(|app| app.state.left), Some(1), "leaving the field is news");
    field.focus();
    link.update(|app| app.state.is_going_on = false);
    assert_eq!((focused(), link.read(|app| app.state.left)), (None, Some(1)), "taking it away is not");
}

#[test]
fn a_dialog_opens_when_it_is_on_the_page_and_tells_when_it_closes() {
    let (root, link, _page) = show(false, |is_open| {
        dialog()
            .set("aria-label", "Settings")
            .open(*is_open)
            .on("close", |app: &mut Little<bool>, _| app.state = false)
            .with(is_open.then(|| button().with("Done")))
    });
    assert!(!root.has("dialog", "Settings"));
    link.update(|app| app.state = true);
    assert_eq!(focused(), Some(root.find("dialog", "Settings").find("button", "Done")));
    press("Escape");
    settle();
    assert_eq!((root.has("dialog", "Settings"), link.read(|app| app.state)), (false, Some(false)));
    link.update(|app| app.state = true);
    assert!(root.has("dialog", "Settings"), "it opens a second time");
    link.update(|app| app.state = false);
    assert!(!root.has("dialog", "Settings"));
}

#[test]
fn a_listener_on_the_page_lives_as_long_as_its_element() {
    let (_root, link, _page) = show((true, 0), |(is_listening, _)| {
        div().with(is_listening.then(|| {
            div()
                .on_page_first("keydown", |app: &mut Little<(bool, u32)>, event| {
                    app.state.1 += 1;
                    event.stop();
                })
                .on_page("keydown", |app, _| app.state.1 += 10)
        }))
    });
    press("a");
    assert_eq!(link.read(|app| app.state.1), Some(1), "the first one stopped it");
    link.update(|app| app.state.0 = false);
    press("a");
    assert_eq!(link.read(|app| app.state.1), Some(1));
}

#[test]
fn a_held_node_is_where_it_was_last_wanted() {
    let host = Node::element("terminal");
    let (root, link, _page) = show((host.clone(), 0), |(host, place)| {
        let hold = |here: usize| if here == *place { div().hold(host) } else { div() };
        div().with(hold(0)).with(hold(1)).with((*place == 2).then(|| span().hold(host)))
    });
    let holder = |root: &Node| {
        let places = root.children()[0].children();
        places.iter().position(|place| place.contains(&host))
    };
    for place in [0, 1, 0, 2, 1, 2, 0] {
        link.update(move |app| app.state.1 = place);
        assert_eq!(holder(&root), Some(place));
    }
    link.update(|app| app.state.1 = 9);
    assert_eq!((holder(&root), host.parent()), (None, None));
}

#[test]
fn an_element_comes_into_view_when_asked() {
    let (root, _link, _page) = show((), |()| div().with(button().with("new").reveal(true)));
    assert_eq!(last_revealed(), Some(root.find("button", "new")));
}
