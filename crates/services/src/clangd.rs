mod messages;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::pending;
use std::pin::pin;
use std::rc::Rc;

use browser::{Heard, Inbox, Kind, Task, Worker, sleep};
use futures_util::future::select;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use source::{Diagnostic, Standard};

use crate::draft::Draft;
use messages::{Incoming, Published, at, capabilities, database, folder, usual_flags};

pub use messages::source_uri;

const HEADER_PAUSE_MS: f64 = 1500.0;
const CRASHED: &str = "the clangd worker crashed";
const STOPPED: &str = "clangd stopped";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Said {
    Diagnostics(Vec<Diagnostic>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    Completion { trigger: Option<String> },
    Hover,
    SignatureHelp,
    Definition,
}

impl Question {
    pub fn about(name: &str, trigger: Option<String>) -> Option<Self> {
        match name {
            "completion" => Some(Self::Completion { trigger }),
            "hover" => Some(Self::Hover),
            "signature" => Some(Self::SignatureHelp),
            "definition" => Some(Self::Definition),
            _ => None,
        }
    }
}

type Answer = Result<Option<Box<RawValue>>, String>;

#[derive(Debug, Default)]
struct Asker(Rc<Inbox<Answer>>);

impl Drop for Asker {
    fn drop(&mut self) {
        self.0.put(Err(STOPPED.into()));
    }
}

#[derive(Debug)]
struct Client {
    worker: Worker,
    draft: RefCell<Rc<Draft>>,
    written: RefCell<Rc<Draft>>,
    version: Cell<u32>,
    asked: Cell<u32>,
    askers: RefCell<BTreeMap<u32, Asker>>,
    waits_for_headers: RefCell<Option<Task>>,
}

impl Client {
    fn new(draft: Rc<Draft>) -> Self {
        Self {
            worker: Worker::start(Kind::Clangd),
            written: RefCell::new(Rc::clone(&draft)),
            draft: RefCell::new(draft),
            version: Cell::default(),
            asked: Cell::default(),
            askers: RefCell::default(),
            waits_for_headers: RefCell::default(),
        }
    }

    fn write_files(&self) {
        self.worker.post(json!({ "files": self.written.borrow().code().files }).to_string().into());
    }

    fn send(&self, mut message: Value) {
        if let Some(fields) = message.as_object_mut() {
            fields.insert("jsonrpc".into(), "2.0".into());
        }
        self.worker.post(json!({ "message": message }).to_string().into());
    }

    fn notify(&self, method: &str, params: &Value) {
        self.send(json!({ "method": method, "params": params }));
    }

    fn ask(&self, method: &str, params: &Value) -> impl Future<Output = Answer> + use<> {
        let id = self.asked.get() + 1;
        self.asked.set(id);
        let asker = Asker::default();
        let answer = Rc::clone(&asker.0);
        self.askers.borrow_mut().insert(id, asker);
        self.send(json!({ "id": id, "method": method, "params": params }));
        async move { answer.take().await }
    }

    fn next_version(&self) -> u32 {
        self.version.set(self.version.get() + 1);
        self.version.get()
    }

    async fn open(&self) -> Result<(), String> {
        self.write_files();
        let standard = self.draft.borrow().code().std;
        let params = json!({
            "processId": null,
            "rootUri": folder(),
            "capabilities": capabilities(),
            "initializationOptions": {
                "compilationDatabaseChanges": database(standard),
                "fallbackFlags": usual_flags(standard),
            },
        });
        self.ask("initialize", &params).await?;
        self.notify("initialized", &json!({}));
        let (version, draft) = (self.next_version(), Rc::clone(&self.draft.borrow()));
        let opened =
            json!({ "uri": source_uri(), "languageId": "cpp", "version": version, "text": draft.code().source });
        self.notify("textDocument/didOpen", &json!({ "textDocument": opened }));
        Ok(())
    }

    fn update(&self) {
        self.waits_for_headers.take();
        let draft = Rc::clone(&self.draft.borrow());
        let are_files_new = self.written.replace(Rc::clone(&draft)).code().files != draft.code().files;
        if are_files_new {
            self.write_files();
        }
        if self.version.get() > 0 {
            let changed = json!({
                "textDocument": { "uri": source_uri(), "version": self.next_version() },
                "contentChanges": [{ "text": draft.code().source }],
                "forceRebuild": are_files_new,
            });
            self.notify("textDocument/didChange", &changed);
        }
    }

    fn obey(&self, text: &str) -> Result<Option<Said>, String> {
        let message = serde_json::from_str(text).map_err(|error| error.to_string())?;
        match message {
            Incoming { failed: Some(why), .. } => return Err(why),
            Incoming { method: None, id: Some(id), result, error, .. } => {
                let asker = id.get().parse().ok().and_then(|id| self.askers.borrow_mut().remove(&id));
                if let Some(asker) = asker {
                    asker.0.put(error.map_or(Ok(result), |error| Err(error.message)));
                }
            }
            Incoming { id: Some(id), .. } => self.send(json!({ "id": id, "result": null })),
            Incoming { method: Some(method), params: Some(params), .. }
                if method == "textDocument/publishDiagnostics" =>
            {
                let published: Published = serde_json::from_str(params.get()).map_err(|error| error.to_string())?;
                let is_current = published.uri == source_uri() && published.version == Some(self.version.get());
                return Ok(is_current.then(|| Said::Diagnostics(published.diagnostics())));
            }
            Incoming { .. } => {}
        }
        Ok(None)
    }

    async fn listen(&self, tell: &impl Fn(Said)) -> String {
        loop {
            let obeyed = match self.worker.hear().await {
                Heard::Said(message) => self.obey(&message.text),
                Heard::Failed(why) => Err(if why.is_empty() { CRASHED.into() } else { why }),
            };
            match obeyed {
                Ok(said) => said.into_iter().for_each(tell),
                Err(why) => return why,
            }
        }
    }

    async fn work(&self, tell: impl Fn(Said)) {
        let opens = async {
            match self.open().await {
                Ok(()) => pending().await,
                Err(why) => why,
            }
        };
        let (why, _) = select(pin!(self.listen(&tell)), pin!(opens)).await.factor_first();
        tell(Said::Failed(why));
    }
}

#[derive(Debug)]
pub(crate) struct Clangd {
    client: Rc<Client>,
    _work: Task,
}

impl Clangd {
    pub(crate) fn start(draft: Rc<Draft>, tell: impl Fn(Said) + 'static) -> Self {
        let client = Rc::new(Client::new(draft));
        let working = Rc::clone(&client);
        let work = Task::start(async move { working.work(tell).await });
        Self { client, _work: work }
    }

    pub(crate) fn change(&self, draft: Rc<Draft>) {
        let before = self.client.draft.replace(draft);
        let only_files_changed = {
            let now = self.client.draft.borrow();
            now.code().source == before.code().source && now.code().files != before.code().files
        };
        if !only_files_changed {
            return self.client.update();
        }
        let client = Rc::downgrade(&self.client);
        let waits = Task::start(async move {
            sleep(HEADER_PAUSE_MS).await;
            if let Some(client) = client.upgrade() {
                client.update();
            }
        });
        self.client.waits_for_headers.replace(Some(waits));
    }

    pub(crate) fn standard(&self, standard: Standard) {
        let settings = json!({ "settings": { "compilationDatabaseChanges": database(standard) } });
        self.client.notify("workspace/didChangeConfiguration", &settings);
    }

    pub(crate) fn ask(&self, question: Question, line: u32, column: u32) -> impl Future<Output = Answer> + use<> {
        let (what, context) = match question {
            Question::Completion { trigger: None } => ("completion", json!({ "triggerKind": 1 })),
            Question::Completion { trigger } => {
                ("completion", json!({ "triggerKind": 2, "triggerCharacter": trigger }))
            }
            Question::Hover => ("hover", Value::Null),
            Question::SignatureHelp => ("signatureHelp", Value::Null),
            Question::Definition => ("definition", Value::Null),
        };
        self.client.ask(&format!("textDocument/{what}"), &at(line, column, &context))
    }
}
