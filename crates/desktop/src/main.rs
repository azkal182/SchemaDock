use std::time::Duration;

use gpui::{
    App, Context, IntoElement, ParentElement, QuitMode, Render, Styled, TaskExt, Window,
    WindowOptions, div, prelude::*, rgb,
};
use tokio::sync::oneshot;

struct SpikeWindow {
    clicks: u32,
    status: &'static str,
}

impl Render for SpikeWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0x172033))
            .text_color(rgb(0xffffff))
            .child("SchemaDock — S1 runtime spike")
            .child(self.status)
            .child(format!("UI clicks: {}", self.clicks))
            .child(
                div()
                    .id("click-test")
                    .px_4()
                    .py_2()
                    .bg(rgb(0x365a96))
                    .cursor_pointer()
                    .child("Click to check responsiveness")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let (tx, rx) = oneshot::channel();
    let worker = runtime.spawn(async move {
        tokio::time::sleep(Duration::from_secs(60)).await;
        let _ = tx.send(());
    });

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            cx.open_window(WindowOptions::default(), |_, cx| {
                cx.new(|cx: &mut Context<SpikeWindow>| {
                    cx.spawn(async move |this, cx| {
                        if rx.await.is_ok() {
                            let _ = this.update(cx, |view, cx| {
                                view.status = "Background operation completed";
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                    SpikeWindow {
                        clicks: 0,
                        status: "Background operation running (60 seconds)",
                    }
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    worker.abort();
    runtime.block_on(async {
        match worker.await {
            Ok(()) => eprintln!("Background operation completed before shutdown"),
            Err(error) if error.is_cancelled() => eprintln!("Background operation cancelled"),
            Err(error) => eprintln!("Background operation failed: {error}"),
        }
    });
    runtime.shutdown_timeout(Duration::from_secs(2));
    eprintln!("Runtime shutdown complete");
    Ok(())
}
