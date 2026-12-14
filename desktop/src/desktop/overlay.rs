use crate::{
    settings,
    ui::{
        base::{glyph, spinner},
        icons,
    },
};
use rune::{
    Align, App, Curve, Cx, Easing, El, OverlayHandle, OverlayOptions, OverlaySpec, RendererKind,
    ScreenEdge, Spring, SpringPair, Transition, el, row, text,
};
use rune_ui_style::hex;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Hud {
    stage: String,
    message: Option<String>,
    since: Option<Instant>,
    seconds: u64,
    bars: [f32; 14],
}

impl Hud {
    pub(super) fn level(&mut self, value: f32) {
        self.bars.rotate_left(1);
        self.bars[13] = value.clamp(0., 1.).sqrt();
    }
}

pub(super) fn attach(shell: &mut App<super::Desktop>) -> OverlayHandle<Hud> {
    let name = if settings::test_dir().is_some() {
        "Murmur test recording"
    } else {
        "Murmur recording"
    };
    let spec = OverlaySpec {
        name,
        size: (300., 58.),
        edge: ScreenEdge::Bottom,
        margin: 80.,
        align: Align::Center,
        inset: 0.,
        interactive: false,
        view,
    }
    .options(OverlayOptions {
        prewarm: true,
        ..Default::default()
    })
    .renderer(RendererKind::Cpu)
    .on_created(move |_| {
        if settings::test_dir().is_some() {
            use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
            let title: Vec<_> = name.encode_utf16().chain([0]).collect();
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            log::info!("Overlay HWND {}", hwnd as usize);
        }
    })
    .poll(|hud, _, tx| {
        let Some(since) = hud.since else { return false };
        let elapsed = since.elapsed();
        tx.wake_after(Duration::from_secs(elapsed.as_secs() + 1) - elapsed);
        let changed = hud.seconds != elapsed.as_secs();
        hud.seconds = elapsed.as_secs();
        changed
    });
    shell.overlay(spec, Hud::default())
}

pub(super) fn pipeline(hud: &OverlayHandle<Hud>, stage: String, message: Option<String>) {
    let idle = stage == "idle";
    hud.update(move |s, tx| {
        if idle || s.stage.is_empty() || s.stage == "idle" {
            tx.settle();
        } else if s.stage != stage {
            tx.animated();
            tx.motion_curve(Curve::tween(0.2, Easing::EASE_OUT));
        }
        if stage == "listening" {
            if s.since.is_none() {
                s.bars.fill(0.);
                s.seconds = 0;
                s.since = Some(Instant::now());
            }
        } else {
            s.since = None;
        }
        s.stage = stage;
        s.message = message;
    });
    if idle { hud.hide() } else { hud.show() }
}

fn view(s: &Hud, _: &mut Cx<Hud>) -> El {
    let purple = hex("#c8afff");
    let label = |value: String| {
        text(value)
            .font(rune::tok::type_::LABEL)
            .color(hex("#faf8ff"))
    };
    let pill = row()
        .key("recording")
        .center()
        .px(18.)
        .min_h(42.)
        .max_w(298.)
        .radius(22.)
        .fill(hex("#201d2b"))
        .border(1., hex("#514560"));
    let mut content = row()
        .key(format!("recording-{}", s.stage))
        .center_y()
        .gap(12.)
        .max_w(260.)
        .transition(
            Transition::push(rune::Edge::Bottom)
                .springs(SpringPair::new(Spring::new(0.16, 0.), Spring::new(0.1, 0.))),
        );
    match s.stage.as_str() {
        "listening" => {
            let mut wave = row().center_y().gap(2.);
            for level in s.bars {
                wave = wave.child(el().size(3., 4. + 19. * level).radius(1.5).fill(purple));
            }
            let timer = label(format!("{}:{:02}", s.seconds / 60, s.seconds % 60))
                .font(rune::tok::type_::LABEL.family(rune::tok::Family::Named("Geist Mono")));
            content = content.child(wave).child(row().w(44.).center().child(timer));
        }
        "transcribing" | "polishing" => {
            let stage = if s.stage == "polishing" {
                "Polishing"
            } else {
                "Transcribing"
            };
            content = content
                .child(spinner(16., purple, stage))
                .child(label(stage.into()));
        }
        "error" => {
            content = content.child(glyph(&icons::WARNING, 16., purple)).child(
                label(s.message.clone().unwrap_or_default())
                    .wrap()
                    .shrink()
                    .max_h(48.),
            )
        }
        "cancelled" => {
            content = content
                .child(glyph(&icons::CLOSE, 16., purple))
                .child(label("Canceled".into()))
        }
        _ => {
            content = content
                .child(glyph(&icons::CHECK, 16., purple))
                .child(label("Done".into()))
        }
    }
    row().w_full().h_full().center().child(pill.child(content))
}
