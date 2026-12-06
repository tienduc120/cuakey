# CuaKey

Type Vietnamese on Windows. CuaKey is a small, free Vietnamese keyboard: switch it on, type in any app, and the accents appear as you type, so `Vieejt Nam` becomes **Việt Nam**.

<a href="https://apps.microsoft.com/detail/9N8VN97FF4L0"><img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft" width="200"></a>

## Install

Open Terminal and run:

```
winget install cuakey
```

If winget lists more than one match, use the Store ID instead: `winget install 9N8VN97FF4L0`.
Or click the badge above to get it from the Microsoft Store. Both give you the Store version: signed by Microsoft, so Windows trusts it, and it updates itself.

## Use

1. Open CuaKey from the Start menu. It sits in the tray next to the clock, and starts with Windows from then on (you can turn that off in the settings).
2. Press **Ctrl+Shift**, or click the tray icon, to switch between Vietnamese and English.
3. Type in Telex: `aa` â, `aw` ă, `ee` ê, `oo` ô, `ow` ơ, `uw` ư, `dd` đ, and the tones `s` sắc, `f` huyền, `r` hỏi, `x` ngã, `j` nặng. VNI and Simple Telex are in the settings.
4. Press **Ctrl+Shift+F5**, or double-click the tray icon, to open the settings.

![The CuaKey control panel](docs/images/ui-sample.png)

## Why CuaKey

- **Game-friendly.** Vietnamese applies only in real text boxes, so game keys like WASD and skill hotkeys are never turned into ư or â. To type Vietnamese in a game's own chat, add the game to the always-on list.
- **A w at the start of a word stays w.** In Telex, `windows` and `web` type as they are instead of starting with ư. This can be turned off in Settings.
- **Never in password boxes.**
- **No Vietnamese on other keyboard layouts.** With a Japanese or any other non-English layout active, keys pass through as typed, so you can keep an English and a Japanese keyboard side by side. This is the "Type with other keyboard layouts" setting.
- **No switching between apps.** The language stays as you set it when you move between apps; per-app memory is off unless you turn it on.

## Features

- Telex, VNI and Simple Telex.
- Five code tables: Unicode, TCVN3, VNI Windows, Unicode Composite and CP1258.
- Spell check that restores the keys you typed when a word is not Vietnamese.
- Macros in a `macros.txt` file, compatible with OpenKey and UniKey.
- Code table conversion, and quick convert from the clipboard.
- An English or Vietnamese interface, light or dark (the button in the settings window's corner); windows reopen where you closed them.

## The zip version

Download the zip from [Releases](https://github.com/tienduc120/cuakey/releases), unpack it, and run `cuakey.exe`.
It is not code-signed: if SmartScreen warns about it, choose "More info", then "Run anyway"; Smart App Control blocks it.
Unlike the Store version, it can run as administrator, to type into apps that run as administrator.
Moving from the zip to the Store: turn off "Start with Windows" in the zip version and exit it first, so only one CuaKey starts with Windows.

## Uninstall

- Store version: uninstall CuaKey in Settings > Apps; its settings and macros go with it.
- Zip version: turn off "Start with Windows" in the settings, choose Exit from the tray menu, and delete the folder. Settings and macros stay in `%APPDATA%\CuaKey`.

CuaKey sends nothing over the network; see the [privacy policy](PRIVACY.md).

## How it works

- A low-level keyboard hook sees each key, and `SendInput` replaces the text it changes.
- UI Automation tells a text box from a password box or a game, so Vietnamese applies only where text is typed.
- The typing engine is written in Rust from scratch and checked against OpenKey's behaviour with `cargo xtask compare-openkey`.
- Windows open in a separate process, so the background process stays small.

## Build

```
cargo build --release -p cuakey-desktop
cargo xtask verify
cargo nextest run
cargo xtask msix              # the Store package, in target/msix
cargo xtask msix --register   # or try it packaged on this PC (Developer Mode)
```

## Contributing

Changes follow the rules in [AGENTS.md](AGENTS.md).
Run `lefthook install` once per clone to set up the git hooks.
Commits use Conventional Commits.
A change to typing keeps `cargo xtask compare-openkey` green.

## License

MIT, Copyright (c) 2026 Luu Tien Duc. See [LICENSE](LICENSE).

## Credits

This project stands on public work. Material that is copied or adapted is listed in [NOTICE.md](NOTICE.md) with its license; this section thanks everyone whose work shaped a decision, whether or not any text was copied.

**Used**

- [rust-base](https://github.com/tienduc120/rust-base): the project standard whose rules, gates, and skills this repository follows.
- The Rust project: the language, cargo, rustfmt, clippy, and rustdoc.
- The character charts the code tables are written from: Unicode's [CP1258 mapping](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1258.TXT), the [TCVN 5712 (VSCII) chart](https://en.wikipedia.org/wiki/VSCII), and the [VNI Windows chart](https://vietunicode.sourceforge.net/charset/) of the Vietnamese Unicode FAQs.
- Crates we depend on: [tokio](https://github.com/tokio-rs/tokio), tokio-util, [serde](https://github.com/serde-rs/serde), [thiserror](https://github.com/dtolnay/thiserror), [anyhow](https://github.com/dtolnay/anyhow), [tracing](https://github.com/tokio-rs/tracing), [tracing-subscriber](https://github.com/tokio-rs/tracing), [jiff](https://github.com/BurntSushi/jiff), [clap](https://github.com/clap-rs/clap), [proc-macro2](https://github.com/dtolnay/proc-macro2), [syn](https://github.com/dtolnay/syn), [cargo_metadata](https://github.com/oli-obk/cargo_metadata), [toml and toml_edit](https://github.com/toml-rs/toml), [walkdir](https://github.com/BurntSushi/walkdir), [serde_json](https://github.com/serde-rs/json), [windows](https://github.com/microsoft/windows-rs) (Microsoft), [egui](https://github.com/emilk/egui) and its [eframe](https://github.com/emilk/egui/tree/main/crates/eframe), [rfd](https://github.com/PolyMeilex/rfd), [winresource](https://github.com/BenjaminRi/winresource) for the executable's icons and version information, and [cc](https://github.com/rust-lang/cc-rs) for the comparison tool only.
- [OpenKey](https://github.com/tuyenvm/OpenKey) (Mai Vu Tuyen): the typing behaviour CuaKey is compared against, as a black box, by a local tool in `tools/openkey-compare`. Its sources are fetched and built on the developer's machine; none of its code is copied.
- Developer tools we run, not copy: [cargo-nextest](https://github.com/nextest-rs/nextest), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (Embark Studios), [cargo-shear](https://github.com/Boshen/cargo-shear), [typos](https://github.com/crate-ci/typos), [lefthook](https://github.com/evilmartians/lefthook) (Evil Martians), [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), [zizmor](https://github.com/zizmorcore/zizmor), [taiki-e/install-action](https://github.com/taiki-e/install-action), [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache), [actions/upload-artifact](https://github.com/actions/upload-artifact), and MakeAppx and MakePri from the Windows SDK (Microsoft) for the Store package.

**Referenced for design** (no code copied)

| Source                                                                                                                          | What shaped us                                                                                                        |
| ------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| [go-base](https://github.com/tienduc120/go-base)                                                                                 | the whole shape: every rule proven by a fixture, one command surface, the agent guard, the layer rules                |
| [matklad&#39;s cargo xtask](https://github.com/matklad/cargo-xtask)                                                              | tooling written in Rust and run with `cargo xtask` instead of Make                                                  |
| [zed](https://github.com/zed-industries/zed)                                                                                     | forbidden crate edges checked from the dependency graph; no `mod.rs` files                                          |
| [openai/codex](https://github.com/openai/codex)                                                                                  | `unwrap_used`/`expect_used` at deny with test exemptions; cargo-deny `wrappers`; the clean-worktree check in CI |
| [astral-sh/uv](https://github.com/astral-sh/uv) and [ruff](https://github.com/astral-sh/ruff)                                     | `CARGO_BUILD_WARNINGS=deny`; nextest timeouts; agent rules on panics, `#[expect]`, and exhaustive matches         |
| [rust-analyzer](https://github.com/rust-lang/rust-analyzer)                                                                      | tidy checks as tests in xtask; new dependencies and public items as architectural changes                             |
| [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)                                              | lint posture, `#[expect]` over `#[allow]`, errors per layer, Rust-shaped code from agents                         |
| [How To Code It: hexagonal architecture in Rust](https://www.howtocodeit.com/articles/master-hexagonal-architecture-rust)        | ports as traits with explicit `Send` futures, generics over `dyn`                                                 |
| [AGENTS.md](https://agents.md)                                                                                                   | the shared agent instruction format                                                                                   |
| [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)                                                    | no `catch_unwind`, no code before `main`, lowercase hex literals                                                  |
| [Chromium Rust documents](https://chromium.googlesource.com/chromium/src/+/main/docs/rust/)                                      | unsafe kept to one opted-in crate, each block justified                                                               |
| [Android lint configuration](https://android.googlesource.com/platform/build/soong/+/HEAD/rust/config/lints.go)                  | `undocumented_unsafe_blocks` and `unsafe_op_in_unsafe_fn` at deny; overflow checks on                             |
| [Fuchsia Rust API rubric](https://fuchsia.dev/fuchsia-src/development/api/rust)                                                  | `Debug` on every public type; unsafe operations in their own blocks                                                 |
| [Linux kernel Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)                                       | `SAFETY:` comments, named cast targets, the unsafe lint set                                                         |
| [ANSSI Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)                                                           | no assert in production, no deliberate leaks, overflow checks never off, no build flags from the environment          |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) and [Rust Style Guide](https://doc.rust-lang.org/style-guide/) | lowercase error messages, acronyms as one word, no `#[path]`                                                        |
| [Rust Foundation safety-critical coding guidelines](https://coding-guidelines.arewesafetycriticalyet.org/) (draft)               | no `as _` casts                                                                                                     |
| [Canonical Rust best practices](https://canonical.github.io/rust-best-practices/)                                                | lowercase hex literals, unsafe discipline                                                                             |
| [egui-winit window settings](https://github.com/emilk/egui/blob/main/crates/egui-winit/src/window_settings.rs)                   | a window's place kept in physical pixels with its monitor's scale, and set again once the window exists               |
