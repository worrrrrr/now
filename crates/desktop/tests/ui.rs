//! Headless UI tests: drive the real egui shell with egui_kittest and AccessKit.
//! No window, no screenshot, no keyboard automation.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use now_db::Store;
use now_desktop::AppState;
use now_desktop::app::NowApp;

fn harness() -> Harness<'static, NowApp> {
    let state = AppState::with_store(Store::memory().expect("in-memory store"));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1240.0, 860.0))
        .with_context_setup(now_desktop::app::install)
        .build_ui_state(|ui, app: &mut NowApp| app.draw(ui), NowApp::headless(state));
    harness.run();
    harness
}

#[test]
fn new_session_button_creates_a_chat() {
    let mut h = harness();
    assert!(h.state().state().sessions.is_empty());
    h.get_by_label("New session").click();
    h.run();
    assert_eq!(h.state().state().sessions.len(), 1);
    assert!(!h.state().state().session.is_empty());
}

#[test]
fn composer_sends_a_direct_expression() {
    let mut h = harness();
    let input = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("composer field");
    input.click();
    input.type_text("9.8 - 9.11");
    h.run();
    h.get_by_label("Send").click();
    h.run();

    let state = h.state().state();
    assert_eq!(state.turns.len(), 1);
    assert_eq!(state.turns[0].input, "9.8 - 9.11");
    assert!(
        state.turns[0].answer.contains("0.69"),
        "{}",
        state.turns[0].answer
    );
    assert_eq!(
        state.turns[0]
            .route
            .pointer("/execution")
            .and_then(|value| value.as_str()),
        Some("direct")
    );
}

#[test]
fn chips_render_and_remove_only_the_token() {
    let mut h = harness();
    let input = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("composer field");
    input.click();
    input.type_text("/calc factorint 360");
    h.run();

    h.get_by_label("Remove /calc").click();
    h.run();
    assert_eq!(h.state().state().input, "factorint 360");
}

#[test]
fn slash_menu_inserts_a_command_template() {
    let mut h = harness();
    let input = h
        .get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("composer field");
    input.click();
    input.type_text("/calc");
    h.run();

    h.get_by_role_and_label(egui::accesskit::Role::Button, "Factor")
        .click_accesskit();
    h.run();
    assert_eq!(h.state().state().input, "/calc factorint ");
}

#[test]
fn trajectory_and_chat_tabs_switch_real_panels() {
    let mut h = harness();
    h.get_by_label("Trajectory").click();
    h.run();
    assert!(h.query_by_label("TRAJECTORY").is_some());
    assert!(h.query_by_label("What should now do?").is_none());

    h.get_by_label("Chat").click();
    h.run();
    assert!(h.query_by_label("TRAJECTORY").is_none());
    assert!(h.query_by_label("What should now do?").is_some());
}

#[test]
fn deleting_a_chat_asks_for_confirmation_first() {
    let mut h = harness();
    h.get_by_label("New session").click();
    h.run();
    let chat = h.state().state().session.clone();

    h.get_by_label("···").click();
    h.run();
    h.get_by_label("Delete chat").click();
    h.run();
    assert_eq!(
        h.state().state().sessions.len(),
        1,
        "not deleted before confirming"
    );

    h.get_by_label("Delete").click();
    h.run();
    assert!(h.state().state().sessions.iter().all(|s| s.id != chat));
    assert!(h.state().state().session.is_empty());
}

#[test]
fn the_last_project_cannot_be_deleted() {
    let mut h = harness();
    h.get_by_label("···").click();
    h.run();
    h.get_by_label("Delete project").click();
    h.run();
    h.get_by_label("Delete").click();
    h.run();

    let state = h.state().state();
    assert_eq!(state.projects.len(), 1);
    assert!(
        state
            .notice
            .as_deref()
            .unwrap_or_default()
            .contains("at least one project"),
        "{:?}",
        state.notice
    );
}

#[test]
fn inspector_tabs_reach_the_real_tools() {
    let mut h = harness();
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Tools")
        .click();
    h.run();
    assert!(h.query_by_label("TOOL CATALOG").is_some());
    assert!(h.query_by_label_contains("calc.eval").is_some());
}

#[test]
fn enter_sends_and_shift_enter_keeps_the_newline() {
    let mut h = harness();
    let input = composer(&h);
    input.click();
    input.type_text("2 + 2");
    h.run();

    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Enter);
    h.run();
    assert!(h.state().state().turns.is_empty());
    assert!(h.state().state().input.ends_with('\n'));

    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().state().turns.len(), 1);
    assert_eq!(h.state().state().turns[0].input, "2 + 2");
    assert_eq!(h.state().state().turns[0].answer.trim(), "4");
}

#[test]
fn trajectory_bar_jumps_to_the_turn_in_chat() {
    let mut h = harness();
    let input = composer(&h);
    input.click();
    input.type_text("2 + 2");
    h.run();
    h.get_by_label("Send").click();
    h.run();

    h.get_by_label("Trajectory").click();
    h.run();
    assert_eq!(h.state().active_view(), "trajectory");

    h.get_by_role_and_label(egui::accesskit::Role::Button, "Jump to turn 1 (tools)")
        .click_accesskit();
    h.step();
    assert_eq!(h.state().active_view(), "chat");
    assert_eq!(h.state().pending_scroll(), Some(0));

    h.run();
    assert!(h.state().pending_scroll().is_none());
    assert!(h.query_by_label("TRAJECTORY").is_none());
}

#[test]
#[ignore = "wgpu render; run manually to refresh the headless screenshots"]
fn headless_screenshots() {
    let mut h = harness_wgpu();
    h.get_by_label("New session").click();
    h.run();
    save(&mut h, "headless-empty.png");

    let input = composer(&h);
    input.click();
    input.type_text("/calc");
    h.run();
    save(&mut h, "headless-slash.png");

    h.get_by_role_and_label(egui::accesskit::Role::Button, "Factor")
        .click_accesskit();
    h.run();
    save(&mut h, "headless-chips.png");

    h.get_by_label("New session").click();
    h.run();
    let input = composer(&h);
    input.click();
    input.type_text("9.8 - 9.11");
    h.run();
    h.get_by_label("Send").click();
    h.run();
    save(&mut h, "headless-chat.png");

    h.get_by_label("Trajectory").click();
    h.run();
    save(&mut h, "headless-trajectory.png");
}

fn composer<'a>(h: &'a Harness<'static, NowApp>) -> egui_kittest::Node<'a> {
    h.get_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("composer field")
}

fn harness_wgpu() -> Harness<'static, NowApp> {
    let state = AppState::with_store(Store::memory().expect("in-memory store"));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1240.0, 860.0))
        .with_context_setup(now_desktop::app::install)
        .wgpu()
        .build_ui_state(|ui, app: &mut NowApp| app.draw(ui), NowApp::headless(state));
    harness.run();
    harness
}

fn save(harness: &mut Harness<'static, NowApp>, name: &str) {
    let image = harness.render().expect("wgpu render");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artifacts")
        .join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image.save(&path).expect("write screenshot");
}
