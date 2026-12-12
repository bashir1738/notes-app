//! Runs the app on Nilk's mock backend: `cargo test`.

use nilk::EventKind;
use nilk_test::TestApp;
use notes_app::App;

fn tap_text(app: &mut TestApp, label: &str) {
    let text_id = app.text_node(label);
    let mut cur = Some(text_id);
    let mut target = None;
    while let Some(id) = cur {
        if app.backend.listens(id, EventKind::Tap) {
            target = Some(id);
            break;
        }
        cur = app.backend.parent(id);
    }
    let node = target.unwrap_or_else(|| panic!("no Tap handler ancestor for {label:?}"));
    app.tap(node, 0.0, 0.0);
}

#[test]
fn renders_initial_notes_list() {
    let app = TestApp::new(App::new());
    let tree = app.tree();
    assert!(tree.contains("Notes"));
    assert!(tree.contains("3 Notes"));
    assert!(tree.contains("Meeting notes"));
    assert!(tree.contains("Book recommendations"));
    assert!(tree.contains("Ideas"));
}

#[test]
fn search_filters_notes_and_clears() {
    let mut app = TestApp::new(App::new());
    let search_field = app.field(0);
    app.type_text(search_field, "Pragmatic");

    let filtered_tree = app.tree();
    assert!(filtered_tree.contains("Book recommendations"));
    assert!(!filtered_tree.contains("Meeting notes"));

    tap_text(&mut app, "Clear");

    let restored_tree = app.tree();
    assert!(restored_tree.contains("Meeting notes"));
    assert!(restored_tree.contains("Book recommendations"));
}

#[test]
fn create_edit_and_delete_note() {
    let mut app = TestApp::new(App::new());

    // Open New Note screen
    tap_text(&mut app, "+");
    assert!(app.tree().contains("New Note"));

    // Enter title and body
    let title_field = app.field(0);
    let body_field = app.field(1);
    app.type_text(title_field, "Grocery list");
    app.type_text(body_field, "Apples, coffee, sourdough");

    // Save Note
    tap_text(&mut app, "Save Note");

    let list_tree = app.tree();
    assert!(list_tree.contains("4 Notes"));
    assert!(list_tree.contains("Grocery list"));

    // Open Detail screen
    tap_text(&mut app, "Grocery list");
    let detail_tree = app.tree();
    assert!(detail_tree.contains("Apples, coffee, sourdough"));
    assert!(detail_tree.contains("3 words"));

    // Edit note
    tap_text(&mut app, "Edit");
    assert!(app.tree().contains("Edit Note"));
    let edit_title_field = app.field(0);
    app.type_text(edit_title_field, "Weekly groceries");
    tap_text(&mut app, "Done");
    assert!(app.tree().contains("Weekly groceries"));

    // Delete note
    tap_text(&mut app, "Delete Note");
    let after_delete = app.tree();
    assert!(after_delete.contains("3 Notes"));
    assert!(!after_delete.contains("Weekly groceries"));
}
