//! Temporary measurements of Slint's ListView for the song-list task;
//! removed before the branch lands.

use std::io::Write;

use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};
use slint_interpreter::{
    Compiler,
    ComponentInstance,
    Value,
};

fn out() -> Box<dyn Write> {
    return match std::env::var("PROBE_OUT") {
        Ok(path) => Box::new(std::fs::File::create(path).expect("create probe output")),
        Err(_error) => Box::new(std::io::stdout()),
    };
}

fn settle() {
    slint::platform::update_timers_and_animations();
}

fn force(instance: &ComponentInstance) {
    instance.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(300.0, 620.0),
    });
    settle();
}

fn number(
    instance: &ComponentInstance,
    name: &str,
) -> f64 {
    let value = instance
        .get_property(name)
        .unwrap_or_else(|error| panic!("property {name}: {error}"));
    return match f64::try_from(value) {
        Ok(found) => found,
        Err(_error) => panic!("property {name} is not a number"),
    };
}

fn click_at(
    instance: &ComponentInstance,
    x: f32,
    y: f32,
) -> i32 {
    instance
        .set_property("clicked", Value::Number(-1.0))
        .unwrap();
    let position = LogicalPosition::new(x, y);
    let window = instance.window();
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window.dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    settle();
    return number(instance, "clicked") as i32;
}

fn build(component: &str) -> ComponentInstance {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(i_slint_backend_testing::init_no_event_loop);
    let mut compiler = Compiler::new();
    compiler.set_edition((1, 20));
    let source = include_str!("listview_probe.slint").to_string();
    let result =
        i_slint_compiler::poll_ready(compiler.build_from_source(source, Default::default()));
    result.print_diagnostics();
    assert!(!result.has_errors(), "probe markup compiles");
    let definition = result.component(component).expect("probe component");
    let instance = definition.create().expect("probe instance");
    instance.show().expect("probe window shows");
    force(&instance);
    return instance;
}

fn true_top_blocks(row: i32) -> f64 {
    // Blocks of 16 rows at 48, 72 and 96 px repeating; 48 rows sum to 3456 px.
    let r = row as f64;
    let whole_blocks = (r / 48.0).floor() * 3456.0;
    let within = r % 48.0;
    return whole_blocks
        + within.min(16.0) * 48.0
        + (within - 16.0).clamp(0.0, 16.0) * 72.0
        + (within - 32.0).clamp(0.0, 16.0) * 96.0;
}

#[test]
fn listview_probe() {
    let mut o = out();
    let rows = 100_000;

    // 1. Blocks of 16 rows, 48/72/96 px: jump to row 90000 by ensure-row-visible.
    let jump = build("JumpProbe");
    jump.set_property("count", Value::Number(rows as f64))
        .unwrap();
    force(&jump);
    writeln!(o, "== blocks pattern, 100000 rows ==").unwrap();
    writeln!(
        o,
        "initial content-height {:.1} true total {:.1} top-row {}",
        number(&jump, "content-height"),
        true_top_blocks(rows as i32),
        click_at(&jump, 300.0, 2.0)
    )
    .unwrap();
    jump.invoke("jump", &[Value::Number(90000.0)]).unwrap();
    force(&jump);
    writeln!(
        o,
        "ensure-row-visible(90000, instant): content-y {:.1} content-height {:.1} top-row {} bottom-row {}",
        number(&jump, "content-y"),
        number(&jump, "content-height"),
        click_at(&jump, 300.0, 2.0),
        click_at(&jump, 300.0, 598.0)
    )
    .unwrap();
    jump.invoke("jump", &[Value::Number(10.0)]).unwrap();
    force(&jump);
    writeln!(
        o,
        "ensure-row-visible(10, instant) from far below: content-y {:.1} top-row {} bottom-row {}",
        number(&jump, "content-y"),
        click_at(&jump, 300.0, 2.0),
        click_at(&jump, 300.0, 598.0)
    )
    .unwrap();
    let wanted = -true_top_blocks(90000);
    jump.invoke("set-content-y", &[Value::Number(wanted)])
        .unwrap();
    force(&jump);
    writeln!(
        o,
        "set content-y = true top of row 90000 = {wanted:.1}: stored content-y {:.1} content-height {:.1} top-row {} bottom-row {}",
        number(&jump, "content-y"),
        number(&jump, "content-height"),
        click_at(&jump, 300.0, 2.0),
        click_at(&jump, 300.0, 598.0)
    )
    .unwrap();

    // 1b. Cycle pattern 48/72/96 every row: visible average equals global average.
    let cycle = build("JumpProbe");
    cycle
        .set_property("count", Value::Number(rows as f64))
        .unwrap();
    cycle.set_property("pattern", Value::Number(1.0)).unwrap();
    force(&cycle);
    writeln!(o, "== cycle pattern, 100000 rows ==").unwrap();
    writeln!(
        o,
        "initial content-height {:.1} true total {:.1}",
        number(&cycle, "content-height"),
        rows as f64 * 72.0
    )
    .unwrap();
    let wanted_cycle = -(90000.0 * 72.0);
    cycle
        .invoke("set-content-y", &[Value::Number(wanted_cycle)])
        .unwrap();
    force(&cycle);
    writeln!(
        o,
        "set content-y = true top of row 90000 = {wanted_cycle:.1}: stored content-y {:.1} content-height {:.1} top-row {} bottom-row {}",
        number(&cycle, "content-y"),
        number(&cycle, "content-height"),
        click_at(&cycle, 300.0, 2.0),
        click_at(&cycle, 300.0, 598.0)
    )
    .unwrap();

    // 2. Scrollbar estimate as the list scrolls in 240 px steps through blocks.
    let bars = build("JumpProbe");
    bars.set_property("count", Value::Number(3000.0)).unwrap();
    force(&bars);
    writeln!(o, "== scroll steps, blocks pattern, 3000 rows ==").unwrap();
    let mut last_thumb_top = 0.0;
    let mut last_thumb_size = 0.0;
    let mut last_y = number(&bars, "content-y");
    let mut previous_height = number(&bars, "content-height");
    for step in 0..40 {
        let y = last_y - 240.0;
        bars.invoke("set-content-y", &[Value::Number(y)]).unwrap();
        force(&bars);
        let content_y = number(&bars, "content-y");
        let content_height = number(&bars, "content-height");
        let thumb_top = -content_y / content_height;
        let thumb_size = 600.0 / content_height;
        if step < 6 || step % 6 == 0 {
            writeln!(
                o,
                "step {step}: content-y {content_y:.1} content-height {content_height:.1} (was {previous_height:.1}) thumb-top {thumb_top:.5} (delta {:.5}) thumb-size {thumb_size:.5} (delta {:.5})",
                thumb_top - last_thumb_top,
                thumb_size - last_thumb_size
            )
            .unwrap();
        }
        last_thumb_top = thumb_top;
        last_thumb_size = thumb_size;
        last_y = content_y;
        previous_height = content_height;
    }

    // 3. Kept place across a model replacement and across a shape change.
    let model: Vec<Value> = (0..3000)
        .map(|v| return Value::Number(v as f64))
        .collect();
    let model_value = Value::from(slint::ModelRc::new(slint::VecModel::from(model.clone())));
    let place = build("ModelProbe");
    place.set_property("model", model_value.clone()).unwrap();
    force(&place);
    place
        .invoke("set-content-y", &[Value::Number(-3000.0 * 60.0)])
        .unwrap();
    force(&place);
    let top_before = click_at(&place, 300.0, 2.0);
    let y_before = number(&place, "content-y");
    let h_before = number(&place, "content-height");
    writeln!(o, "== kept place, model probe ==").unwrap();
    writeln!(
        o,
        "before model replacement: content-y {y_before:.1} content-height {h_before:.1} top-row {top_before}"
    )
    .unwrap();
    // Same rows in a new model object, as a projection with the same length builds.
    place.set_property("model", model_value).unwrap();
    force(&place);
    writeln!(
        o,
        "after model replacement: content-y {:.1} content-height {:.1} top-row {}",
        number(&place, "content-y"),
        number(&place, "content-height"),
        click_at(&place, 300.0, 2.0)
    )
    .unwrap();
    // Shape change: narrowing makes every other row taller.
    let place2 = build("ModelProbe");
    let model_value2 = Value::from(slint::ModelRc::new(slint::VecModel::from(model)));
    place2.set_property("model", model_value2).unwrap();
    force(&place2);
    place2
        .invoke("set-content-y", &[Value::Number(-3000.0 * 60.0)])
        .unwrap();
    force(&place2);
    writeln!(
        o,
        "before narrowing: content-y {:.1} content-height {:.1} top-row {}",
        number(&place2, "content-y"),
        number(&place2, "content-height"),
        click_at(&place2, 300.0, 2.0)
    )
    .unwrap();
    place2
        .set_property("pane-width", Value::Number(300.0))
        .unwrap();
    force(&place2);
    writeln!(
        o,
        "after narrowing: content-y {:.1} content-height {:.1} top-row {}",
        number(&place2, "content-y"),
        number(&place2, "content-height"),
        click_at(&place2, 200.0, 2.0)
    )
    .unwrap();

    // 4. A changed model row that stays in view is updated without resetting the layout.
    let model: Vec<Value> = (0..3000)
        .map(|v| return Value::Number(v as f64))
        .collect();
    let shared = std::rc::Rc::new(slint::VecModel::from(model));
    let place3 = build("ModelProbe");
    place3
        .set_property(
            "model",
            Value::from(slint::ModelRc::from(shared.clone())),
        )
        .unwrap();
    force(&place3);
    place3
        .invoke("set-content-y", &[Value::Number(-3000.0 * 60.0)])
        .unwrap();
    force(&place3);
    let top_before = click_at(&place3, 300.0, 2.0);
    let y_before = number(&place3, "content-y");
    use slint::Model;
    let at = top_before.max(0) as usize;
    shared.set_row_data(at, Value::Number(7.0));
    force(&place3);
    writeln!(
        o,
        "== row change: before top-row {top_before} content-y {y_before:.1}, after top-row {} content-y {:.1}",
        click_at(&place3, 300.0, 2.0),
        number(&place3, "content-y")
    )
    .unwrap();

    o.flush().unwrap();
}
