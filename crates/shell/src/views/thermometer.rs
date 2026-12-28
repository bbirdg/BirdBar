//! The temperature of the processor: what has to be installed for it, and what is in the way.
use super::update::{FOOT, HEAD, PAD, W};
use crate::helper::trouble;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::helper::{driver, Trouble};
use smooth_core::i18n::tr;
use smooth_platform::sensors::Source;

const GAP: f32 = 10.0;

/// What there is to say, and what the button says that does something about it.
fn words(st: &State) -> (Vec<&'static str>, Option<&'static str>) {
    let driver = tr("This installs the PawnIO driver, which other monitoring programs use too. Some anti-cheats have blocked it, such as FACEIT with older versions.");
    let once = tr("Windows asks for an administrator once. You can remove the helper under Settings → Bar.");
    match st.stats.processor.source {
        Source::Program | Source::Helper => (vec![tr("It is in the Processor panel now")], None),
        Source::Trouble(t @ (Trouble::Processor | Trouble::Virtual | Trouble::Reading)) => (vec![trouble(t)], None),
        Source::Trouble(t) => (vec![trouble(t), driver, once], Some(tr("Set up again"))),
        Source::Outdated => (vec![tr("The helper that reads it is from another version of BirdBar."), once], Some(tr("Update the helper"))),
        Source::NotSetUp | Source::Waiting | Source::Unasked => {
            (vec![tr("Windows does not tell programs the temperature of the processor. BirdBar can add a small helper that reads it, and does nothing else."), driver, once], Some(tr("Set up")))
        }
    }
}
fn height(sh: &Shared, s: &str, size: f32) -> f32 {
    sh.measure(s, size, 400, Some(W - 2.0 * PAD)).1.ceil()
}
/// What went wrong the last time.
fn failure(st: &State) -> Option<&str> {
    match &st.helper.stage {
        Stage::Failed(e) => Some(e),
        _ => None,
    }
}

pub fn size(st: &State, sh: &Shared) -> (f32, f32) {
    let text: f32 = words(st).0.iter().map(|s| height(sh, s, ty::BODY) + GAP).sum();
    let bad = failure(st).map_or(0.0, |e| height(sh, e, ty::SMALL) + GAP);
    (W, PAD + HEAD + 12.0 + text + bad + 10.0 + FOOT + PAD - 4.0)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    a.h += 4.0;
    let mut head = a.cut_top(HEAD);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::CPU, head.cut_left(38.0).center(38.0, 38.0), 30.0, c.accent);
    head.cut_left(14.0);
    let title = tr("Processor temperature");
    ui.text(title, head.cut_left(ui.p.measure(title, ty::TITLE, 600) + 8.0), ty::TITLE, 600, c.text);
    if st.stats.processor.source != Source::Program {
        // On the line of the title, not in its middle.
        ui.text(tr("Beta"), head.offset(0.0, 2.0), ty::SMALL, 400, c.faint);
    }
    a.cut_top(12.0);
    let (text, button) = words(st);
    for s in text {
        let r = a.cut_top(height(ui.p.shared(), s, ty::BODY));
        ui.para(s, r, ty::BODY, c.text);
        a.cut_top(GAP);
    }
    if let Some(e) = failure(st) {
        let r = a.cut_top(height(ui.p.shared(), e, ty::SMALL));
        ui.para(e, r, ty::SMALL, c.bad);
    }
    let mut foot = a.cut_bottom(FOOT);
    match st.helper.stage {
        Stage::Fetching(v) => return ui.progress(foot, v, tr("Fetching the PawnIO driver")),
        Stage::Ready => return ui.progress(foot, 1.0, tr("Windows asks for an administrator")),
        _ => {}
    }
    let mut last = |ui: &mut Ui, label: &str, kind, act| {
        let w = (ui.p.measure(label, ty::BODY, 600) + 36.0).max(92.0);
        ui.button(foot.cut_right(w), None, label, kind, act);
        foot.cut_right(6.0);
    };
    let Some(button) = button else { return last(ui, tr("Close"), Kind::Normal, Act::Close) };
    last(ui, if failure(st).is_some() { tr("Try again") } else { button }, Kind::Primary, Act::AddHelper);
    last(ui, tr("Not now"), Kind::Quiet, Act::Close);
    let label = tr("About PawnIO");
    let w = ui.p.measure(label, ty::BODY, 600) + 26.0;
    // The words, not the invisible button, line up with what is above.
    foot.x -= 13.0;
    ui.button(foot.cut_left(w), None, label, Kind::Quiet, Act::Url(driver::SITE.into()));
}
