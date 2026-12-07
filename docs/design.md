# The AI plugin: design

mateusrdp/oxiguitar#227, as a proof of concept (Mateus, 20 Nov 2026): a plugin that talks to a language model, reads and writes the score, runs OxiGuitar's tools and answers the user, in a chat tab of its own with a settings window. Its other purpose is to find what the plugin interface still lacks before v1.0 freezes it; what it found became interface 1.14 (mateusrdp/oxiguitar#323).

## Decided by Mateus (20 Nov 2026)

- **One protocol: OpenAI's chat completions**, which local servers (llama.cpp, Ollama, LM Studio) and the hosted ones (OpenAI, and Anthropic's and Google's compatible endpoints) all speak. Paid services are supported with the user's own keys and anything else they need (headers, a query).
- **Presets fill the address, but every part is its own field**, saved on its own in `settings.json`: scheme, host, port, path, query, the key, the key's environment variable, header and prefix, more headers, the model, the temperature, the most tokens, the timeout, the steps, streaming, the user's instructions.
- **Privacy**: a server on this computer is used at once; one anywhere else only once the user allows it, asked in the chat, naming the server. The packages don't suggest the plugin.
- **The Flatpak** has no network: documented (`flatpak override --share=network`), the app's manifest unchanged.
- **The model may also run tools**, OxiGuitar's and other plugins' ("automate tasks and procedures"), and select bars; not File's entries (files stay the user's).
- **The core owns nothing of the plugin.** No chat widget, text box or hidden field in the core: the plugin drew its own on surfaces (interface 1.14) until plugins could bring their own UI; since interface 1.16 (mateusrdp/oxiguitar#346) the chat and the settings are views of its own Slint file, `ui/ai.slint`, with Slint's text boxes.
- One answer's changes are **one undoable change**; no preview to accept.
- **The key in `settings.json`** at this stage (no keyring); **the chat in memory only** (not saved with the score).
- HTTP: anything pure Rust and reliable. ureq 3 with rustls; rustls's cryptography is ring, the mature provider (it holds C and assembly: the pure-Rust providers, rustls-rustcrypto and graviola, are marked experimental or young). Mozilla's roots built in (webpki-roots), so nothing depends on the system's certificates. A server on this computer is plain HTTP and needs none of it.

## How it works

- `settings.rs`: the settings, the presets, the address built from its parts (`url`), whether the server is on this computer (`is_local`: `localhost`, `*.localhost`, loopback addresses; another computer on the network counts as away), the headers. `Settings::load` reads them from the host every time they are used, so the window's OK takes effect at once.
- `client.rs`: `POST {address}/chat/completions` with the conversation, the tools and `tool_choice: auto`; streamed (server-sent events, `Events` puts text and tool calls together by index, as OpenAI sends them; a server that sends whole objects or no index is understood too) or whole. `GET {address}/models` for the window's list. A server's error is a sentence with a hint (`server_error`).
- `notation.rs`: the score as the model reads and writes it. A bar is its beats separated by `|`; a beat is a duration (`w h q e s t x`, dots, `/3`) and what sounds: `r`, `string/fret` (string 1 the highest), `3/x` dead, `~` tied, a pitch (`C4`, put on the lowest fret free when the track has strings), `k36` a drum's General MIDI key, chords in brackets. The same notation both ways, so the model writes what it reads. `write_bars` checks everything before changing anything (strings, frets, a string twice in a beat, keys only on drum tracks) and reports bars that don't add up, which it still writes, as the editor does.
- `tools.rs`: the model's tools (`definitions`) and the instructions (`INSTRUCTIONS`), and `Workspace`, which works on a copy of the score and hands it back once (`flush`) at the end of the answer, or before a tool of OxiGuitar's runs or the selection moves, so they see the changes. `Editor` is the host's side, a fake in tests.
- Automation (mateusrdp/oxiguitar-ai#26): every feature of OxiGuitar and its plugins is a tool with an options schema that `list_tools` shows and `run_tool` runs, owned by the repository that has the feature (decided by Mateus, 1 Dec 2026: no AI code anywhere else). The instructions name the core's `palette`, `song`, `track`, `bar`, `beat` and `note` tools and the plugins' (NAM's `amp`, the wah's marks, the picking tools), and tell the model to prefer them to rewriting bars, which loses effects. `read_bars` adds a line of the effects a bar's notes and beats have, by the palette tool's ids (`notation::voice_effects`), so the model sees what it can change. Tracks are named by number or name in every tool, read with the SDK's `automation::track`, as OxiGuitar's own tools read them. The plugin's own tools (`write_bars`, `add_track`, `set_bars`, `set_info`) stay, so a piece written in one answer is still one change; a tool run with `run_tool` is a change of its own.
- `agent.rs`: the conversation (`Shared`: what the chat shows and what the model is sent) and the model's turn, on a thread of its own: the request, the answer streamed into the chat (drawn again at most every 80 ms), each tool call run and its result sent back, until the model answers without a call or its steps run out; Stop and New Chat end a turn (a generation number keeps an old turn's results out).
- `skills.rs` (mateusrdp/oxiguitar-ai#10): the user's own notes. A skill is `NAME.md` or `NAME/SKILL.md` in the `skills` folder (a shared folder of the manifest, beside `plugins`, so `Host::folder("skills")` gives the user's and the system's), with an optional header (`name`, `description`, `always`). `load` reads the folders when a question is sent, the user's first, and the first of a name wins; a file over 64 KiB, empty or not UTF-8 text is left out and said in the chat. `prompt` tells the model each on-request skill's name and description, and holds the text of the `always` ones; the `use_skill` tool, offered only when there is a skill to load, gives the rest on request, so a small model's context holds only what it asked for. The layout follows other assistants' skills so a folder can be shared; nothing else of theirs (scripts, resources, tool permissions) is read.
- `ui/ai.slint`: the views. `Chat`, the panel: a New Chat button (the settings are in the Plugins menu only), the conversation in a scroll view that follows the newest unless scrolled up, each answer with Copy; the question waiting for the user's permission; a text box where Enter sends, Shift + Enter starts a new line and Escape stops the model; Send, or Stop while the model works. `SettingsWindow`: six tabs, OK and Cancel.
- `ui/chat.rs`: what the panel shows (`properties`), set again from the model's thread as it writes, and what its callbacks do.
- `ui/settings_window.rs`: the window's draft: what it shows, the texts set only when the window opens or a preset or a listed model fills them (never back under the user's caret), the key hidden unless Show the Key is ticked; the server's models listed on a thread of its own; OK keeps the draft, Cancel or closing the window forgets it.
- `links.rs`: the preset's page for keys, opened in the browser (`https` only) when the user clicks it.

## Skills (mateusrdp/oxiguitar-ai#10, 24 Nov 2026)

The issue asks for a way to use skills, important with local models, so the user can reuse composition preferences and habit directives. Taken as: text files of the user's own, which the model loads when they fit. Not decided by Mateus yet; open to change:

- **Files, not settings.** One box of instructions already exists (AI Settings); skills are many notes, each for one kind of request, kept as files the user edits in any editor, copies and shares.
- **Loaded on request.** Listing every note in every request would fill a small local model's context. The model gets names and descriptions and asks for the text (`use_skill`), as it asks for the score's bars.
- **`always: true`** for habits that hold for every request; the cost is the text in every request.
- **Plain text only.** A skill holds no scripts or tools: the model's tools stay the plugin's own, and nothing a skill says runs by itself.
- **Read at each question**, so edits apply at once and nothing is cached or watched.
- Skills go to the server with the chat, so the privacy rule covers them: a server away from this computer gets them only once allowed.

## Manuals (mateusrdp/oxiguitar-ai#29, 6 Dec 2026)

The issue: the assistant answers where things are and how to do them, in OxiGuitar and in every plugin, from each installed package's manual; every plugin declares its homepage and its manual; without a manual, the assistant says it doesn't know and points to the developers.

Decided by Mateus (6 Dec 2026): manuals are read **online**, from where each package's manifest says its manual is; every repository declares it.

- OxiGuitar 0.29 (interface 3.3, mateusrdp/oxiguitar#405) gives the manifest a `manual` key and plugins `Host::packages`: OxiGuitar first, then every plugin in use, each with its description, homepage and manual. `Editor::packages` is the tools' side.
- `manuals.rs`: a manual is read in one request, from mdBook's `print.html` beside its address (every chapter on one page; our manuals are all mdBook books) or, when that isn't there, from the address itself. html2text (on html5ever) turns the HTML into lines; a line starting with `#` is a heading unless it is in a code block. The sections are kept in the `Library` in `Shared` for the session; a manual that couldn't be read is tried again next time.
- Tools: `manuals` lists the packages; `read_manual` gives the contents, the five sections best matching a search (each cut to 1500 characters), or one section whole (cut at 12,000). The search counts whole words starting with each word asked for, three-letter words and longer, a word in a title thrice.
- The instructions tell the model to look things up rather than guess, to give the manual's address, and, for a package without a manual, to say it doesn't know and send the user to its developers.

Chosen by me, open to change:

- **No permission question for a manual's site.** Reading a manual sends only the request for the page, nothing of the user's; the privacy rule's question is about sending the conversation and the score. The README and the manual say so.
- **The whole book in one request**, not page by page: one request per manual a session, and the search sees every chapter.
- **Section numbers, not links to pages**, in the answers: the whole-book page holds no page addresses, so the model gives the manual's address.


- Skills from the chat ("save this as a skill"), and a skills page in AI Settings listing what was found.

- The conversation saved with the score (plugin data on the score, kept in the `.oxg`).
- A keyring for keys.
- Anthropic's own Messages API and Google's own API, for what their OpenAI-compatible endpoints leave out.
- Selecting text in the conversation (Copy takes a whole answer now); a preview of the changes before they are kept.
- The model hearing the playback position, or playing the score.
- A small model of our own, fine-tuned to write tablature (the issue's hope).
