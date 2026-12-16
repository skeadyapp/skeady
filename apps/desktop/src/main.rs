use gpui_kit::component::*;
use gpui_kit::*;

struct Skeady;

impl Render for Skeady {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(cx.theme().colors.background)
            .text_color(cx.theme().colors.foreground)
            .text_3xl()
            .child("Skeady")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        // GPUI Kitの初期化
        gpui_kit::init(cx);

        // ウィンドウの生成
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(900.0), px(600.0)),
                    cx,
                ))),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Skeady),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
