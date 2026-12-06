// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The manuals of OxiGuitar and its plugins (oxiguitar-ai#29), so the
//! model answers where things are and how to do them from what each
//! package's own manual says.
//!
//! OxiGuitar lists what is installed, each package with the web address
//! of its manual (`Host::packages`, from the manifests' `manual`). A
//! manual is read from there when the model first asks for it, cut into
//! its sections at its headings, and kept for the rest of the session:
//! manuals don't change while OxiGuitar runs.
//!
//! The whole of a manual is read in one request. Our manuals are mdBook
//! books, whose `print.html` holds every chapter on one page; for any
//! other manual, that page isn't there and the address itself is read.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use html2text::render::RichAnnotation;

/// The most of a manual read: far more than any manual's text, and a cap
/// on a server that sends without end.
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// The width lines are wrapped at: wide, as only the model reads them.
const WIDTH: usize = 120;

/// A manual, read into its sections.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manual {
    /// Its sections, in order.
    pub sections: Vec<Section>,
}

/// A section of a manual: a heading and the text up to the next one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Section {
    /// The heading.
    pub title: String,
    /// The heading's level, 1 for a chapter; 0 for any text before the
    /// first heading.
    pub level: usize,
    /// The text under it, without the heading.
    pub text: String,
}

impl Manual {
    /// Reads a manual from its page, HTML: a section at every heading,
    /// except a line of a code block that only looks like one.
    pub fn from_html(html: &[u8]) -> Result<Manual, String> {
        let lines = html2text::config::rich()
            .lines_from_read(html, WIDTH)
            .map_err(|e| format!("its page can't be read as HTML ({e})"))?;
        let mut sections = vec![Section::default()];
        for line in lines {
            let mut text = String::new();
            let mut code = false;
            for s in line.tagged_strings() {
                code |= s
                    .tag
                    .iter()
                    .any(|t| matches!(t, RichAnnotation::Preformat(_)));
                text.push_str(&s.s);
            }
            let level = text.chars().take_while(|&c| c == '#').count();
            if !code && level > 0 && text[level..].starts_with(' ') {
                sections.push(Section {
                    title: text[level..].trim().to_owned(),
                    level,
                    text: String::new(),
                });
            } else if let Some(last) = sections.last_mut() {
                last.text.push_str(text.trim_end());
                last.text.push('\n');
            }
        }
        for s in &mut sections {
            s.text = tidy(&s.text);
        }
        sections.retain(|s| !s.title.is_empty() || !s.text.is_empty());
        Ok(Manual { sections })
    }

    /// The table of contents: a line a section, numbered from 1 and
    /// indented by level.
    pub fn contents(&self) -> String {
        let mut out = String::new();
        for (i, s) in self.sections.iter().enumerate() {
            let indent = "  ".repeat(s.level.saturating_sub(1));
            let title = if s.title.is_empty() {
                "(before the first heading)"
            } else {
                &s.title
            };
            out.push_str(&format!("{indent}{}. {title}\n", i + 1));
        }
        out
    }

    /// The sections that best match `words`, best first, at most `most`:
    /// those holding more of the words first, then those holding them
    /// more often, a word in the title counting thrice. A word of the
    /// manual matches when it starts with one of `words` ("install" finds
    /// "installing"); words shorter than three letters are left out.
    pub fn search(&self, words: &str, most: usize) -> Vec<usize> {
        let wanted: Vec<String> = split_words(words)
            .filter(|w| w.chars().count() > 2)
            .collect();
        let count = |text: &str, w: &str| split_words(text).filter(|t| t.starts_with(w)).count();
        let mut found: Vec<(usize, usize, usize)> = self
            .sections
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let mut held = 0;
                let mut score = 0;
                for w in &wanted {
                    let n = 3 * count(&s.title, w) + count(&s.text, w).min(5);
                    held += usize::from(n > 0);
                    score += n;
                }
                (held > 0).then_some((i, held, score))
            })
            .collect();
        found.sort_by(|a, b| (b.1, b.2).cmp(&(a.1, a.2)).then(a.0.cmp(&b.0)));
        found.into_iter().take(most).map(|(i, ..)| i).collect()
    }

    /// The section `which` names: its number from 1, or its title (case
    /// aside, the first that is it, else the first that holds it).
    pub fn find(&self, which: &str) -> Option<usize> {
        let which = which.trim();
        if let Ok(n) = which.parse::<usize>() {
            return (1..=self.sections.len()).contains(&n).then(|| n - 1);
        }
        let which = which.to_lowercase();
        let titles: Vec<String> = self
            .sections
            .iter()
            .map(|s| s.title.to_lowercase())
            .collect();
        titles
            .iter()
            .position(|t| *t == which)
            .or_else(|| titles.iter().position(|t| t.contains(&which)))
    }
}

/// The words of `text`, lowercase.
fn split_words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

/// `text` without blank lines at either end, and at most one between
/// paragraphs.
fn tidy(text: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            blank = !out.is_empty();
        } else {
            if blank {
                out.push('\n');
                blank = false;
            }
            out.push_str(line);
            out.push('\n');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// The page holding the whole of the manual at `address`: mdBook's
/// `print.html` in the folder the address is in.
pub fn whole_book(address: &str) -> String {
    let host_end = address.find("://").map_or(0, |i| i + 3);
    let folder = match address[host_end..].rfind('/') {
        Some(i) => &address[..host_end + i + 1],
        None => return format!("{address}/print.html"),
    };
    format!("{folder}print.html")
}

/// Reads a web page: its bytes, `None` when the server says it isn't
/// there, or why it couldn't be read.
pub type Fetch = dyn Fn(&str) -> Result<Option<Vec<u8>>, String> + Send + Sync;

/// Reads a web page with an HTTP GET: nothing is sent but the address.
pub fn fetch(address: &str) -> Result<Option<Vec<u8>>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_global(Some(Duration::from_secs(60)))
        .user_agent(concat!("oxiguitar-ai/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut answer = agent.get(address).call().map_err(|e| e.to_string())?;
    match answer.status().as_u16() {
        200..=299 => {}
        404 | 410 => return Ok(None),
        status => return Err(format!("the server answered {status}")),
    }
    let mut bytes = Vec::new();
    answer
        .body_mut()
        .as_reader()
        .take(MAX_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(Some(bytes))
}

/// The manuals read this session, by address.
pub struct Library {
    fetch: Box<Fetch>,
    read: Mutex<HashMap<String, Arc<Manual>>>,
}

impl Default for Library {
    fn default() -> Library {
        Library::with_fetch(Box::new(fetch))
    }
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Library").finish_non_exhaustive()
    }
}

impl Library {
    /// A library reading pages with `fetch`, a stand-in in tests.
    pub fn with_fetch(fetch: Box<Fetch>) -> Library {
        Library {
            fetch,
            read: Mutex::default(),
        }
    }

    /// The manual at `address`, read now or earlier this session. A manual
    /// that couldn't be read is tried again the next time.
    pub fn manual(&self, address: &str) -> Result<Arc<Manual>, String> {
        let read = |a: &str| {
            self.read
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(a)
                .cloned()
        };
        if let Some(m) = read(address) {
            return Ok(m);
        }
        let whole = whole_book(address);
        let page = match (self.fetch)(&whole) {
            Ok(Some(page)) => page,
            // No whole-book page: not an mdBook, or not one of ours.
            Ok(None) | Err(_) if whole != address => (self.fetch)(address)
                .map_err(|e| format!("the manual at {address} couldn't be read: {e}"))?
                .ok_or_else(|| format!("the manual at {address} isn't there (404)"))?,
            Ok(None) => return Err(format!("the manual at {address} isn't there (404)")),
            Err(e) => return Err(format!("the manual at {address} couldn't be read: {e}")),
        };
        let manual = Arc::new(
            Manual::from_html(&page).map_err(|e| format!("the manual at {address}: {e}"))?,
        );
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(address.to_owned(), manual.clone());
        Ok(manual)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small book as mdBook prints it: a menu title, chapters, a code
    /// block whose comment looks like a heading.
    pub(crate) const BOOK: &str = r##"<!DOCTYPE html><html><body>
<div id="menu-bar"><h1 class="menu-title">NAM plugin manual</h1></div>
<main>
<h1 id="nam"><a class="header" href="#nam">NAM</a></h1>
<p>Plays a track through a neural amp model.</p>
<h2 id="turning-it-on"><a class="header" href="#turning-it-on">Turning it on</a></h2>
<p>Open the <strong>Track</strong> tab and tick <em>Amp</em>. Pick a model file.</p>
<pre><code># the models folder
ls ~/.local/share/oxiguitar/nam
</code></pre>
<h1 id="installing"><a class="header" href="#installing">Installing</a></h1>
<ul><li>Linux: apt install oxiguitar-nam</li><li>Windows: unzip the file</li></ul>
</main></body></html>"##;

    #[test]
    fn a_book_is_cut_at_its_headings_but_not_in_code() {
        let m = Manual::from_html(BOOK.as_bytes()).unwrap();
        let titles: Vec<(&str, usize)> = m
            .sections
            .iter()
            .map(|s| (s.title.as_str(), s.level))
            .collect();
        assert_eq!(
            titles,
            [
                ("NAM plugin manual", 1),
                ("NAM", 1),
                ("Turning it on", 2),
                ("Installing", 1)
            ]
        );
        let on = &m.sections[2].text;
        assert!(on.contains("tick Amp"), "{on}");
        assert!(on.contains("# the models folder"), "{on}");
        assert!(m.sections[3].text.contains("apt install oxiguitar-nam"));
        assert_eq!(
            m.contents(),
            "1. NAM plugin manual\n2. NAM\n  3. Turning it on\n4. Installing\n"
        );
    }

    #[test]
    fn search_puts_the_sections_holding_most_words_first() {
        let m = Manual::from_html(BOOK.as_bytes()).unwrap();
        assert_eq!(m.search("how do I turn on the amp model", 5)[0], 2);
        assert_eq!(m.search("install on Windows", 1), [3]);
        assert!(m.search("zzz", 5).is_empty());
        assert_eq!(m.find("3"), Some(2));
        assert_eq!(m.find("installing"), Some(3));
        assert_eq!(m.find("turning"), Some(2));
        assert_eq!(m.find("9"), None);
        assert_eq!(m.find("chords"), None);
    }

    #[test]
    fn the_whole_book_is_print_html_beside_the_address() {
        for (address, whole) in [
            ("https://a.org/nam/", "https://a.org/nam/print.html"),
            (
                "https://a.org/nam/index.html",
                "https://a.org/nam/print.html",
            ),
            ("https://a.org", "https://a.org/print.html"),
            ("https://a.org/", "https://a.org/print.html"),
        ] {
            assert_eq!(whole_book(address), whole, "{address}");
        }
    }

    #[test]
    fn a_manual_is_read_once_from_its_whole_book_or_its_own_page() {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let heard = asked.clone();
        let library = Library::with_fetch(Box::new(move |a: &str| {
            heard.lock().unwrap().push(a.to_owned());
            match a {
                "https://a.org/nam/print.html" | "https://b.org/help.html" => {
                    Ok(Some(BOOK.as_bytes().to_vec()))
                }
                "https://c.org/down/print.html" => Err("refused".into()),
                _ => Ok(None),
            }
        }));
        assert_eq!(
            library.manual("https://a.org/nam/").unwrap().sections.len(),
            4
        );
        library.manual("https://a.org/nam/").unwrap();
        assert!(library.manual("https://b.org/help.html").is_ok());
        let gone = library.manual("https://c.org/down/").unwrap_err();
        assert!(gone.contains("isn't there"), "{gone}");
        assert_eq!(
            *asked.lock().unwrap(),
            [
                "https://a.org/nam/print.html",
                "https://b.org/print.html",
                "https://b.org/help.html",
                "https://c.org/down/print.html",
                "https://c.org/down/",
            ]
        );
    }
}
