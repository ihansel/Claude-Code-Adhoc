in vec2 vU;
in float vD;
flat in vec4 vB, vC, vP;
uniform float uT;
uniform vec2 uRes;
uniform vec3 uLens, uAmb, uWash, uSheet;
uniform sampler2D uDepth;
layout(location=0) out vec4 oC;
float far(vec2 p) { float d = texture(uDepth, p).r * 2. - 1.; return 270. / (91.5 - d * 88.5); }
const vec3 PAPER = vec3(.965, .930, .845), INKC = vec3(.045, .040, .060);
float edge(float d) { float w = fwidth(d) * .7 + 1e-5; return smoothstep(-w, w, d); }
void main() {
  vec2 u = vU;
  float r = length(u), a = 0., pr = vP.x, life = vP.y, hot = vP.z;
  float add = step(.75, vP.w), seed = (vP.w - add) * 2.;
  if (vP.w >= .5 && vP.w < .75) { add = .0; }
  vec3 c = vC.rgb;
  float aa = fwidth(r) * 1.2 + .002;
  int k = int(vB.w + .5);
  float soft = .12;
  if (k == 0) { a = max(0., 1. - r); a = a * a * (1.6 - .6 * a); soft = .5; }
  else if (k == 1) a = smoothstep(1., 1. - aa, r);
  else if (k == 2) {
    // A ring from a loaded brush: fat and thin, broken where it ran dry.
    float an = atan(u.y, u.x), fat = .55 + .45 * sin(an * 2. + seed * 20.), e = pr * fat * (1. - life * .55) + .012;
    float dry = noise(vec2(an * 7. + seed * 40., (1. - r) / max(e, .01) * 3.)) + .35 - life * .85;
    a = edge(e - (1. - r)) * edge(1. - r) * edge(dry);
    c = mix(INKC, mix(PAPER, c, edge(.45 - (1. - r) / e)), edge(.80 - (1. - r) / e) * edge((1. - r) / e - .10));
  }
  else if (k == 3) { float e = abs(u.x) * abs(u.y) * 14. + r * .85; a = edge(.80 - e); c = mix(PAPER * 1.1, c, edge(e - .34)); c = mix(c, INKC, edge(e - .66)); }
  else if (k == 4) {
    // Smoke, cut out with scissors: light above, wash below, ink under it.
    vec2 q = u * 1.25 + seed * 17.; float t = floor(life * 7.) * .5, n = noise(q * 1.6 + t) * .65 + noise(q * 3.9 - t) * .35;
    float e = r * 1.05 + (n - .5) * .95, lim = mix(.92, .18, life * life);
    a = edge(lim - e) * edge(.985 - r);
    float up = u.y * .7 - u.x * .2 + (n - .5) * 1.2;
    float grey = 1. - (max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b))) * 4.;
    vec3 lit_ = mix(uWash, uSheet, edge(up - .02)), own = c * mix(uAmb, vec3(lum(uAmb)), .65) * mix(.62, 1.25, edge(up - .02));
    c = mix(own, lit_, step(0., grey) * step(.35, lum(c)));
    c = mix(c, INKC * .4, edge(e - lim + .10 * smoothstep(.5, -.7, up) + .015)); soft = .10;
  }
  else if (k == 5) { float w = mix(.12, 1., smoothstep(-1., .55, u.x)) * smoothstep(1., .72, u.x), e = abs(u.y) / max(.02, w); a = edge(1. - e); c = mix(PAPER * 1.1, c, edge(e - .52)); }
  else if (k == 6) { vec2 e = smoothstep(vec2(1.), vec2(1.) - fwidth(u) * 1.5, abs(u)); a = e.x * e.y; }
  else if (k == 7) { float y = .5 - u.y * .5, w = mix(pr, 1., y); a = pow(max(0., 1. - abs(u.x) / w), 1.5) * (1. - y) * (1. - y) * smoothstep(0., .04, y) * (.75 + .35 * noise(vec2(u.x * 3. + uT * .3, y * 5. - uT * .5))); soft = .7; }
  else if (k == 8) {
    // Impact, three drawings: the star, the star torn open, the points alone.
    float d = floor(min(life, .999) * 3.), an = atan(u.y, u.x), sp = 9. + floor(seed * 5.);
    float q = an / 6.2831853 * sp + seed * 9. + d * .37, id = mod(floor(q), sp), f = abs(fract(q) - .5) * 2.;
    float len = .50 + .50 * hash(vec2(id * 1.7 + 3., floor(seed * 77.) + d));
    len *= 1. + abs(pr) * (.75 * pr * cos((floor(q) + .5 - seed * 9. - d * .37) / sp * 6.2831853) * .55 - .38);
    float lim = mix(.33 + .05 * d, len, pow(1. - f, 1.7)), in_ = lim - r;
    float hole = d < .5 ? -1. : d < 1.5 ? .30 + .10 * noise(vec2(an * 3., seed * 9.)) : mix(.56, .80, noise(vec2(an * 5., seed * 9.)));
    a = edge(in_) * edge(r - hole);
    float ink = max(edge(.045 * (1.2 - r) + .018 - in_), d > .5 ? edge(hole + .035 - r) : 0.);
    c = mix(PAPER * 1.12, c, edge(r - mix(.52, .20, min(d, 1.)) * lim / .55));
    c = mix(c, INKC, ink);
  }
  else if (k == 9) { float i = length(u - vec2(-.62, 0.)); a = edge(1. - r) * edge(i * (1. + life * .25) - 1.); c = mix(c, PAPER, edge(i - 1.2)); }
  else if (k == 10) {
    float t = floor(uT * 30.), x = u.x; float j = 0., m = 1., q = 3.;
    for (int i = 0; i < 4; i++) { j += (noise(vec2(x * q + seed * 40., t * 1.7 + seed * 9. + float(i))) - .5) * m; m *= .5; q *= 2.3; }
    float e = abs(u.y - j * 1.4 * (1. - x * x)); float w = .15 * (1. - x * x) + .02; a = edge(w - e); c = mix(vec3(1.25), c, edge(e - w * .42)); c = mix(c, INKC, edge(e - w * .80));
  }
  else if (k == 11) {
    float y = u.y * .5 + .5, n = fbm(vec2(u.x * 1.7 + seed * 9., y * 1.9 - uT * 2.2 + seed * 5.));
    float w = (1. - y) * .95 + .05, e = abs(u.x + (n - .5) * .9 * y) / w + y * .75 - n * 1.05 + .1;
    a = edge(.66 - e) * smoothstep(0., .03, y);
    c = mix(vec3(1., .86, .34), c, edge(e + .04)); c = mix(c, c * vec3(.80, .26, .20), edge(e - .34)); c = mix(c, INKC, edge(e - .57)); hot = 0.;
  }
  else if (k == 17) {
    // Falling water: paper, with washes and pen strokes running down it.
    float t = floor(uT * 15.), y = u.y * .5 + .5, wob = (noise(vec2(y * 5. + t * .9, seed * 9.)) - .5) * .22 * (1.2 - y);
    float x = u.x + wob, w = mix(1., .70, y);
    a = edge(w - abs(x) + (noise(vec2(y * 14. + t * 2.1, sign(u.x) * 3. + seed)) - .5) * .20) * edge(y - .05 * noise(vec2(u.x * 9., t)));
    float s1 = noise(vec2(x * 4.5 + seed * 7., y * 1.3 + t * .31)), s2 = noise(vec2(x * 13. + seed * 3., y * .8 + t * .47));
    c = mix(uSheet, uWash, edge(s1 - .56)); c = mix(c, INKC, max(edge(s2 - .80), edge(abs(x) - w + .13))); hot = 0.;
  }
  else if (k == 18) {
    // A wave against the wall, cut in wood: a back that climbs in ribs, a lip
    // that curls over its own shadow, foam in scallops, claws, and drops.
    float t = floor(life * 12.) / 12., up = sin(min(1., .14 + t * 1.02) * 3.14159), late = max(0., t - .42), s0 = floor(seed * 97.);
    vec2 p = vec2(u.x * (fract(seed * 7.3) < .35 ? -.66 : .66), u.y * .5 + .5);
    vec2 C = vec2(.04 + .10 * t, .46 * up), H = C + vec2(.20 - .04 * t, -.15);
    float R = .34 * mix(.55, 1., up), rh = .245 * mix(.6, 1., up);
    float back = up * (.10 + .62 * exp(-pow((p.x + .10) / .30, 2.))) - p.y;
    float disc = R - length(p - C), dug = length((p - H) * vec2(1., .92)) - rh;
    float e = min(max(min(back, .30), disc), dug), foam = -9.; vec2 lit = vec2(0.);
    for (int i = 0; i < 17; i++) {
      float f = float(i), h = hash(vec2(f, s0)), h2 = hash(vec2(f + 5., s0)), an = mix(3.55, -.70, (f + .6 * h) / 16.5);
      float r0 = (.062 + .062 * h) * mix(.6, 1.12, up) * (1. - .7 * late);
      vec2 q = C + vec2(cos(an), sin(an)) * (R - .05 * h2 + late * (.10 + .55 * h2)) - vec2(0., late * late * (1.2 + h));
      if (f > 13.5) { q += vec2(-.03, -.045) * (f - 13.) * (1. - late); r0 *= .74; }      // the claws
      vec2 g = (p - q) / r0; float d = r0 * (1. - length(g));
      if (d > foam) { foam = d; lit = g; }
    }
    // Thrown clear.
    float drop = -9.;
    for (int i = 0; i < 12; i++) {
      float f = float(i), h = hash(vec2(f + 20., s0)), h2 = hash(vec2(f + 31., s0)), an = mix(2.7, .1, h);
      vec2 q = C + vec2(cos(an), sin(an)) * (R + .04 + (.10 + .62 * h2) * t) - vec2(0., t * t * (.35 + .4 * h));
      drop = max(drop, (.008 + .020 * h2) * smoothstep(.0, .2, t) - length((p - q) * vec2(1., .8)));
    }
    float all = max(max(e, foam), drop);
    a = edge(all) * edge(p.y - .004);
    // Not a zebra: a few strokes of a loaded brush, each its own width, that run
    // dry on the way round. The body of the water is one flat wash.
    vec2 hp = p - H; float rr = length(hp) * 6.2 + .22 * noise(p * 5. + s0), row = floor(rr), hr = hash(vec2(row, s0));
    float dry = noise(vec2(atan(hp.y, hp.x) * 2.3 + row * 3.7 + s0, rr * 3.4));
    float ink = .10 + .22 * hr * clamp(p.y / max(up, .1), 0., 1.) - abs(fract(rr) - .5) - max(0., .52 - dry) * 1.1;
    c = mix(uWash, uSheet, edge(ink * .30));
    c = mix(c, INKC, edge(.016 - dug) * step(foam, 0.));                  // inside the curl
    if (foam > -.006 || drop > 0.) c = mix(mix(uSheet, vec3(1.), .6), uWash, edge(lit.x * .5 - lit.y * .8 - .42) * step(drop, 0.));
    c = mix(c, INKC, min(1., edge(.0115 - all) + edge(.006 - abs(foam + .003)) * edge(e) * edge(lit.x * .4 - lit.y * .9 - .10))); hot = 0.;
  }
  else if (k == 19) {
    // Steam under pressure: a hard white blade at the grate, torn wider as it
    // climbs, and a head that rolls over itself. Every lobe swells away from
    // the ink in the crease between it and the next.
    float t = floor(uT * 15.) / 15., y = u.y * .5 + .5, s0 = seed * 31.;
    float sway = (noise(vec2(y * 2.2 - t * 2.4, s0)) - .5) * .30 * y;
    vec2 p = vec2(u.x - sway, y * 2.6);
    vec2 g = vec2(p.x, p.y - t * 4.6) + (vec2(noise(vec2(p.y * 2.1 - t * 6., s0)), noise(vec2(p.x * 2.4, p.y * 1.7 - t * 7.))) - .5) * .30;
    float b1 = abs(noise(g * vec2(3.1, 2.5) + s0) * 2. - 1.), b2 = abs(noise(g * vec2(7.3, 6.1) - s0) * 2. - 1.);
    float puff = b1 * .70 + b2 * .30;                                     // 0 in a crease
    float w = mix(.09, .37, smoothstep(0., .60, y)), stem = w - abs(p.x) + (puff - .22) * mix(.05, .52, y);
    vec2 h = (p - vec2(0., 1.90)) / vec2(.60, .50);
    float head = (1. - length(h)) * .46 + (puff - .20) * .62;
    float d = max(min(stem, (2.0 - p.y) * .8), head) - life * (.26 + .6 * noise(vec2(p.x * 2.6, p.y * 1.4 - t * 3.)));
    a = edge(d) * edge(.985 - abs(u.x)) * edge(.99 - y);
    float dark = p.x * 1.1 - (y - .5) * .35 - puff * .55 + .02;           // the side the lamp is not on
    c = mix(mix(uSheet, vec3(1.), .60), mix(uWash, uSheet, .22), edge(dark) * edge(y - .08));
    float pen = mix(.012, .075, smoothstep(-.35, .25, dark)) * smoothstep(.05, .35, y);
    c = mix(c, INKC, edge(pen - b1 * .62) * edge(d - .035));
    c = mix(c, INKC, edge(pen * .45 - b2 * .5) * edge(d - .10) * edge(dark + .05));
    float dash = noise(vec2(p.x * 19. + s0, p.y * .8 - t * 5.)) - .66 - .34 * smoothstep(.10, .60, y);
    c = mix(c, INKC, edge(dash) * edge(d - .02));
    c = mix(c, INKC, edge(mix(.016, .040, step(0., p.x)) * smoothstep(-.02, .2, y) - d)); hot = 0.;
  }
  else if (k == 12) { float e = abs(u.x) + abs(u.y); a = smoothstep(1., 1. - aa * 2., e); }
  else if (k == 13) {
    float y = u.y * .5 + .5, x = u.x / (.55 + .45 * y), n = noise(vec2(x * 6. + seed * 31., seed * 7.));
    float top = (.25 + .75 * n) * sin(min(1., life * 1.6) * 3.14159); float e = top - y;
    a = smoothstep(0., .06, e) * smoothstep(1., .8, abs(x)) * (1. - life) * (.35 + .65 * smoothstep(.25, .0, e)); c = c * (lum(uAmb) * 1.3 + .10) * 1.15; a *= .55;
  }
  else if (k == 14) { float n = noise(vec2(atan(u.y, u.x) * 5. + seed * 20., life * 2.)); float e = 1. - r; a = smoothstep(0., .03, e) * smoothstep(.42 * (1. - life * .6), .0, e) * (.5 + .7 * n) * (1. - life); c = mix(c, vec3(1.), smoothstep(.12, .0, e) * .6); }
  else if (k == 15) { float y = u.y / max(.04, 1. - u.x * u.x); a = smoothstep(1., .0, abs(y)) * smoothstep(-1., -.2, u.x + 1. - life * 2.); c = mix(vec3(1.), c, smoothstep(.0, .55, abs(y))); hot += 1.; }
  else if (k == 16) {
    // Speed lines, drawn in from the edge of the panel to the blow.
    float an = atan(u.y, u.x), sp = 46., q = an / 6.2831853 * sp + seed * 9., id = mod(floor(q), sp), f = abs(fract(q) - .5) * 2.;
    float h0 = hash(vec2(id * 1.3 + 1., floor(seed * 61.) + floor(life * 2.))), in0 = mix(pr, .80, h0);
    a = edge((r - in0) * 1.5 * (.35 + h0 * .65) - f) * step(.22, h0) * edge(1. - r);
  }
  // Ink does not glow: halos and beams are cut shapes too, and only lift a wash one step.
  if (uLens.z < .5) {
    float br = noise(gl_FragCoord.xy * vec2(.012, .16)) - .5;
    if (k == 0) a = smoothstep(.02, -.02, r - (add > .5 ? .62 : .70) + br * .16) * (add > .5 ? .30 : 1.);
    else if (k == 7) a = smoothstep(.03, -.03, abs(u.x) - mix(pr, 1., .5 - u.y * .5) + br * .10) * .9;
    hot = min(hot, .35);
  }
  a *= vC.a;
  if (uLens.z < .5) {
    float z = far(gl_FragCoord.xy / uRes);
    // Steam stands on its grate and leans on the wall: behind everybody, and
    // still in front of the floor at every height.
    float d = vB.w == 19. ? vD + min(vP.x, (vU.y + 1.) * vB.y * 2.2) : vD;
    a *= vB.w == 14. || soft < .2 ? step(d - .35, z) : clamp((z - d + soft * .5) / soft, 0., 1.);
    if (a <= .002) discard;
    c = lin(c) * (1. + hot * 2.4);
  } else if (a <= .002) discard;
  oC = vec4(c * a, a * (1. - add));
}
