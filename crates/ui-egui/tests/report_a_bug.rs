//! Help ▸ Report a Bug. A test binary of its own: the page is one switch for the whole process.

use craft_publik::report;
use effectcraft_engine::Session;
use effectcraft_ui_egui::{EffectcraftApp, native_menu, panels};
use egui_kittest::Harness;
use serde_json::json;

fn click(app: &mut EffectcraftApp, ctx: &egui::Context, command: &str) {
    let spec = native_menu::build(app);
    let id = spec.items().into_iter().find(|i| i.command == command).unwrap().id.clone();
    native_menu::activate(app, ctx, &spec, &id).unwrap();
}

#[test]
fn the_menu_opens_the_page_and_the_question_about_unsaved_work_closes_it() {
    let mut s = Session::default();
    s.execute("comp.new", json!({"name": "Main", "width": 320, "height": 180, "duration": 4})).unwrap();
    let mut app = EffectcraftApp::new(s);
    app.hooks.clipboard_text = Some(Box::new(|| Some("pasted".into())));
    let ctx = egui::Context::default();
    let closed = native_menu::state_key(&app);
    let label = native_menu::build(&app).items().into_iter().find(|i| i.command == "help.reportIssue").map(|i| i.label.clone());
    assert_eq!(label.as_deref(), Some("Report a Bug"));
    click(&mut app, &ctx, "help.reportIssue");
    assert!(report::is_open());
    assert_ne!(native_menu::state_key(&app), closed, "the menu bar is made again");

    // The menu bar of a Mac: only the rows for the page's text and Quit work.
    let menu = native_menu::build_now(&app, &ctx);
    let on: Vec<&str> = menu.items().into_iter().filter(|i| i.enabled).map(|i| i.command.as_str()).collect();
    for command in ["edit.cut", "edit.copy", "edit.paste", "edit.selectAll"] {
        assert!(on.contains(&command), "{command}: {on:?}");
    }
    assert!(on.iter().all(|c| c.starts_with("edit.") || *c == "app.quit"), "{on:?}");
    let revision = app.session.revision;
    click(&mut app, &ctx, "comp.new");
    click(&mut app, &ctx, "file.save");
    assert!(app.dialog.is_none() && app.session.revision == revision);
    assert!(ctx.input(|i| i.events.is_empty()));
    click(&mut app, &ctx, "edit.paste");
    assert_eq!(ctx.input(|i| i.events.clone()), [egui::Event::Paste("pasted".into())]);

    assert!(panels::unsaved::guard(&mut app, "file.newProject", &json!({})));
    assert!(!report::is_open());
}

/// The smallest window (`apps/effectcraft/src/window.rs`), with the traffic lights of a Mac and the
/// options of the shape tool: nothing lies under the button.
#[test]
fn the_button_has_its_place_in_the_smallest_window() {
    let mut h = Harness::builder().with_size(egui::vec2(960.0, 600.0)).build_eframe(|_| {
        let mut app = EffectcraftApp::new(Session::default());
        (app.integrated_titlebar, app.ui.show_menu_bar) = (true, false);
        app.ui.tool = effectcraft_ui_egui::state::Tool::Rectangle;
        app
    });
    h.run_steps(3);
    let auto = &h.state().auto;
    let button = auto.find("header.reportIssue").unwrap().rect;
    let bar: Vec<_> = auto.query("header.").into_iter().chain(auto.query("tools.")).filter(|e| e.id != "header.reportIssue").collect();
    assert!(bar.len() > 15 && auto.find("header.strokeWidth").is_some());
    for e in bar {
        assert!(e.rect[0] + e.rect[2] <= button[0], "{} at {:?} is under {button:?}", e.id, e.rect);
    }
}
