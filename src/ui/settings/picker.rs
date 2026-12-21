//! Native GPUI HSV controls backed by the same single-line editor as Find.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pad {
    Plane,
    Hue,
    Alpha,
}

#[derive(Clone, Copy)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn from_rgb(color: u32) -> Self {
        let [_, r, g, b] = color.to_be_bytes().map(|n| f32::from(n) / 255.);
        let v = r.max(g).max(b);
        let d = v - r.min(g).min(b);
        let h = if d == 0. {
            0.
        } else if v == r {
            ((g - b) / d).rem_euclid(6.)
        } else if v == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        Self {
            h: h / 6.,
            s: if v > 0. { d / v } else { 0. },
            v,
        }
    }
    fn rgb(self) -> u32 {
        let component = |n: f32| {
            let k = (n + self.h * 6.).rem_euclid(6.);
            (255. * self.v * (1. - self.s * k.min(4. - k).clamp(0., 1.))).round() as u8
        };
        u32::from_be_bytes([0, component(5.), component(3.), component(1.)])
    }
}

struct Field {
    editor: Entity<EditorState>,
    _subscription: Subscription,
}

pub(super) struct Picker {
    pub(super) token: Token,
    pub(super) controls: view::ColorControls,
    pub(super) scroll: ScrollHandle,
    hsv: Hsv,
    fields: Vec<Field>,
    handles: [ScrollHandle; 3],
    dragging: Option<Pad>,
    pub(super) invalid: bool,
}

fn components(token: Token, color: u32) -> Vec<String> {
    let mut values = vec![theme::hex(color, token.alpha())];
    let channels = color.to_be_bytes();
    values.extend(
        channels[usize::from(!token.alpha())..]
            .iter()
            .map(u8::to_string),
    );
    values
}

fn rgb_part(t: Token, value: u32) -> u32 {
    if t.alpha() { value >> 8 } else { value }
}

impl Picker {
    pub(super) fn composing(&self, cx: &App) -> bool {
        self.fields
            .iter()
            .any(|f| f.editor.read(cx).source_revision().is_none())
    }

    fn sync(&mut self, color: u32, except: Option<usize>, cx: &mut Context<Workspace>) {
        self.invalid = false;
        for (i, (field, text)) in self
            .fields
            .iter()
            .zip(components(self.token, color))
            .enumerate()
        {
            if Some(i) != except && field.editor.read(cx).text() != text {
                field.editor.update(cx, |ed, cx| ed.set_text(text, cx));
            }
        }
    }

    fn read_input(&self, index: usize, cx: &App) -> Option<u32> {
        if index == 0 {
            return theme::parse_hex(self.fields[0].editor.read(cx).text(), self.token.alpha());
        }
        let mut color = 0;
        for field in &self.fields[1..] {
            let text = field.editor.read(cx).text();
            if text.len() > 3 || !text.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            color = (color << 8) | u32::from(text.parse::<u8>().ok()?);
        }
        Some(color)
    }

    fn track(&self, pad: Pad, cx: &mut Context<Workspace>) -> Stateful<Div> {
        let handle = &self.handles[pad as usize];
        let frame = div()
            .id(("color-pad", pad as usize))
            .relative()
            .w_full()
            .flex_shrink_0()
            .track_scroll(handle)
            .cursor_crosshair()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    if let Some(pick) = s.settings.as_mut().and_then(|p| p.picker.as_mut()) {
                        pick.dragging = Some(pad);
                    }
                    s.drag_color(e.position, cx);
                }),
            );
        let solid = |h: f32| Hsv { h, s: 1., v: 1. }.rgb();
        let grad = |a, b| {
            linear_gradient(
                90.,
                linear_color_stop(rgb(a), 0.),
                linear_color_stop(rgb(b), 1.),
            )
        };
        match pad {
            Pad::Plane => frame
                .h(px(142.))
                .bg(grad(0xffffff, solid(self.hsv.h)))
                .child(div().absolute().inset_0().bg(linear_gradient(
                    180.,
                    linear_color_stop(rgba(0), 0.),
                    linear_color_stop(rgb(0), 1.),
                )))
                .child(thumb(self.hsv.s, 1. - self.hsv.v)),
            Pad::Hue => frame
                .h(px(16.))
                .flex()
                .children((0..6).map(|i| {
                    div()
                        .flex_1()
                        .h_full()
                        .bg(grad(solid(i as f32 / 6.), solid((i + 1) as f32 / 6.)))
                }))
                .child(thumb(self.hsv.h, 0.5)),
            Pad::Alpha => frame.h(px(16.)).bg(linear_gradient(
                90.,
                linear_color_stop(rgba(self.hsv.rgb() << 8), 0.),
                linear_color_stop(rgb(self.hsv.rgb()), 1.),
            )),
        }
    }

    pub(super) fn render(
        &self,
        colors: Palette,
        draft: &Preferences,
        cx: &mut Context<Workspace>,
    ) -> Div {
        let token = self.token;
        let value = draft.custom.get(token);
        let fill = if token.alpha() {
            rgba(value)
        } else {
            rgb(value)
        };
        let labels = ["HEX", "R", "G", "B", "Alpha"];
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pr(px(19.))
                    .child(
                        view::action(colors, "colors-return", "‹  Colors")
                            .map(|d| self.controls.button(d, "Back to Custom colors", colors, cx))
                            .on_click(cx.listener(|s, _, w, cx| s.leave_color(w, cx))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_ellipsis()
                            .overflow_hidden()
                            .child(token.label),
                    )
                    .child(
                        view::action(colors, "color-reset", "Reset")
                            .map(|d| {
                                self.controls.button(
                                    d,
                                    format!("Reset {}", token.label),
                                    colors,
                                    cx,
                                )
                            })
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if let Some(p) = &mut s.settings
                                    && let Some(pick) = &mut p.picker
                                    && !pick.composing(cx)
                                {
                                    p.draft.reset(|t| t == token);
                                    let value = p.draft.custom.get(token);
                                    pick.hsv = Hsv::from_rgb(rgb_part(token, value));
                                    pick.sync(value, None, cx);
                                    s.preview(cx);
                                }
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .text_color(rgb(colors.muted))
                            .child(format!("{}   /   {}", token.group, token.label)),
                    )
                    .child(
                        div()
                            .w(px(60.))
                            .h(px(24.))
                            .border_1()
                            .border_color(rgb(colors.border))
                            .bg(fill),
                    ),
            )
            .child(self.track(Pad::Plane, cx))
            .child(self.track(Pad::Hue, cx))
            .when(token.alpha(), |d| {
                d.child(
                    self.track(Pad::Alpha, cx)
                        .child(thumb((value & 255) as f32 / 255., 0.5)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(self.fields.iter().enumerate().map(|(i, f)| {
                        let editor = f.editor.read(cx);
                        let channel = ["HEX", "Red", "Green", "Blue", "Alpha"][i];
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w(px(if i == 0 { 110. } else { 58. }))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(colors.muted))
                                    .child(labels[i]),
                            )
                            .child(
                                div()
                                    .id(("channel", i))
                                    .map(|d| {
                                        self.controls.track(d, Some(editor.focus_handle(cx)), cx)
                                    })
                                    .role(Role::TextInput)
                                    .aria_label(format!("{} · {channel}", token.label))
                                    .aria_value(editor.committed_text().to_owned())
                                    .w_full()
                                    .h(px(32.))
                                    .px_1()
                                    .py_1()
                                    .bg(rgb(colors.canvas))
                                    .border_1()
                                    .border_color(rgb(colors.border))
                                    .overflow_hidden()
                                    .focus(move |el| el.border_color(rgb(colors.focus)))
                                    .child(f.editor.clone()),
                            )
                    })),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(if self.invalid {
                        colors.danger
                    } else {
                        colors.muted
                    }))
                    .child(if token.alpha() {
                        "Use #RRGGBBAA or 0–255 per channel. Alpha 0 is transparent."
                    } else {
                        "Use #RRGGBB or 0–255 per channel."
                    }),
            )
    }
}

fn thumb(x: f32, y: f32) -> Div {
    div()
        .absolute()
        .left(relative(x))
        .top(relative(y))
        .ml(px(-5.))
        .mt(px(-5.))
        .size(px(10.))
        .border_1()
        .border_color(rgb(0))
        .child(div().size_full().border_2().border_color(rgb(0xffffff)))
}

impl Workspace {
    pub(super) fn edit_color(&mut self, t: Token, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else {
            return;
        };
        let color = p.draft.custom.get(t);
        let fields = components(t, color)
            .into_iter()
            .enumerate()
            .map(|(i, text)| {
                let editor = cx.new(|cx| EditorState::single_line(w, cx).with_text(text));
                let sub = cx.subscribe(&editor, move |s, ed, event: &EditorEvent, cx| {
                    if !matches!(event, EditorEvent::Changed) {
                        return;
                    }
                    let Some(p) = &mut s.settings else {
                        return;
                    };
                    let Some(pick) = &mut p.picker else {
                        return;
                    };
                    if pick.fields.get(i).is_none_or(|f| f.editor != ed) || pick.composing(cx) {
                        return;
                    }
                    if let Some(value) = pick.read_input(i, cx) {
                        p.draft.custom.set(t, value);
                        pick.hsv = Hsv::from_rgb(rgb_part(t, value));
                        pick.sync(value, Some(i), cx);
                        s.preview(cx);
                    } else {
                        pick.invalid = true;
                        cx.notify();
                    }
                });
                Field {
                    editor,
                    _subscription: sub,
                }
            })
            .collect();
        p.picker = Some(Picker {
            token: t,
            controls: view::ColorControls::default(),
            scroll: ScrollHandle::new(),
            fields,
            hsv: Hsv::from_rgb(rgb_part(t, color)),
            invalid: false,
            handles: std::array::from_fn(|_| ScrollHandle::new()),
            dragging: None,
        });
        p.message = None;
        w.focus(&p.focus, cx);
        cx.notify();
    }
    fn leave_color(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.settings
            && p.ready(cx)
            && let Some(pick) = p.picker.take()
        {
            p.restore_color(pick.token.name, w, cx);
            cx.notify();
        }
    }

    pub(super) fn release_color(&mut self) {
        if let Some(pick) = self.settings.as_mut().and_then(|p| p.picker.as_mut()) {
            pick.dragging = None;
        }
    }
    pub(super) fn drag_color(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        let Some(pick) = &mut p.picker else { return };
        let Some(pad) = pick.dragging else { return };
        if pick.composing(cx) {
            return;
        }
        let bounds = pick.handles[pad as usize].bounds();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        let x = ((pos.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
        let y = ((pos.y - bounds.origin.y) / bounds.size.height).clamp(0., 1.);
        let mut alpha = p.draft.custom.get(pick.token) & 255;
        match pad {
            Pad::Plane => {
                pick.hsv.s = x;
                pick.hsv.v = 1. - y;
            }
            Pad::Hue => pick.hsv.h = x,
            Pad::Alpha => alpha = (x * 255.).round() as u32,
        }
        let mut value = pick.hsv.rgb();
        if pick.token.alpha() {
            value = (value << 8) | alpha;
        }
        p.draft.custom.set(pick.token, value);
        pick.sync(value, None, cx);
        self.preview(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    #[test]
    fn color_space_round_trips() {
        for n in (0..=0xffffff)
            .step_by(1031)
            .chain([0xffffff, 0x808080, 0xff0000, 0x00ff00, 0x0000ff])
        {
            assert_eq!(Hsv::from_rgb(n).rgb(), n);
        }
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
impl Picker {
    pub(super) fn plane(&self) -> Bounds<Pixels> {
        self.handles[0].bounds()
    }
    pub(super) fn hex_field(&self) -> WeakEntity<EditorState> {
        self.fields[0].editor.downgrade()
    }
}
