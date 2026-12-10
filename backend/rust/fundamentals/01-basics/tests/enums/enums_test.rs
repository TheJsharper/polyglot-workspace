use basics::enums::*;

#[test]
fn test_print_color() {
    assert_eq!(print_color(&Color::Red), "Red");
    assert_eq!(print_color(&Color::Green), "Green");
    assert_eq!(print_color(&Color::Blue), "Blue");
}

#[test]
fn test_print_direction() {
    assert_eq!(print_direction(&Direction::Up), "Up");
    assert_eq!(print_direction(&Direction::Down), "Down");
    assert_eq!(print_direction(&Direction::Left), "Left");
    assert_eq!(print_direction(&Direction::Right), "Right");
}
#[test]
fn test_print_web_event() {
    assert_eq!(print_web_event(&WebEvent::PageLoad), "PageLoad");
    assert_eq!(print_web_event(&WebEvent::PageUnload), "PageUnload");
    assert_eq!(
        print_web_event(&WebEvent::Click { x: 10, y: 20 }),
        "Click at (10, 20)"
    );
    assert_eq!(print_web_event(&WebEvent::KeyPress('a')), "KeyPress(a)");
    assert_eq!(print_web_event(&WebEvent::Load), "Load");
    assert_eq!(print_web_event(&WebEvent::Resize), "Resize");
}
#[test]
fn test_print_web_event_page_unload() {
    assert_eq!(print_web_event(&WebEvent::PageUnload), "PageUnload");
}
#[test]
fn test_print_web_event_click() {
    assert_eq!(
        print_web_event(&WebEvent::Click { x: 10, y: 20 }),
        "Click at (10, 20)"
    );
}
#[test]
fn test_print_web_event_key_press() {
    assert_eq!(print_web_event(&WebEvent::KeyPress('a')), "KeyPress(a)");
}
#[test]
fn test_print_web_event_load() {
    assert_eq!(print_web_event(&WebEvent::Load), "Load");
}
#[test]
fn test_print_web_event_resize() {
    assert_eq!(print_web_event(&WebEvent::Resize), "Resize");
}
#[test]
fn test_print_web_event_page_load() {
    assert_eq!(print_web_event(&WebEvent::PageLoad), "PageLoad");
}
#[test]
fn test_print_web_event_click_with_different_coordinates() {
    assert_eq!(
        print_web_event(&WebEvent::Click { x: 5, y: 15 }),
        "Click at (5, 15)"
    );
}
#[test]
fn test_print_web_event_key_press_with_different_character() {
    assert_eq!(print_web_event(&WebEvent::KeyPress('b')), "KeyPress(b)");
}

#[test]
fn test_print_operation() {
    assert_eq!(print_operation(&Operations::Add), "Add");
    assert_eq!(print_operation(&Operations::Subtract), "Subtract");
}
#[test]
fn test_print_very_verbose_enum() {
    assert_eq!(
        print_very_verbose_enum(&VeryVerboseEnumOfThingsToDoWithNumbers::Add),
        "Add"
    );
    assert_eq!(
        print_very_verbose_enum(&VeryVerboseEnumOfThingsToDoWithNumbers::Subtract),
        "Subtract"
    );
}
#[test]
fn test_print_operations() {
    assert_eq!(print_operations(&Operations::Add), "Add");
    assert_eq!(print_operations(&Operations::Subtract), "Subtract");
}
