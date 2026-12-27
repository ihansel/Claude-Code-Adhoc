uniform float uTone;
in vec3 vW, vN, vQ, vH, vM, vF;
in float vJ;            // how far the jaw has carried this point, on the face map
flat in ivec3 vT;
uniform vec4 uAt;
uniform float uUnit;    // metres to a unit of the page, a metre away; 0 in a portrait
uniform float uPalRow, uFade, uWet, uFront, uPx, uDusk, uFrieze;   // uFrieze: how far they are part of the crowd rather than of the fight; uFront: which way the body looks
uniform vec4 uTint;     // hit flash or status: colour, amount
uniform float uPool;    // under this height they are under water
uniform vec4 uGlow;     // aura: colour, amount
uniform vec4 uMood;     // eyes shut, mouth open, anger, and mirth (below zero: pain)
uniform vec4 uHead;     // w: size of the head, 0 for a thing, below it for a thing that is a warning and stays lit
uniform vec4 uGaze;     // look z, look y, stubble, features (bits)
uniform float uOurs;    // one of the heroes, or something they hold
uniform float uHurt;    // what a beating has left: a bit for each of look::MARKS
uniform vec4 uCast;     // how wide the eyes open, their slant, weight of brow, width of mouth
layout(location=0) out vec4 oC;

const int SKIN = 1, LIP = 2, HAIR = 3, EYE = 4, PUPIL = 5, BEARD = 18, METAL = 16, GLOWM = 20, INKM = 22, FACE = 24;
bool has(int b) { return (int(uGaze.w + .5) & b) != 0; }
float seg(vec2 p, vec2 a, vec2 b, float r0, float r1) {
  vec2 d = b - a; float t = clamp(dot(p - a, d) / dot(d, d), 0., 1.);
  return length(p - a - d * t) - mix(r0, r1, t);
}
// Marks of a beating go on last, over cloth, skin and ink alike.
#define LAY(c, k) { float kk = clamp(k, 0., 1.); mk = vec4(mk.a > 0. ? mix(mk.rgb, c, kk) : c, max(mk.a, kk)); }
#define STRIP(p, w, h) (length(max(abs(p) - vec2(w, h) + .0022, 0.)) - .0022)
#define PUT(c, k) { float kk = clamp(k, 0., 1.); over = mix(over * (1. - kk), c, kk); ink = max(ink, kk); }
void main() {
  if (vW.y < uPool) discard;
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
  float gloss = 0., calm = 0., hotEye = 0.;             // calm: where only the pen may put black
  int hurt = int(uHurt + .5); vec4 mk = vec4(0.);
  if (m == FACE) {
    // ---- the face, drawn on the head's own map ----
    float aa = max(.0009, fwidth(vH.y) * .8), front = step(.040, vH.x);
    float sd = sign(vH.z), z = abs(vH.z), y = vH.y;
    float shut = uMood.x, opn = uMood.y, mad = uMood.z;
    // Pain is a face with the eyes screwed up and no fight in it.
    float mirth = max(uMood.w, 0.), pain = max(-uMood.w, shut * opn * (1. - mad) * step(mirth, .05));
    shut = max(shut, smoothstep(.3, .8, mirth));
    shut = mix(shut, sd < 0. ? .0 : 1., smoothstep(.3, .7, pain));   // one eye keeps looking
    if ((hurt & 4) != 0 && sd > 0.) shut = max(shut, .52);
    bool fem = has(1);
    int laid = (int(uGaze.w + .5) >> 17) & 15; // how the blacks lie: see Look::blacks
    bool doll = fem && laid != 3 && laid < 12;   // made up: lashes, liner, a painted mouth
    vec3 line = vec3(.010, .008, .013), pale_ = vec3(.90, .90, .88);
    bool old = has(32);
    float far_ = smoothstep(.0012, .0040, aa);     // small on screen: fewer, bolder marks
    vec2 q2 = vec2(z, y), sp = vec2(vH.x, y);
    // The hair of a dry brush, for the edge of a big black.
    float dry = pow(abs(fract(y / .0066 + .3 * noise(vec2(y * 300., 2.))) - .5) * 2., 3.) * noise(vec2(y * 95., 5.));
    // Drink and weather, as a flat of red.
    if (has(1024)) shift -= .85 * max(smoothstep(.0195 + aa, .0195 - aa, length(q2 - vec2(0., -.0215))) * front, smoothstep(aa, -aa, length((sp - vec2(.036, -.026)) * vec2(.70, 1.)) - .0180 - .003 * dry) * step(.030, z));
    // Stubble is ticks of the pen, and a cooler flat under them.
    if (uGaze.z > 0.) {
      float b = smoothstep(-.016, -.040, y + .10 * max(0., .03 - vH.x)) * smoothstep(-.05, .0, vH.x + .02);
      b = max(b, smoothstep(.0, .010, .030 - z) * smoothstep(.010, .003, abs(y + .044)) * front);
      if (laid == 2) {
        // Shaved this morning; you would not know. The whole muzzle goes slate,
        // up to a line from the ear lobe to the nose.
        float up_ = mix(-.0400, -.0180, smoothstep(.060, -.010, vH.x)) + .0040 * sin(vH.x * 60.);
        b = max(smoothstep(aa, -aa, y - up_ + .004 * dry) * step(.018, z), smoothstep(aa, -aa, y + .0415) * step(z, .0185));
        PUT(mix(ramp(row, 1., .9), vec3(.040, .050, .080), .80) * mix(.12, .62, smoothstep(.30, .36, dot(normalize(vF), normalize(vec3(uFront * .74, .60, .34))))), b * .92);
      } else shift -= b * uGaze.z * .85;
      vec2 c = vec2(atan(vH.z, vH.x) * .07, y) * vec2(330., 210.), id = floor(c), g = fract(c) - .5;
      float tick = step(.42, hash(id)) * smoothstep(.16, .05, abs(g.x + g.y * .4)) * step(abs(g.y), .36);
      PUT(line, tick * b * .75 * smoothstep(.0022, .0010, aa));
    }
    // ---- the blacks: one way of laying them for each face ----
    float bk_ = 1e3;                               // below zero is ink
    if (laid == 1 || laid == 10) {
      // Half of him: everything past the ridge of the nose, but for a
      // splinter of light under the far eye.
      float s0 = -vH.z, c = y > .016 ? .0060 + .10 * (y - .016) : y > -.034 ? .0030 : y > -.052 ? .0120 : .0070 + .06 * (y + .08);
      bk_ = c - s0 + .007 * dry;
      vec2 u = vec2(s0, y);
      float tri = max(max(-.0120 - .10 * (s0 - .02) - y, y + .0400 - .55 * (s0 - .024)), .0160 - s0);
      tri = max(max(y + .0125, .0165 - s0), dot(u - vec2(.0520, -.0130), vec2(.62, -.785)));
      bk_ = max(bk_, -tri);
    } else if (laid == 3) {
      // Shards: he is cut out of black with a hatchet.
      bk_ = max(max(dot(sp - vec2(-.012, -.006), vec2(.29, .957)), dot(sp - vec2(.066, -.050), vec2(.22, -.975)) - .0125), dot(sp - vec2(.010, -.052), vec2(-.92, -.39)) - .002);
      bk_ = max(bk_, .028 - z) + .002 * dry;
      bk_ = min(bk_, max(max(dot(sp - vec2(.052, .020), vec2(.25, -.97)), dot(sp - vec2(.052, .020), vec2(-.42, .91)) - .010), .040 - z));
      bk_ = min(bk_, seg(q2, vec2(.0085, .0170), vec2(.0030, .0560), .0052, .0002));
    } else if (laid == 4 || laid == 13) {
      // Weather: crow's feet, bags, and a furrow for every winter.
      for (int i = 0; i < 4; i++) { float k = float(i), a = .62 - .42 * k; bk_ = min(bk_, seg(sp, vec2(.046, .0010 - .0022 * k), vec2(.046 - .040 * cos(a), .0010 - .0022 * k + .034 * sin(a)), .0021, .0002)); }
      bk_ = max(bk_, .044 - z);
      // One short stroke a side: a whole ring of it is a pair of spectacles.
      { vec2 u = (q2 - vec2(.0330, .0050)) * vec2(.80, 1.); float t_ = clamp(u.x / .0125, -1., 1.); bk_ = min(bk_, max(abs(length(u) - .0215) - .0015 * (1. - t_ * t_), max(u.y, abs(u.x) - .0125))); }
      for (int i = 0; i < 3; i++) { float k = float(i); bk_ = min(bk_, max(seg(sp, vec2(.034 - .013 * k, -.0220 - .003 * k), vec2(.042 - .013 * k, -.0560 - .002 * k), .0024, .0002), .028 - z)); }
      if (laid == 13) {
        // And she has not eaten since Tuesday: the cheek is a hole.
        float c_ = seg(sp, vec2(.000, -.0240), vec2(.0440, -.0640), .0098, .0004) + .0030 * dry;
        bk_ = min(bk_, max(c_, .026 - z));
      }
    } else if (laid == 12) {
      // A cut of ink under the cheekbone, down to the corner of the jaw, and
      // the brow throws one of its own. On the far side it takes the lot.
      float c_ = max(max(dot(sp - vec2(-.004, -.0240), vec2(.345, .939)), dot(sp - vec2(.0500, -.0430), vec2(.62, -.785)) - .0010), dot(sp - vec2(-.010, -.0400), vec2(-.90, .43)) - .0140);
      bk_ = max(c_ + .0045 * dry, .034 - z);
      bk_ = min(bk_, max(max(.0530 - .10 * (y + .03) - z, y - .0100), step(.0, vH.z)) + .0040 * dry);
      bk_ = min(bk_, seg(q2, vec2(.0100, .0135), vec2(.0480, .0165), .0036, .0008));
    } else if (laid == 5) {
      // Soot round the eyes, run by the rain.
      vec2 u = q2 - vec2(.0350, .0020);
      bk_ = length(u * vec2(.78, 1.)) - .0190;
      bk_ = min(bk_, min(seg(u, vec2(-.0040, -.0080), vec2(-.0060, -.0520), .0100, .0004), seg(u, vec2(.0110, -.0060), vec2(.0140, -.0360), .0074, .0004)));
      bk_ = min(bk_, seg(u, vec2(.0, .0090), vec2(.0020, .0500), .0100, .0004));
    } else if (laid == 7) {
      // The brim: night down to the cheekbones, and two eyes in it.
      bk_ = -.0125 - .10 * z + .0045 * sin(z * 150. + 1.) + .008 * dry * step(.012, z) + .016 * smoothstep(.0135, .0070, z) - y;
    } else if (laid == 8) {
      // Nothing but night, and what juts out of it: see `lay` below.
      bk_ = min(length((q2 - vec2(.0360, -.0010)) * vec2(.78, 1.)) - .0200, max(dot(sp - vec2(-.010, -.018), vec2(.40, .917)), .026 - z));
    } else if (laid == 11) {
      // A lamp at his belt, and he looks over it: night down to the eyes, and
      // what is under them is lit by `lay` below, where it looks down.
      bk_ = min(-.0080 - .62 * max(z - .012, 0.) + .0060 * dry * step(.012, z) + .010 * smoothstep(.0125, .0060, z) - y, .0560 + .0040 * dry - z);
    } else if (laid == 9) {
      // The fringe is cut with a ruler, and so is its shadow.
      bk_ = .0068 - y;
    }
    if (laid > 0) PUT(line, smoothstep(aa, -aa, bk_));
    // A black eye: the near one, where it can be seen, swollen half shut.
    if ((hurt & 4) != 0) {
      float e = length((vec2(vH.z, y) - vec2(.0350, -.0050)) * vec2(.78, 1.)) - .0215 - .0035 * dry - .0020 * far_;
      PUT(line, smoothstep(aa, -aa, e) * front); PUT(vec3(.115, .018, .085), smoothstep(aa, -aa, e + .0050) * front * (1. - far_));
    }
    // The hollow of the cheek: one slash under the bone, and strokes off it.
    if (has(256)) {
      // Round cheeks: a jowl that hangs beside the mouth, and a fold under it.
      float t = clamp((-.018 - y) / .066, 0., 1.);
      PUT(line, smoothstep(aa, -aa, abs(z - .0300 - .0290 * sin(t * 2.5)) - .0024 * sin(t * PI)) * step(.001, t) * step(t, .999));
      PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0420, -.0900), vec2(.0120, -.1000), .0030, .0002)));
    } else if (!fem && laid < 2 && !old) {
      // A hard young face: the bone catches the light, two strokes beneath.
      for (int i = 0; i < 3; i++) { float k = float(i); PUT(line, smoothstep(aa, -aa, seg(sp, vec2(.012 + .011 * k, -.0330 - .0030 * k), vec2(.026 + .011 * k, -.0540 + .0010 * k), .0021 - .0004 * k, .0001)) * step(.028, z)); }
    } else if (!fem && laid < 2) {
      float sl = seg(sp, vec2(.000, -.024), vec2(.052, -.052), .0044, .0002);
      for (int i = 1; i < 3; i++) { float k = float(i); sl = min(sl, seg(sp, vec2(.002 + .010 * k, -.0290 - .0052 * k), vec2(.020 + .010 * k, -.0480 - .0040 * k), .0016, .0001)); }
      PUT(line, smoothstep(aa, -aa, sl + (has(128) ? .0 : .0016)) * step(.028, z));
    } else if (fem && laid != 1) {
      PUT(line, smoothstep(aa, -aa, seg(sp, vec2(.002, -.030), vec2(.034, -.046), .0014, .0001)) * step(.030, z) * .7 * (1. - far_));
    }
    // A woman's face is drawn, not lit: no black but the pen's between the
    // cheekbones, or every bump of the sculpt turns into dirt.
    if (fem) calm = front * smoothstep(.060, .050, z + .25 * max(0., -.05 - y)) * smoothstep(-.094, -.086, y) * smoothstep(.040, .030, y);
    // Beside a man's nose the pen has said it all already.
    else calm = front * smoothstep(.030, .024, z) * smoothstep(-.058, -.050, y) * smoothstep(.012, .004, y);
    if (laid > 1 && !fem) calm = max(calm, front * smoothstep(-.010, -.016, y) * smoothstep(-.090, -.080, y) * .9);
    if (front > 0.) {
      vec2 p = vec2(z - .0350, y - .0015);
      p.y -= p.x * ((fem ? .20 : .16) + uCast.y);  // a lift at the outer corner
      float hw = doll ? .0195 : fem ? .0178 : .0165, up = (doll ? .0108 : fem ? .0084 : .0056 + .0020 * (1. - mad)) * (1. - shut), lo = (fem ? .0050 : .0040) * (1. - shut * .9);
      up *= uCast.x; lo *= mix(1., uCast.x, .6);
      // Laughter pushes the lower lid up; pain opens the other eye wide.
      lo *= 1. - 1.5 * mirth; up *= 1. + .35 * pain * step(sd, 0.) - .25 * mirth;
      up = max(up, far_ * (doll ? .0100 : fem ? .0084 : .0062) * (1. - shut));
      float t = p.x / hw, arch = sqrt(max(0., 1. - t * t));
      float top = up * pow(arch, .7), bot = -lo * arch;
      bool sunk = laid == 5 || laid > 6;       // the eye is in the dark already
      // Anger comes down on the inner corner. Without a brow to say it the lid
      // has to say it alone.
      top -= mad * (sunk && laid != 9 ? .0100 : .0040) * clamp(-t * .8 + .3, 0., 1.);
      if (has(2048)) top = min(top, up * .52 + .0012 * t);   // a heavy lid
      // Brow and socket are one black shape, cut by the light on the lid.
      float a = mad * (fem ? .0035 : .0070), h0 = (fem ? .0190 : .0145) - a + pain * .0090 + mirth * .0050, h1 = (fem ? .0300 : .0232) + mad * .0020 - pain * .0050 + mirth * .0060;
      float bz = z - .0075, bt = bz / (fem ? .050 : .053), by = mix(h0, h1, smoothstep(0., .72, bt)) - smoothstep(.70, 1., bt) * .0110 + mirth * .0040 * sin(clamp(bt, 0., 1.) * PI);
      float bw = (fem ? .0034 : .0056) * (1. - .75 * smoothstep(.35, 1., bt)) + far_ * .0012;
      bw *= uCast.z;
      if (!fem) {
        float wedge = smoothstep(-aa, aa, by + bw - y) * smoothstep(-aa, aa, p.y - top + .0004) * step(0., bt) * smoothstep(1.02, .92, bt);
        // Light catches the lid towards the temple.
        float lid = smoothstep(.45, .75, bt) * smoothstep(-aa, aa, by - bw * .8 - y) * smoothstep(-aa, aa, p.y - top - .0036) * (1. - far_);
        lid = max(lid, max(pain, mirth) * smoothstep(-aa, aa, by - bw - y));
        if (laid == 3) lid *= max(pain, mirth);         // no mercy, no light
        PUT(line, wedge * (1. - lid));
        // The inner corner runs down beside the nose.
        PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0110, .008), vec2(.0125, -.0170), .0052, .0004)) * (1. - mirth));
      } else if (!has(64) && laid != 9) {
        // One stroke of a loaded brush: square at the nose, a needle at the temple.
        float arch2 = mix(h0, h1, smoothstep(0., .62, bt)) - smoothstep(.55, 1.05, bt) * .0130 + .0032;
        PUT(line, smoothstep(aa, -aa, abs(y - arch2) - uCast.z * .0044 * (1. - .90 * smoothstep(.30, 1., bt)) - far_ * .0010) * step(0., bt) * step(bt, 1.04));
      }
      if (has(128)) PUT(ramp(row, 3., 3.2), smoothstep(aa, -aa, abs(y - by - .0030) - bw * .75) * step(0., bt) * step(bt, 1.));
      float open_ = smoothstep(.0, .0016, top - bot - .0010 * shut);
      float inside = smoothstep(-aa, aa, top - p.y) * smoothstep(-aa, aa, p.y - bot) * step(abs(t), 1.) * open_;
      PUT(pale_, inside);
      if (fem) PUT(vec3(.50, .49, .56), inside * smoothstep(-aa, aa, p.y - top + .0028) * (1. - far_));
      if (laid == 11) {
        // Nobody's eyes. Two slits in a shutter, and what is behind them.
        float cut_ = max(abs(p.y - .0010 + .0012 * t) - (.0030 + .0011 * far_) * pow(arch, .6) * (1. - shut * (1. - pain)), abs(t) - 1.);
        PUT(line, inside); PUT(ramp(row, 20., 3.4), smoothstep(aa, -aa, cut_)); hotEye = max(hotEye, smoothstep(aa, -aa, cut_)); inside = 0.;
      }
      vec2 g = p - vec2(uGaze.x * sd, uGaze.y) * .0056 - vec2(-.0010, up * .22);
      if (fem) g.y -= up * .16;                      // the lid rests on the iris
      float r = length(g * vec2(1., .92)), ir = doll ? .0068 : fem ? .0060 : .0054 / max(1., uCast.x * uCast.x * .85);
      if (has(16384)) ir = .0026;                    // pinpricks: nobody home
      if (laid == 9) PUT(ramp(row, 17., 3.4), inside * smoothstep(ir + aa, ir - aa, r))
      else PUT(mix(ramp(row, 5., 2.6), line, fem ? .15 : .6), inside * smoothstep(ir + aa, ir - aa, r) * (1. - far_));
      PUT(line, inside * far_ * smoothstep(.0062 + aa, .0062 - aa, r * (has(16384) ? 1.7 : 1.)) * (sunk ? .0 : 1.));
      PUT(line, inside * max(smoothstep(.0034 + aa, .0034 - aa, r * (has(16384) ? 1.6 : 1.)), smoothstep(aa, .0, abs(r - ir) - .0005)) * (1. - far_ * (sunk ? 1. : .5)));
      if (fem) PUT(vec3(1.2), inside * smoothstep(.0016 + aa, .0016 - aa, length(g - vec2(.0026 * sd, .0030))) * (1. - far_));
      // Lids.
      float w = doll ? .0050 : fem ? .0028 : .0020;
      PUT(line, smoothstep(aa, -aa, abs(p.y - top - w * .4) - w * (.60 + .5 * clamp(t, -1., 1.))) * smoothstep(1.16, 1.06, abs(t)) * open_);
      // Shut: a brush mark, sprung upwards by a laugh, a tick when it hurts.
      // Where the socket is black already it is cut out in white, and bolder.
      vec3 slit = laid == 11 ? ramp(row, 20., 3.4) : sunk ? pale_ : line; float bold = sunk ? 1.6 : 1.;
      float bend = mirth * .0072 * bold * (1. - t * t) - pain * .0050 * (1. - abs(t)) * sign(t + .4) - .0020;
      PUT(slit, smoothstep(aa, -aa, abs(p.y - bend) - (.0026 * bold + far_ * .0008) * (1. - .7 * t * t)) * smoothstep(1.15, 1.05, abs(t)) * (1. - open_) * step(.5, shut + mirth));
      if (pain > .3) PUT(slit, smoothstep(aa, -aa, min(seg(p, vec2(.0170, .0040), vec2(.0280, .0110), .0018, .0002), seg(p, vec2(.0170, -.0040), vec2(.0290, -.0080), .0018, .0002))) * (1. - open_) * (1. - far_));
      if (doll) PUT(line, smoothstep(aa, -aa, seg(p, vec2(hw * .72, .0030), vec2(hw * 1.62, .0105), .0046, .0002)));
      if (doll) PUT(line, smoothstep(aa, -aa, abs(p.y - top - .0092 + .0030 * t * t) - .0007) * smoothstep(.95, .6, abs(t - .15)) * (1. - far_) * open_);
      PUT(line, smoothstep(aa, -aa, abs(p.y - bot + .0008) - .0010) * smoothstep(1.05, .7, abs(t)) * open_);
      // Bags under the eyes of men who do not sleep.
      if (!fem && !sunk || old) PUT(line, smoothstep(aa, -aa, seg(p, vec2(-.0120, -.0098), vec2(.0110, -.0088), .0003, .0010) ) * (old ? 1. : .55) * (1. - far_));
      // The scowl, and the lines across the forehead.
      if (!fem && !sunk) {
        PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0058, .0150), vec2(.0040, .0330), .0017, .0002)) * smoothstep(.2, .7, mad + float(old)) * (1. - mirth));
        if (old || mad > .5 || pain > .4) for (int i = 0; i < 2; i++) { float k = float(i); PUT(line, smoothstep(aa, -aa, abs(y - .0440 - .0125 * k + z * z * 3. - .0012 * sin(z * 190. + k * 2.)) - .0007) * smoothstep(.040 - .008 * k, .020, z) * (old ? .95 : .55) * (1. - far_)); }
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
      // From the nose past the mouth: a brush mark, thick in the middle, and
      // pushed out by a grin.
      float gq = clamp((-.0330 - y) / .0300, 0., 1.);
      float grim = abs(z - .0190 - (.0135 + .0090 * mirth) * gq - .0050 * mirth * sin(gq * PI)) - .0019 * sin(gq * PI) * (.45 + .7 * mad + .5 * opn + .4 * float(old) + .5 * mirth);
      PUT(line, smoothstep(aa, -aa, grim) * step(.001, gq) * step(gq, .999) * (fem ? mirth * .8 : 1.));
      // Mouth. It is drawn where the jaw has got to, on the open gap as well.
      float yy = y + vJ, mw = ((fem ? .0190 : .0225) + .002 * mad) * uCast.w * (1. + .32 * mirth + .12 * mad * opn), lt = z / mw;
      float body = sqrt(max(0., 1. - lt * lt));
      float one = vH.z * uFront;                    // one side of a mouth can do what the other does not
      float my = -.0605 + (1. - mad) * z * .055 - mad * z * .16 * smoothstep(.0, .02, z) + mirth * .0125 * lt * lt;
      my += (has(32768) ? .0070 * smoothstep(.004, .024, vH.z) - .0015 : 0.) - (has(65536) ? .20 * max(0., z - .008) : 0.) + pain * (.0016 * sin(vH.z * 190. + 1.) + .0030 - .0110 * lt * lt);
      float gap = opn * (.0260 + .0035 * mirth) * pow(body, mirth > .3 ? .85 : .45), hi = my + .0010, low_ = hi - gap - .0004;
      float wide_ = smoothstep(.05, .16, opn);
      if (fem) {
        // The upper lip lies in shadow, the lower one shines.
        float full_ = has(2097152) ? 1.35 : doll ? 1. : .62, bow = full_ * .0068 * pow(body, 1.3) - .0022 * exp(-z * z * 60000.), fat = full_ * .0094 * body;
        float rise = smoothstep(-aa, aa, my + bow - yy) * step(my, yy), fall = smoothstep(-aa, aa, yy - low_ + fat) * step(yy, low_ + .0004);
        PUT(doll || has(2097152) ? ramp(row, 2., has(2) ? 2.1 : 1.7) : ramp(row, 1., 1.25), rise * step(lt, 1.));
        PUT(doll || has(2097152) ? ramp(row, 2., has(2) ? 3.3 : 2.9) : ramp(row, 1., 2.3), fall * step(lt, 1.));
        PUT(ramp(row, 2., 4.6), smoothstep(aa, -aa, seg(vec2(vH.z, yy - low_), vec2(-.0055 * uFront, -.0050), vec2(.0015 * uFront, -.0054), .0013, .0004)) * (1. - far_));
      } else if (has(2)) {
        float e = smoothstep(aa, -aa, abs(yy - my + .0008) - .0074 * sqrt(max(0., 1. - z * z / (mw * mw))) * (yy > my ? .80 - .25 * exp(-z * z * 60000.) : 1.)) * step(z, mw);
        PUT(ramp(row, 2., 3.2), e);
        gloss += e * .5;
      }
      if (opn > .05) {
        float e = step(lt, 1.) * smoothstep(-aa, aa, hi - yy) * smoothstep(-aa, aa, yy - low_);
        float rim_ = step(lt, 1.08) * smoothstep(aa, -aa, max(yy - hi, low_ - yy) - .0018) * (fem ? 0. : 1.);
        PUT(line, max(e, rim_));
        // A tongue when he laughs; teeth above, and below as well when he means it.
        PUT(vec3(.42, .06, .05), e * mirth * smoothstep(aa, -aa, length(vec2(z, (yy - low_) * 1.25)) - mw * .62));
        float th = min(.0078, gap * .42) * (1. - .20 * lt * lt);
        float up_ = smoothstep(-aa, aa, th - (hi - .0006 - yy)), dn_ = smoothstep(-aa, aa, min(.0062, gap * .40) - (yy - low_ - .0006)) * max(mad, pain) * (1. - mirth) * (fem ? 0. : 1.);
        float cut_ = fem ? 0. : smoothstep(.0011, .0003, abs(fract(vH.z / .0074) - .5) * .0074) * (1. - far_);
        PUT(vec3(.90, .88, .82), e * max(up_, step(.5, dn_) * dn_) * step(lt, .93));
        PUT(line, e * cut_ * max(up_, dn_) * .8);
      }
      PUT(line, smoothstep(aa, -aa, abs(yy - my) - (.0019 + far_ * .0008) * (1. - .55 * lt)) * smoothstep(mw + .002, mw - .001, z) * (1. - wide_));
      // The corner of a laugh, and of a sneer.
      PUT(line, smoothstep(aa, -aa, seg(vec2(z, yy), vec2(mw - .0010, my + .0014), vec2(mw + .0050, my + .0060 * mirth - .0040 * mad), .0020, .0003)) * max(mirth, mad * opn) * (fem ? .6 : 1.));
      // The shadow under the lip, and a cleft.
      PUT(line, smoothstep(aa, -aa, seg(q2, vec2(.0, fem ? -.0800 : -.0785), vec2(fem ? .0095 : .0125, fem ? -.0790 : -.0770), fem ? .0018 : .0026, .0003)));
      if (!fem) PUT(line, smoothstep(aa, -aa, seg(vec2(vH.z, y), vec2(.0008, -.0960), vec2(.0, -.1080), .0006, .0014)) * (1. - far_));
      // Marks.
      if (has(4096)) {
        // Freckles, thrown like paint: across the nose and both cheeks.
        vec2 c = vec2(vH.z, y) * 190., id = floor(c), g_ = fract(c) - .5 - (vec2(hash(id), hash(id + 5.)) - .5) * .5;
        PUT(ramp(row, 1., 1.0), smoothstep(.24, .14, length(g_)) * step(.40, hash(id + 9.)) * smoothstep(.0170, .0130, abs(y + .0185 + .10 * z)) * step(z, .062) * (1. - inside) * (1. - far_) * .9);
      }
      if (has(8192)) PUT(line, smoothstep(aa, -aa, length(vec2(vH.z - .0270, y + .0470)) - .0021 - far_ * .0008));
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
      if (has(512) || (hurt & 2) != 0) {
        // Sticking plaster: a strip across the nose, and two crossed on the near cheek.
        vec2 s0 = vec2(vH.z, y + .0165 + .12 * vH.z); vec2 a1 = vec2((vH.z - vH.x) * .707 + .0110, y + .0400) + step(vH.z, .0) * 9.;
        vec2 u1 = vec2(a1.x * .80 + a1.y * .60, a1.y * .80 - a1.x * .60), u2 = vec2(a1.x * .60 - a1.y * .80, a1.y * .60 + a1.x * .80);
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
  // ---- waved hair, a fish's dress, a lantern's glass ----
  if (vT.y < 21 && !(vT.y == 20 && vT.z == 1)) {
    // Nothing drawn: most of everybody, so it is asked first.
  } else if (vT.y == 34) {
    // Set waves: every strand steps forward and back together, so the light
    // lies in bands across them, and the ink in the hollows between.
    float y = vH.y, hang_ = smoothstep(.10, -.06, y), ph = y * 46. + .6, w = max(.0006, fwidth(y) * .7);
    float set_ = .0135 * sin(ph) * hang_;
    vec2 g = vec2(vH.x - 1.5 * set_ + .020, vH.z - .030 * smoothstep(.02, .13, y));
    float a = atan(g.y, -g.x) * .105 + .3, k = a / .0165, id = floor(k), fr_ = (fract(k) - .5) * .0165;
    float jit = hash(vec2(id, 3.)), far_ = smoothstep(.0030, .0080, px);
    // The hollows: one flat of old gold, a tongue of it to every strand.
    float tone_ = cos(ph + 1.05 + a * 9.) * hang_ + (noise(vec2(a / .0050, 5.)) - .5) * .70 * (1. - .6 * far_);
    float ta = clamp(fwidth(tone_), .02, .4);
    PUT(ramp(row, mat, 2.05), smoothstep(.10 - ta, .10 + ta, tone_));
    PUT(ramp(row, mat, 4.6), smoothstep(.78 - ta, .78 + ta, -tone_) * .9);
    // The strands, thick in a hollow and gone on a crest.
    float lw = .0009 + .0016 * smoothstep(-.7, .9, cos(ph + 1.05 + a * 9.)) * (.4 + jit) + far_ * .0008;
    PUT(vec3(.010, .008, .013), smoothstep(w, -w, abs(fr_) - lw) * step(.30, jit) * (1. - .55 * far_) * smoothstep(.135, .085, y));
  } else if (vT.y == 35) {
    if (vT.z > 0) {
      // Scales, each lapped over the next, large on the hip and lost by the
      // knee, where the rays of a fin begin.
      float s0 = float(vT.z) / 50., a = atan(vQ.z, vQ.x) / 6.2832, y = vQ.y / s0, w = max(.0010, px * .6 / s0);
      vec2 g = vec2(a * 20., -y / .0400); g.x += .5 * mod(floor(g.y), 2.);
      vec2 c = vec2((fract(g.x) - .5) * .0480, fract(g.y) * .0400);
      float arc = length(vec2(c.x, max(c.y - .0060, 0.) * .86)) - .0262, on = smoothstep(.10, .02, y) * smoothstep(-.52, -.34, y + .10 * hash(floor(g)));
      float lt = dot(normalize(vF), normalize(vec3(uFront * .74, .60, .34)));
      PUT(ramp(row, mat, 4.3), smoothstep(w, -w, arc + .0050) * step(.74, hash(floor(g) + 7.)) * on * step(.25, lt));
      PUT(vec3(.010, .008, .013), smoothstep(w, -w, abs(arc) - .0016 - .0016 * smoothstep(.5, .0, lt)) * on * step(.0, c.y));
    }
  } else if (vT.y == 36) {
    // A flame, soot on the roof of the glass, and what looks out.
    float a = atan(vH.z, vH.x), y = vH.y, w = max(.0006, fwidth(y) * .7); vec2 q = vec2(a * .098, y);
    vec3 k = vec3(.010, .008, .013);
    float lick = .010 * sin(q.x * 90. + 1.) + .006 * sin(q.x * 210.);
    PUT(ramp(row, 20., 1.1), smoothstep(w, -w, .046 + lick - y));
    PUT(ramp(row, 20., 4.4), smoothstep(w, -w, seg(q + vec2(lick * .6, 0.), vec2(0., -.040), vec2(.0, .048), .060, .008)));
    PUT(mix(ramp(row, 20., 5.), vec3(1., .96, .78), .75), smoothstep(w, -w, seg(q + vec2(lick * .4, 0.), vec2(0., -.048), vec2(.0, .022), .036, .003)));
    for (int i = 0; i < 2; i++) {
      float sd = i == 0 ? 1. : -1.; vec2 e = vec2((q.x - .0390 * sd) * sd, q.y - .0060);
      float shut = clamp(uMood.x, 0., 1.), d = max(length(e * vec2(.86, 1.)) - .0215, e.y - .0085 + shut * .012 - e.x * mix(.42, .75, clamp(uMood.z, 0., 1.)));
      // Amused, they turn into two arches; hurt, into two dashes.
      if (uMood.w > .5) d = max(length(e) - .0200, .0150 - length(e + vec2(0., .0085)));
      if (uMood.w < -.5) d = seg(e, vec2(-.0160, .0040), vec2(.0170, -.0040), .0050, .0030);
      PUT(k, smoothstep(w, -w, d));
    }
  } else if (vT.y == 40) {
    // Under a great beard there is nothing to be seen.
    float w = max(.0008, fwidth(vH.y)); PUT(vec3(.010, .008, .013), smoothstep(w, -w, vH.y + .034 + .010 * sin(vH.x * 95. + 1.) - .10 * vH.x));
  } else if (vT.y == 39) {
    // A diver has no face, so the window has to make one: a frown let down over
    // it in anger, an arch for a laugh, a cross when it hurts.
    vec3 k = vec3(.010, .008, .013);
    vec2 q = vec2(abs(vH.z), vH.y - .0100); float w = max(.0006, fwidth(vH.y) * .7), mad = smoothstep(.35, .9, uMood.z), joy = smoothstep(.3, .8, uMood.w), woe = smoothstep(.3, .8, -uMood.w);
    PUT(k, smoothstep(w, -w, mix(.0700, -.0140, mad) + q.x * .80 * mad - q.y) * (1. - joy) * (1. - woe));
    float d = joy > .5 ? max(.0300 - length(q + vec2(0., .0200)), -q.y - .0140) : min(seg(q, vec2(.0, .0), vec2(.0480, .0440), .0100, .0090), seg(q, vec2(.0, .0), vec2(.0480, -.0440), .0100, .0090));
    PUT(k, max(step(.5, joy), step(.5, woe)) * smoothstep(-w, w, d));
  } else if (vT.y == 38) {
    // A great fish: one round eye, a slash for the gill, and bars over the back.
    vec3 k = vec3(.010, .008, .013);
    if (vT.z == 0) {
      float w = max(.0006, fwidth(vH.y) * .7), z = abs(vH.z); vec2 q = vH.xy, u = q - vec2(.1000, .1860);
      float side_ = step(.060, z), r = length(u);
      // It feels what he feels: a lid comes down in anger, it is a cross when
      // he is hurt, and it looks where he does.
      float mad = clamp(uMood.z, 0., 1.), woe = clamp(-uMood.w, 0., 1.), joy = clamp(uMood.w, 0., 1.);
      vec2 l = u - vec2(.0060 + uGaze.x * .02, .0);
      PUT(k, smoothstep(w, -w, r - .0600) * side_);
      PUT(mix(ramp(row, 20., 3.4), vec3(.90, .90, .86), woe), smoothstep(w, -w, r - .0480) * side_);
      PUT(k, smoothstep(w, -w, length(l) - .0250 + .0070 * mad) * side_ * (1. - woe));
      PUT(vec3(1.), smoothstep(w, -w, length(l - vec2(.0110, .0130)) - .0080) * side_ * (1. - woe));
      PUT(k, smoothstep(w, -w, max(r - .0600, dot(u, vec2(.30, -.954)) * -1. + .0560 - .0420 * mad)) * side_ * step(joy, .5));
      if (woe > .5) PUT(k, smoothstep(w, -w, min(seg(u, vec2(-.0290, -.0290), vec2(.0290, .0290), .0075, .0075), seg(u, vec2(-.0290, .0290), vec2(.0290, -.0290), .0075, .0075))) * side_);
      for (int i = 0; i < 3; i++) { float x = -.0050 - .0560 * float(i); PUT(k, smoothstep(w, -w, seg(q, vec2(x, .3300), vec2(x - .0300, .1650 - .0100 * float(i)), .0170, .0010))); }
    } else {
      float w = max(.0010, px * .6), z = abs(vQ.z);
      float y = vQ.y / .0820 + .30 * sin(z * 30.), id = floor(y), d = abs(fract(y) - .5) * .0820;
      PUT(k, smoothstep(w, -w, d - .0190 * smoothstep(.1100, .0300, z)) * step(vQ.x, .0));
    }
  } else if (vT.y == 20) {
    // An apron: where she has wiped four fingers and a thumb, all night long.
    vec2 q = vec2(vQ.z, vQ.y); float w = max(.0010, px * .6), e = 1.;
    float rag = (noise(vec2(q.x * 90., q.y * 22.)) - .5) * .020;
    for (int i = 0; i < 4; i++) { float k = float(i); e = min(e, seg(q, vec2(.050 - .036 * k, -.170 - .012 * abs(k - 1.4)), vec2(.100 - .044 * k, -.330 - .060 * hash(vec2(k, 4.))), .0165, .0030)); }
    e = min(e, seg(q, vec2(-.030, -.120), vec2(.040, -.150), .0250, .0300));
    for (int i = 0; i < 5; i++) { float k = float(i); e = min(e, length((q - vec2(.16 - .085 * k, -.44 - .13 * hash(vec2(k, 9.)))) * vec2(1., .7)) - .006 - .010 * hash(vec2(k, 5.))); }
    PUT(vec3(.56, .010, .018), smoothstep(w, -w, e + rag));
  } else if (vT.y == 38) {
    // Two bottle ends. What the eyes behind them are up to shows as black lids
    // across the white, and as nothing else.
    vec2 e = vec2(abs(vH.z) - .0400, vH.y - .0040) / .0320; float w = max(.02, fwidth(e.y) * .8);
    float shut = clamp(uMood.x, 0., 1.), mad = clamp(uMood.z, 0., 1.), joy = clamp(uMood.w, 0., 1.), woe = clamp(-uMood.w, 0., 1.);
    PUT(vec3(.93, .92, .87), 1.);
    // The upper lid: level when she is bored, down over the nose when not.
    float lid = mix(.46 - .30 * mad, 1.2, joy) - shut * .52 * (1. - joy) + e.x * mix(.10, .74, mad) * (1. - joy);
    float d = lid - e.y;
    // Amused, they are two arches; hurt, two crosses.
    d = min(d, e.y - .28 + .95 * e.x * e.x + 3. * (1. - joy));
    if (woe > .4) d = min(seg(e, vec2(-.60, -.56), vec2(.60, .56), .15, .11), seg(e, vec2(-.60, .56), vec2(.60, -.56), .15, .11));
    PUT(vec3(.010, .008, .013), smoothstep(w, -w, min(d, .97 - length(vec2(e.x * 1.04, e.y)))));
  } else {
    // ---- the pen on hands and arms ----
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
    } else if (vT.y == 37) {
      // A boxing glove: the seam where back meets palm, the leather pulled
      // together at the wrist and at the root of the thumb, and laces.
      vec3 h = vQ / sz; float w = max(.0007, px * .5 / sz), g = 1. + px * 40. / sz, bz = h.z * side;
      e = abs(bz - .0290 + 1.6 * (h.y - .070) * (h.y - .070)) - .0008 * g;
      float back = smoothstep(.030, .024, bz);
      for (int i = 0; i < 4; i++) { float x = -.0420 + .0230 * float(i); e = min(e, max(seg(h.xy, vec2(x * .82, .0180), vec2(x, .0400 + .0100 * hash(vec2(float(i), 2.))), .0030 * g, .0002), bz - .026)); }
      e = min(e, max(seg(h.xy, vec2(.0400, .0640), vec2(.0080, .0760), .0050 * g, .0002), bz - .026));
      e = min(e, max(seg(h.xy, vec2(.0380, .0860), vec2(.0180, .1000), .0034 * g, .0002), bz - .026));
      e = min(e, max(seg(h.xy, vec2(-.0700, .0660), vec2(-.0340, .0720), .0040 * g, .0002), bz - .026));
      PUT(k, smoothstep(w, -w, e));
      // Laced on the outside of the wrist, where it can be seen.
      if (h.y < .0120) {
        float u = h.y / .0190, s0 = fract(u) - .5, x = h.x;
        float la = min(abs(x - s0 * .0420), abs(x + s0 * .0420)) * .90 - .0036;
        la = max(la, abs(x) - .0230);
        PUT(k, smoothstep(w, -w, la - .0022 * g) * back);
        PUT(ramp(row, 14., 3.2), smoothstep(w, -w, la) * back);
      }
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
        vec2 b = vec2(h.z * (h.x < 0. ? uFront : -uFront), h.y) - (bib ? vec2(.0, id == 5 ? .0100 : id == 4 ? -.0820 : -.0300) : h.x < 0. ? vec2(.0, .0150) : vec2(h.z > 0. ? -uFront * .0900 : 9., .0550)); b /= big;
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
        } else if (id == 5) {
          // How deep he may be loaded.
          d = min(abs(length(b) - .0980) - .0190, max(abs(b.x) - .1720, abs(b.y) - .0170));
          d = max(d, -h.x);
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
  if (m == BEARD && has(1 << 23) && vH.x > .045) {
    // A beard with nobody's lips to be seen: when it speaks, a hole opens in it.
    // Angry it is two rows of teeth, open or shut.
    float aa = max(.0009, fwidth(vH.y) * .8), joy = clamp(uMood.w, 0., 1.), woe = clamp(-uMood.w, 0., 1.), o_ = uMood.y, grr = smoothstep(.55, .85, uMood.z) * (1. - joy) * (1. - woe) * (has(1 << 22) ? smoothstep(.0, .10, uMood.y) : 1.);
    float hw = mix(mix(.0240, .0340, grr), .0400, joy), hh = max(.0300 * smoothstep(.06, .9, o_) + .0040 * joy, (has(1 << 22) ? .0210 : .0150) * grr), z = vH.z, y = vH.y + (has(1 << 22) ? .0900 + .0480 * grr : .0790) - joy * 2.2 * z * z + (woe + 1.1 * grr) * 5. * z * z;
    float e = max(length(vec2(z / hw, (y + hh * .5 * joy) / max(hh, .0010))) - 1., joy > .5 ? (y - (has(1 << 22) ? .0060 : .0240)) / .0200 : -1.) * min(hw, hh);
    // Under a moustache of its own the hole goes right up to it.
    if (!has(1 << 22)) e = min(e, max((length(vec2(z / (hw * .84), (y + .0030) / .0250)) - 1.) * .0200, -.0030 - y) + .05 * step(o_, .10));
    float on = step(.06, o_ + joy + grr) * (has(1 << 22) ? 1. - woe : 1.), bite_ = grr, up_ = hh * mix(.42, has(1 << 22) ? .10 : .54, joy) - y;
    LAY(vec3(.010, .008, .013), smoothstep(aa, -aa, e - .0022) * on);
    LAY(vec3(.93, .90, .80), smoothstep(aa, -aa, max(e + .0016, mix(up_, min(up_, y + hh * .30), grr))) * on * max(joy, grr));
    LAY(vec3(.010, .008, .013), max(smoothstep(aa, -aa, abs(y) - .0012) * (1. - smoothstep(.25, .55, o_)), smoothstep(aa, -aa, abs(fract(z / .0110) - .5) * .0110 - .0009)) * step(e, 0.) * bite_);
    LAY(vec3(.46, .03, .05), smoothstep(aa, -aa, max(e + .0016, length(vec2(z, (y + hh * 1.35) * 1.1)) - hw * .62)) * on * (1. - grr));
  }
  // ---- what a beating leaves ----
  if (hurt != 0) {
    vec3 k0 = vec3(.010, .008, .013), red = vec3(.58, .006, .012), lint = vec3(.90, .87, .78);
    if (m == FACE || m == HAIR || m == BEARD) {
      float aa = max(.0009, fwidth(vH.y) * .8), far_ = smoothstep(.0012, .0040, aa), y = vH.y, fat = .0016 * far_;
      vec2 zy = vH.zy, sp = vH.xy; float near_ = step(.028, vH.z), front = step(.040, vH.x);
      if ((hurt & 1) != 0 && m != HAIR) {
        // From the near nostril, round the mouth and off the chin.
        float e = min(seg(zy, vec2(.0075, -.0370), vec2(.0125, -.0570), .0030, .0040), seg(zy, vec2(.0125, -.0570), vec2(.0095, -.0930), .0040, .0022));
        e = min(e, seg(zy, vec2(-.0070, -.0370), vec2(-.0085, -.0500), .0024, .0028)) - fat;
        LAY(k0, smoothstep(aa, -aa, e - .0012) * front); LAY(red, smoothstep(aa, -aa, e) * front);
      }
      if ((hurt & 256) != 0 && m == FACE) {
        float e = min(seg(sp, vec2(.0500, -.0180), vec2(.0120, -.0420), .0036, .0004) + (1. - near_), seg(zy, vec2(.0270, .0330), vec2(.0440, .0060), .0028, .0004) + (1. - front)) - fat * .6;
        LAY(k0, smoothstep(aa, -aa, e - .0013)); LAY(red, smoothstep(aa, -aa, e));
      }
      if ((hurt & 64) != 0 && m == FACE) {
        for (int i = 0; i < 3; i++) { float x = .0085 * float(i); LAY(k0, smoothstep(aa, -aa, seg(sp, vec2(.0100 + x, -.0480), vec2(.0220 + x, -.0680), .0017 + fat * .5, .0004)) * near_); }
      }
      if ((hurt & 128) != 0 && m == FACE) {
        float e = 1.;
        for (int i = 0; i < 4; i++) {
          vec2 q = sp - (i == 0 ? vec2(.0330, .0330) : i == 1 ? vec2(.0040, .0100) : i == 2 ? vec2(-.0040, -.0440) : vec2(.0380, -.0800));
          e = min(e, length(vec2(q.x, q.y * (q.y > 0. ? .45 : 1.))) - .0040);
        }
        e -= fat * .8;
        LAY(k0, smoothstep(aa, -aa, e - .0014) * near_); LAY(vec3(1.), smoothstep(aa, -aa, e) * near_);
      }
      if ((hurt & 8) != 0 && m != BEARD) {
        // A turn of bandage, pulled down over the near brow, and what has come through.
        float b = y - .0560 + .20 * vH.z, on = step(length(vH.xz), .150), e = abs(b) - .0155;
        LAY(k0, smoothstep(aa, -aa, e - .0022 - fat) * on); LAY(lint, smoothstep(aa, -aa, e) * on);
        LAY(k0, smoothstep(aa, -aa, abs(b + .16 * vH.x - .0010) - .0006) * on * step(e, 0.) * (1. - far_));
        LAY(k0, smoothstep(aa, -aa, abs(b - .10 * vH.x - .0040) - .0006) * on * step(e, 0.) * (1. - far_));
        LAY(red, smoothstep(aa, -aa, max(length(vec2((atan(vH.z, vH.x) - .72) * .080, b + .0020)) - .0120 - .0030 * noise(vH.xy * 190.), e + .0010)) * on);
      }
    }
    if (vT.y == 20 && (hurt & 32) != 0 && (m == 8 || m == 9)) {
      // The skirts of a coat, in ribbons.
      float w = max(.0010, px * .6), c = (vQ.z + vQ.x * .35) / .150, id = floor(c), f0 = (fract(c) - .5) * .150 + .012 * sin(vQ.y * 34. + id * 2.);
      float top_ = -.20 - .22 * hash(vec2(id, 4.)), d = abs(f0) - .030 * smoothstep(top_, top_ - .34, vQ.y);
      LAY(k0, smoothstep(w, -w, d) * step(vQ.y, top_ - .02));
    } else if (vT.y > 20 && vT.y < 34 || vT.y == 37) {
      float sz = float(vT.z), side = sz < 127.5 ? 1. : -1.; sz = (sz - (side < 0. ? 128. : 0.)) / 50.;
      if ((hurt & 16) != 0 && (vT.y == 21 || vT.y == 31)) {
        // Knuckles, his own and other people's.
        vec3 h = vQ / (sz * 1.14); float w = max(.0007, px * .5 / sz);
        float kx = (h.x + .0465) / .0235, ki = clamp(floor(kx), 0., 3.); vec2 q = h.xy - vec2(ki * .0235 - .0348, .0860);
        float e = min(length(q * vec2(1., .62)) - .0090 - .0030 * hash(vec2(ki, 3.)), seg(q, vec2(.0), vec2(.0030, -.0260 - .0160 * hash(vec2(ki, 8.))), .0050, .0006));
        LAY(red, smoothstep(w, -w, e - px * .3 / sz) * smoothstep(.006, .0, h.z * side));
      } else if ((hurt & 16) != 0 && vT.y == 37) {
        // Even the glove has had to be patched.
        vec3 h = vQ / sz; float w = max(.0007, px * .5 / sz), g = px * .8 / sz; vec2 a = h.xy - vec2(-.0120, .0800), u = vec2(a.x * .80 + a.y * .60, a.y * .80 - a.x * .60);
        float e = min(STRIP(u, .0300, .0088), STRIP(u.yx, .0300, .0088)), on = smoothstep(.026, .020, h.z * side);
        LAY(k0, smoothstep(w, -w, e - .0016 - g) * on); LAY(lint, smoothstep(w, -w, e) * on);
      }
      if (vT.y == 28) {
        float lu = (float(vT.z) - (side < 0. ? 128. : 0.)) / 200., a = atan(-vQ.z * side, vQ.x) * .085, w = max(.0008, px * .5), g = 1. + px * 70.; vec2 q = vec2(a, vQ.y * .40 / lu);
        if ((hurt & 32) != 0 && side > 0.) {
          // Through at the knee, with the threads still across it.
          vec2 u = q - vec2(.0600, .3950); float th = atan(u.y, u.x), e = length(u * vec2(1., .70)) - .0330 - .0070 * sin(th * 5. + 1.) - .0040 * sin(th * 11.);
          LAY(k0, smoothstep(w, -w, e - .0030 * g)); LAY(ramp(row, 1., 3.), smoothstep(w, -w, e));
          LAY(ramp(row, mat, 4.6), smoothstep(w, -w, max(abs(fract((u.y + u.x * .12) / .0200) - .5) * .0200 - .0016 * g, e)));
          e = seg(q, vec2(.0950, .1700), vec2(.0300, .2150), .0080 * g, .0004);
          LAY(k0, smoothstep(w, -w, e - .0030 * g)); LAY(ramp(row, 1., 3.), smoothstep(w, -w, e));
        }
        if ((hurt & 64) != 0) for (int i = 0; i < 3; i++) { float x = .0180 * float(i); LAY(k0, smoothstep(w, -w, seg(q, vec2(.0400 + x, .4900), vec2(.0750 + x, .5450), .0042 * g, .0004))); }
      } else if (vT.y == 30 && m != 21) {
        int id = vT.z / 32; float s0 = float(vT.z - id * 32) / 10.;
        vec3 h = vQ / s0; float w = max(.0008, px * .5 / s0), g = 1. + px * 80. / s0; vec2 q = vec2(h.z, h.y);
        if ((hurt & 32) != 0) {
          float r = .0040 * sin(q.x * 260. + q.y * 90.), e = min(seg(q, vec2(.1500, .0700), vec2(.0600, -.0060), .0002, .0150), seg(q, vec2(.0600, -.0060), vec2(.0280, -.0420), .0150, .0004));
          e = min(e, seg(q, vec2(-.0500, .1000), vec2(-.0900, .0300), .0110, .0004)) + r;
          LAY(k0, smoothstep(w, -w, e - .0034 * g)); LAY(ramp(row, 1., 3.), smoothstep(w, -w, e));
        }
        if ((hurt & 64) != 0) for (int i = 0; i < 3; i++) { float x = .0200 * float(i); LAY(k0, smoothstep(w, -w, seg(q, vec2(.0550 + x, -.1100), vec2(.0900 + x, -.0700), .0048 * g, .0004))); }
      } else if ((hurt & 256) != 0 && (vT.y == 23 || vT.y == 25)) {
        // Three across the chest: a hook, a bottle, somebody's rings.
        vec3 h = vQ / sz; float w = max(.0007, px * .5 / sz), g = px * .8 / sz, on = smoothstep(-.01, .02, h.x), e = 1.;
        for (int i = 0; i < 3; i++) { vec2 o = vec2(.0060, -.0280) * float(i), a = vec2(.1050, .0900) + o, b = vec2(.0150, .0360) + o, c = mix(a, b, .45); e = min(e, min(seg(h.zy, c, a, .0062, .0003), seg(h.zy, c, b, .0062, .0003))); }
        LAY(k0, smoothstep(w, -w, e - .0022 - g) * on); LAY(red, smoothstep(w, -w, e - g * .4) * on);
      } else if ((vT.y == 22 || vT.y == 27) && m == SKIN) {
        vec3 h = vQ / sz; float w = max(.0008, px * .5 / sz), g = 1. + px * 120. / sz; vec2 q = vec2(atan(-h.z * side, h.x) * .045, h.y);
        if ((hurt & 256) != 0 && side > 0.) {
          float e = min(seg(q, vec2(.0560, .0880), vec2(.0250, .0620), .0044 * g, .0003), seg(q, vec2(.0560, .0880), vec2(.0960, .1240), .0044 * g, .0003));
          LAY(k0, smoothstep(w, -w, e - .0022 * g)); LAY(red, smoothstep(w, -w, e));
        }
        if ((hurt & 64) != 0) for (int i = 0; i < 3; i++) { float x = .0110 * float(i); LAY(k0, smoothstep(w, -w, seg(q, vec2(.0400 + x, .2300), vec2(.0560 + x, .2720), .0030 * g, .0003))); }
      }
    }
    if ((hurt & 512) != 0 && vT.y == 38 && vH.z > 0.) {
      // The near glass, starred.
      vec2 q = vec2(vH.z - .0480, vH.y - .0100) / .0320; float w = max(.02, fwidth(q.y) * .8), r = length(q), a = atan(q.y, q.x) / 6.2832 * 7. + .12 * sin(r * 9.), id = floor(a + .5);
      LAY(k0, smoothstep(w, -w, abs(a - id) * r * .90 - .075 * smoothstep(1.5, .0, r)));
      LAY(k0, smoothstep(w, -w, max(max(dot(q, vec2(.80, .60)) - .22, dot(q, vec2(-.95, .31)) - .20), dot(q, vec2(.15, -.99)) - .24)));
    }
    if ((hurt & 512) != 0 && m == GLOWM) {
      // Glass, starred by a boot, with a piece out of it.
      // A lantern, a porthole or an eyeglass.
      bool lamp = vT.y == 36, port = vH.x > .106;
      vec2 q = lamp ? vec2(atan(vH.z, vH.x) * .098 - .0220, vH.y - .0240) : port ? vec2(vH.z - .0140, vH.y - .0120) : vec2(vH.z - .0400, vH.y - .0030); float s1 = lamp ? 1. : port ? .72 : .36; q /= s1;
      float w = max(.0006, fwidth(vH.y) * .7) / s1, r = length(q), a = atan(q.y, q.x) / 6.2832 * 7. + .10 * sin(r * 260.), id = floor(a + .5);
      float e = abs(a - id) * r * .90 - .0020 * smoothstep(.110 + .03 * hash(vec2(mod(id, 7.), 2.)), .0, r) - w * .4;
      LAY(k0, smoothstep(w, -w, e) * step(r, .100 + .04 * hash(vec2(mod(id, 7.), 5.))));
      LAY(k0, smoothstep(w, -w, max(max(dot(q, vec2(.80, .60)) - .0190, dot(q, vec2(-.95, .31)) - .0130), dot(q, vec2(.15, -.99)) - .0170)));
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
  // A figure in a street is drawn with half the lines of a portrait: one flat,
  // one black, and only the folds that say how the body is bent.
  float few = smoothstep(.0045, .0090, uUnit * length(uEye - vW));
  // People carry their own light, as they do in a comic: high, in front of
  // them, whatever the street lamps say.
  vec3 kd = normalize(vec3(uFront * .74, .60, .34) + uKeyDir * vec3(.12, .10, .10));
  // In the street the lamp stands further round to the side: one half of a body
  // is colour, and the other is not drawn at all.
  kd = normalize(mix(kd, vec3(uFront * .88, .52, .16), m == FACE ? 0. : few));
  vec3 local = ramp(row, mat, 3.);
  float dark = 1. - smoothstep(.012, .060, lum(local));
  float edge = clamp(crease * 1.5 - .22, 0., 1.), fold = clamp(-crease * 1.35 - .12, 0., 1.);
  float sh = smoothstep(.35, .65, shadowFlat(vW, normalize(vN)));
  // Light that only grazes cloth breaks up into pixels: call it shade.
  float gz = dot(normalize(vN), uKeyDir) - .07;
  if (abs(gz) < .09) gz += (noise3(vQ * 46.) - .5) * .06;   // further off, it is decided already
  float ga_ = clamp(fwidth(gz), .001, .05);
  sh *= smoothstep(-ga_, ga_, gz);
  // What an arm throws on a chest is small change at that size.
  sh = mix(sh, 1., .75 * few);
  float bib_ = 0.;
  if (!mane && m != FACE && has(1 << 23)) {
    // A beard to the belt and a brim over it would leave a hole where the
    // chest is.
    float k = smoothstep(-.10, -.15, vH.y) * smoothstep(-.62, -.42, vH.y);
    bib_ = k; fold *= 1. - k; sh = mix(sh, 1., .85 * k); open = mix(open, 1., .7 * k);
  }
  // Two ways of lighting a face are for the whole of it: from below, by whatever
  // it is he carries, and not at all, but for the bones.
  int lay = m == FACE ? (int(uGaze.w + .5) >> 17) & 15 : 0;
  if (lay == 6 || lay == 11) { kd = normalize(lay == 6 ? vec3(uFront * .62, -.70, .34) : vec3(uFront * .34, -.92, .20)); sh = 1.; open = mix(open, 1., .8); }
  float base = dot(f, kd);
  bool girl = m == FACE && has(1);
  float L = mix(base, dot(n, kd), (girl ? .14 : m == FACE ? .75 : flesh ? .26 : hard ? .8 : .18) * (m == FACE ? 1. : 1. - .9 * few));
  if (girl) sh = max(sh, calm * smoothstep(.0, .2, base));  // the nose throws no smudge under the eye
  // By night only what looks up is seen, whichever way he turns.
  if (lay == 8) L = dot(n, normalize(vec3(uFront * .22, .90, .30))) - .66;
  if (lay == 11) L = .25 + 1.6 * (dot(n, kd) - .52);
  // Pale hair is drawn in line; only dark hair is spotted black.
  float pale = smoothstep(.18, .45, lum(local));
  L += (mane ? mix(-.26, .10, pale) : m == FACE ? (girl ? .22 : .12) : flesh ? (has(1) ? .02 : -.10) : hard ? .05 : mix(-.13, .02, dark));
  L -= (1. - smoothstep(.05, .50, open)) * (m == FACE ? .40 : mane ? mix(.52, .12, pale) : .52);
  L += edge * .10 - fold * .50 + .42 * bib_;
  L -= (1. - sh) * (m == FACE ? .0 : .30);
  // Whoever waits their turn waits in the dark: what is left of them is an edge
  // of light, the white of the eyes and whatever glows. A pale shirt stays a
  // shape: five men in a row are told apart by it.
  L -= uDusk * (m == FACE ? .06 : flesh ? .14 : mix(.27, .04, pale));
  // The skirts of a coat hang behind the light; they stay in colour, and the
  // black goes to the pleats.
  float skirt = float(vT.y == 20 || vT.y == 35);
  L += .24 * skirt + (m == 19 ? mix(.12, .30, pale) : m == BEARD ? .16 * pale : 0.);
  // Teeth and candles are paper, in any light.
  if (m == EYE) { L = max(L, mix(.10, .60, smoothstep(-.45, -.35, base))); sh = 1.; }
  // What a tail is tied with is seen from anywhere: two flats and no black, or
  // the tail is one dark shape whenever it swings out of the light.
  if (m == 17 && vH.x < -.11 && vH.x > -20. && vH.y > -.12) { L = max(L, mix(.10, .60, smoothstep(-.34, -.26, base))); sh = 1.; }
  // White hair is paper with lines on it, in any light.
  if (mane) L = mix(L, max(L, m == BEARD ? .23 + .20 * base : .16 + .30 * base), pale);
  // The far arm and the far leg go into the dark: one big shape, and the near
  // side reads. A bare shoulder is one shape with the chest: it goes dark from
  // where the arm begins.
  L -= .50 * smoothstep(-.01, -.17, vW.z - uAt.z) * (flesh ? .16 + .84 * smoothstep(-.38, -.54, vH.y) : 1.) * smoothstep(-.10, -.22, vH.y);
  // The lining of a coat is what a coat is opened for: colour, never black.
  if (vT.y == 20 && m == 9) { L = max(L, .10 + .30 * smoothstep(-.2, .5, base)); sh = 1.; }

  // What is lost is lost in one piece, and what is lit keeps no small change.
  if (m != EYE && !hard && !mane) L -= few * (m == FACE ? -.05 : .02) * (1. - .8 * skirt) * (1. - .6 * bib_);

  // What hangs over is heavy: undersides go first.
  if (m != EYE && m != FACE && !mane) L -= few * mix(.26, .08, pale) * smoothstep(.20, .75, -f.y) * (1. - .8 * skirt);
  // White boots, a white coat: what somebody is known by stays paper.
  if (!mane && !hard && m != EYE) L += few * (m == FACE ? 0. : flesh ? .03 : .04 + .13 * pale);

  // One black for a whole figure, not one for every muscle: whatever is behind
  // the middle of a body is lost, and whatever reaches for somebody is lit.
  if (m != FACE && m != EYE && !mane && uHead.w >= 0.) {
    float ahead = clamp((vW.x - uAt.x) * uFront / .26, -1., 1.);
    L += few * (ahead < 0. ? .62 : .16) * ahead * (1. - .75 * pale) * (1. - .8 * skirt) * (1. - .8 * bib_) * (hard ? .4 : 1.);
  }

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
  float len = hard ? 0. : min(.80, (m == FACE ? 10. : mane ? 34. : 60.) * gr) * env * (1. - .7 * skirt) * (vT.y < 21 ? 1. : flesh ? .7 : .4) * (1. - .7 * few);
  float aa = clamp(fwidth(L) * .75, .0015, .10), Lk = L - len * st, ab_ = clamp(fwidth(Lk) * .75, .006, .30);
  float black = 1. - smoothstep(-ab_, ab_, Lk);
  // Seams, straps and hems get a line of their own, thinner in the light.
  float lw = mix(1.55, .75, smoothstep(0., .5, L));
  float seam = (1. - smoothstep(lw - .6, lw + .6, vM.z / max(mpp, 1e-5)));
  // The edge between the two flats is brushed as well, or it would show the
  // corners of the net it is measured on.
  float Lq = L - .20 * len * st;
  float lit = smoothstep(-aa, aa, Lq - (flesh ? .34 : mix(.40, .24, pale)) * (1. - .55 * few)) * mix(.0, 1., sh);

  if (mane && vT.y != 34) {
    float k = ang / .0125 + (noise(vec2(vQ.y * 9., floor(ang / .0125) * 3.1)) - .5) * 1.1, id = floor(k);
    float run = smoothstep(.38, .62, noise(vec2(vQ.y * 13. + id * 5.3, id * 1.7))) * step(.42, hash(vec2(id, 7.)));
    float w = .055 * run + mpp * .28 / .0125;
    seam = max(seam, smoothstep(w + .5 * mpp / .0125, w - .5 * mpp / .0125, abs(fract(k) - .5)) * run * step(.02, run) * smoothstep(.0100, .0050, mpp));
  }
  // Pigment.
  float wash = (noise3(vQ * 7. + 3.) - .5) * .12 * (1. - .7 * few);
  float tone = mix(1.95, 3.15 + .75 * few, lit) + shift * .7 + wash + edge * .25;
  vec3 alb = ramp(row, mat, tone);
  if (pt.z > 0.) {
    float mate = m == 6 ? 7. : m == 8 ? 9. : m == 10 ? 11. : mat;
    alb = mix(alb, ramp(row, mate, tone), pt.z);
  }
  // Shadows of skin go to blood; all others lean to the night. Black cloth is
  // a deep blue in the light, or it would be a hole in the page.
  if (flesh) alb *= mix(vec3(1.10, .76, .66), vec3(1.), lit);
  else alb *= mix(vec3(.82, .84, 1.14), vec3(1.), lit);
  if (lay == 6 || lay == 11) alb = mix(alb, ramp(row, 20., 3.6), .55 * lit);
  alb += dark * vec3(.010, .012, .026) * (.6 + lit);
  alb = mix(alb, over, ink);
  vec3 amb = mix(uGround, uSky, .62), key = mix(uKey, vec3(lum(uKey)), .45);
  vec3 lightc = amb * .52 + key * .90;
  if (uTone > 0.) lightc = mix(vec3(1.), lightc / max(lum(lightc), .02), .30) * uTone;
  // And what is lit is lit: paper white and full colour next to the black.
  alb = mix(alb, max(mix(vec3(lum(alb)), alb, 1.22), 0.), few);
  lightc *= 1. + .26 * few * lit * (1. - uDusk);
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
  if (mane && vT.y != 34) {
    // Black, with a few locks picked out.
    float band = 1. - abs(dot(f, normalize(v + vec3(0., .85, .15))) - .90) / .13;
    // Light on hair runs with the comb: a row of strokes, not a patch.
    float comb_ = noise(vec2(ang / .0042, vQ.y * 6.)) * .65 + noise(vec2(ang / .0110, vQ.y * 4. + 7.)) * .35;
    float grease = smoothstep(.6, .9, shine) * (1. - pale);
    // On grease only the top of the ring shows, as one stroke or two.
    if (grease > .5) { comb_ = .36 + .5 * smoothstep(.35, .60, comb_); band = clamp(band, 0., 1.) * smoothstep(.42, .62, f.y); }
    band = smoothstep(.46, .54, clamp(band, 0., 1.) * (.25 + 1.15 * comb_)) * (m == BEARD ? pale : 1.);
    // Greased, it throws the lamp back white: that is what is left of a black
    // head on a black page.
    c = mix(c, mix(ramp(row, mat, 4.4), vec3(.70, .76, .86), grease) * lightc, band * .85);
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
  seam *= 1. - .65 * few;
  float fk = fold * (m == FACE ? .72 : mane ? 0. : vT.y > 27 ? .7 : 1.), af = clamp(fwidth(fk) * .7, .01, .25);
  float line = smoothstep(.47 - af, .47 + af, fk - (m == FACE ? 0. : .34 * few));
  black = max(max(black * (1. - bite), line), seam * (m == EYE ? 0. : 1.));
  if (m == FACE) black *= (1. - ink) * (1. - calm);
  if (vT.y == 38) black = 0.;
  // What the pen has filled is the same black as what the brush has.
  if (ink > 0.) black = max(black, ink * smoothstep(.030, .012, lum(over)));
  // On the side away from the light the form comes back as one flat of colour,
  // cut hard: black lies between two lights, and no body sinks into the night.
  float bk = dot(normalize(vN), normalize(vec3(-uFront * .92, .22, .05))), ba = clamp(fwidth(bk), .01, .2);
  float back_ = smoothstep(.72 + .10 * few - ba, .72 + .10 * few + ba, bk) * (m == FACE || mane || hard ? 0. : 1.) * step(.35, open);
  vec3 far2 = ramp(row, mat, 1.7) * mix(vec3(1.), uRim / max(lum(uRim), .02), .45) * lum(lightc) * .85;
  c = mix(c, vec3(.0060, .0052, .0090), black);
  c = mix(c, far2, black * back_ * (1. - line) * (1. - seam));
  float nv = max(0., dot(f, v)), nv2 = nv * nv;
  float off = nv2 / max(fwidth(nv2), 1e-4);          // pixels in from the outline
  float heat = clamp(uGlow.a, 0., 1.);
  float wide = 6. * clamp(.0042 / mpp, .7, 3.);
  // A warning is an edge, and most of it is outside of them (`uHalo`): inside
  // it a thin limb would be nothing but red.
  wide *= mix(1., .36, smoothstep(.45, .80, heat));
  float rim = smoothstep(wide + .7, wide - .7, off) * smoothstep(.34, .16, fwidth(nv2)) * smoothstep(.05, .25, dot(f, vec3(-uFront * .90, .36, -.22)));
  rim *= smoothstep(.20, .50, heat) * smoothstep(.12, .30, open) * (m == EYE ? 0. : 1.);
  if (uDusk > 0.) {
    // Three signs of life: the planes of the face, a hand, and an edge of lamp
    // light down one side that the brush keeps losing.
    c *= 1. - mix(.30, .16, pale) * uDusk * (1. - rim);
    // And one ink for all of them, the ink of the page: a row of men who wait is
    // a frieze, and whoever steps out of it steps into colour.
    vec3 page_ = uRim / max(max(uRim.r, max(uRim.g, uRim.b)), .02);
    // One thing each keeps: whatever on them shouts loudest.
    float mx_ = max(local.r, max(local.g, local.b)), loud = smoothstep(.62, .80, (mx_ - min(local.r, min(local.g, local.b))) / max(mx_, .01)) * smoothstep(.22, .40, mx_) * (flesh ? 0. : 1.);
    c = mix(c, page_ * lum(c) * 1.10, mix(.34, .60, smoothstep(.7, 1.1, uDusk)) * (1. - .85 * loud) * min(uDusk, 1.) * (1. - rim));
    float lost = smoothstep(.36, .46, noise(vec2(vW.y * 5.5 + uAt.x * 3., 4.))), w_ = wide * .62;
    float cut_ = smoothstep(w_ + .7, w_ - .7, off) * smoothstep(.34, .16, fwidth(nv2)) * smoothstep(.10, .30, dot(f, vec3(sign(uKeyDir.x + .001) * .90, .36, -.12))) * smoothstep(.10, .25, open);
    c = mix(c, uRim / max(max(uRim.r, max(uRim.g, uRim.b)), .02) * .62, cut_ * lost * uDusk);
  }
  if (uFrieze > 0.) {
    // A crowd is a frieze: ink, and the one colour the shadows of this page are
    // printed in, whatever they wear. Each keeps the loudest thing on them, and
    // steps into colour with their turn.
    float mx_ = max(local.r, max(local.g, local.b)), loud = smoothstep(.62, .80, (mx_ - min(local.r, min(local.g, local.b))) / max(mx_, .01)) * smoothstep(.22, .40, mx_) * (flesh ? 0. : 1.);
    float v_ = lum(alb), up_ = smoothstep(.10, .55, v_);
    vec3 flat_ = uWash * mix(.42, 1.35, up_) + vec3(.09) * smoothstep(.45, .8, v_);
    vec3 crowd_ = mix(uWash * .07, flat_, smoothstep(.35, .65, lit) * smoothstep(.02, .06, v_));
    float w_ = wide * .75, edge_ = smoothstep(w_ + .7, w_ - .7, off) * smoothstep(.34, .16, fwidth(nv2)) * smoothstep(.10, .30, dot(f, vec3(sign(uKeyDir.x + .001) * .90, .36, -.12))) * smoothstep(.10, .25, open);
    crowd_ = mix(crowd_, uRim / max(max(uRim.r, max(uRim.g, uRim.b)), .02) * .80, edge_);
    c = mix(c, crowd_, uFrieze * (1. - .80 * loud) * (1. - rim) * (m == GLOWM ? 0. : 1.));
  }
  c = mix(c, uGlow.rgb, rim);
  if (m == GLOWM) {
    c = ramp(row, mat, 3.) * (1. + glow * 1.4);
    if (vT.y == 36) c = mix(c, over * (1. + glow * step(.05, lum(over))), ink);
    else c += vec3(.9) * smoothstep(.80, .90, dot(n, h));
    if (vT.y == 39) c = mix(c, over, ink);
  } else if (glow > 0.) c += ramp(row, mat, 4.) * glow * 2.2;
  if (hotEye > 0.) c = mix(c, ramp(row, 20., 3.4) * 1.5, hotEye);
  if (mk.a > 0.) c = mix(c, mk.rgb * lightc * mix(.74, 1.04, lit), mk.a);
  c += uFlash * alb * vec3(.7, .8, 1.) * .8;
  c = fog(c, vW);
  // Struck, they flare in their own colours and keep their blacks; only an
  // amount of one makes paper of them.
  vec3 own = uTint.a < .99 ? c * 1.35 + uTint.rgb * .22 : uTint.rgb;
  c = mix(c, own * mix(.012, 1., 1. - black), uTint.a);
  oC = vec4(c, uOurs > .5 ? 1. : .97);   // which of them is a hero: see the great lamp in grade.frag
}
