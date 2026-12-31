use super::*;
#[test]
fn input_capture_is_released_when_the_menu_is_closed() {
    let mut hud = GameHud {
        focus: Default::default(),
        records: None,
        species_menu: false,
        config: Config::default(),
        service: None,
        snapshot: Snapshot::default(),
        config_warning: None,
        menu_open: true,
        ejecting: false,
    };
    let context = imgui::Context::create();
    assert!(
        hud.message_filter(context.io())
            .contains(MessageFilter::InputAll)
    );
    assert!(
        !hud.message_filter(context.io())
            .contains(MessageFilter::WindowClose)
    );
    hud.menu_open = false;
    assert!(hud.message_filter(context.io()).is_empty());
}
