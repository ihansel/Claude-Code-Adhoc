//! The pages of the story, a panel at a time.

use super::*;

pub const SCREEN: Screen = Screen { name: "panels", tick, view, draw, ..BLANK };

/// The page of a `panels` node that whoever jumped in here wants to see.
pub fn enter(a: &mut App, n: &Node) {
    (a.sheet, a.fresh) = (None, None);
    a.upto = a.upto.min(n.panels.len().saturating_sub(1));
    a.panel((0..=a.upto).rev().find(|k| n.panels[*k].turn).unwrap_or(0));
    a.music(house::song(if a.camp.stages == 0 { "story" } else { "dawn" }));
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(true);
    a.story_tick(any);
}
fn view(a: &mut App, v: &mut View) {
    if let Scr::Panels { i, .. } = a.scr {
        a.v_panel(i, v);
    }
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    if let Scr::Panels { i, shown } = a.scr {
        a.d_panels(i, shown, v, out);
    }
}

impl App {
    fn story_tick(&mut self, any: u16) {
        let Scr::Panels { i, .. } = &self.scr else { return };
        let g = self.data.clone();
        let Some(n) = page_of(&g, &self.camp.node) else { return };
        let Some(p) = n.panels.get(*i) else { return };
        let len = (p.text.chars().count() + self.said(p).iter().map(|s| s.1.chars().count()).sum::<usize>()) as f32;
        if let Some((k, w)) = &mut self.ahead {
            *w += 1;
            if self.dry || *w > 6 {
                let k = *k;
                self.panel(k);
            }
            return;
        }
        let Scr::Panels { i, shown } = &mut self.scr else { return };
        if self.t > 24.0 {
            *shown = (*shown + 0.62).min(len);
        }
        // Whoever cannot wait for the light gets it at once, but gets it.
        let (dark, lit) = if p.dark > 0.0 { (p.dark, p.dark + crate::ray::Ray::dawns(self.world.run.def.beacon[2] * 60.0)) } else { (0.0, 0.0) };
        if self.t < dark && any & (btn::HIT | btn::JUMP) != 0 {
            self.t = dark;
        }
        if self.t == dark && dark > 0.0 {
            self.snd.play("relight", 1.0, 0.0);
        }
        let any = if self.t < lit { any & btn::START } else { any };
        if any & btn::START != 0 {
            self.go(Go::Node(n.next.clone()));
        } else if any & (btn::HIT | btn::JUMP) != 0 && self.t > 16.0 || self.t > 60.0 * 11.0 {
            if *shown < len && any != 0 {
                *shown = len;
            } else if *i + 1 < n.panels.len() {
                let k = *i + 1;
                if n.panels[k].turn {
                    self.go(Go::Page(k));
                } else {
                    self.snd.play("page", 0.8, 0.0);
                    self.ahead = Some((k, 0));
                }
            } else {
                self.go(Go::Node(n.next.clone()));
            }
        }
    }
    /// Starts on a panel of the story page.
    pub fn panel(&mut self, i: usize) {
        let Some(p) = self.node(&self.camp.node).and_then(|n| n.panels.get(i)).cloned() else { return };
        let mut def = self.data.scenes.get(&p.art).cloned().unwrap_or_default();
        if p.cam[2] > 0.0 {
            // A slow drift, or the picture looks dead.
            def.pan = [p.cam[0] - 326.0, p.cam[0] - 314.0, 700.0];
        }
        if !p.cast.is_empty() {
            def.cast = p.cast.clone();
        }
        self.scene(def);
        self.scr = Scr::Panels { i, shown: 0.0 };
        self.t = 0.0;
        self.ahead = (i < self.upto).then_some((i + 1, 0));
        self.dry = false;
        if !p.sfx.is_empty() {
            self.sfx(&p.sfx);
        }
    }
    /// What is said in a panel, and by whom.
    pub fn said(&self, p: &haymaker_core::data::Panel) -> Vec<(String, String)> {
        let all = self.camp.heroes.iter().take(2).map(|h| h.e.fighter.clone()).collect::<Vec<_>>();
        let all = if all.is_empty() { vec![self.lead()] } else { all };
        all.into_iter().filter_map(|h| Some((self.data.story.lead_lines.get(&h)?.get(&p.say)?.clone(), h))).map(|(s, h)| (h, s)).collect()
    }
    /// The panels of the page that panel `i` is on: the first of them, and
    /// where each lies.
    fn spread(&self, n: &haymaker_core::data::Node, i: usize) -> (usize, Vec<Pane>) {
        let first = (0..=i.min(n.panels.len().saturating_sub(1))).rev().find(|k| n.panels[*k].turn).unwrap_or(0);
        let len = n.panels[first..].iter().enumerate().position(|(k, p)| k > 0 && p.turn).unwrap_or(n.panels.len() - first);
        let auto = crate::leaf::layout(len);
        let at = |k: usize| {
            let p = &n.panels[first + k];
            if p.pane[2] > 0.0 { Pane { at: p.pane, skew: p.skew } } else { auto[k.min(auto.len() - 1)] }
        };
        (first, (0..len).map(at).collect())
    }
    /// Sets the view up to print the panel that is being drawn.
    fn v_panel(&mut self, i: usize, v: &mut View) {
        let g = self.data.clone();
        let Some(n) = page_of(&g, &self.camp.node) else { return };
        let Some(p) = n.panels.get(i) else { return };
        let (first, at) = self.spread(n, i);
        let on = (self.camp.node.clone(), first);
        let fresh = self.sheet.as_ref() != Some(&on);
        let lost = self.gfx.paper(fresh, PAPER);
        self.sheet = Some(on);
        if lost && i > first {
            // The screen was turned round: the page is drawn again, at once.
            self.upto = i;
            self.panel(first);
            return;
        }
        if p.cam[2] > 0.0 {
            v.cam.at.y = p.cam[1] * crate::render::M;
            v.cam.zoom = p.cam[2] * (1.0 + 0.00012 * self.t);
        }
        if p.slope > 0.0 {
            v.cam.slope = p.slope;
        }
        let pane = at[i - first];
        // Whatever moves in here is printed over what lay under it.
        let same = self.fresh.as_ref().is_some_and(|f| f.1 == i && f.0 == self.camp.node);
        self.gfx.under(!same);
        if !same {
            self.fresh = Some((self.camp.node.clone(), i));
        }
        let b = self.world.run.def.beacon;
        if b[3] > 0.0 {
            let lamp = on_pane(&v.cam, &pane, world(b[0], b[1], -6.0));
            let turn = b[2] * 60.0;
            // Once another panel follows it stays as it is, with its light on.
            let t = if self.ahead.is_some() { turn * 0.07 } else { self.t - p.dark };
            v.ray = crate::ray::Ray::new(lamp, t, turn, b[3] * 0.5 * std::f32::consts::PI / 180.0, !p.shade.is_empty());
        }
        // Inked first, then coloured; and all at once when there is no more time.
        let t = if self.ahead.is_some() || self.wipe.as_ref().is_some_and(|w| w.to.is_some()) { 99.0 } else { self.t };
        v.print = Some(crate::render::Print { pane, drawn: ease((t / 16.0).min(1.0)), burst: p.burst * 3.0 });
        v.turn = clamp((t - 13.0) / 30.0, 0.0, 1.0);
        self.dry = v.turn >= 1.0;
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
        if p.dark > 0.0 {
            // The night before the light: ink, and the little that shows in it.
            let g = v.tone.page;
            v.turn = 1.0;
            v.were = [g[0], lerp3(g[0], g[1], 0.16), lerp3(g[0], g[1], 0.16), lerp3(g[0], g[1], 0.72), g[1]];
        }
    }
    /// The black shapes of whoever plays, in front of the great lamp.
    fn shades(&mut self, p: &haymaker_core::data::Panel, pane: &Pane, ray: &crate::ray::Ray, out: &mut Vec<Page>) {
        if p.shade.is_empty() || ray.t < 0.0 || ray.how[3] > 0.0 {
            return;
        }
        let [x, y, w, h] = pane.at;
        let all: Vec<(String, String)> = self.camp.heroes.iter().take(2).map(|h| (h.e.fighter.clone(), h.e.tint.clone())).collect();
        let all = if all.is_empty() { vec![(self.lead(), String::new())] } else { all };
        let mut u = Ui::new(&self.ty);
        for (k, (who, tint)) in all.iter().enumerate().rev() {
            let two = all.len() > 1;
            let tall = 2.0;
            let mut cam = Cam::new(v3(0.0, 1.98 - tall * 0.5 + 0.10, 0.0), 9.0);
            cam.slope = -0.04;
            cam.zoom = 2.0 * cam.dist / (crate::render::FOCAL * tall);
            let side = if k == 0 { 1.0 } else { -1.0 };
            let ww = h * 1.1;
            let pic = self.studio.act(&mut self.art, &self.data, &self.kits, who, tint, if k == 0 { "shade" } else { "shade2" }, &p.shade, ray.t - 56.0, cam, side, [1.0, 0.92, 0.7], ww, h - 3.0);
            let cx = x + w * if !two { 0.62 } else if k == 0 { 0.54 } else { 0.82 };
            u.pic(&pic, cx - ww * 0.5, y + 1.5, ww, h - 3.0, [1.0; 3], 1.0, [0.0; 4]);
            if let Some(q) = u.q.last_mut() {
                q.seed = 1.0;
            }
        }
        out.push(Page::Flat(u.q));
    }
    /// What somebody in a panel says, `shown` letters of it: in the corner over
    /// their head, its tail towards their mouth.
    #[allow(clippy::too_many_arguments)]
    fn balloon(&self, u: &mut Ui, k: usize, who: &str, text: &str, shown: f32, pane: &Pane, v: &View) {
        let me = self.world.actors.iter().find(|a| self.world.kits[a.kit].id == who).map(|a| a.id);
        let Some(head) = me.and_then(|id| self.head(v, id)).filter(|_| shown > 0.0) else { return };
        let [hx, hy] = on_pane(&v.cam, pane, head);
        let [x, y, w, _] = pane.at;
        let z = 1.24;
        let lines = self.ty.wrap(Face::Small, text, (w * 0.46 / z).min(150.0));
        let bw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(0.0, f32::max) * z + 20.0;
        let bh = lines.len() as f32 * 14.6 + 12.0;
        let left = if self.camp.heroes.len() > 1 { k == 0 } else { hx > x + w * 0.5 };
        let bx = if left { x + 9.0 } else { x + w - bw - 9.0 };
        let by = y + 9.0 + if k > 0 { 6.0 } else { 0.0 };
        // The tail, from the foot of the box towards the mouth.
        let root = [clamp(hx, bx + 22.0, bx + bw - 22.0), by + bh - 1.5];
        let (dx, dy) = (hx - root[0], hy - root[1]);
        let far = dx.hypot(dy).max(1.0);
        let k = clamp((far - 34.0) / far, 0.1, 0.8);
        for (c, fat) in [(INK, 1.6), (PAPER, 0.0)] {
            let n = (far * k / 0.5) as i32;
            for j in 0..n {
                let q = j as f32 / n as f32;
                let half = 7.0 * (1.0 - q) + fat;
                u.rect(root[0] + dx * k * q - half, root[1] + dy * k * q - fat, half * 2.0, 1.0 + fat * 2.0, c, 1.0);
            }
            if fat > 0.0 {
                caption(u, bx, by, bw, bh, 0.0);
            }
        }
        let mut n = shown as usize;
        for (j, l) in lines.iter().enumerate() {
            let s: String = l.chars().take(n).collect();
            n = n.saturating_sub(l.chars().count() + 1);
            u.scaled(Face::Small, bx + 10.0, by + 16.0 + j as f32 * 14.6, &s, Al::L, ink(INK).bare(), z);
        }
    }
    fn d_panels(&mut self, i: usize, shown: f32, v: &View, out: &mut Vec<Page>) {
        let g = self.data.clone();
        let Some(n) = page_of(&g, &self.camp.node) else { return };
        if n.panels.get(i).is_none() {
            return;
        }
        let (first, at) = self.spread(n, i);
        out.push(Page::Leaf);
        self.shades(&n.panels[i], &at[i - first], &v.ray, out);
        let mut u = Ui::new(&self.ty);
        for (k, pane) in at.iter().enumerate().take(i - first + 1) {
            let p = &n.panels[first + k];
            let now = first + k == i;
            if now && self.t < 18.0 {
                break;
            }
            if p.text.is_empty() {
                continue;
            }
            let [x, y, w, h] = pane.at;
            let lines = self.ty.wrap(Face::Small, &p.text, ((w - 30.0) / 1.12).min(230.0));
            let bw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(0.0, f32::max) * 1.12 + 16.0;
            let bh = lines.len() as f32 * 13.4 + 8.0;
            let c = if p.corner.is_empty() { if k % 2 == 0 { "bl" } else { "br" } } else { p.corner.as_str() };
            // On the edge of the panel, a little way out of it.
            let bx = if c.ends_with('l') { x + 7.0 } else { x + w - bw - 7.0 };
            let by = if c.starts_with('t') { y + 7.0 } else { y + h - bh - 7.0 };
            caption(&mut u, bx, by, bw, bh, 0.0);
            let mut left = if now { shown as usize } else { usize::MAX };
            for (j, l) in lines.iter().enumerate() {
                let s: String = l.chars().take(left).collect();
                left = left.saturating_sub(l.chars().count() + 1);
                u.scaled(Face::Small, bx + 8.0, by + 13.4 + j as f32 * 13.4, &s, Al::L, ink(INK).bare(), 1.12);
            }
        }
        let p = &n.panels[i];
        let mut from = p.text.chars().count();
        for (k, (who, text)) in self.said(p).into_iter().enumerate() {
            self.balloon(&mut u, k, &who, &text, shown - from as f32, &at[i - first], v);
            from += text.chars().count();
        }
        let done = shown >= from as f32 && !(v.ray.turns < 1.0 && v.ray.how[2] > 0.5);
        if done && self.wipe.is_none() && (self.clock / 22.0) as i32 % 3 != 2 {
            let q = say("PRESS HIT");
            let qw = self.ty.width(Face::Small, q) + 14.0;
            u.rect(W - qw - 6.0, H - 15.0, qw, 13.0, INK, 1.0);
            u.text(Face::Small, W - 13.0, H - 5.0, q, Al::R, WHITE);
        }
        out.push(Page::Flat(u.q));
    }
}
