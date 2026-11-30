// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The view `chat`, a panel in the window's right-hand area (`Chat` in
//! `ui/ai.slint`): the conversation, following the newest, each entry with
//! its time; under it the box the user types in, with Send (Stop while the
//! model works) and New Chat beside it. The model's thread sets the view
//! again as it writes.

use std::sync::Arc;

use oxiguitar_plugin::{Error, Host, Value};

use crate::agent::{self, Entry, Line, Shared};
use crate::settings::Settings;
use crate::tools::Editor;

/// The view's id in the manifest.
pub const VIEW: &str = crate::CHAT;

/// The chat.
pub struct Chat {
    host: Host,
    shared: Arc<Shared>,
    editor: Arc<dyn Editor + Send + Sync>,
}

impl std::fmt::Debug for Chat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chat").finish_non_exhaustive()
    }
}

/// What the model said, without the thinking some models write out
/// (`<think>…</think>`).
pub fn visible(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    loop {
        match rest.find("<think>") {
            Some(i) => {
                out.push_str(&rest[..i]);
                match rest[i..].find("</think>") {
                    Some(j) => rest = &rest[i + j + "</think>".len()..],
                    None => break,
                }
            }
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    out.trim().to_owned()
}

/// A line as the view's `Entry` struct: its kind, words and time.
fn entry(line: &Line) -> Value {
    let (kind, text) = match &line.entry {
        Entry::User(s) => ("user", s.clone()),
        Entry::Assistant(s) => {
            let shown = visible(s);
            (
                "assistant",
                if shown.is_empty() {
                    "…".into()
                } else {
                    shown
                },
            )
        }
        Entry::Tool(s) => ("tool", s.clone()),
        Entry::Notice(s) => ("notice", s.clone()),
        Entry::Error(s) => ("error", s.clone()),
    };
    Value::Struct(vec![
        ("kind".into(), Value::String(kind.into())),
        ("text".into(), Value::String(text)),
        ("time".into(), Value::String(line.time.clone())),
    ])
}

/// What the view shows of the conversation.
pub fn properties(shared: &Shared) -> Vec<(String, Value)> {
    let c = shared.lock();
    let entries: Vec<Value> = c.lines.iter().map(entry).collect();
    let waiting = c.waiting.as_ref().map(|(server, _)| {
        format!(
            "{server} isn't on this computer. Sending this question sends the conversation and what the model reads of the score there. Allow it?"
        )
    });
    let (running, status) = (c.running, c.status.clone());
    drop(c);
    vec![
        ("entries".into(), Value::List(entries)),
        ("running".into(), Value::Bool(running)),
        ("status".into(), Value::String(status)),
        ("waiting".into(), Value::String(waiting.unwrap_or_default())),
    ]
}

impl Chat {
    /// The chat, changing the score through `editor`.
    pub fn new(host: Host, shared: Arc<Shared>, editor: Arc<dyn Editor + Send + Sync>) -> Chat {
        Chat {
            host,
            shared,
            editor,
        }
    }

    /// Sets the view to the conversation as it is.
    pub fn show(&self) -> Result<(), Error> {
        self.redraw()();
        Ok(())
    }

    /// What the model's thread calls as it writes: the view set again.
    fn redraw(&self) -> Arc<dyn Fn() + Send + Sync> {
        let (host, shared) = (self.host.clone(), self.shared.clone());
        Arc::new(move || {
            let _ = host.set_view(VIEW, properties(&shared));
        })
    }

    /// The user sends a question.
    fn submit(&self, question: &str) -> Result<(), Error> {
        let question = question.trim().to_owned();
        if question.is_empty() || self.shared.lock().running {
            return Ok(());
        }
        self.host.set_view(
            VIEW,
            vec![("question".into(), Value::String(String::new()))],
        )?;
        let settings = Settings::load(&self.host);
        if !settings.may_send() {
            self.shared.lock().waiting = Some((settings.server(), question));
            return Ok(());
        }
        agent::ask(
            &self.shared,
            settings,
            self.editor.clone(),
            question,
            self.redraw(),
        );
        Ok(())
    }

    /// The user allows the server they were asked about, and the question
    /// waiting for it goes.
    fn allow(&self) {
        let Some((server, question)) = self.shared.lock().waiting.take() else {
            return;
        };
        let mut settings = Settings::load(&self.host);
        if !settings.allowed.contains(&server) {
            settings.allowed.push(server);
        }
        if let Err(e) = self.host.set_settings(&settings.to_map()) {
            self.shared.lock().push(Entry::Error(format!(
                "the permission couldn't be saved: {}",
                e.message
            )));
            return;
        }
        agent::ask(
            &self.shared,
            settings,
            self.editor.clone(),
            question,
            self.redraw(),
        );
    }

    /// A callback of the view.
    pub fn callback(&self, callback: &str, args: &[Value]) -> Result<(), Error> {
        match (callback, args.first()) {
            ("send", Some(Value::String(question))) => self.submit(question)?,
            ("new-chat", _) => self.shared.clear(),
            ("stop", _) => self.shared.stop(),
            ("allow", _) => self.allow(),
            ("deny", _) => self.shared.lock().waiting = None,
            _ => return Ok(()),
        }
        self.show()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(p: &'a [(String, Value)], name: &str) -> &'a Value {
        &p.iter().find(|(n, _)| n == name).unwrap().1
    }

    #[test]
    fn thinking_is_left_out_of_what_shows() {
        assert_eq!(visible("<think>hmm</think>\nThe answer."), "The answer.");
        assert_eq!(visible("A <think>x</think>B"), "A B");
        assert_eq!(visible("<think>still thinking"), "");
        assert_eq!(visible("plain"), "plain");
    }

    /// The conversation as the view shows it: each entry's kind, words
    /// and time, the model's thinking left out, a server to allow as a
    /// question.
    #[test]
    fn the_view_shows_the_conversation() {
        let shared = Shared::default();
        let p = properties(&shared);
        assert_eq!(get(&p, "entries"), &Value::List(Vec::new()));
        assert_eq!(get(&p, "waiting"), &Value::String(String::new()));
        {
            let mut c = shared.lock();
            c.push(Entry::User("What key?".into()));
            c.push(Entry::Tool("read bars 1 to 4".into()));
            c.push(Entry::Assistant("<think>hmm</think>G major.".into()));
            c.push(Entry::Assistant("<think>still".into()));
            c.push(Entry::Error("the server didn't answer".into()));
            c.running = true;
            c.status = "Reading the score…".into();
        }
        let times: Vec<String> = shared.lock().lines.iter().map(|l| l.time.clone()).collect();
        let p = properties(&shared);
        let Value::List(entries) = get(&p, "entries") else {
            panic!()
        };
        let shown: Vec<_> = entries
            .iter()
            .map(|e| {
                let Value::Struct(f) = e else { panic!() };
                let names: Vec<&str> = f.iter().map(|(n, _)| n.as_str()).collect();
                assert_eq!(names, ["kind", "text", "time"]);
                (f[0].1.clone(), f[1].1.clone(), f[2].1.clone())
            })
            .collect();
        let s = |t: &str| Value::String(t.into());
        let kinds_and_texts = [
            ("user", "What key?"),
            ("tool", "read bars 1 to 4"),
            ("assistant", "G major."),
            ("assistant", "…"),
            ("error", "the server didn't answer"),
        ];
        let expected: Vec<_> = kinds_and_texts
            .iter()
            .zip(&times)
            .map(|((k, t), time)| (s(k), s(t), s(time)))
            .collect();
        assert_eq!(shown, expected);
        assert_eq!(get(&p, "running"), &Value::Bool(true));
        assert_eq!(get(&p, "status"), &s("Reading the score…"));
        shared.clear();
        shared.lock().waiting = Some(("api.example.com".into(), "Hi".into()));
        let p = properties(&shared);
        assert!(
            matches!(get(&p, "waiting"), Value::String(w) if w.starts_with("api.example.com isn't on this computer"))
        );
    }

    /// Sending: an empty question does nothing; one for a server away from
    /// this computer waits to be allowed, and Cancel forgets it; New Chat
    /// starts again.
    #[test]
    fn a_question_for_a_server_away_waits_and_new_chat_clears() {
        let shared = Arc::new(Shared::default());
        let chat = Chat::new(Host::detached(), shared.clone(), Arc::new(Host::detached()));
        chat.callback("send", &[Value::String("  ".into())])
            .unwrap();
        assert!(shared.lock().lines.is_empty() && !shared.lock().running);
        shared.lock().waiting = Some(("api.example.com".into(), "Hi".into()));
        chat.callback("deny", &[]).unwrap();
        assert!(shared.lock().waiting.is_none());
        shared.lock().push(Entry::User("hi".into()));
        chat.callback("new-chat", &[]).unwrap();
        assert!(shared.lock().lines.is_empty());
    }
}
