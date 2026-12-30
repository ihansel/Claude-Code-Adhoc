//! Pictures of people and places for the Workshop to copy off the canvas.

use super::*;

impl App {
    /// Films up to 32 people at once over the canvas, eight to a row, for the
    /// Workshop's buttons to copy.
    pub fn stills(&mut self, who: &[(String, String)]) -> bool {
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        for (i, (id, tint)) in who.iter().take(32).enumerate() {
            let Some(f) = self.data.fighters.get(id) else { continue };
            let (c, k) = (trail_color(f), W / 8.0);
            let (x, y) = ((i % 8) as f32 * k, (i / 8) as f32 * k);
            u.grad(x, y, k, k, lerp3(c, NIGHT, 0.55), NIGHT, 1.0, 0.0);
            let pic = self.studio.star(&mut self.art, &self.data, &self.kits, id, tint, &format!("still{tint}"), Mood::Grim, "idle", None, c, Framing { tall: 0.42, ..Framing::face(1.0) }, k, k);
            u.pic(&pic, x, y, k, k, [1.0; 3], 1.0, [0.0; 4]);
        }
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// A clip as a strip of frames.
    #[allow(clippy::too_many_arguments)]
    pub fn strip(&mut self, who: &str, tint: &str, clip: &str, from: i32, step: i32, n: usize, cols: usize) -> bool {
        let Some(f) = self.data.fighters.get(who) else { return false };
        let c = trail_color(f);
        let rows = n.div_ceil(cols.max(1)).max(1);
        let (w, h) = (W / cols.max(1) as f32, H / rows as f32);
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, H, [0.30, 0.32, 0.38], [0.20, 0.21, 0.27], 1.0, 0.0);
        for (i, (p, t)) in self.studio.strip(&mut self.art, &self.data, &self.kits, who, tint, clip, from, step.max(1), n, c, w, h).into_iter().enumerate() {
            let (x, y) = ((i % cols) as f32 * w, (i / cols) as f32 * h);
            u.pic(&p, x, y, w, h, [1.0; 3], 1.0, [0.0; 4]);
            u.rect(x, y + h * 0.938, w - 1.0, 0.4, [0.1; 3], 0.6);
            u.text(Face::Small, x + 3.0, y + 10.0, &if i == 0 { format!("{clip} {t}") } else { t.to_string() }, Al::L, DIM);
        }
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// A model sheet: the whole figure, two moves, and the head from two sides.
    pub fn sheet(&mut self, who: &str, tint: &str, acts: &[(String, i32)]) -> bool {
        let Some(f) = self.data.fighters.get(who) else { return false };
        let (c, name, high) = (trail_color(f), f.name.clone(), f.look.build.height);
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, H, [0.62, 0.58, 0.50], [0.48, 0.44, 0.38], 1.0, 0.0);
        let full = |yaw: f32| Framing { tall: high * 1.24, up: 0.0, across: 0.10, yaw, side: 1.0 };
        let head = |yaw: f32| Framing { tall: 0.50, up: -0.03, across: 0.0, yaw, side: 1.0 };
        let put = |u: &mut Ui, st: &mut crate::studio::Studio, art: &mut crate::art::Art, clip: &str, t: i32, fr: Framing, close: bool, r: [f32; 4]| {
            let p = st.figure(art, &self.data, &self.kits, who, tint, clip, t, "", c, fr, close, r[2], r[3]);
            u.pic(&p, r[0], r[1], r[2], r[3], [1.0; 3], 1.0, [0.0; 4]);
        };
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, full(0.0), false, [0.0, 0.0, 250.0, 360.0]);
        for (i, (clip, t)) in acts.iter().take(2).enumerate() {
            put(&mut u, &mut self.studio, &mut self.art, clip, *t, Framing { across: 0.35, tall: high * 1.35, ..full(0.0) }, false, [250.0, 180.0 * i as f32, 210.0, 180.0]);
        }
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, head(0.0), true, [460.0, 0.0, 180.0, 180.0]);
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, head(0.75), true, [460.0, 180.0, 180.0, 180.0]);
        u.text(Face::Head, 8.0, 24.0, &name, Al::L, WHITE);
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// The whole wall of a stage from far away, so nothing leans. Its foot is
    /// the bottom edge. Returns the metres the picture is wide.
    pub fn still_wall(&mut self, id: &str) -> f32 {
        let Some(mut def) = self.data.stages.get(id).cloned() else { return 0.0 };
        def.mood.rain = 0.0;
        def.mood.haze_amount = 0.0;
        def.lamps.clear();
        // Of a shaft, its foot.
        let mut first = true;
        def.wall.retain(|p| match p.str("ride", "") {
            "shaft" => std::mem::replace(&mut first, false),
            "top" => false,
            _ => true,
        });
        let set = crate::art::StageArt::load(&mut self.art, &def);
        let mut v = View { tone: Tone::of(&def.mood), sets: set.walls, sky_kind: 2, ..View::default() };
        let wide = def.length * M;
        let tall = wide * H / W;
        v.cam = Cam::new(v3(wide * 0.5, tall * 0.5, WALL_Z), 16.0 * wide / 8.0);
        v.cam.slope = 0.0;
        v.cam.zoom = 2.0 * v.cam.dist / (crate::render::FOCAL * tall);
        self.gfx.scene(&v);
        wide
    }
}
