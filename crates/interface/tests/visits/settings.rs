use browser::stand_in::{answer, focused, main_editor, press, said, screen, template_editor};
use serde_json::{Value, json};

use crate::visit::{TEMPLATE, Visit, hit};

fn options() -> Value {
    serde_json::from_str(&main_editor().options()).unwrap()
}

#[test]
fn the_editor_follows_its_settings_and_can_go_back_to_the_defaults() {
    let visit = Visit::start();
    let first = json!({
        "autocomplete": false, "closesBrackets": true, "minimap": false, "tabSize": 2, "fontSize": 14,
        "lineHeight": 19, "wraps": false, "font": "'Droid Sans Mono', 'monospace', monospace",
    });
    assert_eq!(options(), first);
    visit.press("Settings");
    let reset = || visit.find("button", "Reset to defaults: the editor settings");
    assert!(reset().attribute("disabled").is_some());
    for switch in ["Autocomplete…", "Close brackets…", "Show the minimap…"] {
        visit.find("checkbox", switch).click();
    }
    visit.find("spinbutton", "Font size").fill("20");
    visit.find("radio", "4 spaces").click();
    let changed = options();
    assert_eq!((&changed["autocomplete"], &changed["closesBrackets"]), (&json!(true), &json!(false)));
    assert_eq!((&changed["minimap"], &changed["fontSize"], &changed["tabSize"]), (&json!(true), &json!(20), &json!(4)));
    assert_eq!(screen().font_size(), 20);
    reset().click();
    assert_eq!((options(), said()), (first, Vec::<String>::new()));
}

#[test]
fn a_new_tab_size_changes_the_template_but_not_code_of_ones_own() {
    let visit = Visit::start();
    main_editor().revealed();
    visit.turn("Show the minimap…");
    let choose = |spaces: &str| {
        visit.press("Settings");
        visit.find("radio", spaces).click();
        visit.press("Done");
    };
    choose("4 spaces");
    assert!(main_editor().text().contains("\n    cin.tie(nullptr);\n    \n"));
    assert_eq!(main_editor().revealed().map(|(line, column, _)| (line, column)), Some((8, 5)));
    main_editor().types("mine");
    choose("2 spaces");
    assert_eq!(main_editor().text(), "mine");
}

#[test]
fn a_number_counts_once_it_is_whole_and_within_its_limits() {
    let visit = Visit::with_every_panel();
    visit.press("Settings");
    let limit = visit.find("spinbutton", "Time limit");
    let is_wrong = || limit.attribute("aria-invalid").as_deref() == Some("true");
    for (typed, wrong) in
        [("1500", false), ("", true), ("3e2", false), ("99999999", true), ("1500.5", true), ("x", true)]
    {
        limit.fill(typed);
        assert_eq!((limit.value().read().as_str(), is_wrong()), (typed, wrong));
    }
    visit.find("combobox", "Compare output").focus();
    assert_eq!((limit.value().read().as_str(), is_wrong()), ("300", false), "the last one that counted comes back");
    visit.find("button", "Reset to defaults: the limits and output check").click();
    assert_eq!(limit.value().read(), "2000");
}

#[test]
fn the_tolerance_shows_only_for_numbers() {
    let visit = Visit::with_every_panel();
    visit.press("Settings");
    assert!(!visit.has("spinbutton", "Tolerance"));
    visit.find("combobox", "Compare output").choose("float");
    let tolerance = visit.find("spinbutton", "Tolerance");
    assert_eq!(tolerance.value().read(), "0.000001");
    tolerance.fill("1e-9");
    assert_eq!(tolerance.attribute("aria-invalid").as_deref(), Some("false"));
}

#[test]
fn settings_close_with_done_escape_or_a_click_beside_them() {
    let visit = Visit::start();
    let is_open = || visit.has("dialog", "Settings");
    let closes: [fn(&Visit); 3] =
        [|visit| visit.press("Done"), |_| assert!(!hit("Escape")), |visit| visit.find("dialog", "Settings").click()];
    for close in closes {
        visit.press("Settings");
        visit.find("heading", "Panels").click();
        assert!(is_open(), "a click inside leaves them open");
        close(&visit);
        assert_eq!((is_open(), focused()), (false, Some(visit.find("button", "Settings"))));
    }
}

#[test]
fn a_template_of_ones_own_starts_new_problems_until_it_is_reset() {
    let visit = Visit::start();
    visit.press("Settings");
    visit.press("Edit template");
    let editor = template_editor();
    assert_eq!(
        (editor.text().as_str(), editor.path(), editor.has_focus()),
        (TEMPLATE, "template:main.cpp".into(), true)
    );
    let dialog = visit.find("dialog", "Starting template");
    assert!(dialog.find("button", "Restore default").attribute("disabled").is_some());
    editor.types(&"x".repeat(100_001));
    let why = dialog.find("alert", "").written();
    assert_eq!(why, "The template is 100,001 characters. Shorten it to 65,536 or fewer to use it.");
    assert!(dialog.find("button", "Use template").attribute("disabled").is_some());
    editor.types("int main() {}\n");
    dialog.find("button", "Use template").click();
    assert!(visit.has("dialog", "Settings") && !visit.has("dialog", "Starting template"));
    assert_eq!(main_editor().text(), "int main() {}\n", "code that nobody touched follows");
    visit.press("Done");
    visit.press("New problem");
    assert_eq!(main_editor().text(), "int main() {}\n");

    visit.press("Settings");
    visit.press("Edit template");
    visit.press("Restore default");
    assert_eq!(template_editor().text(), TEMPLATE);
    visit.press("Cancel");
    answer(false);
    visit.press("Reset to defaults: the editor settings");
    assert_eq!(said(), ["Reset the editor settings? This discards your custom template."]);
    assert_eq!(main_editor().text(), "int main() {}\n");
    answer(true);
    visit.press("Reset to defaults: the editor settings");
    assert_eq!(main_editor().text(), TEMPLATE);
}

#[test]
fn the_keys_of_the_page_rest_while_a_dialog_is_open() {
    let visit = Visit::with_every_panel();
    visit.press("Settings");
    assert!(!press("Ctrl+Enter") && !press("Ctrl+`") && !press("Ctrl+s"));
    visit.press("Done");
    assert!(press("Ctrl+s"));
}
