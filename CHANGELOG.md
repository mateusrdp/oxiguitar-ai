# Changelog

All notable changes to the AI plugin. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- The README and the manual say how to install the plugin with Homebrew on macOS.

## [1.0.0] - 2026-12-24

The first public, stable release, made for OxiGuitar 1.0. The versions before it were for testers and aren't supported.

### Changed

- Built on OxiGuitar's v1.0.0 SDK.

## [0.6.2] - 2026-12-20

### Changed

- **OxiGuitar's SDK v0.29.3** (from v0.29.0). The README and the manual's Requirements say OxiGuitar 0.29 or later, without the notes on what older releases of the plugin needed; the Cargo.toml comments no longer tell the SDK's history. Dependencies updated in Cargo.lock.
- Screenshots retaken in the dark theme, with the current window: the AI Settings window in the README and the manual.
- Screenshots retaken in the dark theme, with the current window: the AI tab.
- The README's and the manual's pictures of a conversation, in the dark theme (the manual's now its own file, ai-chat.png, instead of reusing the empty AI tab's).
- Fewer needless copies: clones the compiler doesn't need, and conversions that only cloned, are gone; the settings' comment no longer speaks of older versions.

### Security

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): a JSON value from untrusted input could overflow the stack, and a `RawValue` read from a map skipped validation.
- **serde 1.0.230**: the version we used (serde 1.0.229, with serde_core and serde_derive) was yanked from crates.io.

## [0.6.1] - 2026-12-07

### Added

- **The assistant knows the manuals** (#29). Ask where something is or how to do something in OxiGuitar or any plugin you have, and the model looks it up in that package's manual, read on the web from where the package says it is, and answers from it with the manual's address. A plugin that declares no manual is one it says it can't explain, pointing you to its developers. New tools for the model: `manuals` and `read_manual`. Needs OxiGuitar 0.29 (plugin interface 3.3).

### Changed

- The SDK is at its tag, `v0.29.0` (plugin interface 3.3), where the manuals change had named a commit of mateusrdp/oxiguitar#405 before the release. Nothing changes in how the plugin works.
- **jiff 1** (from 0.2, which Dependabot's #28 bumps): the clock time each chat message shows now comes from `jiff::ZonedDateTime`, as jiff 1 renamed `Zoned`. Nothing changes for the user.

## [0.6.0] - 2026-12-02

### Added

- **"AI can make mistakes"**, in small italics on a row of its own at the bottom of the AI tab, below the buttons.
- **Every feature within reach** (#26): the model is told about the tools OxiGuitar and its plugins now offer for everything they do (the palette's effects, dynamics and marks put exactly where asked, the Song, Track and Bar settings, the mixer, amp models, wah marks, pick strokes and fingers) and runs them with `list_tools` and `run_tool`. "Palm-mute every open low E of the rhythm guitar" and "turn the amp on for track 2" now work. It reads the effects bars hold, by the names those tools use, and names tracks by their name as well as their number. Each tool it runs is a change of its own for Undo. With an OxiGuitar that has mateusrdp/oxiguitar#373 (and the NAM, wah and picking releases that use it) for the new tools; on older ones the model sees the tools there are.

## [0.5.1] - 2026-11-30

### Changed

- **The chat fills its tab** (#19): the conversation takes the whole tab and follows the window and the tab as they are resized (with the OxiGuitar release that has mateusrdp/oxiguitar#360, where a plugin's panel fills its area). Your messages are blue and on the left, the model's green and on the right, each with the time it was written, and any of it can be selected and copied. The box you type in starts one line tall and grows with the text, or as tall as you drag the line above it. Send (Stop while the model works) and New Chat are icons beside it.

### Removed

- The hint shown while the chat was empty, the New Chat button above the chat, the "You" and "AI" labels and the Copy link on each answer (select the text and copy it instead).

## [0.5.0] - 2026-11-29

### Changed

- **Plugin interface 3.0** (mateusrdp/oxiguitar#358): the manifest asks for `"3.0"` and the SDK is at its tag, `v0.25.0`. Interface 3.0 keeps one version of every message and nothing for older plugins. It reads and writes the one score (free time is a plain field of a bar now) and runs tools with the one `Tool::run`. It needs OxiGuitar 0.25 or later, which no longer loads plugins built for interface 2.

## [0.4.0] - 2026-11-29

### Changed

- **Plugin interface 2.0** (mateusrdp/oxiguitar#346): the manifest asks for `"2.0"` and the SDK is at the tag `v0.24.0`. Interface 2.0 is 1.16 without the plugin UI OxiGuitar drew itself; nothing else changes for this plugin. It needs OxiGuitar 0.24 or later, which no longer loads plugins built for interface 1.

## [0.3.0] - 2026-11-25

### Changed

- **The chat and AI Settings are Slint views** (mateusrdp/oxiguitar#346): `ui/ai.slint` draws the AI tab (`Chat`) and the AI Settings window (`SettingsWindow`), with Slint's own text boxes, scroll view, lists and tabs. The plugin no longer draws on surfaces, measures text or keeps a text box of its own (`ui/text.rs` is gone), and no longer uses OxiGuitar's tabs and dialogs, which OxiGuitar 1.0 retires. The settings' six pages are tabs of a window that can be resized, with its own OK and Cancel. The conversation follows the newest answer unless you scroll up; Enter sends, Shift + Enter starts a new line, Escape stops the model. Get a key opens the provider's page in the browser. Needs OxiGuitar 0.23.0 or later (interface 1.16).

## [0.2.0] - 2026-11-25

### Changed

- **The plugin file is a tar archive** (mateusrdp/oxiguitar#347): `build-oxp.sh` packs `manifest.json` first and the library second (`plugin.so`, `plugin.dll` or `plugin.dylib`), as OxiGuitar 0.23 and later read plugin files, which older OxiGuitars can't load. The SDK is at OxiGuitar v0.23.0 (interface 1.16). `scripts/test-all.py` 1.1.0, as in every repository.
- **CI outlasts a slow Ubuntu mirror**: it installs packages with `scripts/apt-install.sh`, the same file as in every OxiGuitar repository. apt is stopped only when its downloads have not grown for 2 minutes, then tried again on the next mirror; while they grow, it may take as long as it needs (24 Nov 2026: fixed 5-minute tries failed jobs on mirrors at 80 to 185 kB/s).

## [0.1.1] - 2026-11-24

### Added

- **Every test with one command** (mateusrdp/oxiguitar#273): `scripts/test-all.py` builds and runs all of this repository's tests, and tests the plugin against the newest OxiGuitar release, with a progress bar, a summary to paste into an issue and a log to diagnose from. The manual has a Features page naming the tests of every feature (CI checks it) and a Testing page.
- **Skills** (#10): notes of your own the model reads when they fit, such as how you write a shuffle or what you never want in a bass line. Put a Markdown file in the `skills` folder beside OxiGuitar's `plugins` folder (`NAME.md` or `NAME/SKILL.md`, with an optional header giving a `name`, a `description` and `always: true`). The model is told each skill's name and description and loads the text when your request fits, so a small local model's context isn't spent on notes it doesn't need. The manual's "How to use it" page says where the folder is and how to write one.

### Changed

- **Plugins → AI Chat is gone** (mateusrdp/oxiguitar-ai#12): it did nothing, and the AI tab is already in the sidebar. The **Settings…** button is gone from the AI tab too, to clear the screen; **Plugins → AI Settings…** is the one way in.
- Built against the SDK of OxiGuitar 0.21.5 (its tag `v0.21.5`, interface 1.14) instead of a commit of its development branch. Nothing changes in how the plugin works.
- **The manual explains the ideas behind the plugin** (its overview, with pictures), shows how to use it with screenshots, says in Architecture and strategy what it can't do yet, what is left out on purpose and where help is wanted, and has a Credits page listing every project it uses, with links and thanks. The README has a plain-words introduction and a Credits section.

## [0.1.0] - 2026-11-20

### Added

- **The AI plugin** (mateusrdp/oxiguitar#227): a tab **AI** with a chat with a language model, on this computer (Ollama, llama.cpp, LM Studio) or hosted (OpenAI, Anthropic, Google, OpenRouter, any server speaking OpenAI's chat completions). The model reads the score and writes bars, adds tracks, changes bars' time, key, tempo and sections, sets the title, reads and moves the selection, and runs OxiGuitar's tools and other plugins'; each answer's changes are one change to undo. **AI Settings…** sets the server (each part of its address on its own), the key or its environment variable, the key's header, more headers, the model (or picks it from the server's list), the temperature, the most tokens, the timeout, the steps an answer may take, streaming and instructions of your own. A server away from this computer is used only once you allow it. Needs plugin interface 1.14.
