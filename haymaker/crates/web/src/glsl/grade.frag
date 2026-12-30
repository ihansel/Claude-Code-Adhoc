// The last look: the colourist's table. Scenery arrives as values (alpha 0) and
// is washed from the stage's five colours; people and spots (alpha 1) keep theirs.
in vec2 vU;
uniform sampler2D uScene, uBloom, uDepth;
uniform vec2 uPx;
uniform float uSat, uCon, uWhite, uDanger, uKick, uGrey, uT, uExposure, uFadeAmt, uFocus;
uniform vec3 uTint, uFade, uShadowTint;
uniform vec3 uPage[5];  // as displayed: ink, wash 1, wash 2, paper, spot
uniform vec3 uWere[5];  // the inks being painted over
uniform float uTurn;    // how far the brush has got
uniform vec4 uLens;
uniform vec4 uBeam;     // a follow-spot: middle and radii
uniform vec4 uSlab;     // the light a fight stands against: middle, foot, half its width, how strong
uniform float uLamp;    // and what it falls through: data::LIGHTS
uniform vec3 uPit;      // the people in front of a stage: how high they come, how far along it the page is, how cross they are
uniform vec2 uGloom;    // where its shaft starts; 1 when the lights are out
uniform vec4 uSweep;    // the great lamp going by: left, right, how much, how deep people stand
uniform vec3 uWedge;    // a lamp somebody holds: where it is, and where the ground is
uniform vec4 uRay, uCone; // the great lamp in a picture about it: see ray.rs
uniform vec3 uStark;    // on; the sky is paper; hot colours survive
uniform vec3 uHot;      // and so does this one
uniform vec4 uPane, uSkew; // one panel of a page: middle and half a size, and its slants
uniform vec2 uDraw;     // how much of the panel the pen has reached, and how far people may leave it
layout(location=0) out vec4 oC;
// The plain page is printed by a program of its own, so that an ordinary frame
// does not pay for what only a cue or a super can do.
#ifdef CUE
vec3 P[5];
#else
#define P uPage
#endif
#ifdef CUE
// One row of an audience seen from behind: where it is black, and in y how far
// under its edge. `r` is the row, larger and lower towards the page.
vec2 seats(vec2 u, float r) {
  float big = 1.22 + r * .40, w = .118 * big, X = u.x * 1.7778 + uPit.y * (1. + r * .5) + r * .057, id = floor(X / w);
  float best = -1.;
  for (float i = -1.; i < 1.5; i++) {
    float n = id + i, h = fract(sin(n * 12.9898 + r * 78.233) * 43758.5453), g = fract(h * 57.31), m = fract(h * 311.7);
    // Each to a beat of their own, and quicker the crosser they are.
    float bob = sin(uT * (1.6 + g * 1.4 + uPit.z * 6.) + h * 40.) * (.0025 + .010 * uPit.z);
    vec2 p = vec2(X - (n + .5 + (g - .5) * .34) * w, u.y - uPit.x + r * .046 - (h - .5) * .030 - bob) / big;
    float head = 1. - length(p * vec2(1., .86)) / .0235;
    float neck = min(.011 - abs(p.x), -p.y) * 40.;
    float back = 1. - length((p + vec2(0., .088)) * vec2(1. / .062, 1. / .056));
    float hat = -1.;
    if (m < .22) hat = min(.034 - abs(p.x), .005 - abs(p.y - .011)) * 60.;           // a brim
    if (m < .22) hat = max(hat, min(.019 - abs(p.x), min(p.y - .010, .036 - p.y)) * 60.);
    else if (m < .40) hat = (1. - length((p - vec2(0., .026)) * vec2(1. / .012, 1. / .012)));   // a bun
    float arm = -1.;
    if (m > .62 && uPit.z > .45) {
      // An arm goes up, and there is something in the hand.
      float up = smoothstep(.45, .95, uPit.z) * .075 + bob * 1.6, x = p.x - .036 - p.y * .10;
      arm = min(.0085 - abs(x), min(up - p.y, p.y + .07)) * 60.;
      arm = max(arm, 1. - length(vec2(x, p.y - up)) / .0135);
      if (m > .80) arm = max(arm, min(.0065 - abs(x + (p.y - up) * .3), min(up + .040 - p.y, p.y - up)) * 60.);
    }
    best = max(best, max(max(head, neck), max(back, max(hat, arm))));
  }
  return vec2(smoothstep(-.02, .03, best), best);
}
#endif
vec3 film(vec3 x) {
  x = max(vec3(0.), x);
  float l = max(x.r, max(x.g, x.b));
  float m = l < .7 ? l : .7 + (1. - exp(-(l - .7) / .55)) * .32;
  vec3 c = x * (m / max(l, 1e-4));
  return mix(c, vec3(m), smoothstep(1.2, 7., l) * .75);
}
float val(vec3 c) { return pow(max(lum(c), 0.), .4545); }
vec3 washes(float t, float warm) {
  vec3 w = mix(P[1], P[2], warm);
  return mix(mix(P[0], w, clamp(t / .50, 0., 1.)), P[3], smoothstep(.54, .90, t));
}
// How much of the light a fight stands against is here. `near` is one on the
// wall behind the lane, where a bar may not shout over what is being done.
float slab(vec2 u, float tear, float near) {
  if (uSlab.z < .001) return 0.;
  vec2 v = (u - uSlab.xy) * vec2(1., .5625);
  float h = uSlab.z, aa = .0025, up = step(0., v.y), on;
  // On the ground it is a pool, whatever it came through.
  float pool = smoothstep(.02, -.02, length((u - uSlab.xy) / vec2(h, h * .62)) - 1. + tear * 3.);
#define IN(d) smoothstep(aa, -aa, d)
  if (uLamp < .5) {
    // A lamp above the page.
    float k = clamp((1.35 - u.y) / (1.35 - uSlab.y), 0., 1.);
    on = IN(abs(v.x + .17 * (.80 - k)) - h * k + tear) * up;
  } else if (uLamp < 1.5) {
    // A tall window with its blinds half shut.
    float x = v.x + v.y * .16, y = v.y + v.x * .10;
    on = IN(abs(x) - h * .98 + tear * .6) * IN(y - .385) * up;
    float bar = smoothstep(.10, .06, abs(fract(y / .047) - .5) - .09 + tear * .8);
    on *= 1. - bar * (1. - .45 * near) * smoothstep(.02, .04, y);
    float lie = smoothstep(.10, .06, abs(fract((v.y + v.x * .12) / .040) - .5) - .07 + tear * .8);
    pool *= 1. - .8 * lie * smoothstep(-.050, -.070, v.y);
  } else if (uLamp < 2.5) {
    // A door that somebody has left open.
    on = IN(abs(v.x + v.y * .10) - h * .84 + tear * .6) * IN(v.y - .345 - v.x * .06) * up;
    pool = max(IN(abs(v.x - v.y * .35) - h * .84 + v.y * 1.1 + tear) * (1. - up) * smoothstep(-.200, -.192, v.y + tear * .5), pool * up);
  } else if (uLamp < 3.5) {
    // The mouth of a vault.
    float w = h * .92, s = max(.30 - w * .62, .08);
    on = v.y < s ? IN(abs(v.x) - w + tear * .6) * up : IN(length(vec2(v.x, (v.y - s) * 1.55)) - w + tear * .6);
  } else if (uLamp < 4.5) {
    // Two headlamps, low, from over the left edge of the page.
    float x = u.x + .12;
    on = max(IN(abs(v.y - .085 - .03 * x) - .012 - .150 * x + tear * .8), pool * (1. - up));
    pool = max(pool, IN(abs(v.y + .030 + .035 * x) - .018 - .065 * x + tear * .5) * (1. - up));
  } else if (uLamp < 5.5) {
    // The great lamp, slantwise through the rain.
    on = IN(abs(v.x - v.y * .95) - h * (.98 - v.y * .9) + tear) * up;
  } else {
    // A follow spot on a curtain.
    on = IN(length(v - vec2(0., .150)) - max(h * .86, .19) + tear * .35) * up;
  }
  return max(on, pool);
}
void main() {
  vec2 u = vU, d = u - .5, px = gl_FragCoord.xy;
#ifdef CUE
  // A panel is a window on the middle of the picture, pixel for pixel.
  bool cut = uPane.z > 0., dry = false; float along = u.x;
  if (cut) { u = vU - uPane.xy + .5; along = (vU.x - uPane.x) / uPane.z * .5 + .5; }
#endif
  float S = 1. / (uPx.y * 1080.);                 // canvas pixels to a pixel at 1080
  if (uLens.z != 0.) { vec2 q = u - uLens.xy; u -= q * uLens.z * exp(-dot(q, q) * 9.); }
#ifdef CUE
  P = uPage;
  if (uTurn < 1.) {
    // New inks go on with one wide brush, left to right.
    float e = along + (noise(px / S * vec2(.006, .10)) - .5) * .16 + (u.y - .5) * .20;
    if (e > uTurn * 1.5 - .25) { P = uWere; dry = cut; }
  }
  vec2 pg = vec2(vU.x * 640., (1. - vU.y) * 360.);
  float lamp = ray(pg, uRay, uCone);
  if (uCone.z > .5 && lamp < .5) P = uWere;
#endif
  vec4 s = texture(uScene, u);
  vec3 g = s.rgb;
  // Off-register plates on a heavy hit.
  if (uKick > .001) { vec2 o = vec2(uKick * .004, 0.); g = vec3(texture(uScene, u + o).r, g.g, texture(uScene, u - o).b); }
  // People: their own colours, a touch flatter.
  vec3 own = film((g + texture(uBloom, u).rgb * GLOW) * uExposure);
  own = pow(own, vec3(1. / 2.2));
  own = mix(own, own * own * (3. - 2. * own), uCon);
  // Scenery: value in, wash out.
  float t = val(s.rgb), warm = smoothstep(.10, .24, (s.r - s.b) / max(s.r, .002));
  // Pigment gathers where a wash stops against something lighter.
  vec2 o = uPx * 2.6 * S; float hi = 0.;
  hi = max(max(val(texture(uScene, u + vec2(o.x, 0.)).rgb), val(texture(uScene, u - vec2(o.x, 0.)).rgb)), max(val(texture(uScene, u + vec2(0., o.y)).rgb), val(texture(uScene, u - vec2(0., o.y)).rgb)));
  float rim = clamp((hi - t) * 3., 0., 1.) * smoothstep(.10, .25, t);
  vec2 q = px / S;
  float mott = fbm(q * vec2(.0045, .009)) - .5, tooth = noise(q * .55) * .5 + noise(q * 1.15 + 9.) * .5 - .5;
  // Blacks are spotted, not shaded: whatever is dark enough goes all the way,
  // with the drag of a dry brush along its edge.
  float drag = noise(q * vec2(.012, .19)) - .5, spot = smoothstep(-.012, .012, t - BLACK - drag * .11 - mott * .10);
  float inky = max(t, .16) * spot, hush = 1.;
  if (uSlab.w > 0. && s.a < .5) {
    // Behind a fight there is one hard slab of light, thrown from above the
    // page: in it the wall is paper and line, outside of it the ink closes in.
    float in1 = slab(u, (noise(q * vec2(.010, .13)) - .5) * .05, smoothstep(.016, .030, s.a));
    float paper = spot * (.57 + .32 * smoothstep(.28, .62, t));
    inky = mix(inky, mix(inky * .62, paper, in1), uSlab.w);
    warm = mix(warm, 1., in1 * uSlab.w);
    // Black on paper is for whoever stands in front of it. What the wall behind
    // them has in black is printed there in wash.
    float back = smoothstep(.020, .036, s.a) * smoothstep(.12, .06, s.a);
    // Above their heads it may be as black as it likes.
    inky = max(inky, .27 * back * in1 * uSlab.w * smoothstep(.80, .68, u.y + (noise(q * vec2(.014, .10)) - .5) * .06));
    hush = 1. - in1 * uSlab.w;
    // Behind the bars there is ink: no sign over a shop, no light, no writing.
    float bars = (noise(q * vec2(.008, .11)) - .5) * .05;
    inky *= 1. - .92 * uSlab.w * smoothstep(.006, -.006, u.x - .43 + bars * 1.6) * smoothstep(-.006, .006, u.y - .815 + bars * .5);
  }
  vec3 c = washes(inky + mott * MOTTLE * smoothstep(.1, .3, t), warm);
  c *= 1. - rim * GATHER;
  // Where people stand the wall behind them has half its contrast, round a dark
  // tint of the page: they are cut out of it, whatever they wear.
  float quiet = smoothstep(.020, .036, s.a) * smoothstep(.12, .06, s.a);
  c = mix(c, washes(.25, warm * .6), QUIET * quiet * hush);
  c = mix(c, own, smoothstep(.04, 1., s.a));
#ifdef PLAIN
  c = own;
#endif
#ifdef CUE
  // Before the great lamp is lit nothing has a colour of its own.
  if (uCone.z > .5 && lamp < .5) c = mix(c, washes(val(own * own) * .8, 0.), s.a);
  float inside = 1.;
  if (uGloom.y > .5) {
    if (uGloom.y > 1.5) {
      // Lamps on a tunnel wall, going the other way.
      float tear = noise(px / S * vec2(.010, .13)) - .5;
      inside = smoothstep(.012, -.012, abs(fract(u.x * 1.55 + (u.y - .5) * .34 + uGloom.x + tear * .035) - .5) - uBeam.z);
    } else {
    // One lamp on a gantry somewhere above the page.
    float tear = noise(q * vec2(.010, .13)) - .5, k = clamp((1.3 - u.y) / (1.3 - uBeam.y), 0., 1.);
    inside = smoothstep(.02, -.02, length((u - uBeam.xy) / max(uBeam.zw, vec2(1e-4))) - 1. + tear * .10);
    inside = max(inside, step(uBeam.y, u.y) * smoothstep(.02, -.02, abs(u.x - mix(uGloom.x, uBeam.x, k)) / max(uBeam.z * k, 1e-4) - 1. + tear * .10)) * step(.001, uBeam.z);
    }
  }
  if (uStark.x > .5) {
    // Two values, and whatever burns too hot to be drained.
    float far = step(.99999, texture(uDepth, u).r) * (1. - s.a), v = val(own * own), w = fwidth(v) + .02;
    float cut = uGloom.y > .5 ? .34 : .54, wt = fwidth(t) + .006, q = mix(smoothstep(cut - wt, cut + wt, t + mott * .10), smoothstep(.40 - w, .40 + w, v), s.a);
    q = mix(q, uStark.y, far);
    // Outside the light a body is only its edge.
    if (uGloom.y > .5) {
      vec2 k = uPx * max(2.3 * S, 1.5); float a = min(min(texture(uScene, u + vec2(k.x, 0.)).a, texture(uScene, u - vec2(k.x, 0.)).a), min(texture(uScene, u + vec2(0., k.y)).a, texture(uScene, u - vec2(0., k.y)).a));
      q = mix(step(.6, s.a) * max(1. - a, smoothstep(.74, .82, v)), q, inside);
    }
    float mx = max(own.r, max(own.g, own.b)), sat = (mx - min(own.r, min(own.g, own.b))) / max(mx, .01);
    float keep = s.a * smoothstep(.74, .82, sat) * step(own.b, own.r) * smoothstep(.16, .24, mx) * uStark.z;
    keep = max(keep, s.a * step(.01, dot(uHot, uHot)) * smoothstep(.955, .975, dot(normalize(own + .0001), normalize(uHot + .0001))) * smoothstep(.70, .80, sat) * smoothstep(.10, .20, mx) * uStark.z);
    // In the light of the one lamp there is, people have their colours: that is
    // how a fight is told from its shadows.
    if (uGloom.y > .5) keep = max(keep, s.a * inside);
    // The page gives up its colours; people do not. Drained as well, three of them
    // over one another are scraps of cloth on paper.
    else keep = max(keep, s.a * uStark.z * .88 * smoothstep(.6, .9, s.a));
    vec3 two = mix(P[0], P[3], q);
    // White cloth on a white page is nobody either: people are lit in the
    // colour the page is washed with.
    if (uGloom.y < .5) two = mix(two, mix(P[3], P[2], .24), q * smoothstep(.6, .9, s.a) * (1. - far));
    // The wall goes down a tone and leaves the paper to the floor: a pale coat
    // has something to be pale against.
    if (uGloom.y < .5) two = mix(two, mix(P[3], P[2], .62), q * smoothstep(.37, .43, u.y) * (1. - smoothstep(.4, .6, s.a)) * (1. - far));
    // With the lamp somewhere else there is still a floor to stand on.
    else two = mix(two, mix(P[0], P[1], .50), (1. - inside) * (1. - smoothstep(.4, .6, s.a)) * (1. - far) * smoothstep(cut - .10, cut - .04, t + mott * .10) * smoothstep(.45, .33, u.y + drag * .05));
    // Nor is the room gone: what stood in it is there still, a tone or two of
    // the wash over the ink, and what was bright is a rim.
    if (uGloom.y > .5 && uGloom.y < 1.5) {
      float room = (1. - inside) * (1. - smoothstep(.4, .6, s.a)) * (1. - far) * smoothstep(.40, .46, u.y + drag * .03);
      float a1 = smoothstep(.150, .165, t + drag * .06), a2 = smoothstep(.335, .35, t + drag * .10 + mott * .06);
      two = mix(two, mix(mix(P[0], P[1], .30), mix(P[0], P[1], .62), a1), room);
      two = mix(two, mix(P[1], P[2], .34), a2 * room * .80);
    }
    // Black cloth on a black page is nobody. One flat tone holds a body
    // together, with a hint of what colour it was; only folds are ink.
    vec3 hue = own / max(max(own.r, max(own.g, own.b)), .02);
    float body = step(.6, s.a) * smoothstep(.150 - w, .150 + w, v) * (1. - q);
    if (uGloom.y > .5) body = max(body * inside, step(.6, s.a) * (1. - inside) * (1. - q) * .30);
    two = mix(two, mix(P[0], P[3], .30) * mix(vec3(1.), hue * 1.25, .55), body);
    two = mix(two, P[4], far * step(.5, warm) * step(.30, t));
    // With the lamp gone they are not drawn by their edges alone, or four of them
    // are one tangle: a dim flat each, in what they wear.
    if (uGloom.y > .5) two = mix(two, mix(vec3(lum(own)), own, 1.2) * .62, smoothstep(.6, .9, s.a) * (1. - inside) * (1. - q));
    c = mix(two, own, keep);
  }
#endif
#ifdef CUE
  if (uSweep.z > 0.) {
    // Whoever the lamp passes is a hole in the light.
    float tear = noise(px / S * vec2(.010, .13)) - .5, x = u.x + (u.y - .5) * .10 + tear * .05;
    if (uWedge.z > 0.) {
      // From there to the ground, and what it passes on the way.
      float k = (uWedge.y - uWedge.z) / max(uWedge.y - u.y, .001);
      x = uWedge.x + (u.x - uWedge.x) * k + tear * .02 * k;
      // Not the lamp itself.
      if (u.y > uWedge.y - .062) x = -9.;
    }
    float in1 = smoothstep(-.004, .004, x - uSweep.x) * smoothstep(-.004, .004, uSweep.y - x) * uSweep.z;
    float man = step(.5, s.a) * step(texture(uDepth, u).r, uSweep.w);
    float mx = max(own.r, max(own.g, own.b)), sat = (mx - min(own.g, own.b)) / max(mx, .01);
    float red = smoothstep(.70, .78, sat) * step(own.g, own.r * .42) * smoothstep(.20, .30, mx);
    vec3 two = mix(mix(P[3], P[0], smoothstep(.135, .115, t) * step(s.a, .9)), mix(P[0], vec3(.76, .06, .09), red), man);
    // Whoever you are is never a hole: in the light of it their own colours, a
    // shade up, and the ink they are drawn in.
    two = mix(two, own * 1.12, man * smoothstep(.980, .995, s.a));
    c = mix(c, two, in1);
  }
  if (lamp > 0.) {
    // In the light there is paper, and what is black enough to stand it.
    float far = step(.99999, texture(uDepth, u).r) * (1. - s.a);
    vec2 d = pg - uRay.xy; float r = length(d), a = atan(d.y, d.x), v = val(own * own);
    float mx = max(own.r, max(own.g, own.b)), sat = (mx - min(own.r, min(own.g, own.b))) / max(mx, .01);
    // Water is turned over: the light lies on it, and the waves are drawn.
    float sea = (1. - far) * step(.005, s.a) * step(s.a, .05), lit = smoothstep(.285, .30, t + drag * .05);
    vec3 two = mix(P[0], P[3], mix(mix(mix(lit, 1. - smoothstep(.10, .13, t), sea), 1., far), smoothstep(.40, .42, v), step(.05, s.a) * s.a));
    two = mix(two, P[4], (1. - s.a) * (1. - far) * (1. - sea) * step(.5, warm) * step(.24, t));
    two = mix(two, own, s.a * smoothstep(.58, .66, sat) * smoothstep(.16, .24, mx));
    // Seen from in front it throws spokes.
    float sp = noise(vec2(a * 15., 2.)) * .6 + noise(vec2(a * 41., 9.)) * .4;
    two = mix(two, P[4], far * smoothstep(.0, .012, sp - .95 + .35 * min(uCone.y * 1.4, 1.) + 8. / max(r, 1.)) * smoothstep(26., 26.5, r));
    c = mix(c, two, lamp * (uCone.w > .5 ? far : 1.));
  }
  if (uPit.x > 0.) {
    // Whoever has paid for this: in front of everything, with the light of the
    // stage along their heads.
    for (float r = 0.; r < 1.5; r++) {
      vec2 k = seats(u, r);
      float lit = smoothstep(.13, .02, k.y) * (.30 + .70 * smoothstep(.42, .05, abs(u.x - uBeam.x)));
      c = mix(c, mix(P[0] * .55, mix(P[1], P[2], .35), lit * (1. - r * .45)), k.x);
    }
  }
  // Inked before it is coloured.
  if (dry) c = mix(c, mix(P[0], P[3], step(.36, val(own * own))), s.a);
#endif
  float l = lum(c);
  c = mix(vec3(l), c, uSat > 1. ? 1. : uSat);
  c = mix(c, washes(l, 0.), uGrey);
  // Paper: tooth bites the washes, and lets a little light through the black.
  c *= 1. + tooth * TOOTH * smoothstep(.04, .30, l);
#ifndef PLAIN
  c += P[3] * (.012 + .05 * smoothstep(.22, .42, tooth)) * (1. - smoothstep(.0, .12, l));
#endif
  if (uDanger > 0.) { float e = max(abs(d.x) * 1.02, abs(d.y) * 1.0) + (noise(q * .02) - .5) * .05; c = mix(c, vec3(.72, .05, .07), smoothstep(.455, .46, e) * uDanger); }
  // The panel: paper gutter and a pen line that is not quite straight.
#ifdef CUE
  if (cut) {
    float b = pane(vU, uPane, uSkew, uPx) + (noise(q * .013) - .5) * 1.6, man = step(.5, s.a) * step(.001, uDraw.y);
    // Rain is as solid as people are, but nowhere near as wide.
    if (b < 0. && man > .5) man = step(.5, max(texture(uScene, u + vec2(uPx.x * 9. * S, 0.)).a, texture(uScene, u - vec2(uPx.x * 9. * S, 0.)).a));
    if (b < -uDraw.y * man || along + (noise(px / S * vec2(.008, .12)) - .5) * .14 > uDraw.x * 1.3 - .1) discard;
    c = mix(c, P[0], smoothstep(4.6, 3.6, b) * (1. - man));
    oC = vec4(c * uTint, 1.);
    return;
  }
#endif
#ifdef FRAME
  vec2 e = min(vU, 1. - vU) / uPx / S; float b = min(e.x, e.y) + (noise(q * .013) - .5) * 1.6;
  c = mix(c, P[0], smoothstep(FRAME.y + .5, FRAME.y - .5, b)); c = mix(c, P[3] * (1. + tooth * .06), smoothstep(FRAME.x + .5, FRAME.x - .5, b));
#endif
  c += uWhite;
  c = mix(c * uTint, uFade, uFadeAmt);
  oC = vec4(c, 1.);
}
