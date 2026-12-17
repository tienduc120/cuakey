//! Whether the control with the keyboard focus takes typing, judged from what UI Automation says about it.

use crate::FocusClass;

/// What UI Automation and the control's window say about the focused control: everything [`classify`] judges it by.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ElementProps {
    /// The UI Automation control type id, such as 50004 for an edit box.
    pub control_type: i32,
    pub flags: ElementFlags,
    /// What the Value pattern says, or `None` for a control without one.
    pub value_read_only: Option<bool>,
    /// The class name UI Automation reports, which is the window class for a classic control.
    pub class_name: String,
    /// The lower-cased executable file name of the app whose top-level window holds the focus, such as `excel.exe`.
    pub process: String,
    /// A classic edit window with the `ES_PASSWORD` style, which hides what is typed.
    pub es_password: bool,
}

/// The yes-or-no properties UI Automation reports for the focused control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ElementFlags {
    /// UI Automation's `IsPassword`.
    pub password: bool,
    pub enabled: bool,
    /// The control offers the text-edit pattern.
    pub text_edit: bool,
}

// UI Automation control type ids.
const EDIT: i32 = 50004;
const GROUP: i32 = 50026;
const DATA_ITEM: i32 = 50029;
const DOCUMENT: i32 = 50030;

/// The control types that never take typing, judged by type alone: a key typed on one is a shortcut or a jump to an
/// item, whatever its value says.
const NEVER_TEXT: [i32; 33] = [
    50000,     // button
    50001,     // calendar
    50002,     // check box
    50005,     // hyperlink
    50006,     // image
    50007,     // list item
    50008,     // list
    50009,     // menu
    50010,     // menu bar
    50011,     // menu item
    50012,     // progress bar
    50013,     // radio button
    50014,     // scroll bar
    50015,     // slider
    50017,     // status bar
    50018,     // tab
    50019,     // tab item
    50020,     // text, a label
    50021,     // tool bar
    50022,     // tooltip
    50023,     // tree
    50024,     // tree item
    50027,     // thumb
    50028,     // data grid
    DATA_ITEM, // a grid row; an Excel cell is a built-in rule
    50031,     // split button
    50034,     // header
    50035,     // header item
    50036,     // table
    50037,     // title bar
    50038,     // separator
    50039,     // semantic zoom
    50040,     // app bar
];

const CONSOLE_CLASS: &str = "ConsoleWindowClass";
const EXCEL: &str = "excel.exe";
const TERMINALS: [&str; 2] = ["windowsterminal.exe", "openconsole.exe"];
/// `CuaKey`'s window process. The background never reaches this rule, since the focus watch skips its own process.
const CUAKEY: &str = "cuakey.exe";

/// What the focused control is. A password box is checked first, so no later rule can let typing into one; a disabled
/// control takes none; the built-in rules come before the generic ones because those apps' text areas are not edit
/// boxes or documents to UI Automation. Past those, a control takes typing unless something shows it does not: a
/// missed text box is worse than typing converted in a game.
pub fn classify(props: &ElementProps) -> FocusClass {
    if props.flags.password || props.es_password {
        return FocusClass::Password;
    }
    if !props.flags.enabled {
        return FocusClass::NotText;
    }
    if built_in_text(props) {
        return FocusClass::Text;
    }
    let editable = match props.control_type {
        EDIT => props.value_read_only != Some(true),
        // A web page's body is a document too, so a document must show it takes typing: a writable value, or the
        // text-edit pattern, which a rich editor offers even when its value says read-only.
        DOCUMENT => props.value_read_only == Some(false) || props.flags.text_edit,
        // A plain contenteditable is a group. Zalo's chat box says its value is writable; Chrome gives it no Value
        // pattern, so there the text-edit pattern is all that says it takes typing.
        GROUP => match props.value_read_only {
            Some(read_only) => !read_only,
            None => props.flags.text_edit,
        },
        never_text if NEVER_TEXT.contains(&never_text) => false,
        // Anything else may be a text box whatever it is called: a web search box with suggestions is a combo box, and
        // a game or a canvas app says nothing at all. Only a read-only value with no text-edit pattern rules it out.
        _ => props.value_read_only != Some(true) || props.flags.text_edit,
    };
    if editable {
        FocusClass::Text
    } else {
        FocusClass::NotText
    }
}

/// Text areas UI Automation describes as something else: an Excel cell is a data item that typing edits, a console's
/// or Windows Terminal's text area is a plain window or a custom control, and `CuaKey`'s own windows show UI Automation
/// nothing but a pane, though their text boxes, such as the macro table's, take Vietnamese.
fn built_in_text(props: &ElementProps) -> bool {
    let process = props.process.as_str();
    (process == EXCEL && props.control_type == DATA_ITEM)
        || props.class_name == CONSOLE_CLASS
        || TERMINALS.contains(&process)
        || process == CUAKEY
}

/// `ES_PASSWORD`, the edit window style that hides what is typed.
#[cfg(any(windows, test))]
const ES_PASSWORD: isize = 0x20;

/// Whether a window `style` hides what is typed. The bit means `ES_PASSWORD` only on an edit window; on other classes
/// it is a different style.
#[cfg(any(windows, test))]
pub(crate) const fn style_says_password(control_type: i32, style: isize) -> bool {
    control_type == EDIT && style & ES_PASSWORD != 0
}

#[cfg(test)]
mod tests;
