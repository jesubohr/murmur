use crate::{
    i18n::{self, Lang, Text},
    settings,
    ui::{
        base::{glyph, spinner},
        icons,
    },
};
use rune::{
    Align, App, Color, Cx, Curve, Easing, El, LineCap, OverlayHandle, OverlayOptions, OverlaySpec,
    RendererKind, ScreenEdge, Shape, Spring, SpringPair, Transition, canvas, row, text,
};
use rune_ui_style::hex;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

/// How often the listening wave redraws. Smooth for a small HUD and light for the CPU overlay.
const FRAME: Duration = Duration::from_millis(33);
/// The waveform's box in the pill, in points. It keeps the full height so ordinary speech can
/// fill it, and it is narrow enough that the timer stays the widest part of the pill.
const WAVE: (f32, f32) = (136., 40.);
/// Space kept between a wave peak and the box edge, so peaks round off instead of clipping.
const HEADROOM: f32 = 2.;
/// Contour lines above the middle; each one mirrors below it.
const CONTOURS: usize = 6;
/// Horizontal padding inside the pill.
const PADDING: f32 = 18.;
/// Gap between the wave and the elapsed timer.
const GAP: f32 = 12.;
/// Fixed slot for the elapsed timer. It fits `m:ss` and `mm:ss` in the mono label font, so the
/// pill does not resize when the minutes change.
const TIMER: f32 = 44.;
/// Widest pill the overlay allows. Status and error text use the full width.
const PILL_MAX: f32 = 298.;
/// The listening pill's width: both paddings, the wave, the gap, and the timer.
const LISTENING_WIDTH: f32 = PADDING * 2. + WAVE.0 + GAP + TIMER;
/// Below this level the microphone floor counts as silence.
const NOISE_FLOOR: f32 = 0.08;
/// Width of the soft gate above the noise floor.
const GATE_KNEE: f32 = 0.14;
/// Share of the wave's reach that the resting line keeps.
const REST: f32 = 0.15;

#[derive(Default)]
pub(super) struct Hud {
    stage: String,
    message: Option<String>,
    since: Option<Instant>,
    seconds: u64,
    wave: Wave,
    lang: Lang,
    /// Set by the view: the system asks for reduced motion, so the wave holds still.
    reduced: Cell<bool>,
    /// The poll clock at the last step, for the wave's frame delta.
    clock: Option<f64>,
}

impl Hud {
    pub(super) fn level(&mut self, value: f32) {
        if self.since.is_some() {
            self.wave.set_level(value);
        }
    }

    /// Runs the elapsed clock while listening and stops it for every other stage.
    fn track(&mut self, stage: &str) {
        if stage == "listening" {
            if self.since.is_none() {
                self.wave.reset();
                self.seconds = 0;
                self.since = Some(Instant::now());
                self.clock = None;
            }
        } else {
            self.since = None;
            self.clock = None;
        }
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
    .poll(|hud, clock, tx| {
        let Some(since) = hud.since else {
            hud.clock = None;
            return false;
        };
        let elapsed = since.elapsed();
        let second = elapsed.as_secs();
        let mut changed = hud.seconds != second;
        hud.seconds = second;
        if hud.reduced.get() {
            // The static cue needs no frames; wake only for the timer.
            tx.wake_after(Duration::from_secs(second + 1) - elapsed);
        } else {
            let dt = hud.clock.map_or(0.0, |last| (clock - last) as f32);
            hud.wave.advance(dt);
            hud.clock = Some(clock);
            tx.wake_after(FRAME);
            changed |= dt > 0.0;
        }
        changed
    });
    shell.overlay(spec, Hud::default())
}

pub(super) fn pipeline(
    hud: &OverlayHandle<Hud>,
    stage: String,
    message: Option<String>,
    lang: Lang,
) {
    let idle = stage == "idle";
    hud.update(move |s, tx| {
        s.lang = lang;
        if idle || s.stage.is_empty() || s.stage == "idle" {
            tx.settle();
        } else if s.stage != stage {
            tx.animated();
            tx.motion_curve(Curve::tween(0.2, Easing::EASE_OUT));
        }
        s.track(&stage);
        s.stage = stage;
        s.message = message;
    });
    if idle { hud.hide() } else { hud.show() }
}

fn view(s: &Hud, cx: &mut Cx<Hud>) -> El {
    let reduced = cx.is_reduced_motion();
    s.reduced.set(reduced);
    row().w_full().h_full().center().child(hud_pill(s, reduced))
}

/// The HUD pill for one stage. Shared by the overlay and the preview scene.
fn hud_pill(s: &Hud, reduced: bool) -> El {
    debug_assert!(LISTENING_WIDTH <= PILL_MAX, "the listening pill must fit inside its cap");
    let lang = s.lang;
    let purple = hex("#c8afff");
    let label = |value: String| {
        text(value)
            .font(rune::tok::type_::LABEL)
            .color(hex("#faf8ff"))
    };
    let pill = row()
        .key("recording")
        .center()
        .px(PADDING)
        .min_h(46.)
        .max_w(PILL_MAX)
        .radius(23.)
        .fill(hex("#201d2b"))
        .border(1., hex("#514560"));
    let mut content = row()
        .key(format!("recording-{}", s.stage))
        .center_y()
        .gap(GAP)
        .max_w(260.)
        .transition(
            Transition::push(rune::Edge::Bottom)
                .springs(SpringPair::new(Spring::new(0.16, 0.), Spring::new(0.1, 0.))),
        );
    match s.stage.as_str() {
        "listening" => {
            let wave = canvas(s.wave.shape(WAVE.0, WAVE.1, reduced))
                .key("listening-wave")
                .size(WAVE.0, WAVE.1)
                .a11y_hidden();
            let timer = label(format!("{}:{:02}", s.seconds / 60, s.seconds % 60))
                .font(rune::tok::type_::LABEL.family(rune::tok::Family::Named("Geist Mono")));
            content = content
                .child(wave)
                .child(row().key("elapsed").w(TIMER).center().child(timer));
        }
        "transcribing" | "polishing" => {
            let stage = i18n::t(
                lang,
                if s.stage == "polishing" {
                    Text::Polishing
                } else {
                    Text::Transcribing
                },
            );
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
                .child(label(i18n::t(lang, Text::Canceled).into()))
        }
        _ => {
            content = content
                .child(glyph(&icons::CHECK, 16., purple))
                .child(label(i18n::t(lang, Text::Done).into()))
        }
    }
    pill.child(content)
}

/// The listening wave at time `at` for the preview scene: one pill per level, so the frame
/// dumps show the flow at several amplitudes.
#[cfg(debug_assertions)]
pub(super) fn preview(at: f32) -> El {
    let mut column = rune::col().w_full().h_full().items_start().gap(14.).padding(24.);
    for (index, level) in [0.0, 0.25, 0.6, 0.9, 0.35].into_iter().enumerate() {
        let hud = Hud {
            stage: "listening".into(),
            seconds: index as u64 * 19,
            wave: Wave {
                level,
                envelope: level,
                flow: at + index as f32 * 0.55,
            },
            lang: Lang::English,
            ..Hud::default()
        };
        column = column.child(hud_pill(&hud, false).key(format!("hud-preview-{index}")));
    }
    let reduced = Hud {
        stage: "listening".into(),
        seconds: 5,
        wave: Wave {
            level: 0.9,
            envelope: 0.9,
            flow: 3.2,
        },
        lang: Lang::English,
        ..Hud::default()
    };
    column.child(hud_pill(&reduced, true).key("hud-preview-reduced"))
}

/// A flowing waveform: six mirrored hairline contours whose spread follows the audio level and
/// whose phases drift with time. Nothing is random, so equal states draw equal shapes.
#[derive(Default)]
struct Wave {
    level: f32,
    envelope: f32,
    flow: f32,
}

impl Wave {
    fn set_level(&mut self, value: f32) {
        self.level = if value.is_finite() { value.clamp(0., 1.) } else { 0. };
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Steps `dt` seconds: the envelope chases the level with a quick attack and a slow
    /// release, and the flow moves on.
    fn advance(&mut self, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.1) } else { 0. };
        let rate = if self.level > self.envelope { 16. } else { 4. };
        self.envelope =
            (self.envelope + (self.level - self.envelope) * (1. - (-dt * rate).exp())).clamp(0., 1.);
        self.flow = (self.flow + dt) % 1024.;
    }

    /// The waveform in a `width` by `height` box. `reduced` draws the calm cue: a fixed shape
    /// that neither moves nor changes with the level.
    fn shape(&self, width: f32, height: f32, reduced: bool) -> Shape {
        let level = if reduced { 0.3 } else { gain(self.envelope) };
        let time = if reduced { 0. } else { self.flow };
        let middle = height / 2.;
        let reach = middle - HEADROOM;
        let xs = samples(width);
        let mut shape = Shape::new();
        for i in 0..CONTOURS {
            let line = i as f32;
            let phase = line * 0.83;
            let amp = reach
                * (REST + (1. - REST) * level)
                * (0.35 + 0.65 * (line * 1.9 + 0.7).sin().abs());
            let freq = 5.5 + line * 1.35;
            let direction = if i % 2 == 1 { -1. } else { 1. };
            let upper: Vec<[f32; 2]> = xs
                .iter()
                .map(|&x| {
                    let u = x / width;
                    let y = amp
                        * taper(u)
                        * (u * freq + time * (1. + line * 0.06) * direction + phase).sin()
                        * (0.35 + 0.65 * lobes(u, time * 0.55 + phase, 1.05));
                    [x, middle + y]
                })
                .collect();
            let mirror: Vec<[f32; 2]> =
                upper.iter().map(|[x, y]| [*x, 2. * middle - y]).collect();
            let upper_alpha = 0.36 + 0.12 * (i % 3) as f32;
            let mirror_alpha = 0.2 + 0.09 * (i % 2) as f32;
            shape = shape
                .stroke_with(upper, false, 0.9, LineCap::Butt, Color::WHITE.alpha(upper_alpha))
                .stroke_with(mirror, false, 0.9, LineCap::Butt, Color::WHITE.alpha(mirror_alpha));
        }
        let centre: Vec<[f32; 2]> = xs.iter().map(|&x| [x, middle]).collect();
        shape.stroke_with(centre, false, 0.7, LineCap::Butt, Color::WHITE.alpha(0.35))
    }
}

/// Even x positions along the wave, spaced like the gallery's canvas sampling.
fn samples(width: f32) -> Vec<f32> {
    let step = (width / 260.).max(0.6);
    let count = (width / step).ceil().max(2.) as usize;
    (0..=count).map(|i| i as f32 * width / count as f32).collect()
}

/// The ends of the wave fade to nothing; the middle keeps its full height.
fn taper(u: f32) -> f32 {
    (std::f32::consts::PI * u).sin().max(0.).powf(0.8)
}

/// Maps a smoothed 0..1 level to the share of the wave's reach that it draws. A soft gate
/// keeps the microphone floor calm, and a concave curve lifts quiet speech so it clearly
/// opens the contours. The curve keeps rising for loud speech instead of pinning every
/// voice to the top of the box.
fn gain(level: f32) -> f32 {
    let level = level.clamp(0., 1.);
    let t = ((level - NOISE_FLOOR) / GATE_KNEE).clamp(0., 1.);
    let gate = t * t * (3. - 2. * t);
    gate * (0.45 + 0.55 * level).powf(0.8)
}

/// The lobed voiceprint at `u` for `phase`: three fast sines summed and lifted to 0..1, so
/// every lobe is a rounded hill instead of a cusp and the ribbon looks spoken, not drawn.
fn lobes(u: f32, phase: f32, detail: f32) -> f32 {
    let a = (u * 26. * detail + phase * 2.0).sin();
    let b = (u * 17. * detail - phase * 1.2 + 1.4).sin();
    let c = (u * 11. * detail + phase * 0.7 + 2.6).sin();
    (0.5 + 0.5 * (0.55 * a + 0.30 * b + 0.15 * c)).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::shape::Op;

    fn wave(level: f32, flow: f32) -> Wave {
        Wave {
            level,
            envelope: level,
            flow,
        }
    }

    fn points(shape: &Shape) -> impl Iterator<Item = &[f32; 2]> {
        shape.ops.iter().flat_map(|op| match op {
            Op::Stroke { points, .. } => points.as_slice(),
            _ => &[],
        })
    }

    /// The furthest any contour point sits from the middle line.
    fn spread(level: f32) -> f32 {
        points(&wave(level, 0.9).shape(WAVE.0, WAVE.1, false))
            .map(|p| (p[1] - WAVE.1 / 2.).abs())
            .fold(0., f32::max)
    }

    #[test]
    fn envelope_stays_in_bounds() {
        let mut wave = Wave::default();
        for (level, dt) in [
            (0.8, 0.033),
            (f32::NAN, 0.033),
            (2.0, 0.5),
            (0.1, -1.0),
            (0.6, f32::NAN),
            (1.0, 0.1),
            (0.0, 0.1),
        ] {
            wave.set_level(level);
            wave.advance(dt);
            assert!(wave.envelope.is_finite() && (0.0..=1.0).contains(&wave.envelope));
            assert!(wave.flow.is_finite() && (0.0..1024.0).contains(&wave.flow));
        }
    }

    #[test]
    fn envelope_attacks_faster_than_it_releases() {
        let mut wave = Wave::default();
        wave.set_level(1.0);
        wave.advance(0.05);
        let rise = wave.envelope;
        wave.set_level(0.0);
        wave.advance(0.05);
        let fall = rise - wave.envelope;
        assert!(rise > 0.3, "attack too slow: {rise}");
        assert!(rise > fall * 2.0, "rise {rise} should outpace fall {fall}");
    }

    #[test]
    fn envelope_settles_at_the_level() {
        let mut wave = Wave::default();
        wave.set_level(0.6);
        for _ in 0..200 {
            wave.advance(0.033);
        }
        assert!((wave.envelope - 0.6).abs() < 0.01, "{}", wave.envelope);
    }

    #[test]
    fn equal_states_draw_equal_shapes() {
        assert_eq!(
            wave(0.7, 1.25).shape(WAVE.0, WAVE.1, false),
            wave(0.7, 1.25).shape(WAVE.0, WAVE.1, false)
        );
    }

    #[test]
    fn shape_stays_inside_its_box() {
        for level in [0.0, 0.3, 0.6, 0.9, 1.0] {
            for flow in [0.0, 0.7, 2.5, 100.0] {
                let shape = wave(level, flow).shape(WAVE.0, WAVE.1, false);
                assert!(!shape.is_empty());
                for point in points(&shape) {
                    assert!(point[0] >= 0.0 && point[0] <= WAVE.0, "x {} at level {level}", point[0]);
                    assert!(
                        point[1] >= HEADROOM - 0.001 && point[1] <= WAVE.1 - HEADROOM + 0.001,
                        "y {} at level {level} hits the edge",
                        point[1]
                    );
                }
            }
        }
    }

    #[test]
    fn contours_are_thin_open_strokes() {
        let shape = wave(0.6, 0.9).shape(WAVE.0, WAVE.1, false);
        assert_eq!(shape.ops.len(), CONTOURS * 2 + 1);
        for op in &shape.ops {
            let Op::Stroke { points, closed, width, cap, .. } = op else {
                panic!("contours must be strokes, not fills");
            };
            assert!(!closed);
            assert!(*width <= 1.0, "contour is not a hairline: {width}");
            // Butt caps meet end to end, so translucent segments do not double-blend at joints.
            assert_eq!(*cap, LineCap::Butt);
            assert!(points.len() > 2);
        }
    }

    #[test]
    fn contours_mirror_around_the_middle() {
        let shape = wave(0.7, 1.2).shape(WAVE.0, WAVE.1, false);
        for pair in 0..CONTOURS {
            let (Op::Stroke { points: upper, .. }, Op::Stroke { points: lower, .. }) =
                (&shape.ops[pair * 2], &shape.ops[pair * 2 + 1])
            else {
                panic!("contours come in mirrored pairs");
            };
            assert_eq!(upper.len(), lower.len());
            for (a, b) in upper.iter().zip(lower) {
                assert_eq!(a[0], b[0]);
                assert!((a[1] + b[1] - WAVE.1).abs() < 1e-3, "pair {pair} is not mirrored");
            }
        }
        let Op::Stroke { points, .. } = &shape.ops[CONTOURS * 2] else {
            panic!("missing middle line");
        };
        assert!(points.iter().all(|p| p[1] == WAVE.1 / 2.));
    }

    #[test]
    fn contours_follow_independent_phases() {
        let shape = wave(0.6, 0.9).shape(WAVE.0, WAVE.1, false);
        let lines: Vec<&Vec<[f32; 2]>> = (0..CONTOURS)
            .map(|i| match &shape.ops[i * 2] {
                Op::Stroke { points, .. } => points,
                _ => unreachable!(),
            })
            .collect();
        for a in 0..CONTOURS {
            for b in a + 1..CONTOURS {
                assert_ne!(lines[a], lines[b], "contours {a} and {b} share a phase");
            }
        }
    }

    #[test]
    fn louder_audio_opens_the_contours() {
        assert!(spread(1.0) > spread(0.6));
        assert!(spread(0.6) > spread(0.3));
        assert!(spread(0.3) > spread(0.0));
    }

    #[test]
    fn ordinary_speech_uses_the_box() {
        // Levels the microphone reports: soft, ordinary, and loud speech.
        let soft = spread(crate::audio::level_from_rms(0.01));
        let medium = spread(crate::audio::level_from_rms(0.03));
        let loud = spread(crate::audio::level_from_rms(0.08));
        assert!(loud >= medium && medium > soft);
        assert!(soft > WAVE.1 * 0.22, "soft speech stays thin: {soft}");
        assert!(medium > WAVE.1 * 0.26, "ordinary speech fills {medium}");
        assert!(loud > WAVE.1 * 0.31, "loud speech fills {loud}");
        assert!(medium < loud * 0.95, "ordinary speech saturates: {medium} vs {loud}");
    }

    #[test]
    fn quiet_speech_clears_the_microphone_floor() {
        // The real RMS normalization: a quiet room, then quiet speech.
        let floor = spread(crate::audio::level_from_rms(0.001));
        let quiet = spread(crate::audio::level_from_rms(0.01));
        assert!(floor < WAVE.1 * 0.08, "the microphone floor draws a wave: {floor}");
        assert!(quiet > floor * 3.0, "quiet speech {quiet} should clear the floor {floor}");
    }

    #[test]
    fn visual_gain_is_monotonic_and_smooth() {
        let mut last = 0.;
        for step in 0..=200 {
            let value = gain(step as f32 / 200.);
            assert!((0. ..=1.).contains(&value), "gain out of range at {step}: {value}");
            assert!(value >= last - 1e-6, "gain fell at {step}: {last} to {value}");
            assert!(value - last < 0.1, "gain jumped at {step}: {last} to {value}");
            last = value;
        }
        assert_eq!(gain(0.), 0.);
        assert_eq!(gain(NOISE_FLOOR), 0.);
        assert!(gain(0.11) < 0.1, "the microphone floor is not calm: {}", gain(0.11));
        assert!(gain(0.25) > 0.5, "quiet speech is not lifted: {}", gain(0.25));
        assert!(gain(0.6) < 0.9, "ordinary speech is pinned to the top: {}", gain(0.6));
    }

    #[test]
    fn pill_is_compact_and_keeps_the_timer() {
        assert!((130. ..=140.).contains(&WAVE.0), "wave width {}", WAVE.0);
        assert!(TIMER >= 44., "timer slot too narrow: {TIMER}");
        assert!(
            (220. ..=230.).contains(&LISTENING_WIDTH),
            "listening pill width {LISTENING_WIDTH}"
        );
        assert!(LISTENING_WIDTH <= PILL_MAX, "listening pill exceeds its cap: {LISTENING_WIDTH}");
    }

    #[test]
    fn quiet_audio_stays_a_thin_line() {
        let height = spread(0.0);
        assert!(height > 0.0, "silence lost its calm baseline");
        assert!(height < WAVE.1 * 0.10, "silence draws a wave: {height}");
    }

    #[test]
    fn flow_moves_the_wave() {
        assert_ne!(
            wave(0.8, 0.0).shape(WAVE.0, WAVE.1, false),
            wave(0.8, 0.6).shape(WAVE.0, WAVE.1, false)
        );
    }

    #[test]
    fn reduced_wave_is_static() {
        assert_eq!(
            wave(0.1, 0.2).shape(WAVE.0, WAVE.1, true),
            wave(1.0, 8.4).shape(WAVE.0, WAVE.1, true)
        );
    }

    #[test]
    fn tracking_starts_and_stops_the_clock() {
        let mut hud = Hud::default();
        hud.track("listening");
        assert!(hud.since.is_some());
        hud.wave.set_level(0.9);
        hud.track("listening");
        assert_eq!(hud.wave.level, 0.9, "a running clock keeps its wave");
        hud.track("transcribing");
        assert!(hud.since.is_none());
        hud.track("listening");
        assert_eq!(hud.wave.level, 0.0, "a new recording starts fresh");
        assert_eq!(hud.seconds, 0);
    }

    #[test]
    fn levels_are_ignored_outside_listening() {
        let mut hud = Hud::default();
        hud.level(0.8);
        assert_eq!(hud.wave.level, 0.0);
        hud.track("listening");
        hud.level(0.8);
        assert_eq!(hud.wave.level, 0.8);
    }
}
