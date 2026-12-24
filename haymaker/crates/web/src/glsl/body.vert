// People and things: up to four bones a vertex, read from a texture.
layout(location=0) in vec3 aP;
layout(location=1) in vec4 aN;
layout(location=2) in vec4 aM;
layout(location=3) in vec4 aB;
layout(location=4) in vec4 aW;
layout(location=5) in vec4 aQ;
uniform mat4 uVP;
uniform sampler2D uBones;
uniform vec4 uAt;       // place, size
uniform vec4 uHead;     // head centre at rest, face unit
uniform float uSide, uRow, uFlip;
uniform vec2 uSmear;    // strength, streak seed
uniform vec4 uMood;     // shut, open, anger, talk
uniform float uInk;     // outline width in metres; zero for the body itself
out vec3 vW, vN, vQ, vH;
out vec3 vM;            // crease, openness, line weight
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
    p.y -= k * .026 * uHead.w; p.x -= k * .007 * uHead.w;
    float s = smoothstep(.012, .030, abs(vH.z)) * smoothstep(.02, .0, abs(vH.y + .058)) * step(.05, vH.x);
    p.y += s * uMood.z * -.004 * uHead.w;
  }
  // Faces are lit as if they were rounder than they are, which keeps small
  // bumps from breaking up the expression.
  if (vT.x == 24) nf = normalize(mix(n, normalize(vH * vec3(1., .8, 1.1) + vec3(.02, .01, 0.)), .55));
  mat3x4 m = pose(uRow * 2.);
  vec3 q = vec4(p, 1.) * m;
  n = normalize(vec4(n, 0.) * m); nf = normalize(vec4(nf, 0.) * m);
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
      q -= d * back * uSmear.x * mix(.18, 1., limb) * smoothstep(.045, .16, l) * (.45 + .9 * s);
    }
  }
#endif
  float line = aQ.w * 4.;
  q += n * uInk * line * (.72 + .5 * aM.y / 255.);
  vec3 w = vec3(q.x * uSide, q.y, q.z) * uAt.w + uAt.xyz;
  vN = vec3(nf.x * uSide, nf.y, nf.z);
  vW = w; vQ = aQ.xyz * 2.; vM = vec3(aN.w, aM.y / 255., line);
  w.y *= uFlip;
  gl_Position = uVP * vec4(w, 1.);
}
