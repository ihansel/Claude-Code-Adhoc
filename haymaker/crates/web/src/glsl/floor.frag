// The ground: stone, boards, tarmac or open water, wet or dry, with the scene
// standing in it upside down.
in vec3 vW;
uniform sampler2D uMirror;
uniform vec2 uRes;
uniform vec3 uTone[6];
uniform int uKind;        // 0 asphalt, 1 flags, 2 deck, 3 water
uniform float uSeed, uWet, uRain, uKerb, uDepthZ, uDrift;
uniform vec4 uMark;       // paint colour, amount
layout(location=0) out vec4 oC;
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
void main() {
  vec2 p = vW.xz; float px = length(fwidth(p)), fine = clamp(1. - px * 40., 0., 1.);
  float h = 0., s = 2.6, pool = 0., gloss = uWet;
  vec3 paint = vec3(0.); float pk = 0.;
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
  float sh = shadowAt(vW, vec3(0., 1., 0.));
  float damp = clamp(uWet * .75 + pool, 0., 1.);
  float k = min(dot(n, uKeyDir) * .5 + .5, mix(.36, 1., sh)), lit = smoothstep(.42, .92, k);
  vec3 alb = mix(tone(s + lit * .7 - .35), paint, pk) * mix(1., .50, damp) * mix(1., .55, pool * step(float(uKind), 2.5));
  vec3 c = alb * (mix(uGround, uSky, .85) + uKey * lit);
  vec3 hv = vec3(0.);
  for (int i = 0; i < uN; i++) {
    vec3 L = uL[i].xyz - vW; float d = length(L); L /= d;
    float a = 1. - d / (uL[i].w * 1.25); if (a <= 0.) continue;
    a *= a;
    float cone = mix(1., smoothstep(.45, .85, L.y), uC[i].w);
    c += alb * uC[i].rgb * a * cone * clamp(dot(n, L) * .85 + .15, 0., 1.) * 2.0 * mix(.55, 1., sh);
    // Lamps smear towards you across the wet.
    vec3 r = reflect(-v, normalize(n * vec3(.55, 1., .55)));
    vec3 q = r - L; float sp = exp(-(q.x * q.x * mix(60., 220., pool) + q.y * q.y * mix(5., 26., pool) + q.z * q.z * 5.));
    hv += uC[i].rgb * a * sp;
  }
  vec2 uv = gl_FragCoord.xy / uRes + off * vec2(1., -1.);
  float blur = mix(.020, .0025, pool);
  vec3 m = vec3(0.);
  for (int i = -2; i <= 2; i++) m += texture(uMirror, uv + vec2((hash(gl_FragCoord.xy + float(i)) - .5) * blur * .35, float(i) * blur)).rgb;
  m /= 5.;
  float fr = .10 + .90 * pow(1. - max(0., dot(n, v)), 3.2);
  float refl = mix(uWet * .34, .82, pool) * clamp(fr * 1.5, 0., 1.);
  c = c * (1. - refl * .55) + m * refl * 1.25 + hv * mix(uWet * .35, .55, pool);
  c += ring * (uSky * .5 + m * .6 + uKey * .15);
  c += uFlash * alb * vec3(.7, .8, 1.);
  // It gets darker towards the lens, which frames the fight.
  c *= mix(1., .62, smoothstep(uDepthZ * .9, uDepthZ * 1.75, p.y));
  oC = vec4(fog(c, vW), 1.);
}
