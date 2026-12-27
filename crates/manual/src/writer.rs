use std::borrow::Cow;
use std::iter::Peekable;
use std::mem;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeStream};

use crate::values::Values;
use crate::{code, interaction, speed, wrong_answer};

type Html = Cow<'static, str>;

#[derive(Default)]
pub(crate) struct Parts {
    pub(crate) intro: String,
    pub(crate) tabs: String,
    pub(crate) sections: String,
}

#[derive(Clone, Copy)]
enum Cell {
    OfHead,
    FirstOfRow,
    Other,
}

pub(crate) struct Writer<'a> {
    events: Peekable<TextMergeStream<'a, Parser<'a>>>,
    values: Values<'a>,
    written: Parts,
    cell: Cell,
}

impl<'a> Writer<'a> {
    pub(crate) fn new(manual: &'a str, values: Values<'a>) -> Self {
        let options = Options::ENABLE_TABLES | Options::ENABLE_HEADING_ATTRIBUTES | Options::ENABLE_DEFINITION_LIST;
        let events = TextMergeStream::new(Parser::new_ext(manual, options)).peekable();
        Self { events, values, written: Parts::default(), cell: Cell::Other }
    }

    pub(crate) fn write(mut self) -> Result<Parts, String> {
        while let Some(event) = self.events.next() {
            let html = match event {
                Event::Start(tag) => self.start(tag)?,
                Event::End(tag) => self.end(tag).into(),
                Event::Text(text) => self.values.fill(&text)?.into(),
                Event::Code(code) => format!("<code>{}</code>", self.values.fill(&code)?).into(),
                other => return Err(format!("the page can't show {other:?}")),
            };
            self.written.sections += &html;
        }
        self.written.sections += "</div></section>\n";
        Ok(self.written)
    }

    fn text_until(&mut self, end: TagEnd) -> String {
        let mut text = String::new();
        for event in self.events.by_ref() {
            match event {
                Event::Text(part) | Event::Code(part) => text += &part,
                Event::End(tag) if tag == end => break,
                _ => {}
            }
        }
        text
    }

    fn start(&mut self, tag: Tag) -> Result<Html, String> {
        Ok(match tag {
            Tag::Paragraph => match self.events.next_if(|next| matches!(next, Event::Start(Tag::Image { .. }))) {
                Some(Event::Start(Tag::Image { dest_url, .. })) => self.figure(&dest_url)?.into(),
                _ => "<p>".into(),
            },
            Tag::Heading { level, id, attrs, .. } => {
                let tab = attrs.iter().find(|(name, _)| &**name == "tab").and_then(|(_, tab)| tab.as_deref());
                self.heading(level, id.as_deref(), tab)?.into()
            }
            Tag::CodeBlock(CodeBlockKind::Fenced(kind)) => self.code(&kind)?.into(),
            Tag::Emphasis => code::keys(&self.text_until(TagEnd::Emphasis)).into(),
            Tag::Strong => "<b>".into(),
            Tag::Link { dest_url, .. } => format!(r#"<a href="{}">"#, self.values.fill(&dest_url)?).into(),
            Tag::List(None) => "<ul>\n".into(),
            Tag::List(Some(_)) => "<ol>\n".into(),
            Tag::Item => "<li>".into(),
            Tag::DefinitionList => "<dl class=\"docs-notes\">\n".into(),
            Tag::DefinitionListTitle => "<dt>".into(),
            Tag::DefinitionListDefinition => "<dd>".into(),
            Tag::Table(_) => "<div class=\"docs-table\"><table>\n".into(),
            Tag::TableHead => {
                self.cell = Cell::OfHead;
                "<thead><tr>".into()
            }
            Tag::TableRow => {
                self.cell = Cell::FirstOfRow;
                "<tr>".into()
            }
            Tag::TableCell => match self.cell {
                Cell::OfHead => r#"<th scope="col">"#.into(),
                Cell::FirstOfRow => r#"<th scope="row">"#.into(),
                Cell::Other => "<td>".into(),
            },
            other => return Err(format!("the page can't show {other:?}")),
        })
    }

    fn end(&mut self, tag: TagEnd) -> &'static str {
        match tag {
            TagEnd::Paragraph => "</p>\n",
            TagEnd::Strong => "</b>",
            TagEnd::Link => "</a>",
            TagEnd::List(true) => "</ol>\n",
            TagEnd::List(false) => "</ul>\n",
            TagEnd::Item => "</li>\n",
            TagEnd::DefinitionList => "</dl>\n",
            TagEnd::DefinitionListTitle => "</dt>\n",
            TagEnd::DefinitionListDefinition => "</dd>\n",
            TagEnd::Table => "</tbody>\n</table></div>\n",
            TagEnd::TableHead => "</tr></thead>\n<tbody>\n",
            TagEnd::TableRow => "</tr>\n",
            TagEnd::TableCell => match self.cell {
                Cell::OfHead => "</th>",
                Cell::FirstOfRow => {
                    self.cell = Cell::Other;
                    "</th>"
                }
                Cell::Other => "</td>",
            },
            _ => "",
        }
    }

    fn heading(&mut self, level: HeadingLevel, id: Option<&str>, tab: Option<&str>) -> Result<String, String> {
        let title = self.text_until(TagEnd::Heading(level));
        let title = self.values.fill(&title)?;
        match (level, id, tab) {
            (HeadingLevel::H1, None, None) => Ok(format!("<h1 id=\"docs-title\">{title}</h1>\n")),
            (HeadingLevel::H2, Some(id), Some(tab)) => {
                let Parts { intro, tabs, sections } = &mut self.written;
                let before = if tabs.is_empty() {
                    *intro = mem::take(sections);
                    ""
                } else {
                    "</div></section>\n"
                };
                tabs.push_str(&[r##"<a href="#"##, id, r#"">"#, tab, "</a>\n"].concat());
                Ok(format!(
                    r##"{before}<section id="{id}" aria-labelledby="{id}-title"><h2 id="{id}-title"><a href="#{id}">{title}</a></h2><div class="docs-body">
"##
                ))
            }
            (HeadingLevel::H3, Some(id), None) => {
                Ok(format!("<h3 id=\"{id}\" class=\"docs-topic\"><a href=\"#{id}\">{title}</a></h3>\n"))
            }
            _ => Err(format!("a section needs an id and a tab, and a topic only an id: {title}")),
        }
    }

    fn figure(&mut self, name: &str) -> Result<String, String> {
        let caption = self.text_until(TagEnd::Image);
        self.text_until(TagEnd::Paragraph);
        let caption = self.values.fill(&caption)?;
        match name {
            "interaction" => Ok(interaction::diagram(&caption)),
            "wrong-answer" => Ok(wrong_answer::figure(&caption)),
            _ => Err(format!("there is no figure {name}")),
        }
    }

    fn code(&mut self, kind: &str) -> Result<String, String> {
        let text = self.text_until(TagEnd::CodeBlock);
        let named = text.trim().strip_prefix('{').and_then(|name| name.strip_suffix('}'));
        let text = named.map(|name| self.values.value(name)).transpose()?.unwrap_or(text);
        match kind.split_once(' ').unwrap_or((kind, "C++")) {
            ("cpp", name) => Ok(code::cpp(&self.values.fill(name)?, &text)),
            ("command", _) => Ok(code::command(&text)),
            ("session", _) => Ok(code::session(&text)),
            ("speed-chart", _) => speed::chart(&text),
            _ => Err(format!("the page can't show code of the kind {kind}")),
        }
    }
}
