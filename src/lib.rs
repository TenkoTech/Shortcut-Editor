//! Arrange the Shortcut Editor: the order of its rows and the details they show, Delete and Edit, where the heading bar and the create or edit form sit, and the form's fields and buttons.
//! Tenko lists every shortcut from its own records, keeps each id, Unavailable reason and key recorder, and checks every form. It saves, deletes and records keys only after your click, and changing the layout never does any of these.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

// Action, short caption and public icon. An empty icon keeps Tenko's glyph.
// Edit the last two values or reorder the layout below. Actions stay local.
const BUTTONS: &[(&str, &str, &str)] = &[
    ("find", "Find", "search"),
    ("personal", "My shortcuts", "star"),
    ("first", "Start", ""),
    ("last", "End", ""),
];

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "browse" => &["first", "last", "find"],
        "personal" => &["personal", "find", "first", "last"],
        _ => &["find", "personal"],
    }
}

// The editor's screen. Tenko fills every row from the live shortcut list and your shortcuts file,
// draws the form's controls with their checks and error line, and runs each button.
struct View {
    // Top to bottom: "header" (the heading with Refresh and New shortcut), "shortcuts" (the list) and
    // "editor" (the create or edit form), each once. The heading sits above or below the list.
    // Declared before the list, the form opens in its declared place above the list, which stays
    // in view. Declared after the list, the form covers the panel while it is open, as in Tenko.
    sections: [&'static str; 3],
    // Row order, outermost first: "owner" (your shortcuts first, then each plugin's), "scope"
    // (system-wide shortcuts first), "kind" (by type of action) or "state" (working shortcuts first).
    // At most two, each once. Grouping only orders the rows: it never hides or heads one.
    groups: &'static [&'static str],
    // Details after each shortcut's id, in order: "label" (its name), "scope" (where it works),
    // "action" (what it runs) and "owner" (the plugin that adds it), each at most once. A caption
    // (up to 36 characters, starting with a letter or digit) names its detail in the tooltip.
    // The id, an Unavailable reason and the key recorder always show.
    columns: &'static [(&'static str, &'static str)],
    // Delete on your own shortcuts: None leaves it out, Some((caption, icon)) keeps it.
    // Empty values keep Tenko's button. A caption makes it an icon: "trash" or "close".
    delete: Option<(&'static str, &'static str)>,
    // Edit (the form for your own shortcut), always kept: (caption, icon).
    // Empty values keep Tenko's button. A caption makes it an icon: "edit".
    edit: (&'static str, &'static str),
    // The form's fields in order, each with its label: "id", "keys" and "action", each once.
    form: [(&'static str, &'static str); 3],
    // Cancel and Save: (caption, icon). Empty values keep Tenko's words. A caption makes the button
    // an icon: "close" for Cancel, "check-circle" for Save. Cancel always stays left of Save.
    cancel: (&'static str, &'static str),
    save: (&'static str, &'static str),
}

// Tenko's own screen: the heading above the list, where each shortcut works, its action and its
// plugin, Delete and Edit on your own shortcuts, and the form covering the panel.
const FIND: View = View {
    sections: ["header", "shortcuts", "editor"],
    groups: &[],
    columns: &[("scope", "Scope"), ("action", "Action"), ("owner", "Plugin")],
    delete: Some(("", "")),
    edit: ("", ""),
    form: [("id", "Shortcut id"), ("keys", "Chord"), ("action", "Action")],
    cancel: ("", ""),
    save: ("", ""),
};

// Each plugin's shortcuts together, by type of action, with the action first. The heading moves
// below the list, Delete is left out and the form asks for the action first.
const BROWSE: View = View {
    sections: ["shortcuts", "header", "editor"],
    groups: &["owner", "kind"],
    columns: &[("action", "Action"), ("label", "Name"), ("scope", "Scope")],
    delete: None,
    edit: ("Change the action", "edit"),
    form: [("action", "Action"), ("keys", "Keys"), ("id", "Shortcut id")],
    cancel: ("", ""),
    save: ("", ""),
};

// Your shortcuts first, working ones before unavailable ones, each with its name. The form opens
// above the list, keys first, so your list stays in view while you edit.
const PERSONAL: View = View {
    sections: ["header", "editor", "shortcuts"],
    groups: &["owner", "state"],
    columns: &[("label", "Name"), ("action", "Action"), ("scope", "Scope")],
    delete: Some(("Remove", "trash")),
    edit: ("", ""),
    form: [("keys", "Keys"), ("action", "Action"), ("id", "Shortcut id")],
    cancel: ("", ""),
    save: ("", ""),
};

fn view(layout: &str) -> &'static View {
    match layout {
        "browse" => &BROWSE,
        "personal" => &PERSONAL,
        _ => &FIND,
    }
}

// The shortcut row above the editor. Tenko binds each action to the matching
// local command and adds its description to the tooltip.
fn toolbar(settings: &Value) -> Result<Vec<Value>, String> {
    let layout = tools(settings["layout"].as_str().unwrap_or_default());
    let first = settings["first"].as_str().filter(|key| BUTTONS.iter().any(|b| b.0 == *key));
    let style = settings["toolbar"].as_str().unwrap_or_default();
    let count = if style == "compact" { 2 } else { BUTTONS.len() };
    let mut nodes = vec![json!({"id":"tools","kind":"row","parent":null,"props":{"wrap":true}})];
    let others = layout.iter().copied().filter(|key| Some(*key) != first);
    for id in first.into_iter().chain(others).take(count) {
        let &(_, caption, icon) = BUTTONS.iter().find(|b| b.0 == id).ok_or("Unknown shortcut")?;
        let mut button = json!({"action":id, "label":id, "size":"compact"});
        if style != "system" {
            button["iconOnly"] = json!(true);
            button["label"] = json!(caption);
            if !icon.is_empty() { button["icon"] = json!(icon); }
        }
        nodes.push(json!({"id":id, "kind":"button", "parent":"tools", "props":button}));
    }
    Ok(nodes)
}

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// One button of a row or of the form. Empty values keep Tenko's; a caption makes it an icon button.
fn slot(action: &str, decision: Option<&str>, (caption, icon): (&str, &str)) -> Value {
    let mut props = json!({"action":action, "label":action});
    if let Some(decision) = decision { props["decision"] = json!(decision); }
    if !caption.is_empty() {
        props["iconOnly"] = json!(true);
        props["label"] = json!(caption);
        if !icon.is_empty() { props["icon"] = json!(icon); }
    }
    props
}

// Declare the editor after the shortcuts: the details, then the heading, the list and the form in
// their order. No shortcut, key, action or name is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    // A misspelt, repeated or missing name fails the render, so the editor never changes without notice.
    if repeated(&view.sections) || view.sections.iter().any(|section| !["header", "shortcuts", "editor"].contains(section)) {
        return Err("Unknown or repeated shortcut editor section".into());
    }
    if view.groups.len() > 2 || repeated(view.groups) || view.groups.iter().any(|key| !["owner", "scope", "kind", "state"].contains(key)) {
        return Err("Unknown or repeated shortcut grouping".into());
    }
    let fields: Vec<&str> = view.columns.iter().map(|column| column.0).collect();
    if repeated(&fields) || fields.iter().any(|field| !["label", "scope", "action", "owner"].contains(field)) {
        return Err("Unknown or repeated shortcut detail".into());
    }
    let form: Vec<&str> = view.form.iter().map(|field| field.0).collect();
    if repeated(&form) || form.iter().any(|field| !["id", "keys", "action"].contains(field)) {
        return Err("Unknown or repeated form field".into());
    }
    // Each button's icon must be one Tenko allows for it, and an icon needs a caption.
    let looks: [((&str, &str), &[&str]); 4] = [
        (view.delete.unwrap_or(("", "")), &["trash", "close"]),
        (view.edit, &["edit"]),
        (view.cancel, &["close"]),
        (view.save, &["check-circle"]),
    ];
    if looks.iter().any(|&((caption, icon), icons)| !icon.is_empty() && (caption.is_empty() || !icons.contains(&icon))) {
        return Err("Unknown button icon, or an icon without a caption".into());
    }
    nodes.push(json!({"id":"view", "kind":"column", "parent":null, "props":{}}));
    nodes.push(json!({"id":"columns", "kind":"row", "parent":"view", "props":{}}));
    for &(field, header) in view.columns {
        nodes.push(json!({"id":format!("columns.{field}"), "kind":"text", "parent":"columns", "props":{"text":header}}));
    }
    for section in view.sections {
        match section {
            // The heading with Refresh and New shortcut: one bar Tenko draws.
            "header" => nodes.push(json!({"id":"header", "kind":"row", "parent":"view", "props":{}})),
            "shortcuts" => {
                nodes.push(json!({"id":"shortcuts", "kind":"column", "parent":"view", "props":{}}));
                for &key in view.groups {
                    nodes.push(json!({"id":format!("shortcuts.by-{key}"), "kind":"row", "parent":"shortcuts", "props":{}}));
                }
                // The row stays the last child: Delete reaches one shortcut only, then Edit.
                nodes.push(json!({"id":"shortcuts.row", "kind":"row", "parent":"shortcuts", "props":{}}));
                if let Some(look) = view.delete {
                    nodes.push(json!({"id":"shortcuts.row.actions", "kind":"actions", "parent":"shortcuts.row", "props":{}}));
                    nodes.push(json!({"id":"shortcuts.row.delete", "kind":"button", "parent":"shortcuts.row.actions",
                        "props":slot("delete", Some("negative"), look)}));
                }
                nodes.push(json!({"id":"shortcuts.row.tools", "kind":"row", "parent":"shortcuts.row", "props":{}}));
                nodes.push(json!({"id":"shortcuts.row.edit", "kind":"button", "parent":"shortcuts.row.tools",
                    "props":slot("edit", None, view.edit)}));
            }
            _ => {
                // The form: each field's label in order, then Cancel and Save.
                nodes.push(json!({"id":"editor", "kind":"column", "parent":"view", "props":{}}));
                for &(field, label) in &view.form {
                    nodes.push(json!({"id":format!("editor.{field}"), "kind":"text", "parent":"editor", "props":{"text":label}}));
                }
                nodes.push(json!({"id":"editor.actions", "kind":"actions", "parent":"editor", "props":{}}));
                for (action, decision, look) in [("cancel", "negative", view.cancel), ("save", "affirmative", view.save)] {
                    nodes.push(json!({"id":format!("editor.{action}"), "kind":"button", "parent":"editor.actions",
                        "props":slot(action, Some(decision), look)}));
                }
            }
        }
    }
    Ok(())
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid panel settings")?;
        // Older desktops get the original buttons.
        if input["panelToolbarVersion"].as_u64() != Some(1) {
            return tenko_layout_sdk::render(&props, tools);
        }
        let settings = &input["settings"];
        let mut nodes = toolbar(settings)?;
        if input["panelViewVersion"].as_u64().is_some_and(|version| version >= 1) {
            declare(&mut nodes, view(settings["layout"].as_str().unwrap_or_default()))?;
        }
        Ok(json!({"version":4, "nodes":nodes}).to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);
