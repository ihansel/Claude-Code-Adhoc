// The ground: stone, boards, tarmac or open water, wet or dry, with the scene
// standing in it upside down.
in vec3 vW;
uniform sampler2D uMirror;
uniform vec2 uRes;
uniform vec3 uTone[6];
uniform int uKind;        // 0 asphalt, 1 flags, 2 deck, 3 water, 4 tiles
uniform float uSeed, uWet, uRain, uKerb, uDepthZ, uDrift;
uniform vec2 uBrink;      // where it ends
uniform float uLevel;     // more than 0: it has come in over a floor
uniform int uCast;        // what stands between the great lamp and this floor: 1 window, 2 crane, 3 rigging, 4 pillars
uniform vec4 uMark;       // paint colour, amount
uniform vec4 uBelt[4];    // moving floors: from and to, along and across
uniform vec4 uRun, uWay;  // how far each has gone, and which way it goes
layout(location=0) out vec4 oC;
// A belt: rubber slats, arrows somebody painted on them, a striped rail at
// each side and a roller at each end: its value, whether there is one here, and
// whether that is warning paint.
vec3 belt(vec2 p, float grit) {
  for (int i = 0; i < 4; i++) {
    vec4 b = uBelt[i]; if (b.y <= b.x) continue;
    float in_ = min(min(p.x - b.x, b.y - p.x), min(p.y - b.z, b.w - p.y));
    if (in_ < 0.) continue;
    float mid = (b.z + b.w) * .5, side = min(p.y - b.z, b.w - p.y), end = min(p.x - b.x, b.y - p.x);
    if (side < .13) {
      float k = step(.5, fract(p.x * 2.1 + (p.y - mid) * 2.1));
      return vec3(side < .018 || side > .112 ? 0. : k * .80, 1., 1.);
    }
    if (end < .15) return vec3(abs(end - .075) < .035 ? .88 : 0., 1., 0.);
    float x = p.x - uRun[i], s = fract(x / .26), v = .27;
    float a = fract((x * sign(uWay[i]) - abs(p.y - mid) * -.9) / 1.56);
    float worn = smoothstep(.30, .52, noise(vec2(x, p.y) * 5.) + grit * .22);
    // Told to do something else, they say so first: every arrow, in the hot colour.
    if (abs(uWay[i]) > 1.5 && a < .26 && side > .20) return vec3(.7, 1., 2.);
    if (a < .20 && side > .24) v = mix(v, .88, worn);
    v = mix(v, 0., smoothstep(.10, .07, abs(s - .5)) + step(.86, noise(vec2(x * 2.2, p.y * 9.))) * .8);
    return vec3(max(v, 0.), 1., 0.);
  }
  return vec3(0.);
}
vec3 tone(float s) { s = clamp(s, 0., 5.); int a = int(s); return mix(uTone[a], uTone[min(a + 1, 5)], s - float(a)); }
float cell(vec2 p, out vec2 id) {
  vec2 i = floor(p), f = fract(p); float a = 9., b = 9.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(x, y), o = vec2(hash(i + g), hash(i + g + 31.7)), r = g + o - f; float d = dot(r, r);
    if (d < a) { b = a; a = d; id = i + g; } else if (d < b) b = d;
  }
  return sqrt(b) - sqrt(a);
}
vec3 rings(vec2 w) {
  vec3 o = vec3(0.);
  for (int k = 0; k < 2; k++) {
    vec2 q = w * 5.2 + float(k) * 13.7, c = floor(q);
    float h = hash(c + float(k)), s = uT * (1.1 + h * .7) + h * 7., t = fract(s);
    if (hash(c + floor(s)) > uRain * .45) continue;
    vec2 d = fract(q) - .5 - (vec2(hash(c + 5.), hash(c + 9.)) - .5) * .4;
    float r = length(d), e = r - t * .42, a = exp(-e * e * 2600.) * (1. - t) * smoothstep(.5, .3, r);
    o += vec3(normalize(d + .0001) * a, a);
  }
  return o;
}
// Something large that is never seen lays its shadow over the ground: black,
// on the slant, and never two alike side by side.
float thrown(vec2 p) {
  float P = uCast == 4 ? 5.2 : 8.6, s = p.x + p.y * 1.35, n = floor(s / P + .5), k = hash(vec2(n, uSeed + 7.));
  float y = p.y, u = s - (n + (k - .5) * .30) * P, w = fwidth(p.x + p.y * 1.35) + .012;
  if (uCast == 1) {
    // A wall in the way, and the light that comes through its panes.
    vec2 q = vec2((u + .2) / .92, (y - .10) / .62), f = abs(fract(q) - .5);
    float pane = step(max(f.x * .92, f.y * .62) , 0.) + smoothstep(0., .02, min(.39 - f.x * .92, .25 - f.y * .62));
    float on = step(0., q.y) * step(q.y, 2.) * step(-1., q.x) * step(q.x, 2.);
    return smoothstep(w, 0., abs(u - .2) - 2.1) * (1. - pane * on);
  }
  if (uCast == 2) {
    // The arm of a crane: two rails and the lattice between them.
    float a = abs(u) - .50, r = smoothstep(w, 0., abs(a) - .115);
    float z = abs(fract(y * 1.25 + k) - .5) * 2., br = smoothstep(w, 0., abs(u - (z - .5) * 1.0) - .075) * step(a, 0.);
    return max(max(r, br), smoothstep(w, 0., abs(u - 1.5 - y * .5) - .05));
  }
  if (uCast == 3) {
    // A mast, its yard, and ropes that run together at the top.
    float m = smoothstep(w, 0., abs(u) - .20), o = 0.;
    for (int i = 1; i < 4; i++) { float s = float(i) * .52; o = max(o, smoothstep(w, 0., abs(abs(u) - s * (.35 + y * .55)) - .022)); }
    return max(m, o);
  }
  return smoothstep(w, 0., abs(u) - .34 - .12 * k);
}
void main() {
  if (vW.x < uBrink.x || vW.x > uBrink.y) discard;
  vec2 p = vW.xz; float px = length(fwidth(p)), fine = clamp(1. - px * 40., 0., 1.);
  float h = 0., s = 2.6, pool = 0., gloss = uWet;
  vec3 paint = vec3(0.); float pk = 0., tile = 0.;
  float big = fbm(p * .55 + uSeed), mid = fbm(p * 2.7 + uSeed * 1.7), grit = noise(p * 70.) * .5 + noise(p * 31.) * .5;
  if (uKind == 0) {
    h = grit * .0022 * fine + mid * .006;
    s += (big - .5) * 1.1 + (mid - .5) * .9 + (grit - .5) * .9 * fine;
    // Patches laid by different hands, tar between them.
    vec2 g = p * vec2(.34, .62) + uSeed, c = floor(g), f = fract(g) - .5; float id = hash(c);
    if (id > .62) { vec2 e = abs(f) - vec2(.30 + .16 * id, .34); float d = max(e.x, e.y); s += smoothstep(.01, -.01, d) * (id - .8) * 2.4; s -= smoothstep(.022, .008, abs(d)) * 1.2; h -= smoothstep(.03, .0, abs(d)) * .002; }
    vec2 ci; float cr = cell(p * .9 + vec2(noise(p * 5.), noise(p * 5. + 9.)) * .22 + uSeed, ci);
    float ck = smoothstep(.035, .0, cr) * smoothstep(.45, .62, noise(p * .7 + 3.));
    s -= ck * 1.7; h -= ck * .006;
    // Road paint, worn by the years.
    if (uMark.a > 0.) {
      float z = p.y - uDepthZ * .60, dash = step(fract(p.x * .30 + .1), .52);
      float a = smoothstep(.055, .045, abs(z)) * dash;
      float bx = p.x - floor(p.x / 14.) * 14. - 7.;
      float zeb = step(abs(bx), 1.5) * step(fract(bx * 1.7), .52) * smoothstep(.55, .60, p.y);
      a = max(a * step(1.6, abs(bx)), zeb);
      pk = a * smoothstep(.30, .55, mid + .25 * grit) * uMark.a; paint = uMark.rgb;
    }
    // A manhole every so often.
    vec2 mh = vec2(p.x - floor(p.x / 9.) * 9. - 3.1, (p.y - uDepthZ * .34)); float r = length(mh);
    if (r < .40) {
      float gr = max(step(.44, abs(fract(mh.x * 9.) - .5)), step(.44, abs(fract(mh.y * 9.) - .5)));
      s = 1.5 + gr * .9 - smoothstep(.02, .0, abs(r - .33)) * 1.4 + (mid - .5); h = gr * .004; pk = 0.; gloss = max(gloss, .7);
    }
    pool = smoothstep(.50, .60, fbm(p * vec2(.36, .72) + uSeed * 3.1) + .12 * (1. - smoothstep(.0, .5, p.y)) - (1. - uWet) * .22 - h * 2.);
    if (uKerb > 0.) {
      // Pavement slabs, a kerb stone and the gutter.
      float kz = uKerb;
      if (p.y < kz) {
        vec2 q = vec2(p.x * 1.15, p.y * 1.5), k = floor(q), e = abs(fract(q) - .5);
        float j = smoothstep(.47, .488, max(e.x, e.y));
        s = 3.0 + (hash(k) - .5) * .8 + (mid - .5) * .8 + (grit - .5) * .5 * fine - j * 1.8; h = -j * .006 + grit * .001; pool *= .35; pk = 0.;
      }
      float kk = smoothstep(.075, .065, abs(p.y - kz));
      if (kk > 0.) { float j = smoothstep(.485, .495, abs(fract(p.x * .9) - .5)); s = mix(s, 3.7 - j * 2. + (mid - .5), kk); h = mix(h, .02, kk); pool *= 1. - kk; pk *= 1. - kk; }
      s -= smoothstep(.20, .08, abs(p.y - kz - .15)) * .9; pool = max(pool, smoothstep(.12, .04, abs(p.y - kz - .15 - .03 * sin(p.x * 1.7))) * uWet);
    }
  } else if (uKind == 1) {
    // Flagstones in uneven courses.
    float rw = p.y * 1.55 + .06 * noise(p * 1.3), ro = floor(rw), wd = .85 + .5 * hash(vec2(ro, uSeed)), x = p.x / wd + hash(vec2(ro, 3.)) * 7.;
    vec2 k = vec2(floor(x), ro), f = vec2((fract(x) - .5) * wd, (fract(rw) - .5) / 1.55), b = vec2(wd * .5, .5 / 1.55);
    float e = min(b.x - abs(f.x), b.y - abs(f.y)) + (noise(p * 14.) - .5) * .018, id = hash(k + uSeed);
    float d = smoothstep(.0, .030, e - .008);
    h = d * (.016 + .010 * id) + mid * .008 + grit * .0015 * fine + dot(f, vec2(id - .5, hash(k + 5.) - .5)) * .03;
    s += (id - .5) * 1.5 * d - (1. - d) * 1.9 + (mid - .5) * 1.0 + (grit - .5) * .7 * fine + smoothstep(.05, .02, e) * d * .5;
    pool = smoothstep(.54, .62, fbm(p * vec2(.40, .8) + uSeed * 2.3) + (1. - d) * .10 - (1. - uWet) * .25);
  } else if (uKind == 2) {
    float b = .24, g = p.y / b, r = floor(g), f = (fract(g) - .5) * b, L = 3.1, x = p.x / L + hash(vec2(r, uSeed)) * 5.;
    float e = min(b * .5 - abs(f), (.5 - abs(fract(x) - .5)) * L), id = hash(vec2(floor(x), r));
    float d = smoothstep(.002, .012, e), gr = noise(vec2(p.x * 2.2 + id * 40., p.y * 46.)) * .6 + noise(vec2(p.x * 7. + id * 9., p.y * 130.)) * .4;
    h = d * .012 + gr * .003; s += (d - 1.) * 2.2 + (id - .5) * 1.3 + (gr - .5) * 1.5 + (big - .5) * .6;
    vec2 nl = vec2(abs((abs(fract(x) - .5) - .5) * L) - .08, abs(f) - .06); float nr = length(nl); s -= smoothstep(.014, .008, nr) * 1.4;
    pool = smoothstep(.62, .72, fbm(p * vec2(.4, 1.1) + uSeed)) * step(.2, uWet);
  }
  else if (uKind == 4) {
    // A dance floor: two colours of tile laid on the slant, waxed for years.
    vec2 g = mat2(.7071, -.7071, .7071, .7071) * p * 1.45 + uSeed, k = floor(g), f = abs(fract(g) - .5);
    float e = .5 - max(f.x, f.y), d = smoothstep(.0, .022, e), id = hash(k);
    tile = mod(k.x + k.y, 2.);
    h = d * .004 + grit * .0006 * fine; s += (d - 1.) * 2.4 + (id - .5) * .5;
    // A run of brass set into it, where the dancing starts.
    float bz = abs(p.y - uDepthZ * .10); pk = smoothstep(.045, .035, bz); paint = vec3(.9, .8, .5);
    pool = smoothstep(.56, .64, fbm(p * vec2(.30, .9) + uSeed * 2.1) + (id - .5) * .05 - (1. - uWet) * .20);
  }
  vec3 bl = belt(p, grit);
  if (bl.y > .5) { pool = 0.; pk = 0.; h = 0.; }
  vec3 n = vec3(0., 1., 0.), v = normalize(uEye - vW);
  vec2 off = vec2(0.);
  float ring = 0.;
  if (uKind == 3) {
    float t = uT, far = clamp((uEye.z - vW.z) / 30., 0., 1.);
    vec2 q = vec2(p.x + uDrift, p.y);
    float a = sin(q.x * 1.1 + q.y * 1.9 + t * 1.3) * .5 + sin(q.x * 2.3 - q.y * 3.1 + t * 1.9 + noise(q * .6) * 4.) * .3 + noise(q * vec2(1.7, 4.2) + vec2(t * .4, -t * .6)) * 1.1 + noise(q * vec2(4., 11.) - t * .7) * .6;
    h = a * .055; n = bump(n, vW, h); s = 1.2 + a * .9; pool = 1.; off = n.xz * vec2(.10, .20);
    float foam = smoothstep(1.52, 1.80, a + .35 * noise(q * 9. + t)); pk = foam * .8; paint = vec3(.72, .82, .90);
  } else {
    h = mix(h, .004, pool * .92);
    n = bump(n, vW, h);
    vec3 r = uRain > 0. ? rings(p) * max(pool, .35 * uWet) : vec3(0.);
    ring = r.z; n = normalize(n + vec3(r.x, 0., r.y) * .55);
    off = n.xz * mix(.10, .055, pool) + vec2(sin(p.y * 9. + uT * 2.2) * .0012 * pool, 0.);
  }
#ifdef PLAIN
  {
    float k = shadowAt(vW, vec3(0., 1., 0.));
    if (uCast > 0 && bl.y < .5) k *= 1. - thrown(p);
    vec3 c = mix(mix(tone(s), paint, pk), vec3(bl.x) * vec3(.9, .8, .3), bl.y), light = uSky * .9 + uKey * max(n.y, 0.) * k;
    for (int i = 0; i < uN; i++) {
      vec3 L = uLamps[i * 2].xyz - vW; float d = length(L); L /= d;
      float a = 1. - d / (uLamps[i * 2].w * 1.25); if (a <= 0.) continue;
      light += uLamps[i * 2 + 1].rgb * a * a * mix(1., smoothstep(.45, .85, L.y), uLamps[i * 2 + 1].w);
    }
    // Wet, it shows what stands in it, the more the flatter it is looked at.
    float wet = uKind == 3 || uLevel > 0. ? 1. : pool * uWet;
    c = c * light * mix(1., .55, wet) + texture(uMirror, gl_FragCoord.xy / uRes + off * vec2(.5, -.3)).rgb * wet * mix(.25, .8, pow(1. - max(v.y, 0.), 3.));
    c += ring * .25 * uSky;
    oC = vec4(fog(c, vW), 0.);
    return;
  }
#endif
  // ---- ink and wash ----
  float dry = noise(p * vec2(2.6, 40.)) * .6 + noise(p * vec2(7., 95.)) * .4 - .5;
  float sh = smoothstep(.38, .62, shadowFlat(vW + vec3(dry * .16, 0., dry * .03), vec3(0., 1., 0.)));
  if (uCast > 0 && bl.y < .5) sh *= 1. - thrown(p + vec2(dry * .10, 0.));
  float t = .74, warm = 0.;                                  // the lightest big shape on the page
  // In a street it is shallow enough for the light to lie on: long flat strokes
  // the way it runs, black between them.
  if (uLevel > 0.) {
    vec2 q = vec2(p.x + uDrift, p.y);
    float a = noise(q * vec2(.42, 5.2)) + .55 * noise(q * vec2(1.3, 13.)) + .10 * sin(q.x * 1.7 + p.y * 3. + uT * .05);
    t = a < .56 ? 0. : a < 1.04 ? .46 : .74;
    t = mix(t, .97, smoothstep(1.27, 1.29, a + .10 * dry));
  } else if (uKind == 3) t = s < .75 ? 0. : s < 1.9 ? T[1] : T[2];
  else {
    t = mix(t, .64, smoothstep(.0, .02, big - .52 + dry * .12));      // a second pass of the same wash
    float as = clamp(fwidth(s), .02, .5);
    float line = smoothstep(1.25 + as, 1.25 - as, s) * smoothstep(-.02, .06, mid - .50 + dry * .10);
    t -= line * .30;
    if (uKind == 4) t = mix(t - .05, .50, tile * (1. - line));
  }
  t = mix(t, .88, smoothstep(.45, .55, pk));
  t = mix(t, bl.x, bl.y);
  float lamp = 0.;
  for (int i = 0; i < uN; i++) {
    vec3 L = uLamps[i * 2].xyz - vW; float d = length(L); L /= d;
    float a = 1. - d / (uLamps[i * 2].w * 1.25); if (a <= 0.) continue;
    lamp += lum(uLamps[i * 2 + 1].rgb) * a * a * mix(1., smoothstep(.45, .85, L.y), uLamps[i * 2 + 1].w);
  }
  warm = smoothstep(.52, .55, lamp + dry * .14);
  t += warm * .04;
  warm = mix(warm, min(bl.z, 1.), bl.y);
  t = mix(t, 0., (1. - sh) * step(.3, t));                 // cast shadows: one flat, brushed at the rim
  // Wet ground keeps black shapes, not a mirror. Rows of the brush break them up.
  float near = smoothstep(-.01, .01, p.y - uDepthZ * .74 + dry * .30);
  float wetm = uKind == 3 ? 1. : smoothstep(.45, .55, pool + dry * .4) * mix(.0, 1., near);
  if (wetm > .0) {
    float rw = floor(p.y * 30.), j = noise(vec2(rw * 3.7, uT * 1.5)) - .5;
    vec4 m = texture(uMirror, gl_FragCoord.xy / uRes + vec2(j * .010, 0.) + off * vec2(.5, -.3));
    float mt = pow(lum(m.rgb), .4545);
    float dash = smoothstep(.30, .36, noise(vec2(p.x * 1.6 + rw * 9., rw)) + .10);
    float r = mt < .36 ? .0 : mt > .70 ? .90 : T[1];
    r = mix(r, 0., m.a);                                     // people are always ink down there
    if (uLevel > 0.) dash *= step(.52, noise(vec2(rw * 1.3, p.x * .8 + 40.)));
    t = mix(t, r, wetm * dash);
    warm = mix(warm, step(.12, (m.r - m.b) / max(m.r, .01)), wetm * dash);
  }
  t = mix(t, .93, smoothstep(.55, .75, ring) * step(.5, pool));
  // The foot of the page is ink, like the head of it.
  t = mix(t, 0., smoothstep(-.01, .01, p.y - uDepthZ * 1.24 + (dry + big - .5) * .55));
  // Water is marked, so that the great lamp can turn it over.
  oC = vec4(value(t, warm) + uFlash * .2, uKind == 3 ? .02 : 0.);
  if (bl.z > 1.5) oC = vec4(.80, .012, .010, 1.);  // told to turn: the red of the lamps, whatever colour the page is
}
