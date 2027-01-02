use common::text::escape;

use crate::Element;
use crate::html::{Field, Html, Parts};

fn choose<A>(options: &mut [Html<A>], chosen: &str) {
    for option in options {
        if let Html::Element(Element(option)) = option
            && option.attributes.iter().any(|(name, value)| *name == "value" && value == chosen)
        {
            option.attributes.push(("selected", "".into()));
        }
    }
}

impl<A> Html<A> {
    fn html(self) -> String {
        match self {
            Self::Text(text) => escape(&text),
            Self::Element(element) => element.html(),
            Self::Memo(memo) => (memo.draw)().html(),
        }
    }
}

impl<A> Element<A> {
    pub fn html(self) -> String {
        let Parts { tag, mut attributes, field, mut children, .. } = *self.0;
        let mut inside = String::new();
        match (tag, field) {
            ("select", Some(Field::Text(chosen))) => choose(&mut children, &chosen.read()),
            ("textarea", Some(Field::Text(text))) => inside = escape(&text.read()),
            (_, Some(Field::Text(text))) => attributes.push(("value", text.read().into())),
            (_, Some(Field::Switch(true))) => attributes.push(("checked", "".into())),
            _ => {}
        }
        let attributes = attributes.iter().map(|(name, value)| format!(" {name}=\"{}\"", escape(value)));
        let start = format!("<{tag}{}>", attributes.collect::<String>());
        inside.extend(children.into_iter().map(Html::html));
        if tag == "input" { start } else { format!("{start}{inside}</{tag}>") }
    }
}

#[cfg(test)]
mod tests {
    use browser::Text;

    use super::*;
    use crate::memo;

    fn new(tag: &'static str) -> Element<()> {
        Element::new(tag)
    }

    #[test]
    fn texts_and_attributes_stay_what_they_are_and_cant_become_elements() {
        let link = new("a").set("title", "\"5 < 6\" & more").on("click", |(), _| {}).with("1 < 2 && 3 > 2");
        assert_eq!(link.html(), r#"<a title="&quot;5 &lt; 6&quot; &amp; more">1 &lt; 2 &amp;&amp; 3 &gt; 2</a>"#);
    }

    #[test]
    fn what_a_field_holds_is_written_the_way_that_html_has_for_it() {
        let choice = |value: &'static str| new("option").set("value", value).with(value);
        let choices = new("select").value(Text::from("b")).with(choice("a")).with(choice("b"));
        assert_eq!(
            choices.html(),
            r#"<select><option value="a">a</option><option value="b" selected="">b</option></select>"#
        );
        assert_eq!(new("textarea").value(Text::from("1 <\n2")).html(), "<textarea>1 &lt;\n2</textarea>");
        assert_eq!(new("input").value(Text::from("x")).html(), r#"<input value="x">"#);
        assert_eq!(new("input").checked(true).html(), r#"<input checked="">"#);
        assert_eq!(new("input").checked(false).html(), "<input>");
    }

    #[test]
    fn what_is_drawn_only_when_it_changes_is_written_too() {
        let card = memo("1", 5, |number| new("p").with(number.to_string()));
        assert_eq!(new("div").with(card).with(None::<&str>).html(), "<div><p>5</p></div>");
    }
}
