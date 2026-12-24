in vec3 vW, vN, vQ, vH, vM;
flat in ivec3 vT;
uniform float uPalRow, uFade, uWet, uFront;   // uFront: which way the body looks
uniform vec4 uTint;     // hit flash or status: colour, amount
uniform vec4 uGlow;     // aura: colour, amount
uniform vec4 uMood;     // shut, open, anger, talk
uniform vec4 uGaze;     // look z, look y, stubble, features (bits)
layout(location=0) out vec4 oC;

const int SKIN = 1, LIP = 2, HAIR = 3, EYE = 4, PUPIL = 5, BEARD = 18, METAL = 16, GLOWM = 20, INKM = 22, FACE = 24;
bool has(int b) { return (int(uGaze.w + .5) & b) != 0; }
float seg(vec2 p, vec2 a, vec2 b, float r0, float r1) {
  vec2 d = b - a; float t = clamp(dot(p - a, d) / dot(d, d), 0., 1.);
  return length(p - a - d * t) - mix(r0, r1, t);
}
void main() {
  if (uFade < 1.) {
    float d = noise3(vW * 26.) * .8 + .2 * hash(gl_FragCoord.xy);
    if (d > uFade) discard;
  }
  vec3 n = normalize(vN), v = normalize(uEye - vW);
  int m = vT.x;
  float crease = vM.x, open = vM.y, px = length(fwidth(vQ));
  float mat = float(m == FACE ? SKIN : m), row = uPalRow;
  vec2 pr = params(row, mat);
  float shine = pr.x, glow = pr.y;
  vec4 pt = pattern(vT.y, float(vT.z), vQ, n, px);
  n = bump(n, vW, pt.x);
  float shift = pt.y * .55;
  vec3 over = vec3(0.); float ink = 0.;    // drawn features: colour, how much
  float gloss = 0.;
  if (m == FACE) {
    // ---- the face, drawn on the head's own map ----
    float aa = max(.0009, fwidth(vH.y) * .8), front = step(.040, vH.x);
    float sd = sign(vH.z), z = abs(vH.z), y = vH.y;
    float shut = uMood.x, opn = uMood.y, mad = uMood.z;
    bool fem = has(1);
    #define PUT(c, k) { float kk = clamp(k, 0., 1.); over = mix(over * (1. - kk), c, kk); ink = max(ink, kk); }
    vec3 line = ramp(row, 1., 0.) * .35, hair = ramp(row, 3., .9);
    // Warmth in the cheeks, nose and ears; stubble on the jaw.
    float blush = smoothstep(.034, .0, length(vec2(z - .046, y + .026))) + smoothstep(.016, .0, length(vec2(z, y + .022)));
    shift += blush * .10;
    if (uGaze.z > 0.) {
      float b = smoothstep(-.018, -.050, y + .3 * max(0., .03 - vH.x)) * smoothstep(-.03, .02, vH.x + .02) * (1. - smoothstep(.018, .0, length(vec2(z, y + .061)) - .006));
      b = max(b, smoothstep(.0, .010, .030 - z) * smoothstep(.010, .003, abs(y + .044)) * front);
      shift -= b * uGaze.z * (.55 + .5 * noise(vec2(z * sd, y) * 900.) * clamp(1.5 - px * 900., 0., 1.));
    }
    if (front > 0.) {
      vec2 p = vec2(z - .0345, y - .0025);
      p.y -= p.x * (fem ? .16 : .08);              // a lift at the outer corner
      float hw = fem ? .0200 : .0185, up = (fem ? .0128 : .0100) * (1. - shut) * (1. - .30 * mad), lo = .0072 * (1. - shut * .9);
      float t = p.x / hw, arch = sqrt(max(0., 1. - t * t));
      float top = up * pow(arch, .85) + .001, bot = -lo * arch * arch;
      top -= mad * .0055 * clamp(-t * .7 + .35, 0., 1.);
      float inside = smoothstep(-aa, aa, top - p.y) * smoothstep(-aa, aa, p.y - bot) * step(abs(t), 1.);
      vec3 white = mix(vec3(.80, .82, .86), vec3(.42, .46, .60), smoothstep(top - .0065, top, p.y));
      PUT(white, inside);
      vec2 g = p - vec2(uGaze.x * sd, uGaze.y) * .0060 + vec2(.0012, .0);
      float r = length(g * vec2(1., .92)), ir = fem ? .0088 : .0078;
      vec3 iris = mix(ramp(row, 5., 3.4), ramp(row, 5., 1.4), smoothstep(-.002, .006, g.y));
      PUT(iris, inside * smoothstep(ir + aa, ir - aa, r));
      PUT(line * .4, inside * max(smoothstep(.0038 + aa, .0038 - aa, r), smoothstep(aa, .0, abs(r - ir) - .0005) * .8));
      PUT(vec3(1.6), inside * smoothstep(.0021 + aa, .0021 - aa, length(g - vec2(.0030 * sd, .0034))));
      // Lids: a heavy upper line with a wing, a hint below, a fold above.
      float w = fem ? .0030 : .0023;
      PUT(line, smoothstep(aa, -aa, abs(p.y - top - w * .4) - w * (.55 + .5 * clamp(t, -1., 1.))) * smoothstep(1.16, 1.06, abs(t)));
      if (fem) PUT(line, smoothstep(aa, -aa, seg(p, vec2(hw * .92, .001), vec2(hw * 1.36, .0062), .0017, .0002)));
      PUT(line, smoothstep(aa, -aa, abs(p.y - bot + .0006) - .0008) * smoothstep(1., .3, abs(t - .3)) * .75);
      PUT(line, smoothstep(aa, -aa, abs(p.y - top - .0062) - .0006) * smoothstep(1., .5, abs(t)) * .45 * (1. - shut));
      // Brow.
      float a = mad * .0100, h0 = .0215 - a, h1 = .0270 + mad * .002 - (1. - mad) * .001;
      float bw = fem ? .0024 : .0042;
      float bz = z - .010, bt = bz / .048, by = mix(h0, h1, smoothstep(0., .65, bt)) - smoothstep(.62, 1., bt) * .0085;
      float be = smoothstep(aa, -aa, abs(y - by) - bw * (1. - bt * .72) * (.86 + .3 * noise(vec2(z * 900., y * 300.)))) * step(0., bt) * step(bt, 1.);
      if (!has(64)) PUT(hair, be);
      PUT(line, smoothstep(aa, -aa, seg(vec2(z, y), vec2(.0060, .016), vec2(.0040, .029), .0010, .0002)) * smoothstep(.4, 1., mad));
      // Nostrils, the shade under the nose, and the lines beside the mouth.
      PUT(line, smoothstep(aa, -aa, seg(vec2(z, y), vec2(.0050, -.0362), vec2(.0110, -.0355), .0013, .0008)) * .85);
      float grim = smoothstep(aa * 1.5, -aa, seg(vec2(z, y), vec2(.0190, -.0340), vec2(.0300, -.0560), .0006, .0009));
      PUT(line, grim * (.18 + .5 * mad + .35 * opn) * (fem ? .5 : 1.));
      // Mouth.
      float mw = (fem ? .0170 : .0205) + .002 * mad, my = -.0605 + (1. - mad) * z * .055 - mad * z * .10 * smoothstep(.0, .02, z);
      if (has(2) || fem) {
        vec3 lip = has(2) ? ramp(row, 2., 3.2) : ramp(row, 1., 1.9);
        float e = smoothstep(aa, -aa, abs(y - my + .0004) - .0062 * sqrt(max(0., 1. - z * z / (mw * mw))) * (y > my ? .85 : 1.)) * step(z, mw);
        PUT(lip, e * (has(2) ? .95 : .55));
        gloss += e * .5 * float(has(2));
      }
      if (opn > .04) {
        float e = step(z, mw) * smoothstep(-.0640, -.0630, y) * smoothstep(-.0565, -.0585, y);
        PUT(vec3(.055, .010, .016), e);
        PUT(vec3(.74, .72, .68), e * smoothstep(-.0603, -.0597, y) * step(z, mw * .82));
        PUT(vec3(.36, .07, .08), e * smoothstep(-.0619, -.0625, y) * step(z, mw * .6));
      }
      PUT(line, smoothstep(aa, -aa, abs(y - my) - .0011 * (1. - .6 * z / mw)) * smoothstep(mw + .002, mw - .001, z) * (1. - smoothstep(.04, .12, opn)));
      PUT(line, smoothstep(aa * 2., -aa, seg(vec2(z, y), vec2(.0, -.0765), vec2(.0095, -.0755), .0005, .0001)) * .4);
      // Marks.
      if (has(4)) {
        float e = seg(vec2(vH.z, y), vec2(.026, .046), vec2(.050, -.034), .0016, .0009);
        PUT(ramp(row, 1., 4.6), smoothstep(aa, -aa, e) * .85);
        PUT(line, smoothstep(aa, -aa, abs(e - .0012) - .0004) * .5);
      }
      if (has(8)) { PUT(ramp(row, 17., 2.6), smoothstep(aa, -aa, abs(y + .003 + .1 * z) - .0135) * smoothstep(.074, .066, z) * (1. - inside)); }
      if (has(16)) for (int i = 0; i < 2; i++) { float o = float(i) * .0115; PUT(ramp(row, 17., 3.), smoothstep(aa, -aa, seg(vec2(z, y), vec2(.032, -.022 - o), vec2(.058, -.018 - o), .0030, .0018))); }
    }
    // Inside of the ear.
    float ear = smoothstep(.013, .007, length((vH.xy - vec2(-.015, .002)) * vec2(1.3, .72))) * step(.070, z) * step(vH.x, .02);
    shift -= ear * 1.1;
  }
  if (m == SKIN && pt.z < 0.) { PUT(ramp(row, 22., 2.4), -pt.z * .82); }

  // ---- light ----
  // People are lit like people in a comic: the key swings round to the side
  // they are looking, whatever the street lamps say, and faces never go black.
  vec3 kd = normalize(vec3(mix(uKeyDir.x, uFront * abs(uKeyDir.x), .8), uKeyDir.y, uKeyDir.z + .18));
  if (m == FACE) kd = normalize(vec3(uFront * .50, .42, .76));
  vec3 key = mix(uKey, vec3(lum(uKey)), .30) * 1.32;
  float sh = shadowAt(vW, normalize(vN));
  sh = mix(sh, 1., m == FACE ? .85 : .30);
  float brush = noise3(vQ * 34.) - .5;
  float ndl = dot(n, kd);
  float occ = mix(.42, 1., smoothstep(.02, .80, open));
  float k = (ndl * .5 + .5) * mix(.62, 1., open) + brush * .05;
  k = min(k, mix(.40, 1., sh));
  bool flesh = m == SKIN || m == FACE;
  float soft = flesh ? .045 : .028;
  float lit = smoothstep(.555 - soft, .555 + soft, k), hot = smoothstep(.86, .93, k), deep = 1. - smoothstep(.25, .33, k * occ + .05);
  float tone = mix(2., 3., lit) + hot * .75 - deep * .85 + shift;
  float edge = clamp(crease * 1.5 - .22, 0., 1.), fold = clamp(-crease * 1.35 - .12, 0., 1.);
  tone += edge * (flesh ? .25 : .60) - fold * 1.25;
  vec3 alb = ramp(row, mat, tone);
  if (pt.z > 0.) {
    float mate = m == 6 ? 7. : m == 8 ? 9. : m == 10 ? 11. : mat;
    alb = mix(alb, ramp(row, mate, tone), pt.z);
  }
  if (flesh) {
    // Blood under the skin where light turns to shade.
    float t = 1. - abs(k - .555) / .13;
    alb = mix(alb, alb * vec3(1.32, .74, .62), clamp(t, 0., 1.) * .55);
  }
  alb = mix(alb, over, ink);
  float hemi = n.y * .5 + .5;
  vec3 amb = mix(uGround, uSky, hemi) * mix(.50, 1., occ) * 1.16;
  vec3 c = alb * (amb + key * lit * (.92 + .22 * hot));

  // Lamps.
  vec3 hv = vec3(0.);
  for (int i = 0; i < uN; i++) {
    vec3 L = uL[i].xyz - vW; float d = length(L); L /= d;
    float a = 1. - d / uL[i].w; if (a <= 0.) continue;
    a *= a;
    float nl = dot(n, L) * .5 + .5, b = smoothstep(.47, .60, nl * mix(.75, 1., open) + brush * .05) * .85 + .15 * nl;
    c += alb * uC[i].rgb * a * b * 1.25;
    float sp = pow(max(0., dot(n, normalize(L + v))), mix(18., 70., shine));
    hv += uC[i].rgb * a * smoothstep(.35, .55, sp);
  }
  // Rim: a crisp band on the far edge and a softer one all round.
  float fr = 1. - max(0., dot(n, v));
  float side = dot(n, uRimDir) * .5 + .5;
  float rim = smoothstep(.56, .68, fr * smoothstep(.28, .86, side) * 1.18) * mix(.35, 1., open);
  c += uRim * rim * (.30 + .75 * alb) * (1. - ink * .7);
  // Gloss.
  vec3 h = normalize(kd + v);
  float nh = max(0., dot(n, h));
  if (m == HAIR || m == BEARD) {
    float band = 1. - abs(dot(n, normalize(v + vec3(0., .85, .15))) - .90) / .10;
    band = smoothstep(.25, .70, band * (.55 + .8 * pt.w)) * mix(.3, 1., lit);
    c += ramp(row, mat, 4.8) * band * (.25 + shine) * (amb + key * .8);
  } else if (m == METAL) {
    vec3 r = reflect(-v, n);
    float e = smoothstep(.02, .10, r.y) * .55 + smoothstep(.55, .62, r.y) * .8 - smoothstep(-.10, -.02, -abs(r.y + .06)) * .3;
    c = c * .62 + ramp(row, mat, 4.2) * max(0., e) * (amb * .8 + key * mix(.35, 1., sh)) * .85;
    c += key * smoothstep(.80, .88, pow(nh, 40.)) * 1.6 * sh + hv * 1.1;
  } else {
    float s = max(shine, uWet * .55 * (.4 + .6 * noise3(vQ * 60.)));
    float g = smoothstep(.55, .68, pow(nh, mix(14., 60., s))) * sh * lit;
    c += (key * g * .55 + hv * .45) * s * mix(vec3(1.), alb * 2., .35) * (1. - ink);
    c += key * gloss * pow(nh, 30.) * .8;
    if (m == INKM && shine > .5) { vec3 r = reflect(-v, n); c += uSky * smoothstep(.25, .32, r.y) * .8 + uRim * smoothstep(.72, .76, r.x * uRimDir.x) * .5; }
  }
  if (glow > 0.) c += ramp(row, mat, 4.) * glow * 2.6 * (.75 + .25 * fr);
  c += uFlash * alb * vec3(.7, .8, 1.) * (.4 + .6 * hemi);
  c = fog(c, vW);
  c += uGlow.rgb * uGlow.a * (.03 + 1.3 * fr * fr * fr);
  c = mix(c, uTint.rgb, uTint.a);
  oC = vec4(c, 1.);
}
