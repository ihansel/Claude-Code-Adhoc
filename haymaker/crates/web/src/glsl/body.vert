// People and things: up to four bones a vertex, read from a texture.
layout(location=0) in vec3 aP;
layout(location=1) in vec4 aN;
layout(location=2) in vec4 aM;
layout(location=3) in vec4 aB;
layout(location=4) in vec4 aW;
layout(location=5) in vec4 aQ;
layout(location=6) in vec4 aF;
uniform mat4 uVP;
uniform sampler2D uBones;
uniform vec4 uAt;       // place, size
uniform vec4 uHead;     // head centre at rest, face unit
uniform float uSide, uRow, uFlip;
uniform vec2 uSmear;    // strength, streak seed
uniform vec4 uGaze;     // as the face reads it: only the first bit matters here
uniform vec4 uMood;     // eyes shut, mouth open, anger, mirth
uniform float uBulk;    // metres of flesh more than was sculpted, below the chin
uniform float uInk;     // outline width in metres; zero for the body itself
uniform float uHalo;    // how much paper is left around them
uniform float uLine;    // 1: the light behind them, 2: the ink outside that
uniform float uBehind;  // pushes the outline back, so that only the silhouette keeps it
uniform vec3 uKeyDir, uEye;
out vec3 vW, vN, vQ, vH, vF;
out vec3 vM;            // crease, openness, metres to the nearest seam
out float vJ;           // how far the jaw has carried it, on the face map
flat out ivec3 vT;      // material, pattern, size
mat3x4 bone(float i, float r) {
  int x = int(i + .5) * 3, y = int(r + .5);
  return mat3x4(texelFetch(uBones, ivec2(x, y), 0), texelFetch(uBones, ivec2(x + 1, y), 0), texelFetch(uBones, ivec2(x + 2, y), 0));
}
mat3x4 pose(float r) {
  mat3x4 m = bone(aB.x, r) * aW.x;
  if (aW.y > 0.) m += bone(aB.y, r) * aW.y;
  if (aW.z > 0.) m += bone(aB.z, r) * aW.z;
  if (aW.w > 0.) m += bone(aB.w, r) * aW.w;
  return m;
}
void main() {
  vec3 p = aP, n = normalize(aN.xyz), nf = n;
  vT = ivec3(aM.x + .5, aM.z + .5, aM.w + .5);
  vH = (aP - uHead.xyz) / uHead.w;
  if (uHead.w > 0. && (vT.x == 24 || vT.x == 18)) {
    // The jaw drops.
    float k = smoothstep(-.0575, -.0635, vH.y) * smoothstep(-.03, .035, vH.x) * uMood.y;
    if (vT.x == 18 && (int(uGaze.w + .5) >> 22 & 1) != 0) {
      // A moustache says what the mouth under it cannot: it parts and goes up
      // for a laugh or a roar, and hangs in pain.
      float out_ = smoothstep(.0, .050, abs(vH.z)), joy = max(uMood.w, 0.), woe = max(-uMood.w, 0.), wide = max(joy, min(1., uMood.y * 1.3) * (1. - woe)), lip = smoothstep(.030, .066, vH.x) * smoothstep(-.180, -.120, vH.y);
      if (abs(vH.z) > .085 || vH.x > .058) {
        p.z += sign(vH.z) * wide * (.006 + .026 * smoothstep(-.050, -.110, vH.y)) * smoothstep(.0, .010, abs(vH.z)) * lip * uHead.w;
        p.y += ((.006 + .034 * out_ * smoothstep(-.044, -.075, vH.y)) * wide - .024 * out_ * woe) * lip * uHead.w;
      }
      if (vH.y > -.125) k = 0.;
    }
    p.y -= k * .026 * uHead.w; p.x -= k * .007 * uHead.w;
    float s = smoothstep(.012, .030, abs(vH.z)) * smoothstep(.02, .0, abs(vH.y + .058)) * step(.05, vH.x);
    p.y += s * uMood.z * -.004 * uHead.w;
  }
  if (uBulk != 0.) p += n * uBulk * smoothstep(-.16, -.34, vH.y);
  vJ = uHead.w > 0. ? (p.y - aP.y) / uHead.w : 0.;
  // Faces are lit as if they were rounder than they are, which keeps small
  // bumps from breaking up the expression.
  vec3 ff = length(aF.xyz) > .1 ? normalize(aF.xyz) : n;
  if (vT.x == 24) {
    vec3 egg = normalize(vH * vec3(1., .8, 1.1) + vec3(.02, .01, 0.));
    nf = normalize(mix(n, egg, .30));
    // A woman's is lit as an egg, or nearly: one shadow with one edge.
    if ((int(uGaze.w + .5) & 1) != 0) ff = normalize(mix(ff, egg, .80));
  }
  mat3x4 m = pose(uRow * 2.);
  vec3 q = vec4(p, 1.) * m;
  n = normalize(vec4(n, 0.) * m); nf = normalize(vec4(nf, 0.) * m); ff = normalize(vec4(ff, 0.) * m);
#ifndef DEPTH
  if (uSmear.x > 0.) {
    // Whatever trails a fast limb is dragged out behind it.
    vec3 d = q - vec4(p, 1.) * pose(uRow * 2. + 1.);
    float l = length(d);
    if (l > .045) {
      float back = max(0., -dot(n, d / l));
      float s = fract(sin(dot(floor(aP.yz * 46.) + uSmear.y, vec2(12.98, 78.2))) * 43758.5);
      // Limbs smear; heads and ribs barely.
      float limb = max(smoothstep(.20, .34, abs(aP.z)), smoothstep(.54, .40, aP.y / max(uHead.y, .1)));
      d *= min(1., .30 / l);
      q -= d * back * uSmear.x * mix(.18, 1., limb) * smoothstep(.045, .16, l) * (.45 + .9 * s);
    }
  }
#endif
  float line = aQ.w * 4.;
  // A brush, not a pen: heavy underneath and away from the light, thin where
  // the light bites, never quite even.
  float press = .62 + .62 * (1. - smoothstep(-.6, .5, dot(vec3(n.x * uSide, n.yz), uKeyDir))) + .30 * sin(aP.y * 23. + aP.x * 31. + aP.z * 17.);
  if (uLine > 0.) {
    // The backlight is a brush stroke too: it swells and dies along the edge.
    float a = smoothstep(.15, .85, dot(vec3(n.x * uSide, n.yz), normalize(vec3(-uSide * .90, .36, -.22))));
    press = uLine < 1.5 ? .30 + 1.30 * a : press * mix(1., .55, a) + (.30 + 1.30 * a) * .62;
    // But the paper round whoever matters is cut with a knife.
    press = mix(press, uLine < 1.5 ? 1.25 : 1.45, uHalo);
  }
  q += n * uInk * line * press;
  vec3 w = vec3(q.x * uSide, q.y, q.z) * uAt.w + uAt.xyz;
  vN = vec3(nf.x * uSide, nf.y, nf.z); vF = vec3(ff.x * uSide, ff.y, ff.z);
  vW = w; vQ = aQ.xyz * 2.; vM = vec3(aN.w, aM.y / 255., aF.w * .03 * uAt.w);
  w.y *= uFlip;
  // Where a limb runs on from the trunk there is no outline, and skin that folds
  // there must not show the ink behind it either.
  // A finger's breadth of depth is not worth a line anywhere: it reads as grit.
  float back = uInk > 0. ? max(uBehind, .010) + .07 * (1. - smoothstep(.02, .16, line)) : 0.;
  if (back > 0.) w += normalize(w - uEye) * back;
  gl_Position = uVP * vec4(w, 1.);
}
