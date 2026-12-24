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
    // A wave breaking on the wall: fingers of foam that reach, curl and tear.
    float t = floor(life * 9.) / 9., y = u.y * .5 + .5, up = sin(min(1., .16 + t * 1.05) * 3.14159);
    float x = u.x * (1.12 - .30 * y) - .30 * y * y + .05 * sin(y * 11. + u.x * 7. + seed * 40.), q = x * 7. + seed * 31. + .35 * sin(x * 9.), id = floor(q), f = abs(fract(q) - .5) * 2.;
    float len = .50 + .50 * hash(vec2(id, floor(seed * 97.))), body = pow(max(0., 1. - x * x), .55);
    float top = up * body * mix(.46 + .16 * noise(vec2(x * 5., seed * 7.)), len, sqrt(max(0., 1. - f * f * 1.25))), e = top - y;
    float tear = noise(vec2(x * 7. + seed * 5., y * 9. - t * 4.)) - (t * 1.25 - .30) * (.35 + y);
    a = edge(e) * edge(tear);
    // Drops thrown clear of it.
    vec2 g = vec2(x * 9., y * 9. - t * 3.) + seed * 13., gi = floor(g), gp = fract(g) - .5; float hh = hash(gi);
    a = max(a, edge(.12 + .20 * hh - length(gp - (vec2(hash(gi + 7.), hash(gi + 3.)) - .5) * .5)) * step(.80, hh) * edge(up * body * 1.05 - y) * edge(y - .1));
    c = mix(uSheet, uWash, edge(noise(vec2(x * 8. - y * 3., seed * 9. + y * 3.)) - .60)); 
    c = mix(c, INKC, max(edge(.030 - e) * step(0., e), edge(.05 - tear) * step(0., tear))); hot = 0.;
  }
  else if (k == 19) {
    // Steam under pressure: narrow at the grate, all scallops as it climbs,
    // each with a wash under it and a pen line where it meets the next.
    float t = floor(uT * 15.) / 15., y = u.y * .5 + .5, x = u.x, best = 9.; vec2 lit = vec2(0.); float idh = 0.;
    float w0 = mix(.16, .58, pow(y, .8)) * (1. + .25 * (noise(vec2(y * 4. - t * 5., seed * 9.)) - .5));
    for (int i = 0; i < 26; i++) {
      float f = float(i), h1 = hash(vec2(f, floor(seed * 97.))), run = f / 26. + t * 1.15, ph = fract(run), h2 = hash(vec2(f + 3., floor(run) + seed * 31.));
      float w = mix(.13, .60, pow(ph, .8)), rr = mix(.13, .30, ph) * (.75 + .6 * h1) * (1. - .55 * smoothstep(.72, 1., ph)) * (1. - life * (.35 + .65 * h2));
      vec2 q = vec2(x - (h2 * 2. - 1.) * w * .85, (y - ph * .93 - .03) * 2.7);
      float e = length(q) - rr; if (e < best) { best = e; lit = q / rr; idh = h2; }
    }
    float core = max(abs(x) - w0 * .8, y - .72) + life * 1.1, d = min(best, core);
    a = edge(-d);
    float shade = lit.x * .75 - lit.y * .75;
    c = mix(uSheet, vec3(1.), .7);
    if (best < core + .05) { c = mix(c, mix(uWash, uSheet, .45), edge(shade - .42)); c = mix(c, INKC, edge(best + .022) * edge(shade - .10)); }
    hot = 0.;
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
    a *= vB.w == 14. || soft < .2 ? step(vD - .35, z) : clamp((z - vD + soft * .5) / soft, 0., 1.);
    if (a <= .002) discard;
    c = lin(c) * (1. + hot * 2.4);
  } else if (a <= .002) discard;
  oC = vec4(c * a, a * (1. - add));
}
