//! A fork in the road: every way on one page, the one picked alive.

use super::*;

pub const SCREEN: Screen = Screen { name: "choice", ready, tick, view, draw };

pub fn enter(a: &mut App, _: &Node) {
    a.sheet = None;
    a.scr = Scr::Choice { sel: 0 };
    a.choice_view(0);
    a.music(house::song("select"));
}
fn ready(a: &mut App) {
    if let Scr::Choice { sel } = a.scr {
        a.roads(sel);
    }
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(false);
    a.choice_tick(any);
}
fn view(a: &mut App, v: &mut View) {
    if let Scr::Choice { sel } = a.scr {
        a.v_road(sel, v);
    }
}
fn draw(a: &mut App, _: &mut View, out: &mut Vec<Page>) {
    if let Scr::Choice { sel } = a.scr {
        a.d_choice(sel, out);
    }
}

impl App {
    fn choice_tick(&mut self, any: u16) {
        let Scr::Choice { sel } = &mut self.scr else { return };
        let g = self.data.clone();
        let n = page_of(&g, &self.camp.node).map_or(&[][..], |n| &n.choices);
        let was = *sel;
        let moved = step(sel, n.len().max(1), any & (btn::LEFT | btn::UP) != 0, any & (btn::RIGHT | btn::DOWN) != 0);
        let s = *sel;
        if moved {
            self.sfx("blip");
            self.wait_in_ink(was);
            self.choice_view(s);
            self.scr = Scr::Choice { sel: s };
        } else if any & OK != 0 && self.t > 20.0 {
            self.sfx("start");
            self.go(Go::Node(n.get(s).map(|c| c.1.clone()).unwrap_or_default()));
        }
    }
    /// The highlighted road, with somebody on it.
    pub fn choice_view(&mut self, sel: usize) {
        let to = self.node(&self.camp.node).and_then(|n| n.choices.get(sel)).map(|c| c.1.clone()).unwrap_or_default();
        let st = self.node(&to).map(|n| n.stage.clone()).unwrap_or_default();
        let mut def = self.data.stages.get(&st).cloned().unwrap_or_default();
        let see = self.node(&self.camp.node).and_then(|n| n.views.get(sel)).cloned().unwrap_or_default();
        let x = if see.cam[2] > 0.0 { see.cam[0] } else { 580.0 };
        def.pan = [x - 326.0, x - 314.0, 700.0];
        def.front.clear();
        def.cast = see.cast;
        self.scene(def);
    }
    fn d_choice(&mut self, sel: usize, out: &mut Vec<Page>) {
        let g = self.data.clone();
        let Some(n) = page_of(&g, &self.camp.node) else { return };
        out.push(Page::Leaf);
        let mut u = Ui::new(&self.ty);
        let aw = self.ty.width(Face::Head, &n.title) * 1.15 + 30.0;
        caption(&mut u, 24.0, 22.0, aw, 24.0, 0.12);
        u.scaled(Face::Head, 24.0 + aw * 0.5, 39.2, &n.title, Al::C, ink(INK).bare(), 1.15);
        for (i, ((text, to), pane)) in n.choices.iter().zip(crate::leaf::layout(n.choices.len())).enumerate() {
            let on = i == sel;
            let inn = ease(((self.t - 6.0 - i as f32 * 6.0) / 14.0).clamp(0.0, 1.0));
            let (head, body) = text.split_once(':').unwrap_or((text, ""));
            let mut s = body.trim().to_string();
            if let Some(f) = s.get(0..1) {
                s = f.to_uppercase() + &s[1..] + ".";
            }
            let [px, py, pw, ph] = pane.at;
            let st = self.node(to).and_then(|n| self.data.stages.get(&n.stage));
            let name = st.map(|s| s.name.clone()).unwrap_or_default();
            let lines = self.ty.wrap(Face::Small, &s, pw - 90.0);
            let z = if on { 1.15 } else { 0.95 };
            let nz = ((pw - 76.0) / self.ty.width(Face::Head, &name).max(1.0)).min(1.0);
            // What the road is, in a box at the foot of its picture.
            let cw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(self.ty.width(Face::Head, &name) * nz, f32::max) + 24.0;
            let ch = lines.len() as f32 * 13.0 + 26.0;
            let left = px < 40.0;
            let x = if left { px + 14.0 } else { px + pw - 14.0 - cw } + (1.0 - inn) * if left { -400.0 } else { 400.0 };
            let y = py + ph - ch - 14.0;
            caption(&mut u, x, y, cw, ch, 0.0);
            u.scaled(Face::Head, x + 11.0, y + 18.0, &name, Al::L, ink(if on { BLOOD } else { INK }).bare(), nz);
            for (j, l) in lines.iter().enumerate() {
                u.text(Face::Small, x + 11.0, y + 32.0 + j as f32 * 13.0, l, Al::L, ink(INK).bare());
            }
            let hw = self.ty.width(Face::Big, head) * z;
            let hx = if left { x + 4.0 } else { x + cw - hw - 12.0 };
            let c = if on { BLOOD } else { INK };
            u.fill(Fin::Brush, hx - 14.0, y - 34.0, hw + 44.0, 38.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, hx, y - 5.0, head, Al::L, if on { WHITE } else { ink(PAPER) }, z);
        }
        out.push(Page::Flat(u.q));
    }
    /// Both roads lie on one page: the one picked is alive and in colour, the
    /// others wait in ink. This draws the ones that wait, when it has to.
    fn roads(&mut self, sel: usize) {
        let g = self.data.clone();
        let Some(n) = page_of(&g, &self.camp.node) else { return };
        let on = (self.camp.node.clone(), 0);
        let fresh = self.sheet.as_ref() != Some(&on);
        if !self.gfx.paper(fresh, PAPER) && !fresh {
            return;
        }
        self.sheet = Some(on);
        for i in (0..n.choices.len()).filter(|i| *i != sel) {
            self.choice_view(i);
            self.settle();
            self.wait_in_ink(i);
        }
        self.choice_view(sel);
        self.settle();
    }
    /// Everybody in a new picture finds their place.
    fn settle(&mut self) {
        self.world.live();
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
    }
    /// The road on show goes back to ink where it stands.
    fn wait_in_ink(&mut self, i: usize) {
        let live = self.world.tick as f32;
        let mut v = view::build(&self.world, &mut self.art, &self.set, &self.crew, &mut self.fx, live, 1.0);
        v.t = self.clock / 60.0;
        self.v_road(i, &mut v);
        v.turn = 0.0;
        self.gfx.scene(&v);
    }
    fn v_road(&self, i: usize, v: &mut View) {
        let Some(n) = self.node(&self.camp.node) else { return };
        let Some(pane) = crate::leaf::layout(n.choices.len()).get(i).copied() else { return };
        if let Some(s) = n.views.get(i).filter(|s| s.cam[2] > 0.0) {
            v.cam.at.y = s.cam[1] * crate::render::M;
            v.cam.zoom = s.cam[2];
        }
        v.print = Some(crate::render::Print { pane, drawn: 1.0, burst: 0.0 });
        v.turn = clamp(self.world.tick as f32 / 26.0, 0.0, 1.0);
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
    }
}
