uniform float uTone;
in vec3 vW, vN, vQ, vH, vM, vF;
flat in ivec3 vT;
uniform vec4 uAt;
uniform float uPalRow, uFade, uWet, uFront, uPx;   // uFront: which way the body looks
uniform vec4 uTint;     // hit flash or status: colour, amount
uniform vec4 uGlow;     // aura: colour, amount
uniform vec4 uMood;     // shut, open, anger, talk
uniform vec4 uGaze;     // look z, look y, stubble, features (bits)
uniform vec4 uCast;     // how wide the eyes open, their slant, weight of brow, width of mouth
layout(location=0) out vec4 oC;

const int SKIN = 1, LIP = 2, HAIR = 3, EYE = 4, PUPIL = 5, BEARD = 18, METAL = 16, GLOWM = 20, INKM = 22, FACE = 24;
bool has(int b) { return (int(uGaze.w + .5) & b) != 0; }
float seg(vec2 p, vec2 a, vec2 b, float r0, float r1) {
  vec2 d = b - a; float t = clamp(dot(p - a, d) / dot(d, d), 0., 1.);
  return length(p - a - d * t) - mix(r0, r1, t);
}
#define PUT(c, k) { float kk = clamp(k, 0., 1.); over = mix(over * (1. - kk), c, kk); ink = max(ink, kk); }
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
  vec4 pt = vT.y == 24 ? pattern(1, 64., vQ, n, px) : pattern(vT.y, float(vT.z), vQ, n, px);
  n = bump(n, vW, pt.x);
  float shift = pt.y * .55;
  vec3 over = vec3(0.); float ink = 0.;    // drawn features: colour, how much
  float gloss = 0., calm = 0.;             // calm: where only the pen may put black
  if (m == FACE) {
    // ---- the face, drawn on the head's own map ----
    float aa = max(.0009, fwidth(vH.y) * .8), front = step(.040, vH.x);
    float sd = sign(vH.z), z = abs(vH.z), y = vH.y;
    float shut = uMood.x, opn = uMood.y, mad = uMood.z;
    bool fem = has(1);
    vec3 line = ramp(row, 1., 0.) * .35, hair = ramp(row, 3., .9);
    bool old = has(32);
    line = vec3(.010, .008, .013);
    float far_ = smoothstep(.0012, .0040, aa);     // small on screen: fewer, bolder marks
    vec2 q2 = vec2(z, y), sp = vec2(vH.x, y);
    // Stubble is ticks of the pen, and a cooler flat under them.
    if (uGaze.z > 0.) {
      float b = smoothstep(-.016, -.040, y + .10 * max(0., .03 - vH.x)) * smoothstep(-.05, .0, vH.x + .02);
      b = max(b, smoothstep(.0, .010, .030 - z) * smoothstep(.010, .003, abs(y + .044)) * front);
      shift -= b * uGaze.z * .85;
      vec2 c = vec2(atan(vH.z, vH.x) * .07, y) * vec2(330., 210.), id = floor(c), g = fract(c) - .5;
      float tick = step(.42, hash(id)) * smoothstep(.16, .05, abs(g.x + g.y * .4)) * step(abs(g.y), .36);
      PUT(line, tick * b * .75 * smoothstep(.0022, .0010, aa));
    }
    // The hollow of the cheek: one slash under the bone, and strokes off it.
    if (has(256)) {
      // Round cheeks: a jowl that hangs beside the mouth, and a fold under it.
      float t = clamp((-.018 - y) / .066, 0., 1.);
      PUT(line, smoothstep(aa, -aa, abs(z - .0300 - .0290 * sin(t * 2.5)) - .0024 * sin(t * PI)) * step(.001, t) * step(t, .999));
      PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0420, -.0900), vec2(.0120, -.1000), .0030, .0002)));
    } else if (!fem && !old) {
      // A hard young face: the bone catches the light, two strokes beneath.
      for (int i = 0; i < 3; i++) { float k = float(i); PUT(line, smoothstep(aa, -aa, seg(sp, vec2(.012 + .011 * k, -.0330 - .0030 * k), vec2(.026 + .011 * k, -.0540 + .0010 * k), .0021 - .0004 * k, .0001)) * step(.028, z)); }
    } else if (!fem) {
      float sl = seg(sp, vec2(.000, -.024), vec2(.052, -.052), .0044, .0002);
      for (int i = 1; i < 3; i++) { float k = float(i); sl = min(sl, seg(sp, vec2(.002 + .010 * k, -.0290 - .0052 * k), vec2(.020 + .010 * k, -.0480 - .0040 * k), .0016, .0001)); }
      PUT(line, smoothstep(aa, -aa, sl + (has(128) ? .0 : .0016)) * step(.028, z));
    } else {
      PUT(line, smoothstep(aa, -aa, seg(sp, vec2(.002, -.030), vec2(.034, -.046), .0014, .0001)) * step(.030, z) * .7 * (1. - far_));
    }
    // A woman's face is drawn, not lit: no black but the pen's between the
    // cheekbones, or every bump of the sculpt turns into dirt.
    if (fem) calm = front * smoothstep(.046, .036, z + .25 * max(0., -.05 - y)) * smoothstep(-.094, -.086, y) * smoothstep(.040, .030, y);
    // Beside a man's nose the pen has said it all already.
    else calm = front * smoothstep(.030, .024, z) * smoothstep(-.058, -.050, y) * smoothstep(.012, .004, y);
    if (front > 0.) {
      vec2 p = vec2(z - .0350, y - .0015);
      p.y -= p.x * ((fem ? .20 : .16) + uCast.y);  // a lift at the outer corner
      float hw = fem ? .0195 : .0165, up = (fem ? .0108 : .0056 + .0020 * (1. - mad)) * (1. - shut), lo = (fem ? .0050 : .0040) * (1. - shut * .9);
      up *= uCast.x; lo *= mix(1., uCast.x, .6);
      up = max(up, far_ * (fem ? .0100 : .0062) * (1. - shut));
      float t = p.x / hw, arch = sqrt(max(0., 1. - t * t));
      float top = up * pow(arch, .7), bot = -lo * arch;
      top -= mad * .0040 * clamp(-t * .8 + .3, 0., 1.);
      // Brow and socket are one black shape, cut by the light on the lid.
      float a = mad * (fem ? .0035 : .0070), h0 = (fem ? .0190 : .0145) - a, h1 = (fem ? .0300 : .0232) + mad * .0020;
      float bz = z - .0075, bt = bz / (fem ? .050 : .053), by = mix(h0, h1, smoothstep(0., .72, bt)) - smoothstep(.70, 1., bt) * .0110;
      float bw = (fem ? .0034 : .0056) * (1. - .75 * smoothstep(.35, 1., bt)) + far_ * .0012;
      bw *= uCast.z;
      if (!fem) {
        float wedge = smoothstep(-aa, aa, by + bw - y) * smoothstep(-aa, aa, p.y - top + .0004) * step(0., bt) * smoothstep(1.02, .92, bt);
        // Light catches the lid towards the temple.
        float lid = smoothstep(.45, .75, bt) * smoothstep(-aa, aa, by - bw * .8 - y) * smoothstep(-aa, aa, p.y - top - .0036) * (1. - far_);
        PUT(line, wedge * (1. - lid));
        // The inner corner runs down beside the nose.
        PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0110, .008), vec2(.0125, -.0170), .0052, .0004)));
      } else if (!has(64)) {
        // One stroke of a loaded brush: square at the nose, a needle at the temple.
        float arch2 = mix(h0, h1, smoothstep(0., .62, bt)) - smoothstep(.55, 1.05, bt) * .0130 + .0032;
        PUT(line, smoothstep(aa, -aa, abs(y - arch2) - uCast.z * .0044 * (1. - .90 * smoothstep(.30, 1., bt)) - far_ * .0010) * step(0., bt) * step(bt, 1.04));
      }
      if (has(128)) PUT(ramp(row, 3., 3.2), smoothstep(aa, -aa, abs(y - by - .0030) - bw * .75) * step(0., bt) * step(bt, 1.));
      float inside = smoothstep(-aa, aa, top - p.y) * smoothstep(-aa, aa, p.y - bot) * step(abs(t), 1.);
      PUT(vec3(.90, .90, .88), inside);
      if (fem) PUT(vec3(.50, .49, .56), inside * smoothstep(-aa, aa, p.y - top + .0028) * (1. - far_));
      vec2 g = p - vec2(uGaze.x * sd, uGaze.y) * .0056 - vec2(-.0010, up * .22);
      if (fem) g.y -= up * .16;                      // the lid rests on the iris
      float r = length(g * vec2(1., .92)), ir = fem ? .0068 : .0054 / max(1., uCast.x * uCast.x * .85);
      PUT(mix(ramp(row, 5., 2.6), line, fem ? .15 : .6), inside * smoothstep(ir + aa, ir - aa, r) * (1. - far_));
      PUT(line, inside * far_ * smoothstep(.0062 + aa, .0062 - aa, r));
      PUT(line, inside * max(smoothstep(.0034 + aa, .0034 - aa, r), smoothstep(aa, .0, abs(r - ir) - .0005)) * (1. - far_ * .5));
      if (fem) PUT(vec3(1.2), inside * smoothstep(.0016 + aa, .0016 - aa, length(g - vec2(.0026 * sd, .0030))) * (1. - far_));
      // Lids.
      float w = fem ? .0050 : .0020;
      PUT(line, smoothstep(aa, -aa, abs(p.y - top - w * .4) - w * (.60 + .5 * clamp(t, -1., 1.))) * smoothstep(1.16, 1.06, abs(t)));
      if (fem) PUT(line, smoothstep(aa, -aa, seg(p, vec2(hw * .72, .0030), vec2(hw * 1.62, .0105), .0046, .0002)));
      if (fem) PUT(line, smoothstep(aa, -aa, abs(p.y - top - .0092 + .0030 * t * t) - .0007) * smoothstep(.95, .6, abs(t - .15)) * (1. - far_));
      PUT(line, smoothstep(aa, -aa, abs(p.y - bot + .0008) - .0010) * smoothstep(1.05, .7, abs(t)));
      // Bags under the eyes of men who do not sleep.
      if (!fem || old) PUT(line, smoothstep(aa, -aa, seg(p, vec2(-.0120, -.0098), vec2(.0110, -.0088), .0003, .0010) ) * (old ? 1. : .55) * (1. - far_));
      // The scowl, and the lines across the forehead.
      if (!fem) {
        PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0058, .0150), vec2(.0040, .0330), .0017, .0002)) * smoothstep(.2, .7, mad + float(old)));
        if (old || mad > .5) for (int i = 0; i < 2; i++) { float k = float(i); PUT(line, smoothstep(aa, -aa, abs(y - .0440 - .0125 * k + z * z * 3. - .0012 * sin(z * 190. + k * 2.)) - .0007) * smoothstep(.040 - .008 * k, .020, z) * (old ? .95 : .55) * (1. - far_)); }
      }
      // The nose: black under the tip, black down the side the light misses.
      vec3 kf = normalize(vec3(mix(uKeyDir.x, uFront * abs(uKeyDir.x), .8), uKeyDir.y, uKeyDir.z + .10));
      float under = seg(q2, vec2(.0, -.0375), vec2(.0125, -.0355), .0020, .0032);
      if (fem) {
        // Two nostrils and the shadow of the tip; the rest is left to the eye.
        under = min(seg(q2, vec2(.0030, -.0395), vec2(.0098, -.0365), .0005, .0021), seg(q2, vec2(.0, -.0400), vec2(.0040, -.0394), .0008, .0005));
        PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0122, -.0350), vec2(.0136, -.0285), .0012, .0002)) * smoothstep(.62, .52, dot(n, kf)) * (1. - far_));
      }
      PUT(line, smoothstep(aa, -aa, under));
      if (!fem) PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0140, -.0060), vec2(.0170, -.0300), .0004, .0034)) * smoothstep(.55, .35, dot(n, kf)));
      // From the nose past the mouth: a brush mark, thick in the middle.
      float gq = clamp((-.0330 - y) / .0300, 0., 1.);
      float grim = abs(z - .0190 - .0135 * gq) - .0019 * sin(gq * PI) * (.45 + .7 * mad + .5 * opn + .4 * float(old));
      PUT(line, smoothstep(aa, -aa, grim) * step(.001, gq) * step(gq, .999) * (fem ? 0. : 1.));
      // Mouth.
      float mw = ((fem ? .0190 : .0225) + .002 * mad) * uCast.w, my = -.0605 + (1. - mad) * z * .055 - mad * z * .16 * smoothstep(.0, .02, z);
      if (fem) {
        // The upper lip lies in shadow, the lower one shines.
        float lt = z / mw, body = sqrt(max(0., 1. - lt * lt)), bow = .0068 * pow(body, 1.3) - .0022 * exp(-z * z * 60000.), low_ = .0094 * body;
        float rise = smoothstep(-aa, aa, my + bow - y) * step(my, y), fall = smoothstep(-aa, aa, y - my + low_) * step(y, my);
        PUT(ramp(row, 2., has(2) ? 2.1 : 1.7), rise * step(lt, 1.));
        PUT(ramp(row, 2., has(2) ? 3.3 : 2.9), fall * step(lt, 1.));
        PUT(ramp(row, 2., 4.6), smoothstep(aa, -aa, seg(vec2(vH.z, y), vec2(-.0055 * uFront, my - .0050), vec2(.0015 * uFront, my - .0054), .0013, .0004)) * (1. - far_));
      } else if (has(2)) {
        float e = smoothstep(aa, -aa, abs(y - my + .0008) - .0074 * sqrt(max(0., 1. - z * z / (mw * mw))) * (y > my ? .80 - .25 * exp(-z * z * 60000.) : 1.)) * step(z, mw);
        PUT(ramp(row, 2., 3.2), e);
        gloss += e * .5;
      }
      if (opn > .04) {
        float e = step(z, mw) * smoothstep(-.0650, -.0638, y) * smoothstep(-.0555, -.0575, y);
        PUT(line, e);
        PUT(vec3(.88, .86, .80), e * smoothstep(-.0612, -.0604, y) * step(z, mw * .84));
        PUT(line, e * smoothstep(.0009, .0003, abs(fract(z / .0068 + .5) - .5) * .0068) * .7 * (1. - far_));
      }
      PUT(line, smoothstep(aa, -aa, abs(y - my) - (.0019 + far_ * .0008) * (1. - .55 * z / mw)) * smoothstep(mw + .002, mw - .001, z) * (1. - smoothstep(.04, .12, opn)));
      // The shadow under the lip, and a cleft.
      PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0, fem ? -.0800 : -.0785), vec2(fem ? .0095 : .0125, fem ? -.0790 : -.0770), fem ? .0018 : .0026, .0003)));
      if (!fem) PUT(line, smoothstep(aa, -aa, seg(vec2(vH.z, y), vec2(.0008, -.0960), vec2(.0, -.1080), .0006, .0014)) * (1. - far_));
      // Marks.
      if (has(4)) {
        // One long cut over the skull and through the brow, sewn up on a rolling deck.
        vec2 u = vec2(vH.z + .0010 * sin(y * 170.), y);
        float e = seg(u, vec2(.0140, .0940), vec2(.0370, .0190), .0012, .0042), st = 1e3;
        for (int i = 0; i < 4; i++) { vec2 c0 = mix(vec2(.0175, .0800), vec2(.0310, .0370), float(i) / 3.); st = min(st, seg(u, c0 - vec2(.0110, .0034), c0 + vec2(.0110, .0034), .0013 + far_ * .0008, .0009 + far_ * .0008)); }
        PUT(line, smoothstep(aa, -aa, e - .0014 - far_ * .0008));
        PUT(ramp(row, 1., 3.6) * vec3(1.06, .86, .82), smoothstep(aa, -aa, e));
        PUT(line, smoothstep(aa, -aa, st));
      }
      if (has(8)) { PUT(ramp(row, 17., 2.6), smoothstep(aa, -aa, abs(y + .003 + .1 * z) - .0135) * smoothstep(.074, .066, z) * (1. - inside)); }
      if (has(512)) {
        // Sticking plaster: a strip across the nose, and two crossed on the near cheek.
        vec2 s0 = vec2(vH.z, y + .0165 + .12 * vH.z); vec2 a1 = vec2((vH.z - vH.x) * .707 + .0110, y + .0400) + step(vH.z, .0) * 9.;
        vec2 u1 = vec2(a1.x * .80 + a1.y * .60, a1.y * .80 - a1.x * .60), u2 = vec2(a1.x * .60 - a1.y * .80, a1.y * .60 + a1.x * .80);
        #define STRIP(p, w, h) (length(max(abs(p) - vec2(w, h) + .0022, 0.)) - .0022)
        float e = min(STRIP(s0, .0230, .0056), min(STRIP(u1, .0190, .0050), STRIP(u2, .0190, .0050)));
        PUT(line, smoothstep(aa, -aa, e - .0016 - far_ * .0010));
        PUT(vec3(.90, .87, .78), smoothstep(aa, -aa, e));
        PUT(line, smoothstep(aa, -aa, abs(abs(s0.x) - .0100) - .0005) * step(abs(s0.y), .0050) * (1. - far_));
      }
      if (has(16)) for (int i = 0; i < 2; i++) { float o = float(i) * .0115; PUT(ramp(row, 17., 3.), smoothstep(aa, -aa, seg(vec2(z, y), vec2(.032, -.022 - o), vec2(.058, -.018 - o), .0030, .0018))); }
    }
    // The ear: a hook of black for the hollow, a line for the rim.
    vec2 er = vec2(vH.x + .0165, y + .001); er = vec2(er.x + er.y * .20, er.y - er.x * .20) / vec2(.0165, .0290);
    float ew = aa / .0165, el = length(er), eo = step(.070, z) * step(vH.x, .02);
    float hook = max(length(er - vec2(.10, -.10)) - .46, .40 - length(er - vec2(-.16, -.26)));
    PUT(line, eo * smoothstep(ew, -ew, hook));
    PUT(line, eo * smoothstep(ew, -ew, abs(el - .74) - .055 * (1. + er.y)) * step(-.35, er.y - er.x * .6) * (1. - far_));
  }
  // ---- the pen on hands and arms ----
  if (vT.y >= 21) {
    float sz = float(vT.z), side = sz < 127.5 ? 1. : -1.; sz = (sz - (side < 0. ? 128. : 0.)) / 50.;
    vec3 k = vec3(.010, .008, .013);
    float e = 1e3;
    if (vT.y == 21 || vT.y == 31) {
      vec3 h = vQ / (sz * 1.14); float w = max(.0007, px * .5 / sz);
      // Between the knuckles, running back and dying on the hand.
      float bk = smoothstep(.004, -.002, h.z * side);
      e = min(min(seg(h.xy, vec2(.0238, .0960), vec2(.0160, .0460), .0036, .0001), seg(h.xy, vec2(.0002, .0980), vec2(.0010, .0560), .0036, .0001)), seg(h.xy, vec2(-.0230, .0920), vec2(-.0130, .0360), .0034, .0001));
      e = min(e, seg(h.xy, vec2(.0400, .0500), vec2(.0220, .0160), .0026, .0001));
      // A hook of black behind each knuckle.
      float kx = (h.x + .0465) / .0235, ki = clamp(floor(kx), 0., 3.); vec2 kq = h.xy - vec2(ki * .0235 - .0348, .0740 + .0050 * step(.5, ki) + .0040 * step(1.5, ki) - .0050 * step(2.5, ki));
      e = min(e, max(abs(length(kq) - .0092) - .0015 * smoothstep(.010, -.008, kq.y), kq.y + .001));
      PUT(k, smoothstep(w, -w, e - px * .25 / sz) * bk * smoothstep(.0170, .0110, px));
      // Bandages: wound on the slant, each turn lying on the last.
      if (vT.y == 31) PUT(k, smoothstep(w, -w, abs(fract((h.y + h.x * .45) / .0190) - .5) * .0190 - .0006) * step(h.y, .074) * .8 * smoothstep(.0060, .0030, px));
    } else if (vT.y == 23) {
      // Breastbone, collarbones, the slab of the chest, and a ladder of belly.
      vec3 h = vQ / sz; float w = max(.0007, px * .5 / sz), more = px * .30 / sz; vec2 q = vec2(abs(h.z), h.y);
      e = seg(q, vec2(.0160, .1160), vec2(.0950, .1370), .0024, .0002);
      if (side > 0.) {
        e = min(e, seg(q, vec2(.0, .0800), vec2(.0, .0120), .0002, .0020));
        e = min(e, min(seg(q, vec2(.0060, .0060), vec2(.0560, -.0080), .0006, .0034), seg(q, vec2(.0560, -.0080), vec2(.1180, .0240), .0034, .0002)));
        e = min(e, seg(q, vec2(.0140, -.0520), vec2(.0800, -.1050), .0022, .0002));
        e = min(e, seg(q, vec2(.0, -.0520), vec2(.0, -.1900), .0018, .0008));
        for (int i = 0; i < 3; i++) { float y0 = -.0850 - .0360 * float(i); e = min(e, seg(q, vec2(.0030, y0), vec2(.0420, y0 + .0070), .0022, .0001)); }
      } else {
        e = min(e, seg(q, vec2(.0, -.0800), vec2(.0, -.1500), .0002, .0012));
        e = min(e, seg(q, vec2(.0550, -.1050), vec2(.0420, -.1850), .0014, .0001));
      }
      PUT(k, smoothstep(w, -w, e - more) * smoothstep(-.01, .02, h.x));
    } else if (vT.y == 24 || vT.y > 31) {
      // Cloth caught in the crook of an elbow: strokes that burst from it,
      // loaded at the fold and dry before they reach the seam.
      float lu = (float(vT.z) - (side < 0. ? 128. : 0.)) / 200.;
      vec2 q = vec2(abs(atan(-vQ.z * side, vQ.x)) * .066, vQ.y - lu);
      float w = max(.0008, px * .5), g = 1. + px * 110.;
      e = min(seg(q, vec2(.0060, .0060), vec2(.1000, .0340), .0052 * g, .0002), seg(q, vec2(.0040, -.0080), vec2(.1040, -.0240), .0060 * g, .0002));
      e = min(e, seg(q, vec2(.0100, .0200), vec2(.0800, .0820), .0044 * g, .0002));
      e = min(e, seg(q, vec2(.0100, -.0240), vec2(.0860, -.0800), .0046 * g, .0002));
      // Pulled round the point of the elbow, and dragged from the shoulder.
      e = min(e, seg(q, vec2(.1500, -.0420), vec2(.1980, .0120), .0002, .0034 * g));
      e = min(e, seg(q, vec2(.0560, -.2300), vec2(.1150, -.1150), .0036 * g, .0002));
      PUT(k, smoothstep(w, -w, e) * smoothstep(.0170, .0110, px));
      // Bands: two on the upper arm, or an officer's two at the cuff, on a
      // forearm that leaves the elbow at an angle.
      if (vT.y > 31) {
        float on = vT.y == 32 ? abs(vQ.y / lu - .52) - .085 : abs(dot(vQ.xy - vec2(0., lu), vec2(.8724, .4891)) / lu - .47) - .115;
        pt.z = max(pt.z, smoothstep(w, -w, (abs(on) - .050) * lu));
      }
    } else if (vT.y == 28) {
      // A trouser leg: dragged from the crotch and off the hip, burst from the
      // back of the knee, and dropped on the boot. Loaded brush, needle ends.
      float lu = (float(vT.z) - (side < 0. ? 128. : 0.)) / 200., a = atan(-vQ.z * side, vQ.x) * .085;
      float w = max(.0008, px * .5), g = 1. + px * 70., k0 = lu / .40; vec2 q = vec2(a, vQ.y / k0), u = vec2(abs(a), q.y);
      e = min(seg(q, vec2(-.1150, .0350), vec2(.0400, .1500), .0085 * g, .0003), seg(q, vec2(-.1200, .1000), vec2(.0050, .2550), .0075 * g, .0003));
      e = min(e, seg(q, vec2(.1500, .0700), vec2(.0850, .2150), .0060 * g, .0003));
      e = min(e, min(seg(u, vec2(.2250, .3750), vec2(.0850, .3080), .0090 * g, .0003), seg(u, vec2(.2300, .4080), vec2(.0600, .4020), .0085 * g, .0003)));
      e = min(e, seg(u, vec2(.2200, .4400), vec2(.0900, .5050), .0080 * g, .0003));
      e = min(e, seg(q, vec2(-.0500, .4450), vec2(.0480, .4380), .0004, .0042 * g));
      e = min(e, seg(q, vec2(-.0700, .5250), vec2(.0600, .5850), .0070 * g, .0003));
      e = min(e, seg(q, vec2(.1900, .5400), vec2(.0550, .6250), .0070 * g, .0003));
      PUT(k, smoothstep(w, -w, e) * smoothstep(.0200, .0130, px));
      // The outer seam and the mouth of a pocket, when there is room for them.
      e = min(abs(a - .1330) - .0007, max(abs(length(q - vec2(.0200, -.0500)) - .1150) - .0009, a - .1330));
      PUT(k, smoothstep(w, -w, e) * .85 * smoothstep(.0034, .0020, px));
    } else if (vT.y == 29) {
      // A boot: a cap over the toe, creases at the ankle, laces, lugs under it.
      vec3 h = vQ / sz; float w = max(.0008, px * .5 / sz), g = 1. + px * 90. / sz; vec2 q = h.xy;
      if (m == 13) e = max(.0022 * g - abs(fract(h.x / .0230) - .5) * .0230 + .0040, h.y + .0600) * step(.0, .5 - fract(h.x / .0230));
      else {
        e = abs(h.x - .0960 - .30 * (h.y + .030)) - .0016 * g;
        e = min(e, min(seg(q, vec2(.0420, .0120), vec2(-.0120, -.0020), .0052 * g, .0002), seg(q, vec2(.0380, .0400), vec2(-.0180, .0300), .0052 * g, .0002)));
        e = min(e, seg(q, vec2(-.0700, .0200), vec2(-.0200, .0080), .0040 * g, .0002));
        float lace = max(abs(fract((h.y - .30 * h.x) / .0240) - .5) * .0240 - .0030, abs(h.z) - .0200);
        if (h.x > .015 && h.y > -.018) e = min(e, lace);
        e = min(e, abs(h.y + .0440) - .0012 * g);
      }
      PUT(k, smoothstep(w, -w, e) * smoothstep(.0170, .0110, px));
    } else if (vT.y == 30) {
      // The body of a garment: pulled from the armpit, gathered at the waist.
      int id = vT.z / 32; float s0 = float(vT.z - id * 32) / 10.;
      vec3 h = vQ / s0; float w = max(.0008, px * .5 / s0), g = 1. + px * 80. / s0; vec2 q = vec2(abs(h.z), h.y);
      e = min(seg(q, vec2(.1550, .0550), vec2(.0600, .0050), .0080 * g, .0003), seg(q, vec2(.1600, .0150), vec2(.0850, -.0750), .0070 * g, .0003));
      e = min(e, seg(q, vec2(.1250, -.2050), vec2(.0800, -.0900), .0070 * g, .0003));
      e = min(e, seg(q, vec2(.0700, -.2150), vec2(.0450, -.1300), .0055 * g, .0003));
      PUT(k, smoothstep(w, -w, e) * smoothstep(.0170, .0110, px) * (m == 21 || id > 0 && m == 10 ? 0. : 1.));
      if (id > 0) {
        // The mark: on the back, small on the breast, or over the whole of a bib.
        bool bib = m != 8; float big = bib ? .84 : h.x < 0. ? (id == 1 ? 1.08 : id == 2 ? 1.55 : 1.22) : .36;
        vec2 b = vec2(h.z * (h.x < 0. ? uFront : -uFront), h.y) - (bib ? vec2(.0, id == 4 ? -.0820 : -.0300) : h.x < 0. ? vec2(.0, .0150) : vec2(h.z > 0. ? -uFront * .0900 : 9., .0550)); b /= big;
        float d = 1e3, w1 = w / big;
        if (id == 1) {
          // A castle: battlements, neck, tower, foot.
          float x = abs(b.x);
          d = max(max(x - .0620, abs(b.y - .0820) - .0240), -max(abs(abs(b.x) - .0270) - .0095, .0900 - b.y));
          d = min(d, max(x - .0420, abs(b.y - .0480) - .0120));
          d = min(d, max(x - mix(.0560, .0340, clamp((b.y + .0800) / .1200, 0., 1.)), abs(b.y + .0200) - .0600));
          d = min(d, max(x - .0740, abs(b.y + .0980) - .0170));
        } else if (id == 2) {
          // A moon going like the clappers.
          d = max(length(b - vec2(.0150, .0)) - .0640, .0560 - length(b - vec2(.0420, .0200)));
          for (int i = 0; i < 3; i++) { float y = float(i) * .0300 - .0300; d = min(d, seg(b, vec2(-.0560, y), vec2(-.1150 + abs(y) * .6, y), .0075, .0010)); }
        } else if (id == 3) {
          // The Undertow: a ring, a wave, and an arrow that goes down.
          float l = length(b);
          d = abs(l - .0780) - .0090;
          d = min(d, max(abs(b.y - .0220 - .0140 * sin(b.x * 62.)) - .0085, l - .0780));
          d = min(d, max(abs(b.x) - .0110, abs(b.y - .0050) - .0400));
          d = min(d, max(abs(b.x) - (b.y + .0720) * .9, b.y + .0300));
        } else {
          // What is left of a haddock: skull, spine, ribs and tail.
          float x = abs(b.x);
          d = max(max(x * .92 + (b.y - .1420) * .55, .0640 - b.y), x - .0420);
          d = max(d, .0088 - length(b - vec2(.0150, .0900)));
          d = max(d, .0024 - seg(b, vec2(.0, .1420), vec2(-.0140, .1000), .0, .0));
          d = min(d, seg(b, vec2(.0, .0800), vec2(.0, -.1150), .0062, .0040));
          for (int i = 0; i < 4; i++) { float y = .0420 - .0330 * float(i); d = min(d, seg(vec2(x, b.y), vec2(.0, y), vec2(.0560 - .0085 * float(i), y - .0220), .0062, .0022)); }
          d = min(d, max(x + (.0980 + b.y) * 1.1, -.1280 - .5 * x - b.y));
        }
        float on = smoothstep(w1, -w1, d) * step(.030, abs(h.x));
        if (m == 21) { PUT(k, on); } else pt.z = max(pt.z, on);
      }
    } else if (vT.y == 25) {
      // The gut: two that sag, a navel like a thumbprint, and what the belt does.
      vec3 h = vQ / sz; float w = max(.0007, px * .5 / sz), more = px * .30 / sz; vec2 q = vec2(abs(h.z), h.y);
      if (side < 0.) {
        // A ship's load line. Fresh water, salt water, lunch.
        vec2 b = vec2(h.z, h.y + .1150); float ld = min(abs(length(b) - .0520) - .0075, max(abs(b.x) - .0880, abs(b.y) - .0075));
        PUT(ramp(row, 22., 2.4), smoothstep(w, -w, ld) * smoothstep(-.01, .02, h.x));
      }
      e = min(seg(q, vec2(.0120, -.0020), vec2(.0660, -.0240), .0006, .0050), seg(q, vec2(.0660, -.0240), vec2(.1300, .0220), .0050, .0002));
      e = min(e, seg(q, vec2(.0, .0760), vec2(.0, .0080), .0002, .0018));
      e = min(e, seg(q, vec2(.0160, .1160), vec2(.0950, .1370), .0024, .0002));
      float nv = max(length((q - vec2(.0, -.2050)) * vec2(1., .72)) - .0110, -(length((q - vec2(.0, -.2130)) * vec2(1., .8)) - .0062));
      e = min(e, nv);
      e = min(e, seg(q, vec2(.0060, -.1880), vec2(.0260, -.1830), .0020, .0002));
      e = min(e, seg(q, vec2(.1900, -.0620), vec2(.1180, -.0800), .0040, .0002));
      e = min(e, seg(q, vec2(.1980, -.1180), vec2(.1300, -.1420), .0044, .0002));
      e = min(e, seg(q, vec2(.0900, -.3000), vec2(.0300, -.2780), .0030, .0002));
      float front = smoothstep(-.01, .02, h.x);
      PUT(k, smoothstep(w, -w, e - more) * front);
      // Hair on the chest and down to the belt, in ticks.
      vec2 c = vec2(h.z, h.y) * vec2(150., 78.), id = floor(c), gg = fract(c) - .5;
      float rug = max(smoothstep(.066, .030, q.x + .5 * abs(h.y - .050)), smoothstep(.016, .004, q.x) * smoothstep(-.180, -.150, h.y) * step(h.y, .0));
      PUT(k, step(.38, hash(id)) * smoothstep(.17, .06, abs(gg.x + gg.y * (hash(id + 3.) - .5) * .9)) * step(abs(gg.y), .38) * rug * front * smoothstep(.0060, .0030, px / sz));
    } else if (vT.y == 26) {
      // A shark's grin in house paint, from hinge to hinge.
      vec3 h = vQ / sz; float w = max(.0006, px * .6 / sz), z = abs(h.z), t = clamp(z / .1040, 0., 1.);
      float mid = -.0760 + .0330 * t * t, half_ = .0300 * sqrt(max(0., 1. - t * t)), fr = smoothstep(-.030, -.010, h.x);
      float gape = max(abs(h.y - mid) - half_, z - .1040);
      PUT(ramp(row, 2., 3.2), smoothstep(w, -w, gape - .0085) * fr);
      PUT(k, smoothstep(w, -w, gape) * fr);
      // Teeth: big ones in the middle, set in from the lip.
      float n0 = z / (.0250 - .0060 * t), id = floor(n0 + .5), tri = abs(n0 - id) * 2., bite_ = half_ * .96;
      float up = (mid + half_ - h.y) - bite_ * (1. - tri), n1 = floor(n0), tri2 = abs(n0 - n1 - .5) * 2.;
      float dn = (h.y - mid + half_) - bite_ * (1. - tri2);
      float th = smoothstep(w, -w, min(up, dn)) * smoothstep(w, -w, gape + .0010) * step(gape, 0.);
      PUT(vec3(.90, .87, .78), th * fr);
      // Runs of paint, and the scars of old sparks.
      float run = min(seg(vec2(h.z, h.y), vec2(.0420, -.1080), vec2(.0420, -.1300), .0026, .0034), seg(vec2(h.z, h.y), vec2(-.0300, -.1100), vec2(-.0300, -.1220), .0024, .0030));
      PUT(ramp(row, 2., 3.2), smoothstep(w, -w, run) * fr);
    } else {
      // Unrolled: once round is six; the front of the arm is nought.
      vec3 h = vQ / sz; float w = max(.0008, px * .5 / sz), a = atan(-h.z * side, h.x) * .045;
      vec2 q = vec2(a + fract(sz * 7.3) * .014 - .007, h.y);
      // Where the shoulder ends in a point, and biceps parts from triceps.
      float g = 1. + px * 170. / sz;            // small on the page: a fatter brush, the same needle ends
      e = min(seg(q, vec2(.0340, .0660), vec2(.0650, .1420), .0002 * g, .0038 * g), seg(q, vec2(.1040, .1000), vec2(.0800, .1420), .0002 * g, .0024 * g));
      e = min(e, seg(q, vec2(.0830, .1640), vec2(.0880, .2500), .0030 * g, .0002 * g));
      // The long muscle of the forearm, and the cords at the wrist.
      if (vT.y != 27) e = min(e, min(seg(q, vec2(.0640, .3000), vec2(.0480, .4100), .0034 * g, .0002 * g), seg(q, vec2(.0920, .3050), vec2(.0800, .4250), .0026 * g, .0002 * g)));
      PUT(k, smoothstep(w, -w, e) * smoothstep(.0170, .0110, px));
      if (vT.y == 27) {
        // The anchor every deckhand gets in his first port: flat on the outside
        // of the forearm, which leaves the elbow at an angle.
        float ga = 1. + px * 120. / sz; vec2 b = h.xy - vec2(.0, .3050), u = vec2(dot(b, vec2(-.4891, .8724)), dot(b, vec2(.8724, .4891)) - .1080) * .82;
        float an = min(seg(u, vec2(.0, -.0300), vec2(.0, .0360), .0038 * ga, .0046 * ga), seg(u, vec2(-.0150, -.0160), vec2(.0150, -.0160), .0032 * ga, .0032 * ga));
        an = min(an, abs(length(u - vec2(.0, -.0400)) - .0085) - .0026 * ga);
        an = min(an, max(abs(length(u - vec2(.0, .0060)) - .0300) - .0040 * ga, .0140 - u.y));
        an = min(an, min(seg(u, vec2(-.0300, .0140), vec2(-.0215, .0190), .0064 * ga, .0010), seg(u, vec2(.0300, .0140), vec2(.0215, .0190), .0064 * ga, .0010)));
        PUT(ramp(row, 22., 2.4), smoothstep(w, -w, an) * .92 * step(h.z * side, -.010));
      }
    }
  }
  if (m == SKIN && pt.z < 0.) { PUT(ramp(row, 22., 2.4), -pt.z * .82); }

  // ---- ink and wash ----
  // Two flats of colour and black, no more. Where the black falls is decided
  // by the big form, not by its wrinkles, so it stays a few large shapes; its
  // edge is drawn out into the light with a brush.
  bool flesh = m == SKIN || m == FACE, mane = m == HAIR || m == BEARD, hard = m == METAL;
  vec3 f = normalize(vF);
  float mpp = uPx * length(uEye - vW);           // metres to a pixel
  // People carry their own light, as they do in a comic: high, in front of
  // them, whatever the street lamps say.
  vec3 kd = normalize(vec3(uFront * .74, .60, .34) + uKeyDir * vec3(.12, .10, .10));
  vec3 local = ramp(row, mat, 3.);
  float dark = 1. - smoothstep(.012, .060, lum(local));
  float edge = clamp(crease * 1.5 - .22, 0., 1.), fold = clamp(-crease * 1.35 - .12, 0., 1.);
  float sh = smoothstep(.35, .65, shadowFlat(vW, normalize(vN)));
  // Light that only grazes cloth breaks up into pixels: call it shade.
  float gz = dot(normalize(vN), uKeyDir) - .07 + (noise3(vQ * 46.) - .5) * .06, ga_ = clamp(fwidth(gz), .001, .05);
  sh *= smoothstep(-ga_, ga_, gz);
  float base = dot(f, kd);
  bool girl = m == FACE && has(1);
  float L = mix(base, dot(n, kd), girl ? .30 : m == FACE ? .75 : flesh ? .26 : hard ? .8 : .18);
  // Pale hair is drawn in line; only dark hair is spotted black.
  float pale = smoothstep(.18, .45, lum(local));
  L += (mane ? mix(-.26, .10, pale) : m == FACE ? (girl ? .22 : .12) : flesh ? -.10 : hard ? .05 : mix(-.13, .02, dark));
  L -= (1. - smoothstep(.05, .50, open)) * (m == FACE ? .40 : .52);
  L += edge * .10 - fold * .50;
  L -= (1. - sh) * (m == FACE ? .0 : .30);
  // The skirts of a coat hang behind the light; they stay in colour, and the
  // black goes to the pleats.
  float skirt = float(vT.y == 20);
  L += .24 * skirt + (m == 19 ? .12 : 0.);
  // The far arm and the far leg go into the dark: one big shape, and the near
  // side reads.
  L -= .50 * smoothstep(-.01, -.17, vW.z - uAt.z) * smoothstep(-.10, -.22, vH.y);

  // The brush. Strokes follow the hair, or run round the limb; they keep their
  // width on the page at any distance, and end like needles.
  float ang = atan(vQ.z, vQ.x) * .10;
  vec2 q = mane ? vec2(vQ.y, ang) : vec2(ang, vQ.y);
  float y = q.y + q.x * .16 + (noise(q * 23.) - .5) * .016;
  float lv = log2(max(20. * mpp, 1e-5) / .012), l0 = floor(lv), w0 = .012 * exp2(l0);
  float st = mix(abs(fract(y / w0) - .5), abs(fract(y / (2. * w0)) - .5), smoothstep(.3, .7, lv - l0)) * 2.;
  st = pow(st, 5.);
  float env = smoothstep(.45, .62, noise(vec2(y / (w0 * 5.), 2.7))) * (.35 + .65 * noise(vec2(y / w0 * 1.1, 9.)));
  float gr = max(length(vec2(dFdx(base), dFdy(base))), 1e-4);
  float len = hard ? 0. : min(.80, (m == FACE ? 10. : mane ? 34. : 60.) * gr) * env * (1. - .7 * skirt) * (vT.y < 21 ? 1. : flesh ? .7 : .4);
  float aa = clamp(fwidth(L) * .75, .0015, .10), Lk = L - len * st, ab_ = clamp(fwidth(Lk) * .75, .006, .30);
  float black = 1. - smoothstep(-ab_, ab_, Lk);
  // Seams, straps and hems get a line of their own, thinner in the light.
  float lw = mix(1.55, .75, smoothstep(0., .5, L));
  float seam = 1. - smoothstep(lw - .6, lw + .6, vM.z / max(mpp, 1e-5));
  // The edge between the two flats is brushed as well, or it would show the
  // corners of the net it is measured on.
  float Lq = L - .20 * len * st;
  float lit = smoothstep(-aa, aa, Lq - (flesh ? .34 : mix(.40, .24, pale))) * mix(.0, 1., sh);

  if (mane) {
    float k = ang / .0125 + (noise(vec2(vQ.y * 9., floor(ang / .0125) * 3.1)) - .5) * 1.1, id = floor(k);
    float run = smoothstep(.38, .62, noise(vec2(vQ.y * 13. + id * 5.3, id * 1.7))) * step(.42, hash(vec2(id, 7.)));
    float w = .055 * run + mpp * .28 / .0125;
    seam = max(seam, smoothstep(w + .5 * mpp / .0125, w - .5 * mpp / .0125, abs(fract(k) - .5)) * run * step(.02, run) * smoothstep(.0100, .0050, mpp));
  }
  // Pigment.
  float wash = (noise3(vQ * 7. + 3.) - .5) * .12;
  float tone = mix(1.95, 3.15, lit) + shift * .7 + wash + edge * .25;
  vec3 alb = ramp(row, mat, tone);
  if (pt.z > 0.) {
    float mate = m == 6 ? 7. : m == 8 ? 9. : m == 10 ? 11. : mat;
    alb = mix(alb, ramp(row, mate, tone), pt.z);
  }
  // Shadows of skin go to blood; all others lean to the night. Black cloth is
  // a deep blue in the light, or it would be a hole in the page.
  if (flesh) alb *= mix(vec3(1.10, .76, .66), vec3(1.), lit);
  else alb *= mix(vec3(.82, .84, 1.14), vec3(1.), lit);
  alb += dark * vec3(.010, .012, .026) * (.6 + lit);
  alb = mix(alb, over, ink);
  vec3 amb = mix(uGround, uSky, .62), key = mix(uKey, vec3(lum(uKey)), .45);
  vec3 lightc = amb * .52 + key * .90;
  if (uTone > 0.) lightc = mix(vec3(1.), lightc / max(lum(lightc), .02), .30) * uTone;
  vec3 c = alb * lightc;

  // Lamps lay a second colour over the flats and cut into the black.
  vec3 lampc = vec3(0.);
  for (int i = 0; i < uN; i++) {
    vec3 l = uL[i].xyz - vW; float d = length(l); l /= d;
    float a = 1. - d / uL[i].w; if (a <= 0.) continue;
    lampc += uC[i].rgb * mix(.10, .55, step(.42, a)) * step(.12, a) * smoothstep(.20, .26, dot(mix(f, n, .35), l));
  }
  float bite = smoothstep(.20, .34, lum(lampc));
  c = mix(c, c * .55 + alb * lampc * (lum(lightc) / max(lum(lampc), .05)) * .75, .65 * bite);

  // Gloss, as shapes rather than sheen.
  vec3 h = normalize(kd + v);
  float nh = max(0., dot(n, h));
  if (mane) {
    // Black, with a few locks picked out.
    float band = 1. - abs(dot(f, normalize(v + vec3(0., .85, .15))) - .90) / .13;
    // Light on hair runs with the comb: a row of strokes, not a patch.
    float comb_ = noise(vec2(ang / .0042, vQ.y * 6.)) * .65 + noise(vec2(ang / .0110, vQ.y * 4. + 7.)) * .35;
    band = smoothstep(.46, .54, clamp(band, 0., 1.) * (.25 + 1.15 * comb_)) * (m == BEARD ? pale : 1.);
    c = mix(c, ramp(row, mat, 4.4) * lightc, band * .85);
    black = min(black, 1. - band * step(-.45, L));
  } else if (hard) {
    vec3 np = normalize(mix(n, f, .95)), r = reflect(-v, np);   // plate, not foil
    nh = max(0., dot(np, h));
    float ab = clamp(fwidth(r.y), .01, .2);
    float e = smoothstep(.02 - ab, .02 + ab, r.y) * smoothstep(.36 + ab, .36 - ab, r.y) + smoothstep(.62 - ab, .62 + ab, r.y);
    c = mix(ramp(row, mat, 2.2) * lightc, ramp(row, mat, 4.6) * lightc * 1.1, e);
    black = max(black, smoothstep(-.22 - ab, -.22 + ab, r.y) * smoothstep(ab, -ab, r.y));
    c = mix(c, vec3(.95) * lightc, smoothstep(.60, .66, pow(nh, 40.)));
  } else {
    float s = max(shine, uWet * .30), g = pow(max(0., dot(f, h)), mix(22., 60., s)), ag = clamp(fwidth(g), .01, .3);
    g = smoothstep(.62 - ag, .62 + ag, g) * step(.34, s) * step(.0, L);
    c = mix(c, (alb * .5 + .5) * lightc, g * min(1., s * .9) * (1. - ink) * (flesh ? 0. : 1.));
    c += uKey * gloss * smoothstep(.4, .5, pow(nh, 24.)) * .5;
  }

  // Black, then the light behind them cut out of it: a sliver of even width,
  // on the outside of the big form only.
  // Ink is black or it is not there: a grey crease looks like dirt.
  float fk = fold * (m == FACE ? .72 : mane ? 0. : vT.y > 27 ? .7 : 1.), af = clamp(fwidth(fk) * .7, .01, .25);
  float line = smoothstep(.47 - af, .47 + af, fk);
  black = max(max(black * (1. - bite), line), seam * (m == EYE ? 0. : 1.));
  if (m == FACE) black *= (1. - ink) * (1. - calm);
  // On the side away from the light the form comes back as one flat of colour,
  // cut hard: black lies between two lights, and no body sinks into the night.
  float bk = dot(normalize(vN), normalize(vec3(-uFront * .92, .22, .05))), ba = clamp(fwidth(bk), .01, .2);
  float back_ = smoothstep(.72 - ba, .72 + ba, bk) * (m == FACE || mane || hard ? 0. : 1.) * step(.35, open);
  vec3 far2 = ramp(row, mat, 1.7) * mix(vec3(1.), uRim / max(lum(uRim), .02), .45) * lum(lightc) * .85;
  c = mix(c, vec3(.0060, .0052, .0090), black);
  c = mix(c, far2, black * back_ * (1. - line) * (1. - seam));
  float nv = max(0., dot(f, v)), nv2 = nv * nv;
  float off = nv2 / max(fwidth(nv2), 1e-4);          // pixels in from the outline
  float heat = clamp(uGlow.a, 0., 1.);
  float wide = 6. * clamp(.0042 / mpp, .7, 3.);
  float rim = smoothstep(wide + .7, wide - .7, off) * smoothstep(.34, .16, fwidth(nv2)) * smoothstep(.05, .25, dot(f, vec3(-uFront * .90, .36, -.22)));
  rim *= smoothstep(.20, .50, heat) * smoothstep(.12, .30, open) * (m == EYE ? 0. : 1.);
  c = mix(c, uGlow.rgb, rim);
  if (m == GLOWM) c = ramp(row, mat, 3.) * (1. + glow * 1.4) + vec3(.9) * smoothstep(.80, .90, dot(n, h));
  else if (glow > 0.) c += ramp(row, mat, 4.) * glow * 2.2;
  c += uFlash * alb * vec3(.7, .8, 1.) * .8;
  c = fog(c, vW);
  c = mix(c, uTint.rgb * mix(.012, 1., 1. - black), uTint.a);
  oC = vec4(c, 1.);
}
