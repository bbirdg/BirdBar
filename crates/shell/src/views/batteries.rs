//! The batteries of wireless devices, on the bar and in their panel.
use super::bar::percent;
use super::quick;
use crate::state::*;
use crate::ui::{g, ty, Kind as Button, Ui};
use smooth_core::batteries::{on_bar, Device, Kind, Power};
use smooth_core::color::{Color, Palette};
use smooth_core::config::BatteryShows;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const ROW: f32 = 60.0;
const GAP: f32 = 8.0;
/// A row between those of other islands.
pub const PART: f32 = 38.0;
const NONE: f32 = 150.0;
/// How long the level is on the bar.
pub const LEVEL: f32 = 26.0;

pub fn glyph(k: Kind) -> char {
    match k {
        Kind::Mouse => g::MOUSE,
        Kind::Keyboard => g::KEYBOARD,
        Kind::Headset => g::HEADPHONES,
        Kind::Controller => g::CONTROLLER,
        Kind::Phone => g::PHONE,
        Kind::Other => g::BLUETOOTH,
    }
}
/// The devices on the bar.
pub fn shown(st: &State) -> Vec<&Device> {
    on_bar(st.batteries.all.as_deref().unwrap_or_default(), st.cfg.bar.batteries, &st.cfg.bar.hidden_batteries)
}
/// Whoever wants to see only low ones sees no island until there is one.
pub fn quiet(st: &State) -> bool {
    st.cfg.bar.batteries == BatteryShows::Low && shown(st).is_empty()
}
/// Those in the panel.
fn listed(st: &State) -> impl Iterator<Item = &Device> {
    st.batteries.all.iter().flatten().filter(|d| !st.cfg.bar.hidden_batteries.contains(&d.id))
}

fn color(c: &Palette, d: &Device) -> Color {
    match d.power {
        _ if d.asleep => c.faint,
        Power::Charging | Power::Full => c.good,
        Power::Battery if d.low() => c.bad,
        Power::Battery => c.accent,
    }
}
/// For the figure: it stays quiet until there is something to worry about.
pub fn ink(c: &Palette, d: &Device) -> Color {
    if d.asleep {
        c.dim
    } else if d.low() {
        c.bad
    } else {
        c.text
    }
}
pub fn level(d: &Device) -> f32 {
    d.level as f32 / 100.0
}
pub fn meter(ui: &Ui, r: Rect, d: &Device) {
    ui.p.fill(r, r.h / 2.0, ui.c.track);
    ui.p.fill(rect(r.x, r.y, (r.w * level(d)).max(r.h), r.h), r.h / 2.0, color(&ui.c, d));
}
fn state(d: &Device) -> &'static str {
    match d.power {
        // The level is the one it told last.
        _ if d.asleep => tr("Asleep"),
        Power::Charging => tr("Charging"),
        Power::Full => tr("Full"),
        Power::Battery if d.low() => tr("Low"),
        Power::Battery => "",
    }
}

/// All of them in words.
pub fn detail<'a>(all: impl IntoIterator<Item = &'a Device>) -> String {
    all.into_iter().map(|d| format!("{} {}", d.name, percent(level(d)))).collect::<Vec<_>>().join(", ")
}

/// The list in the panel, without the button below it.
pub fn height(st: &State) -> f32 {
    match listed(st).count() {
        0 => NONE,
        n => n as f32 * (ROW + GAP) - GAP,
    }
}
pub fn part_height(st: &State) -> f32 {
    listed(st).count().max(1) as f32 * PART
}

pub fn panel(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let mut foot = quick::footer(&mut a);
    let busy = st.batteries.busy;
    quick::refresh(ui, &mut foot, busy, Act::BatteryRefresh);
    ui.button(foot, None, tr("Open settings"), Button::Normal, Act::FindSetting(tr("Batteries")));
    if listed(st).next().is_none() {
        let (title, sub) = if st.batteries.all.is_none() { (tr("Looking for devices…"), "") } else { (tr("No batteries found"), tr("Turn on a Logitech or Bluetooth device")) };
        return ui.empty(a, g::BATTERY[10], title, sub);
    }
    ui.out.body = Some((a, height(st)));
}
pub fn rows(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    for d in listed(st) {
        let r = a.cut_top(ROW);
        a.cut_top(GAP);
        ui.card(r);
        let mut q = r.inset(14.0, 10.0);
        ui.p.icon(glyph(d.kind), q.cut_left(22.0), 18.0, if d.asleep { c.dim } else { c.text });
        q.cut_left(12.0);
        let mut top = q.cut_top(20.0);
        let value = percent(level(d));
        ui.right(&value, top.cut_right(46.0), ty::BODY, 600, ink(&c, d));
        let state = state(d);
        let w = ui.p.measure(state, ty::SMALL, 400).ceil() + 2.0;
        ui.right(state, top.cut_right(w), ty::SMALL, 400, c.dim);
        top.cut_right(10.0);
        ui.text(&d.name, top, ty::BODY, 600, c.text);
        meter(ui, rect(q.x, q.bottom() - 9.0, q.w, 7.0), d);
    }
}
/// Between the parts of joined islands.
pub fn part(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if listed(st).next().is_none() {
        ui.center(if st.batteries.all.is_none() { tr("Loading…") } else { tr("No batteries found") }, a, ty::BODY, 400, c.dim);
    }
    for d in listed(st) {
        let mut r = a.cut_top(PART);
        ui.p.icon(glyph(d.kind), r.cut_left(28.0), 16.0, c.dim);
        r.cut_left(8.0);
        ui.right(&percent(level(d)), r.cut_right(46.0), ty::BODY, 600, ink(&c, d));
        meter(ui, r.cut_right(74.0).center(74.0, 7.0), d);
        r.cut_right(12.0);
        ui.text(&d.name, r, ty::BODY, 400, c.text);
    }
}
