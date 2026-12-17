use super::{ElementFlags, ElementProps, classify, style_says_password};
use crate::FocusClass;

// UI Automation control type ids.
const BUTTON: i32 = 50000;
const CHECK_BOX: i32 = 50002;
const COMBO_BOX: i32 = 50003;
const EDIT: i32 = 50004;
const HYPERLINK: i32 = 50005;
const LIST_ITEM: i32 = 50007;
const LIST: i32 = 50008;
const MENU_ITEM: i32 = 50011;
const SLIDER: i32 = 50015;
const TAB_ITEM: i32 = 50019;
const TEXT: i32 = 50020;
const TREE_ITEM: i32 = 50024;
const CUSTOM: i32 = 50025;
const GROUP: i32 = 50026;
const DATA_ITEM: i32 = 50029;
const DOCUMENT: i32 = 50030;
const WINDOW: i32 = 50032;
const PANE: i32 = 50033;
const TABLE: i32 = 50036;

/// `ES_PASSWORD`, the edit window style that hides what is typed.
const ES_PASSWORD: isize = 0x20;

const ENABLED: ElementFlags = ElementFlags {
    password: false,
    enabled: true,
    text_edit: false,
};

/// An enabled control of `control_type` in `process`, with nothing else known about it.
fn element(control_type: i32, process: &str, class_name: &str) -> ElementProps {
    ElementProps {
        control_type,
        flags: ENABLED,
        value_read_only: None,
        class_name: class_name.to_owned(),
        process: process.to_owned(),
        es_password: false,
    }
}

#[test]
fn chrome_input() {
    let input = ElementProps {
        value_read_only: Some(false),
        ..element(EDIT, "chrome.exe", "")
    };

    assert_eq!(
        classify(&input),
        FocusClass::Text,
        "a web page's text field takes typing"
    );
}

#[test]
fn chrome_search_box_with_suggestions() {
    // Google's and YouTube's search boxes are marked as combo boxes, since they show suggestions, and Chrome reports
    // each as a combo box with a writable value.
    let search = ElementProps {
        value_read_only: Some(false),
        ..element(COMBO_BOX, "chrome.exe", "")
    };

    assert_eq!(
        classify(&search),
        FocusClass::Text,
        "a search box that shows suggestions takes typing"
    );
}

#[test]
fn a_control_that_says_nothing_takes_typing() {
    let game = element(PANE, "game.exe", "");
    let java_window = element(WINDOW, "javaw.exe", "SunAwtFrame");
    let custom = element(CUSTOM, "app.exe", "");
    let unknown_type = element(0, "", "");

    assert_eq!(
        [&game, &java_window, &custom, &unknown_type].map(classify),
        [FocusClass::Text; 4],
        "a pane, a window, a custom control and a control of an unknown type may be text boxes, so they take typing"
    );
}

#[test]
fn a_read_only_value_without_text_editing_takes_no_typing() {
    let dropdown = ElementProps {
        value_read_only: Some(true),
        ..element(COMBO_BOX, "chrome.exe", "")
    };
    let editable_combo_box = ElementProps {
        flags: ElementFlags {
            text_edit: true,
            ..ENABLED
        },
        value_read_only: Some(true),
        ..element(COMBO_BOX, "chrome.exe", "")
    };

    assert_eq!(
        classify(&dropdown),
        FocusClass::NotText,
        "a dropdown whose value is read-only takes no typing"
    );
    assert_eq!(
        classify(&editable_combo_box),
        FocusClass::Text,
        "the text-edit pattern outweighs a value that says read-only"
    );
}

#[test]
fn controls_that_never_take_typing() {
    let writable = [
        BUTTON, CHECK_BOX, HYPERLINK, LIST, LIST_ITEM, MENU_ITEM, SLIDER, TAB_ITEM, TEXT, TREE_ITEM, DATA_ITEM, TABLE,
    ]
    .map(|control_type| ElementProps {
        value_read_only: Some(false),
        ..element(control_type, "chrome.exe", "")
    });

    assert_eq!(
        writable.each_ref().map(classify),
        [FocusClass::NotText; 12],
        "a button, checkbox, link, list, list item, menu item, slider, tab, label, tree item, grid row or table takes no \
         typing, even when it says its value is writable"
    );
}

#[test]
fn chrome_password() {
    let password = ElementProps {
        flags: ElementFlags {
            password: true,
            ..ENABLED
        },
        value_read_only: Some(false),
        ..element(EDIT, "chrome.exe", "")
    };

    assert_eq!(
        classify(&password),
        FocusClass::Password,
        "a web page's password field is never typed into"
    );
}

#[test]
fn chrome_page_body() {
    let page = ElementProps {
        value_read_only: Some(true),
        ..element(DOCUMENT, "chrome.exe", "Chrome_RenderWidgetHostHWND")
    };

    assert_eq!(
        classify(&page),
        FocusClass::NotText,
        "a page body whose value is read-only, with no text-edit pattern, takes no typing"
    );
}

#[test]
fn contenteditable() {
    let editor = ElementProps {
        flags: ElementFlags {
            text_edit: true,
            ..ENABLED
        },
        value_read_only: Some(true),
        ..element(DOCUMENT, "chrome.exe", "")
    };

    assert_eq!(
        classify(&editor),
        FocusClass::Text,
        "the text-edit pattern marks a document that takes typing, even when its value says read-only"
    );
}

#[test]
fn notepad_edit() {
    let classic = ElementProps {
        value_read_only: Some(false),
        ..element(EDIT, "notepad.exe", "Edit")
    };
    let document = ElementProps {
        flags: ElementFlags {
            text_edit: true,
            ..ENABLED
        },
        value_read_only: Some(false),
        ..element(DOCUMENT, "notepad.exe", "RichEditD2DPT")
    };

    assert_eq!(
        classify(&classic),
        FocusClass::Text,
        "a classic edit window takes typing"
    );
    assert_eq!(
        classify(&document),
        FocusClass::Text,
        "the new Notepad's document says it is writable and takes typing"
    );
}

#[test]
fn only_a_document_needs_evidence_of_editing() {
    let silent_document = element(DOCUMENT, "firefox.exe", "");
    let writable_document = ElementProps {
        value_read_only: Some(false),
        ..element(DOCUMENT, "winword.exe", "")
    };
    let silent_edit = element(EDIT, "notepad.exe", "Edit");

    assert_eq!(
        classify(&silent_document),
        FocusClass::NotText,
        "a document with no Value pattern and no text-edit pattern shows nothing that takes typing"
    );
    assert_eq!(
        classify(&writable_document),
        FocusClass::Text,
        "a document whose value is writable takes typing"
    );
    assert_eq!(
        classify(&silent_edit),
        FocusClass::Text,
        "an edit box takes typing unless it says it is read-only"
    );
}

#[test]
fn win32_password_edit() {
    let password = ElementProps {
        es_password: true,
        ..element(EDIT, "mstsc.exe", "Edit")
    };

    assert_eq!(
        classify(&password),
        FocusClass::Password,
        "a classic edit with the password style is a password box even when UI Automation does not say so"
    );
}

#[test]
fn excel_cell() {
    let cell = element(DATA_ITEM, "excel.exe", "");
    let elsewhere = element(DATA_ITEM, "explorer.exe", "");

    assert_eq!(
        classify(&cell),
        FocusClass::Text,
        "typing into a selected Excel cell edits it"
    );
    assert_eq!(
        classify(&elsewhere),
        FocusClass::NotText,
        "a data item outside Excel is a row in a list"
    );
}

#[test]
fn console() {
    let console = element(PANE, "cmd.exe", "ConsoleWindowClass");

    assert_eq!(classify(&console), FocusClass::Text, "a console window takes typing");
}

#[test]
fn windows_terminal() {
    let terminal = element(TEXT, "windowsterminal.exe", "TermControl");
    let open_console = element(PANE, "openconsole.exe", "");

    assert_eq!(classify(&terminal), FocusClass::Text, "Windows Terminal takes typing");
    assert_eq!(
        classify(&open_console),
        FocusClass::Text,
        "its console host takes typing"
    );
}

#[test]
fn contenteditable_group() {
    // A chat box as Zalo reports it: a group with a writable value and no text-edit pattern.
    let chat_box = ElementProps {
        value_read_only: Some(false),
        ..element(GROUP, "zalo.exe", "")
    };

    assert_eq!(
        classify(&chat_box),
        FocusClass::Text,
        "a group that says its value is writable takes typing"
    );
}

#[test]
fn chrome_contenteditable_group() {
    // A plain contenteditable as Chrome reports it: a group with the text-edit pattern and no Value pattern.
    let editor = ElementProps {
        flags: ElementFlags {
            text_edit: true,
            ..ENABLED
        },
        ..element(GROUP, "chrome.exe", "")
    };

    assert_eq!(
        classify(&editor),
        FocusClass::Text,
        "a group with the text-edit pattern and no value takes typing"
    );
}

#[test]
fn a_group_that_shows_no_editing_takes_no_typing() {
    let read_only = ElementProps {
        value_read_only: Some(true),
        ..element(GROUP, "zalo.exe", "")
    };
    let read_only_text = ElementProps {
        flags: ElementFlags {
            text_edit: true,
            ..ENABLED
        },
        value_read_only: Some(true),
        ..element(GROUP, "chrome.exe", "")
    };
    let video_player = element(GROUP, "chrome.exe", "html5-video-player");
    let disabled = ElementProps {
        flags: ElementFlags {
            enabled: false,
            ..ENABLED
        },
        value_read_only: Some(false),
        ..element(GROUP, "zalo.exe", "")
    };
    let password = ElementProps {
        flags: ElementFlags {
            password: true,
            ..ENABLED
        },
        value_read_only: Some(false),
        ..element(GROUP, "zalo.exe", "")
    };

    assert_eq!(
        [&read_only, &read_only_text, &video_player, &disabled].map(classify),
        [FocusClass::NotText; 4],
        "a group with a read-only value, even with the text-edit pattern, one with neither pattern, and a disabled \
         one take no typing"
    );
    assert_eq!(
        classify(&password),
        FocusClass::Password,
        "a password box still comes first"
    );
}

#[test]
fn cuakey_windows() {
    let pane = element(PANE, "cuakey.exe", "");
    let password = ElementProps {
        flags: ElementFlags {
            password: true,
            ..ENABLED
        },
        ..element(PANE, "cuakey.exe", "")
    };

    assert_eq!(
        classify(&pane),
        FocusClass::Text,
        "CuaKey's own windows take typing, though UI Automation sees only a pane"
    );
    assert_eq!(
        classify(&password),
        FocusClass::Password,
        "a password box still comes first"
    );
}

#[test]
fn desktop_list() {
    let desktop = element(LIST, "explorer.exe", "SysListView32");

    assert_eq!(
        classify(&desktop),
        FocusClass::NotText,
        "the desktop's icon list takes no typing"
    );
}

#[test]
fn disabled_edit() {
    let disabled = ElementProps {
        flags: ElementFlags {
            enabled: false,
            ..ENABLED
        },
        value_read_only: Some(false),
        ..element(EDIT, "notepad.exe", "Edit")
    };

    assert_eq!(
        classify(&disabled),
        FocusClass::NotText,
        "a disabled edit box takes no typing"
    );
}

#[test]
fn read_only_edit() {
    let read_only = ElementProps {
        value_read_only: Some(true),
        ..element(EDIT, "notepad.exe", "Edit")
    };

    assert_eq!(
        classify(&read_only),
        FocusClass::NotText,
        "a read-only edit box takes no typing"
    );
}

#[test]
fn password_beats_rules() {
    let password = ElementFlags {
        password: true,
        ..ENABLED
    };
    let disabled_password = ElementProps {
        flags: ElementFlags {
            enabled: false,
            ..password
        },
        ..element(EDIT, "chrome.exe", "")
    };
    let password_in_terminal = ElementProps {
        flags: password,
        ..element(TEXT, "windowsterminal.exe", "TermControl")
    };
    let password_style_in_excel = ElementProps {
        es_password: true,
        ..element(DATA_ITEM, "excel.exe", "")
    };

    assert_eq!(
        [&disabled_password, &password_in_terminal, &password_style_in_excel].map(classify),
        [FocusClass::Password; 3],
        "a password box is never typed into, whatever other rule matches it"
    );
}

#[test]
fn a_control_not_known_to_be_enabled_takes_no_typing() {
    let nothing_known = ElementProps::default();

    assert_eq!(
        classify(&nothing_known),
        FocusClass::NotText,
        "a control nothing is known about, not even that it is enabled, takes no typing"
    );
}

#[test]
fn password_style_counts_only_on_edits() {
    assert!(
        style_says_password(EDIT, ES_PASSWORD | 0x1),
        "an edit window with the style hides what is typed"
    );
    assert!(
        !style_says_password(EDIT, 0x1),
        "an edit window without it shows what is typed"
    );
    assert!(
        !style_says_password(BUTTON, ES_PASSWORD),
        "on another kind of window the same bit is a different style"
    );
}
